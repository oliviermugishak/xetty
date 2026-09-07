use thiserror::Error;

#[derive(Debug, Error)]
pub enum XettyError {
    #[error("yt-dlp is not installed")]
    YtDlpMissing,

    #[error("invalid URL: {0}")]
    InvalidUrl(String),

    #[error("download failed: {0}")]
    DownloadFailed(String),

    #[error("failed to create output directory: {0}")]
    OutputDirCreation(#[from] std::io::Error),
}
