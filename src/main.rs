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
use crate::format::Quality;
use console::style;
use clap::Parser;
use dialoguer::Confirm;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Download {
            url,
            format,
            path,
            max_items,
            yes,
            quality,
        } => {
            // Check dependencies first
            if let Err(e) = ensure_dependencies(false).await {
                eprintln!("{} Missing dependencies. Run with --auto-install or 'xetty check --auto-install'", 
                    style("ERROR").red().bold());
                eprintln!("{} {}", style("Details:").yellow(), e);
                return Ok(());
            }

            let output_dir = PathBuf::from(&path);
            let config = DownloadConfig::builder()
                .urls(url)
                .output_format(format.into())
                .output_dir(output_dir)
                .max_items(max_items)
                .quality(quality.map(|q| Quality::from(q)))
                .skip_confirmation(yes)
                .build();

            // Check if any URL is a playlist and warn about size
            let has_playlist = config.urls.iter().any(|u| crate::url::is_playlist_url(u));
            if has_playlist && !yes {
                println!(
                    "{}",
                    style("⚠ Some URLs are playlists. Use --max-items to limit downloads.").yellow()
                );
                if !Confirm::new()
                    .with_prompt("Continue?")
                    .interact()?
                {
                    println!("{}", style("Cancelled.").cyan());
                    return Ok(());
                }
            }

            let downloader = Downloader::new(config);
            let results = downloader.download_all().await;
            downloader.print_summary(&results);

            // Exit with error code if any download failed
            let failed = results.iter().any(|r| !r.success);
            if failed {
                std::process::exit(1);
            }
        }
        Commands::Info { url } => {
            if let Err(e) = ensure_dependencies(false).await {
                eprintln!("{} {}", style("ERROR:").red().bold(), e);
                return Ok(());
            }

            println!("{} Fetching info for: {}", style("→").cyan(), url);

            let output = std::process::Command::new("yt-dlp")
                .args(["--dump-json", "--skip-download"])
                .arg(&url)
                .output()?;

            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                println!("{}", stdout);
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                eprintln!("{} Failed to fetch info: {}", style("✗").red(), stderr);
            }
        }
        Commands::Check { auto_install } => {
            if auto_install {
                ensure_dependencies(true).await?;
                println!("{}", style("All dependencies are now installed!").green());
            } else {
                deps::check_dependencies()?;
            }
        }
    }

    Ok(())
}