use crate::error::XettyError;
use console::style;
use std::process::Command;

/// Check if a binary is installed and available in PATH
pub fn is_binary_installed(name: &str) -> bool {
    which::which(name).is_ok()
}

/// Check all required dependencies and install if missing (Arch Linux specific)
pub async fn ensure_dependencies(auto_install: bool) -> Result<(), anyhow::Error> {
    let mut missing = Vec::new();

    if !is_binary_installed("yt-dlp") {
        missing.push("yt-dlp");
    }

    if !is_binary_installed("ffmpeg") {
        missing.push("ffmpeg");
    }

    if missing.is_empty() {
        println!(
            "{} All dependencies are installed!",
            style("✓").green().bold()
        );
        Ok(())
    } else if auto_install {
        install_dependencies(&missing).await?;
        Ok(())
    } else {
        Err(XettyError::YtDlpMissing.into())
    }
}

/// Install missing dependencies on Arch Linux (Omazhmy)
async fn install_dependencies(missing: &[&str]) -> Result<(), anyhow::Error> {
    println!("{}", style("Installing missing dependencies...").yellow());

    for dep in missing {
        match *dep {
            "yt-dlp" => {
                println!("Installing yt-dlp...");
                // Try pipx first, then pip, then pacman (AUR helper)
                let status = Command::new("sh")
                    .arg("-c")
                    .arg("pipx install yt-dlp 2>/dev/null || pip install --user yt-dlp 2>/dev/null || yay -S yt-dlp --noconfirm 2>/dev/null || paru -S yt-dlp --noconfirm 2>/dev/null || sudo pacman -S yt-dlp --noconfirm")
                    .status()
                    .map_err(|e| anyhow::anyhow!("Failed to install yt-dlp: {}", e))?;

                if !status.success() {
                    return Err(anyhow::anyhow!(
                        "Failed to install yt-dlp. Please install it manually: pipx install yt-dlp"
                    ));
                }
                println!("{} yt-dlp installed successfully!", style("✓").green());
            }
            "ffmpeg" => {
                println!("Installing ffmpeg...");
                let status = Command::new("sh")
                    .arg("-c")
                    .arg("sudo pacman -S ffmpeg --noconfirm 2>/dev/null || yay -S ffmpeg --noconfirm 2>/dev/null || paru -S ffmpeg --noconfirm 2>/dev/null")
                    .status()
                    .map_err(|e| anyhow::anyhow!("Failed to install ffmpeg: {}", e))?;

                if !status.success() {
                    return Err(anyhow::anyhow!("Failed to install ffmpeg. Please install it manually: sudo pacman -S ffmpeg"));
                }
                println!("{} ffmpeg installed successfully!", style("✓").green());
            }
            _ => {}
        }
    }

    Ok(())
}

/// Check and report status of dependencies (for `xetty check` command)
pub fn check_dependencies() -> Result<(), anyhow::Error> {
    println!("{}", style("Checking dependencies...").cyan());

    let yt_dlp_ok = is_binary_installed("yt-dlp");
    let ffmpeg_ok = is_binary_installed("ffmpeg");

    if yt_dlp_ok {
        println!("{} yt-dlp found", style("✓").green());
    } else {
        println!("{} yt-dlp not found", style("✗").red());
        println!("  Install with: {}", style("pipx install yt-dlp").yellow());
        #[cfg(target_os = "linux")]
        println!(
            "  Or on Arch Linux: {}",
            style("sudo pacman -S yt-dlp").yellow()
        );
    }

    if ffmpeg_ok {
        println!("{} ffmpeg found", style("✓").green());
    } else {
        println!("{} ffmpeg not found", style("✗").red());
        #[cfg(target_os = "linux")]
        println!(
            "  Install on Arch Linux: {}",
            style("sudo pacman -S ffmpeg").yellow()
        );
    }

    if !yt_dlp_ok || !ffmpeg_ok {
        Err(anyhow::anyhow!(
            "Missing dependencies. Please install them."
        ))
    } else {
        Ok(())
    }
}
