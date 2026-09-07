use console::style;
use std::path::Path;
use std::process::Command;

/// Check if a binary is installed and available in PATH
pub fn is_binary_installed(name: &str) -> bool {
    which::which(name).is_ok()
}

/// Check required dependencies, installing them when `auto_install` is set.
/// Quiet when everything is present (download/info call this on every run).
pub async fn ensure_dependencies(auto_install: bool) -> Result<(), anyhow::Error> {
    let mut missing = Vec::new();

    if !is_binary_installed("yt-dlp") {
        missing.push("yt-dlp");
    }

    if !is_binary_installed("ffmpeg") {
        missing.push("ffmpeg");
    }

    if missing.is_empty() {
        return Ok(());
    }

    if auto_install {
        install_dependencies(&missing).await
    } else {
        Err(anyhow::anyhow!(
            "missing dependencies: {}. Install them manually or run 'xetty check --auto-install'",
            missing.join(", ")
        ))
    }
}

/// Install missing dependencies. yt-dlp goes through pipx (works on any distro
/// with Python); ffmpeg uses the best available Arch-based package manager.
async fn install_dependencies(missing: &[&str]) -> Result<(), anyhow::Error> {
    println!("{}", style("Installing missing dependencies...").yellow());

    for dep in missing {
        match *dep {
            "yt-dlp" => {
                println!("Installing yt-dlp via pipx...");
                if !is_binary_installed("pipx") {
                    return Err(anyhow::anyhow!(
                        "pipx is required. Install it first:\n  \
                         Arch Linux:  sudo pacman -S python-pipx\n  \
                         Other distros: pip install --user pipx\n  \
                         See: https://pipx.pypa.io"
                    ));
                }
                let status = Command::new("pipx")
                    .args(["install", "yt-dlp"])
                    .status()
                    .map_err(|e| anyhow::anyhow!("Failed to run pipx: {}", e))?;

                if !status.success() {
                    return Err(anyhow::anyhow!(
                        "Failed to install yt-dlp. Try manually: pipx install yt-dlp"
                    ));
                }
                println!("{} yt-dlp installed successfully!", style("✓").green());
            }
            "ffmpeg" => {
                println!("Installing ffmpeg...");
                // AUR helpers refuse to run as root, so pacman-under-sudo is
                // the fallback, not the first choice.
                let status = Command::new("sh")
                    .arg("-c")
                    .arg("paru -S ffmpeg --noconfirm || yay -S ffmpeg --noconfirm || sudo pacman -S ffmpeg --noconfirm")
                    .status()
                    .map_err(|e| anyhow::anyhow!("Failed to install ffmpeg: {}", e))?;

                if !status.success() {
                    return Err(anyhow::anyhow!(
                        "Failed to install ffmpeg. Please install it manually: sudo pacman -S ffmpeg"
                    ));
                }
                println!("{} ffmpeg installed successfully!", style("✓").green());
            }
            _ => {}
        }
    }

    Ok(())
}

