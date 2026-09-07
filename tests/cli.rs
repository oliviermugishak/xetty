use assert_cmd::Command;

#[test]
fn help_lists_all_subcommands() {
    let output = Command::cargo_bin("xetty")
        .unwrap()
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for subcommand in ["download", "info", "check"] {
        assert!(stdout.contains(subcommand), "help missing `{subcommand}`");
    }
}

#[test]
fn version_matches_cargo_metadata() {
    let output = Command::cargo_bin("xetty")
        .unwrap()
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout.trim(),
        format!("xetty {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn download_requires_url() {
    let output = Command::cargo_bin("xetty")
        .unwrap()
        .args(["download"])
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[test]
fn download_rejects_zero_concurrency_with_warning() {
    // The warning prints before dependency checks and URL validation, so an
    // invalid URL keeps this test hermetic: no yt-dlp call, no network.
    let output = Command::cargo_bin("xetty")
        .unwrap()
        .args([
            "download",
            "--url",
            "not-a-youtube-url",
            "--concurrency",
            "0",
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("--concurrency 0 is invalid"),
        "expected concurrency warning, got: {stdout}"
    );
}
