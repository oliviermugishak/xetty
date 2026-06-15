use clap::ValueEnum;
use std::fmt;

#[derive(Debug, Clone, ValueEnum, serde::Serialize, serde::Deserialize, Default)]
pub enum OutputFormat {
    #[default]
    Mp4,
    Webm,
    Mkv,
    Mp3,
    M4a,
    Wav,
}

#[derive(Debug, Clone, ValueEnum, serde::Serialize, serde::Deserialize, Default)]
pub enum Quality {
    #[default]
    Best,
    FourK,
    Hd1080,
    Hd720,
    Hd480,
    Sd360,
}

impl OutputFormat {
    /// Returns the yt-dlp format selector string for video formats with optional quality
    /// Uses smart fallback: tries preferred quality, falls back to lower quality if needed
    pub fn video_format_selector(&self, quality: Option<&Quality>) -> String {
        let base = match self {
            OutputFormat::Mp4 => "bestvideo+bestaudio/best",
            OutputFormat::Webm => "bestvideo[ext=webm]+bestaudio[ext=webm]/best[ext=webm]",
            OutputFormat::Mkv => "bestvideo+bestaudio/best",
            OutputFormat::Mp3 => "bestaudio/best",
            OutputFormat::M4a => "bestaudio/best",
            OutputFormat::Wav => "bestaudio/best",
        };

        // Insert quality filter for video formats with smart fallback
        if quality.is_some() && !self.is_audio() {
            let q = quality.unwrap();
            let selectors = match q {
                Quality::FourK => vec![
                    "bestvideo[height>=2160]+bestaudio/best",
                    "bestvideo[height>=1440]+bestaudio/best", // 1440p fallback
                    "bestvideo[height>=1080]+bestaudio/best", // 1080p fallback
                    "bestvideo+bestaudio/best",
                ],
                Quality::Hd1080 => vec![
                    "bestvideo[height>=1080]+bestaudio/best",
                    "bestvideo[height>=720]+bestaudio/best",
                    "bestvideo+bestaudio/best",
                ],
                Quality::Hd720 => vec![
                    "bestvideo[height>=720]+bestaudio/best",
                    "bestvideo[height>=480]+bestaudio/best",
                    "bestvideo+bestaudio/best",
                ],
                Quality::Hd480 => vec![
                    "bestvideo[height>=480]+bestaudio/best",
                    "bestvideo+bestaudio/best",
                ],
                Quality::Sd360 => vec![
                    "bestvideo[height>=360]+bestaudio/best",
                    "bestvideo+bestaudio/best",
                ],
                Quality::Best => vec![base],
            };

            // Join selectors for fallback (yt-dlp uses / to separate fallback options)
            selectors.join("/")
        } else {
            base.to_string()
        }
    }

    /// Returns the merge output format for yt-dlp
    pub fn merge_output_format(&self) -> &'static str {
        match self {
            OutputFormat::Mp4 | OutputFormat::Mkv => "mp4",
            OutputFormat::Webm => "webm",
            OutputFormat::Mp3 => "mp3",
            OutputFormat::M4a => "m4a",
            OutputFormat::Wav => "wav",
        }
    }

    /// Returns the file extension for this format
    pub fn extension(&self) -> &'static str {
        match self {
            OutputFormat::Mp4 => "mp4",
            OutputFormat::Webm => "webm",
            OutputFormat::Mkv => "mkv",
            OutputFormat::Mp3 => "mp3",
            OutputFormat::M4a => "m4a",
            OutputFormat::Wav => "wav",
        }
    }

    /// Returns true if this format is audio-only
    pub fn is_audio(&self) -> bool {
        matches!(
            self,
            OutputFormat::Mp3 | OutputFormat::M4a | OutputFormat::Wav
        )
    }

    /// Returns the audio format string for yt-dlp
    pub fn audio_format_for_yt_dlp(&self) -> &'static str {
        match self {
            OutputFormat::Mp3 => "mp3",
            OutputFormat::M4a => "m4a",
            OutputFormat::Wav => "wav",
            _ => "mp3",
        }
    }
}

impl Quality {
    /// Get the height for quality (for sorting purposes)
    pub fn height(&self) -> usize {
        match self {
            Quality::FourK => 2160,
            Quality::Hd1080 => 1080,
            Quality::Hd720 => 720,
            Quality::Hd480 => 480,
            Quality::Sd360 => 360,
            Quality::Best => 2160, // Prefer highest available
        }
    }

    /// Returns a human-readable quality label
    pub fn label(&self) -> &'static str {
        match self {
            Quality::FourK => "4K (2160p)",
            Quality::Hd1080 => "1080p HD",
            Quality::Hd720 => "720p HD",
            Quality::Hd480 => "480p",
            Quality::Sd360 => "360p",
            Quality::Best => "Best available",
        }
    }
}

impl fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.extension())
    }
}
