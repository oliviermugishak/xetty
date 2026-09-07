mod cli;
mod config;
mod deps;
mod downloader;
mod error;
mod format;
mod playlist;
mod url;

use crate::cli::{Cli, Commands};
use crate::config::DownloadConfig;
use crate::deps::ensure_dependencies;
use crate::downloader::Downloader;
use crate::format::{OutputFormat, Quality};
use clap::Parser;
use console::style;
use dialoguer::Confirm;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Notify;

/// Shared yt-dlp extractor args — YouTube's client policy changes often, so
/// keep this in one place (download, info, and playlist resolution all use it).
pub const EXTRACTOR_ARGS: &str = "youtube:player_client=visionos,web_embedded,mweb";

#[tokio::main]
async fn main() {
    std::process::exit(run().await);
}

async fn run() -> i32 {
    let cli = Cli::parse();

    match cli.command {
        Commands::Download {
            url,
            format,
            path,
            max_items,
            yes,
            quality,
            concurrency,
            audio_only,
        } => {
            // Flag-conflict warnings instead of silent ignores.
            if audio_only && format.is_some() {
                println!(
                    "{} --audio-only is ignored when --format is given",
                    style("⚠").yellow()
                );
            }
            let is_audio_only = audio_only && format.is_none();
            let effective_format: OutputFormat = match format {
                Some(f) => f.into(),
                None => OutputFormat::Mp4,
            };
            if quality.is_some() && effective_format.is_audio() {
                println!(
                    "{} --quality is ignored for audio formats",
                    style("⚠").yellow()
                );
            }
            let concurrency = if concurrency == 0 {
                println!(
                    "{} --concurrency 0 is invalid, using 1",
                    style("⚠").yellow()
                );
                1
            } else if concurrency > 8 {
                println!(
                    "{} High concurrency may trigger YouTube rate limiting.",
                    style("⚠").yellow()
                );
                concurrency
            } else {
                concurrency
            };

            // Check dependencies first
            if let Err(e) = ensure_dependencies(false).await {
                eprintln!(
                    "{} Missing dependencies. Run 'xetty check --auto-install'",
                    style("ERROR").red().bold()
                );
                eprintln!("{} {}", style("Details:").yellow(), e);
                return 2;
            }

            let output_dir = PathBuf::from(&path);
            let config = DownloadConfig::builder()
                .urls(url)
                .output_format(effective_format)
                .output_dir(output_dir)
                .max_items(max_items)
                .quality(quality.map(Quality::from))
                .concurrency(concurrency)
                .audio_only(is_audio_only)
                .build();

            // Check if any URL is a playlist and warn about size
            let has_playlist = config.urls.iter().any(|u| crate::url::is_playlist_url(u));
            if has_playlist && !yes {
                println!(
                    "{}",
                    style("⚠ Some URLs are playlists. Use --max-items to limit downloads.")
                        .yellow()
                );
                // Non-interactive shells (no TTY) get Err -> declined, so piped
                // runs never hang on a prompt; use --yes to proceed.
                let confirmed = Confirm::new()
                    .with_prompt("Continue?")
                    .interact()
                    .unwrap_or(false);
                if !confirmed {
                    println!("{}", style("Cancelled.").cyan());
                    return 0;
                }
            }

            // Ctrl+C wakes every worker, which drops (and via kill_on_drop
            // kills) its yt-dlp child. A second Ctrl+C force-quits immediately.
            let abort_notify = Arc::new(Notify::new());
            let aborted = Arc::new(std::sync::atomic::AtomicBool::new(false));
            {
                let abort_notify = abort_notify.clone();
                let aborted = aborted.clone();
                tokio::spawn(async move {
                    if tokio::signal::ctrl_c().await.is_err() {
                        return;
                    }
                    println!(
                        "\n{} Ctrl+C received, cancelling downloads... (press again to force quit)",
                        style("⚠").yellow()
                    );
                    // Set the flag before notifying: workers not yet waiting on
                    // the Notify miss notify_waiters but still see the flag.
                    aborted.store(true, std::sync::atomic::Ordering::SeqCst);
                    abort_notify.notify_waiters();
                    if tokio::signal::ctrl_c().await.is_ok() {
                        std::process::exit(130);
                    }
                });
            }

            let downloader = Downloader::new(config);
            let results = downloader.download_all(abort_notify, aborted.clone()).await;
            downloader.print_summary(&results);

            if aborted.load(std::sync::atomic::Ordering::SeqCst) {
                // Cancelled by the user — 130 is the conventional SIGINT exit code.
                130
            } else if results.iter().any(|r| !r.success) {
                1
            } else {
                0
            }
        }
        Commands::Info { url } => {
            if let Err(e) = ensure_dependencies(false).await {
                eprintln!("{} {}", style("ERROR:").red().bold(), e);
                return 2;
            }

            println!("{} Fetching info for: {}", style("→").cyan(), url);

            let output = match tokio::process::Command::new("yt-dlp")
                .args(["--dump-json", "--skip-download"])
                .args(["--extractor-args", EXTRACTOR_ARGS])
                .arg(&url)
                .output()
                .await
            {
                Ok(output) => output,
                Err(e) => {
                    eprintln!("{} Failed to run yt-dlp: {}", style("✗").red(), e);
                    return 2;
                }
            };

            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                println!("{}", stdout);
                0
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                eprintln!("{} Failed to fetch info: {}", style("✗").red(), stderr);
                1
            }
        }
        Commands::Check { auto_install } => {
            if auto_install {
                if let Err(e) = ensure_dependencies(true).await {
                    eprintln!("{} {}", style("ERROR:").red().bold(), e);
                    return 2;
                }
                println!("{}", style("All dependencies are now installed!").green());
                0
            } else if let Err(e) = deps::check_dependencies() {
                eprintln!("{} {}", style("ERROR:").red().bold(), e);
                1
            } else {
                0
            }
        }
    }
}
