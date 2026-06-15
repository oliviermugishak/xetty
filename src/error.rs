use thiserror::Error;

#[derive(Debug, Error)]
pub enum XettyError {
    #[error("yt-dlp is not installed")]
    YtDlpMissing,

    #[error("ffmpeg is not installed")]
    FfmpegMissing,

    #[error("invalid URL: {0}")]
    InvalidUrl(String),

    #[error("download failed: {0}")]
    DownloadFailed(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Failed to create output directory: {0}")]
    OutputDirCreation(String),

    #[error("Playlist may contain many or endless items. Use --max-items to limit.")]
    PlaylistTooLarge,

    #[error("Invalid arguments: {0}")]
    InvalidArguments(String),
}
