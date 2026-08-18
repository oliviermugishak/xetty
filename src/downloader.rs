use crate::config::DownloadConfig;
use crate::error::XettyError;
use crate::playlist::DownloadItem;
use crate::url::{extract_video_id, is_valid_youtube_url};
use console::style;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::sync::Arc;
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

    /// Download multiple videos concurrently using worker pool
    pub async fn download_all(&self, abort_notify: Arc<Notify>) -> Vec<DownloadResult> {
        let items = self.resolve_urls().await;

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

            let handle = tokio::spawn(async move {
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

    /// Static download method for spawned tasks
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
                .template("{spinner} {msg} [{elapsed_precise}]")
                .unwrap(),
        );
        let progress_msg = match item.index {
            Some(i) => format!("Downloading {}: {}", i, item.title.as_deref().unwrap_or(&item.id)),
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
                error: Some(XettyError::OutputDirCreation(e.to_string()).to_string()),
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
        cmd.args(["--extractor-args", "youtube:player_client=visionos,web_embedded,mweb"]);
        cmd.arg("--output").arg(&output_template);
        cmd.arg(&item.url);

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

        match cmd.spawn() {
            Ok(mut child) => match child.wait().await {
                Ok(status) => {
                    if status.success() {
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
                        let error_msg = XettyError::DownloadFailed("yt-dlp process exited with error".to_string()).to_string();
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
                    let err = format!("Process error: {}", e);
                    eprintln!("{} Error: {} ({})", style("✗").red(), item.id, err);
                    DownloadResult {
                        success: false,
                        video_id: item.id.clone(),
                        title: item.title.clone(),
                        error: Some(err),
                    }
                }
            },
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
        }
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