/// Upgrade yt-dlp via pipx — the component YouTube breakage hits most.
pub async fn upgrade_ytdlp() -> i32 {
    println!("{}", style("Upgrading yt-dlp via pipx...").cyan());
    match tokio::process::Command::new("pipx")
        .args(["upgrade", "yt-dlp"])
        .status()
        .await
    {
        Ok(s) if s.success() => {
            println!(
                "{} yt-dlp upgraded. ffmpeg updates come from your package manager.",
                style("✓").green()
            );
            0
        }
        Ok(_) => {
            eprintln!(
                "{} pipx upgrade failed. Try manually: {}",
                style("✗").red(),
                style("pipx upgrade yt-dlp").yellow()
            );
            1
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!(
                "{} pipx not found. Install it first: {}",
                style("✗").red(),
                style("sudo pacman -S python-pipx").yellow()
            );
            1
        }
        Err(e) => {
            eprintln!("{} Failed to run pipx: {}", style("✗").red(), e);
            1
        }
    }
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
        println!(
            "  pipx not installed? See: {}",
            style("https://pipx.pypa.io").yellow()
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

    if yt_dlp_ok {
        report_ytdlp_health();
    }

    if !yt_dlp_ok || !ffmpeg_ok {
        Err(anyhow::anyhow!(
            "Missing dependencies. Please install them."
        ))
    } else {
        Ok(())
    }
}

/// Informational yt-dlp health report: version, staleness, PO Token providers.
/// Never affects the exit code — an old yt-dlp or a missing provider is a
/// hint, not an error.
fn report_ytdlp_health() {
    let Some(version) = ytdlp_version() else {
        return;
    };
    println!("{} yt-dlp version: {}", style("ℹ").cyan(), version);

    if let Some(months) = months_behind(version.trim(), today_year_month()) {
        if months >= 2 {
            println!(
                "  {} yt-dlp is ~{months} month(s) old; YouTube breaks old versions often. Run {}",
                style("⚠").yellow(),
                style("xetty check --update").yellow()
            );
        }
    }

    let providers = detect_pot_providers();
    if providers.is_empty() {
        println!("{} No PO Token provider installed.", style("⚠").yellow());
        println!("  Not required today — consider one only if downloads start failing");
        println!(
            "  with 403 errors: {}",
            style("https://github.com/yt-dlp/yt-dlp/wiki/PO-Token-Guide").yellow()
        );
    } else {
        println!(
            "{} PO Token provider: {}",
            style("✓").green(),
            providers.join(", ")
        );
    }
}

/// yt-dlp version string (e.g. "2026.08.19"), or None if it can't be run/read.
fn ytdlp_version() -> Option<String> {
    let output = Command::new("yt-dlp").arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let v = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

/// Months between a `YYYY.MM.DD` yt-dlp version date and `today: (year, month)`.
fn months_behind(version: &str, today: (i32, u32)) -> Option<i64> {
    let (vy, vm, _vd) = parse_ytdlp_version(version)?;
    Some(((today.0 as i64 - vy as i64) * 12 + (today.1 as i64 - vm as i64)).max(0))
}

fn parse_ytdlp_version(v: &str) -> Option<(i32, u32, u32)> {
    let mut parts = v.split('.');
    let y: i32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some((y, m, d))
}

/// Current UTC date as (year, month).
fn today_year_month() -> (i32, u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (y, m, _d) = civil_from_days(secs.div_euclid(86_400));
    (y, m)
}

/// Days since the Unix epoch → civil (year, month, day). Howard Hinnant's
/// algorithm; avoids a date-time dependency for a ~2-month granularity check.
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((y + i64::from(m <= 2)) as i32, m, d)
}

/// Detect installed yt-dlp PO Token provider plugins.
///
/// Provider plugins are `getpot_<name>.py` modules inside a
/// `yt_dlp_plugins/extractor` package — either in a standard yt-dlp plugin
/// directory or in the site-packages of the Python environment yt-dlp runs
/// from (e.g. injected with `pipx inject`). Returns the provider names.
fn detect_pot_providers() -> Vec<String> {
    let mut roots = vec![
        Path::new("/etc/yt-dlp/plugins").to_path_buf(),
        Path::new("/usr/local/share/yt-dlp/plugins").to_path_buf(),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        let home = Path::new(&home);
        roots.push(home.join(".local/share/yt-dlp/plugins"));
        // pipx venv site-packages (any Python version directory)
        let lib = home.join(".local/share/pipx/venvs/yt-dlp/lib");
        if let Ok(entries) = std::fs::read_dir(&lib) {
            for entry in entries.flatten() {
                roots.push(entry.path().join("site-packages/yt_dlp_plugins/extractor"));
            }
        }
    }

    let mut providers = Vec::new();
    for root in &roots {
        collect_pot_modules(root, 0, &mut providers);
    }
    providers.sort();
    providers.dedup();
    providers
}

fn collect_pot_modules(dir: &Path, depth: u8, out: &mut Vec<String>) {
    if depth > 5 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_pot_modules(&path, depth + 1, out);
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if let Some(provider) = provider_from_filename(name) {
                out.push(provider);
            }
        }
    }
}

/// `getpot_bgutil.py` → `bgutil`; anything else → None.
fn provider_from_filename(name: &str) -> Option<String> {
    name.strip_prefix("getpot_")
        .and_then(|r| r.strip_suffix(".py"))
        .filter(|s| !s.is_empty())
        .map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ytdlp_version_dates() {
        assert_eq!(parse_ytdlp_version("2026.08.19"), Some((2026, 8, 19)));
        assert_eq!(
            parse_ytdlp_version("2026.08.19.232815"),
            Some((2026, 8, 19))
        );
        assert_eq!(parse_ytdlp_version("garbage"), None);
        assert_eq!(parse_ytdlp_version("2026.13.01"), None);
    }

    #[test]
    fn epoch_maps_to_unix_epoch_date() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(31), (1970, 2, 1));
        assert_eq!(civil_from_days(365), (1971, 1, 1));
    }

    #[test]
    fn months_behind_computes_calendar_distance() {
        assert_eq!(months_behind("2026.08.19", (2026, 8)), Some(0));
        assert_eq!(months_behind("2026.01.01", (2026, 8)), Some(7));
        assert_eq!(months_behind("2025.12.15", (2026, 8)), Some(8));
        // Future-dated version must not go negative.
        assert_eq!(months_behind("2027.01.01", (2026, 8)), Some(0));
        assert_eq!(months_behind("junk", (2026, 8)), None);
    }

    #[test]
    fn extracts_provider_name_from_plugin_filename() {
        assert_eq!(
            provider_from_filename("getpot_bgutil.py"),
            Some("bgutil".to_string())
        );
        assert_eq!(provider_from_filename("bgutil.py"), None);
        assert_eq!(provider_from_filename("getpot_.py"), None);
        assert_eq!(provider_from_filename("getpot_bgutil.pyc"), None);
    }
}
