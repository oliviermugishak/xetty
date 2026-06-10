use crate::error::XettyError;
use serde::Deserialize;
use std::process::Command;

/// Represents a playlist entry from yt-dlp
#[derive(Debug, Deserialize, Clone)]
pub struct PlaylistEntry {
    pub id: String,
    pub title: Option<String>,
    pub url: Option<String>,
    #[serde(rename = "playlist_index")]
    pub playlist_index: Option<usize>,
}

/// Represents resolved download item
#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub id: String,
    pub url: String,
    pub title: Option<String>,
    pub index: Option<usize>,
}

/// Get playlist entries using yt-dlp
pub async fn get_playlist_entries(
    playlist_url: &str,
    max_items: Option<usize>,
) -> Result<Vec<DownloadItem>, anyhow::Error> {
    let output = Command::new("yt-dlp")
        .args([
            "--flat-playlist",
            "--dump-json",
            "--skip-download",
            "--quiet",
        ])
        .arg(playlist_url)
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                XettyError::YtDlpMissing.into()
            } else {
                anyhow::anyhow!("Failed to run yt-dlp: {}", e)
            }
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow::anyhow!("yt-dlp failed: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let entries: Vec<PlaylistEntry> = stdout
        .lines()
        .filter_map(|line| {
            serde_json::from_str(line).ok()
        })
        .collect();

    let limit = max_items.unwrap_or(entries.len());
    if max_items.is_none() && entries.len() > 50 {
        return Err(XettyError::PlaylistTooLarge.into());
    }

    let items: Vec<DownloadItem> = entries
        .into_iter()
        .take(limit)
        .map(|entry| {
            // Build full URL from video ID
            let url = format!(
                "https://www.youtube.com/watch?v={}",
                entry.id
            );
            DownloadItem {
                id: entry.id,
                url,
                title: entry.title,
                index: entry.playlist_index,
            }
        })
        .collect();

    Ok(items)
}

/// Build full YouTube URL from video ID
pub fn build_video_url(video_id: &str) -> String {
    format!("https://www.youtube.com/watch?v={}", video_id)
}