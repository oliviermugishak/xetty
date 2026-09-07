use crate::config::DownloadConfig;
use crate::error::XettyError;
use crate::playlist::DownloadItem;
use crate::url::{extract_video_id, is_valid_youtube_url};
use console::style;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::AsyncBufReadExt;
use tokio::process::Command;
use tokio::sync::{Notify, Semaphore};

pub struct DownloadResult {
    pub success: bool,
    pub video_id: String,
    pub title: Option<String>,
    pub error: Option<String>,
}

pub struct Downloader {
    config: DownloadConfig,
    multi_progress: MultiProgress,
}

impl Downloader {
    pub fn new(config: DownloadConfig) -> Self {
        Self {
            config,
            multi_progress: MultiProgress::new(),
        }
    }

    /// Download multiple videos concurrently using worker pool.
    ///
    /// `aborted` mirrors the abort signal as a plain flag so workers spawned
    /// after the Ctrl+C notification (which only wakes current waiters) still
    /// see it.
    pub async fn download_all(
        &self,
        abort_notify: Arc<Notify>,
        aborted: Arc<AtomicBool>,
    ) -> Vec<DownloadResult> {
        // Playlist resolution can take a while — abort must work during it too
        // (notify_waiters before any worker exists would otherwise be swallowed).
        let items = tokio::select! {
            _ = abort_notify.notified() => Vec::new(),
            items = self.resolve_urls() => items,
        };

        if items.is_empty() {
            return Vec::new();
        }

        println!(
            "{} Starting {} download(s) with {} worker(s)...",
            style("→").cyan(),
            items.len(),
            self.config.concurrency
        );
        println!("{} Press Ctrl+C to cancel...", style("ℹ").blue());

        let semaphore = Arc::new(Semaphore::new(self.config.concurrency));
        let mut handles = Vec::new();

        for item in items {
            let sem = semaphore.clone();
            let config = self.config.clone();
            let multi_progress = self.multi_progress.clone();
            let abort = abort_notify.clone();
            let aborted = aborted.clone();

            let handle = tokio::spawn(async move {
                // Check the flag first: covers workers spawned after the notify
                // fired (notify_waiters only wakes tasks already waiting).
                if aborted.load(Ordering::SeqCst) {
                    return DownloadResult {
                        success: false,
                        video_id: item.id.clone(),
                        title: item.title.clone(),
                        error: Some("Cancelled".to_string()),
                    };
                }
                tokio::select! {
                    _ = abort.notified() => {
                        // Abort requested, return without downloading
                        DownloadResult {
                            success: false,
                            video_id: item.id.clone(),
                            title: item.title.clone(),
                            error: Some("Cancelled".to_string()),
                        }
                    }
                    result = async {
                        let _permit = sem.acquire().await.unwrap();
                        Self::download_item_static(&item, &config, multi_progress).await
                    } => result
                }
            });
            handles.push(handle);
        }

        let mut results = Vec::new();
        for handle in handles {
            if let Ok(result) = handle.await {
                results.push(result);
            }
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
                        eprintln!(
                            "{} Failed to resolve playlist {}: {}",
                            style("✗").red(),
                            url,
                            e
                        );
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

    /// Spawn a yt-dlp download for one item, streaming its output into the
    /// progress bar. The child is killed when this future is dropped (abort).
    async fn download_item_static(
        item: &DownloadItem,
        config: &DownloadConfig,
        multi_progress: MultiProgress,
    ) -> DownloadResult {
        // Validate URL
        if !is_valid_youtube_url(&item.url) {
            return DownloadResult {
                success: false,
                video_id: item.id.clone(),
                title: item.title.clone(),
                error: Some(XettyError::InvalidUrl(item.url.clone()).to_string()),
            };
        }

        let bar = multi_progress.add(ProgressBar::new(100));
        bar.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner} {msg} [{elapsed_precise}] {pos}/100")
                .unwrap(),
        );
        let progress_msg = match item.index {
            Some(i) => format!(
                "Downloading {}: {}",
                i,
                item.title.as_deref().unwrap_or(&item.id)
            ),
            None => format!("Downloading: {}", item.title.as_deref().unwrap_or(&item.id)),
        };
        bar.set_message(progress_msg);

        // Create output directory if needed
        if let Err(e) = std::fs::create_dir_all(&config.output_dir) {
            bar.finish();
            return DownloadResult {
                success: false,
                video_id: item.id.clone(),
                title: item.title.clone(),
                error: Some(XettyError::OutputDirCreation(e).to_string()),
            };
        }

        // Build yt-dlp command
        let format_selector = if config.audio_only {
            // Audio-only mode: use best audio, skip extraction/conversion
            String::from("bestaudio/best")
        } else if config.output_format.is_audio() {
            config.output_format.video_format_selector(None)
        } else {
            config
                .output_format
                .video_format_selector(config.quality.as_ref())
        };

        let output_template = format!("{}/%(title)s.%(ext)s", config.output_dir.display());

        let mut cmd = Command::new("yt-dlp");
        cmd.args(["-f", &format_selector]);
        cmd.args(["--newline", "--progress"]);
        // Parsed stdout must be clean of ANSI codes for stable progress matching.
        cmd.args(["--color", "never"]);
        // No forced player clients: yt-dlp's maintained defaults handle the
        // YouTube client/PO Token policy, and forcing a list (e.g. mweb) makes
        // downloads demand GVS PO Tokens we can't supply.
        cmd.arg("--output").arg(&output_template);
        cmd.arg(&item.url);
        // Kill yt-dlp when this future is dropped (Ctrl+C abort) — otherwise
        // cancelled downloads keep running and writing files in the background.
        cmd.kill_on_drop(true);
        // Don't overwrite finished downloads when retrying the same item.
        cmd.arg("--no-overwrites");

        if config.audio_only {
            // Audio-only mode: no extraction, no conversion, keep default format
        } else if config.output_format.is_audio() {
            cmd.arg("-x")
                .arg("--audio-format")
                .arg(config.output_format.audio_format_for_yt_dlp());
        } else {
            cmd.arg("--merge-output-format")
                .arg(config.output_format.merge_output_format());
        }

        let result = run_with_progress(cmd, &bar).await;

        let result = match result {
            Ok(status) => {
                if status {
                    bar.finish();
                    println!("{} Downloaded: {}", style("✓").green(), item.id);
                    DownloadResult {
                        success: true,
                        video_id: item.id.clone(),
                        title: item.title.clone(),
                        error: None,
                    }
                } else {
                    bar.finish();
                    let error_msg =
                        XettyError::DownloadFailed("yt-dlp process exited with error".to_string())
                            .to_string();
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
                bar.finish();
                let err = if e.kind() == std::io::ErrorKind::NotFound {
                    XettyError::YtDlpMissing.to_string()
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
        };

        result
    }

    /// Print download summary
    pub fn print_summary(&self, results: &[DownloadResult]) {
        let completed = results.iter().filter(|r| r.success).count();
        let failed = results.iter().filter(|r| !r.success).count();

        println!("\n{}", style("Download summary:").bold().cyan());
        println!("  {} {}", style("Completed:").green(), completed);
        println!("  {} {}", style("Failed:").red(), failed);

        if failed > 0 {
            println!("\n{}", style("Failed downloads:").bold().red());
            for result in results.iter().filter(|r| !r.success) {
                let title = result.title.as_deref().unwrap_or(&result.video_id);
                let error = result.error.as_deref().unwrap_or("unknown error");
                println!("  {} {} - {}", style("✗").red(), title, error);
            }
        }
    }
}

/// Run a yt-dlp child process, parsing `--newline` progress lines into the bar.
///
/// stdout is parsed for progress; stderr is drained in the background so the
/// child never blocks on a full pipe.
async fn run_with_progress(mut cmd: Command, bar: &ProgressBar) -> std::io::Result<bool> {
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    let mut child = cmd.spawn()?;

    // Drain stderr concurrently; yt-dlp writes warnings/errors there.
    let stderr = child.stderr.take();
    let stderr_task = tokio::spawn(async move {
        let mut collected = String::new();
        if let Some(stderr) = stderr {
            let mut reader = tokio::io::BufReader::new(stderr);
            let mut line = String::new();
            while reader.read_line(&mut line).await.unwrap_or(0) > 0 {
                collected.push_str(&line);
                line.clear();
            }
        }
        collected
    });

    if let Some(stdout) = child.stdout.take() {
        let mut reader = tokio::io::BufReader::new(stdout);
        let mut line = String::new();
        while reader.read_line(&mut line).await.unwrap_or(0) > 0 {
            if let Some(pct) = parse_progress_percent(&line) {
                bar.set_position(pct);
            }
            line.clear();
        }
    }

    let status = child.wait().await?;
    let stderr_text = stderr_task.await.unwrap_or_default();

    // Surface yt-dlp's own diagnostics even on success: warnings like missing
    // PO Tokens predict intermittent failures that a bare exit code hides.
    let notes = stderr_notes(&stderr_text);
    for line in &notes {
        bar.println(format!("  yt-dlp {line}"));
    }

    if !status.success()
        && !stderr_text.trim().is_empty()
        && !notes.iter().any(|l| l.starts_with("ERROR:"))
    {
        // Show yt-dlp's own error line rather than a generic message when the
        // diagnostics above didn't already include one.
        let last_line = stderr_text.lines().rev().find(|l| !l.trim().is_empty());
        if let Some(err_line) = last_line {
            bar.println(format!("  yt-dlp: {}", err_line.trim()));
        }
    }

    Ok(status.success())
}

/// Extract yt-dlp diagnostic lines (`WARNING:`/`ERROR:`) from collected stderr.
///
/// Progress goes to stdout; stderr carries the signals that explain
/// intermittent download failures (PO Token warnings, bot checks, retries).
fn stderr_notes(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("WARNING:") || l.starts_with("ERROR:"))
        .collect()
}

/// Extract a 0-100 percent from a yt-dlp `--newline` progress line.
///
/// Matches the `[download]  42.3%` form and rescales range progress
/// (`[download] 100% of ~10.00MiB at ...`) implicitly by clamping.
fn parse_progress_percent(line: &str) -> Option<u64> {
    let rest = line.strip_prefix("[download]")?;
    let rest = rest.trim_start();
    let pct_token = rest.split_whitespace().next()?;
    let value: f64 = pct_token.strip_suffix('%')?.parse().ok()?;
    if !(0.0..=100.0).contains(&value) {
        return None;
    }
    Some(value.round() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_progress_lines() {
        assert_eq!(
            parse_progress_percent("[download]  42.3% of    3.50MiB at    1.20MiB/s ETA 00:02"),
            Some(42)
        );
        assert_eq!(parse_progress_percent("[download] 100%"), Some(100));
        assert_eq!(
            parse_progress_percent("[download]   0.0% of 10MiB"),
            Some(0)
        );
    }

    #[test]
    fn ignores_non_progress_lines() {
        assert_eq!(
            parse_progress_percent("[info] abc123: Downloading webpage"),
            None
        );
        assert_eq!(parse_progress_percent("ERROR: something broke"), None);
        assert_eq!(parse_progress_percent(""), None);
    }

    #[test]
    fn clamps_out_of_range_percent() {
        assert_eq!(parse_progress_percent("[download] 150% of junk"), None);
        assert_eq!(parse_progress_percent("[download] -5% of junk"), None);
    }

    #[test]
    fn extracts_warning_and_error_lines() {
        let stderr = "WARNING: [youtube] abc: needs a PO Token\n\
                      [download] something on stderr\n\
                      ERROR: unable to download video data: HTTP Error 403\n";
        let notes = stderr_notes(stderr);
        assert_eq!(notes.len(), 2);
        assert!(notes[0].starts_with("WARNING:"));
        assert!(notes[0].contains("PO Token"));
        assert!(notes[1].starts_with("ERROR:"));
    }

    #[test]
    fn no_notes_for_clean_stderr() {
        assert!(stderr_notes("").is_empty());
        assert!(stderr_notes("[info] abc: Downloading webpage\n").is_empty());
    }
}
