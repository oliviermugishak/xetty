use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "xetty")]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Download YouTube videos or playlists
    Download {
        /// Video or playlist URLs (can specify multiple)
        #[arg(short, long, required = true)]
        url: Vec<String>,

        /// Output format (mp4, mp3, webm, mkv, m4a, wav)
        #[arg(short, long, value_enum)]
        format: Option<FormatOpt>,

        /// Output directory
        #[arg(short, long, default_value = "./downloads")]
        path: String,

        /// Maximum playlist items to download
        #[arg(long)]
        max_items: Option<usize>,

        /// Skip confirmation prompts
        #[arg(short, long)]
        yes: bool,

        /// Quality selection (best, four-k, hd1080, hd720, hd480, sd360)
        #[arg(long, value_enum)]
        quality: Option<QualityOpt>,

        /// Number of concurrent downloads (default: 4)
        #[arg(short = 'c', long, default_value = "4")]
        concurrency: usize,

        /// Download audio only in default format (no conversion)
        #[arg(long)]
        audio_only: bool,
    },

    /// Show video information without downloading
    Info {
        /// Video or playlist URL
        #[arg(short, long, required = true)]
        url: String,
    },

    /// Check if yt-dlp and ffmpeg are installed
    Check {
        /// Auto-install missing dependencies
        #[arg(long)]
        auto_install: bool,

        /// Upgrade yt-dlp to the latest version via pipx
        #[arg(long)]
        update: bool,
    },
}

#[derive(Debug, Clone, ValueEnum)]
pub enum FormatOpt {
    Mp4,
    Webm,
    Mkv,
    Mp3,
    M4a,
    Wav,
}

impl From<FormatOpt> for crate::format::OutputFormat {
    fn from(val: FormatOpt) -> Self {
        match val {
            FormatOpt::Mp4 => crate::format::OutputFormat::Mp4,
            FormatOpt::Webm => crate::format::OutputFormat::Webm,
            FormatOpt::Mkv => crate::format::OutputFormat::Mkv,
            FormatOpt::Mp3 => crate::format::OutputFormat::Mp3,
            FormatOpt::M4a => crate::format::OutputFormat::M4a,
            FormatOpt::Wav => crate::format::OutputFormat::Wav,
        }
    }
}

#[derive(Debug, Clone, ValueEnum, Default)]
pub enum QualityOpt {
    #[default]
    Best,
    FourK,
    Hd1080,
    Hd720,
    Hd480,
    Sd360,
}

impl From<QualityOpt> for crate::format::Quality {
    fn from(val: QualityOpt) -> Self {
        match val {
            QualityOpt::Best => crate::format::Quality::Best,
            QualityOpt::FourK => crate::format::Quality::FourK,
            QualityOpt::Hd1080 => crate::format::Quality::Hd1080,
            QualityOpt::Hd720 => crate::format::Quality::Hd720,
            QualityOpt::Hd480 => crate::format::Quality::Hd480,
            QualityOpt::Sd360 => crate::format::Quality::Sd360,
        }
    }
}
