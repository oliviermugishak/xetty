use crate::config::DownloadConfig;
use crate::playlist::DownloadItem;
use crate::url::{extract_video_id, is_valid_youtube_url};
use console::style;
use std::process::Command;

pub struct DownloadResult {
    pub success: bool,
    pub video_id: String,
    pub title: Option<String>,
    pub error: Option<String>,
}

pub struct Downloader {
    config: DownloadConfig,
}

impl Downloader {
    pub fn new(config: DownloadConfig) -> Self {
        Self { config }
    }

    /// Download multiple videos sequentially
    pub async fn download_all(&self) -> Vec<DownloadResult> {
        let items = self.resolve_urls().await;
        let mut results = Vec::new();

        for item in items {
            let result = self.download_item(&item).await;
            results.push(result);
        }

        results
    }

    /// Resolve all URLs into download items
    async fn resolve_urls(&self) -> Vec<DownloadItem> {
        let mut items = Vec::new();

        for url in &self.config.urls {
            if crate::url::is_playlist_url(url) {
                match crate::playlist::get_playlist_entries(url, self.config.max_items).await {
                    Ok(playlist_items) => {
                        items.extend(playlist_items);
                    }
                    Err(e) => {
                        eprintln!("{} Failed to resolve playlist {}: {}", 
                            style("✗").red(), url, e);
                    }
                }
            } else {
                // Single video
                let video_id = extract_video_id(url).unwrap_or_else(|| "unknown".to_string());
                items.push(DownloadItem {
                    id: video_id,
                    url: url.clone(),
                    title: None,
                    index: None,
                });
            }
        }

        items
    }

    /// Download a single item
    async fn download_item(&self, item: &DownloadItem) -> DownloadResult {
        // Validate URL
        if !is_valid_youtube_url(&item.url) {
            return DownloadResult {
                success: false,
                video_id: item.id.clone(),
                title: item.title.clone(),
                error: Some(format!("Invalid URL: {}", item.url)),
            };
        }

        println!(
            "{} Downloading: {} ({})",
            style("→").cyan(),
            item.title.as_deref().unwrap_or(&item.id),
            item.id
        );

        // Build yt-dlp command
        let mut cmd = Command::new("yt-dlp");

        // Add format options
        if self.config.output_format.is_audio() {
            cmd.args([
                "-x",
                "--audio-format",
                self.config.output_format.audio_format_for_yt_dlp(),
            ]);
        } else {
            let format_selector = self.config.output_format.video_format_selector(self.config.quality.as_ref());
            cmd.args(["-f", &format_selector]);
            cmd.args(["--merge-output-format", self.config.output_format.merge_output_format()]);
        }

        // Set output template
        let output_path = self.config.output_dir.display().to_string();
        let output_template = format!("{}/%(title)s.%(ext)s", output_path);
        cmd.args(["-o", &output_template]);

        // Add progress and newline options
        cmd.args(["--newline", "--progress"]);

        cmd.arg(&item.url);

        // Create output directory if needed
        if let Err(e) = std::fs::create_dir_all(&self.config.output_dir) {
            return DownloadResult {
                success: false,
                video_id: item.id.clone(),
                title: item.title.clone(),
                error: Some(format!("Failed to create output directory: {}", e)),
            };
        }

        // Run download
        match cmd.output() {
            Ok(output) => {
                if output.status.success() {
                    println!("{} Downloaded: {}", style("✓").green(), item.id);
                    DownloadResult {
                        success: true,
                        video_id: item.id.clone(),
                        title: item.title.clone(),
                        error: None,
                    }
                } else {
                    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                    let error_msg = if stderr.is_empty() {
                        "Unknown error".to_string()
                    } else {
                        stderr.lines().last().unwrap_or("Unknown error").to_string()
                    };
                    eprintln!("{} Failed: {} ({})", style("✗").red(), item.id, error_msg);
                    DownloadResult {
                        success: false,
                        video_id: item.id.clone(),
                        title: item.title.clone(),
                        error: Some(error_msg),
                    }
                }
            }
            Err(e) => {
                let err = if e.kind() == std::io::ErrorKind::NotFound {
                    "yt-dlp not found".to_string()
                } else {
                    e.to_string()
                };
                eprintln!("{} Error: {} ({})", style("✗").red(), item.id, err);
                DownloadResult {
                    success: false,
                    video_id: item.id.clone(),
                    title: item.title.clone(),
                    error: Some(err),
                }
            }
        }
    }

    /// Print download summary
    pub fn print_summary(&self, results: &[DownloadResult]) {
        let completed = results.iter().filter(|r| r.success).count();
        let failed = results.iter().filter(|r| !r.success).count();

        println!("\n{}", style("Download summary:").bold().cyan());
        println!("  {} {}", style("Completed:").green(), completed);
        println!("  {} {}", style("Failed:").red(), failed);
    }
}