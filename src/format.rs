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

impl Quality {
    /// Minimum-height constraints for this quality tier, most preferred first.
    /// Each entry becomes one fallback alternative in the format selector chain.
    fn height_filters(&self) -> &'static [&'static str] {
        match self {
            Quality::Best => &[],
            Quality::FourK => &["height>=2160", "height>=1440", "height>=1080"],
            Quality::Hd1080 => &["height>=1080", "height>=720"],
            Quality::Hd720 => &["height>=720", "height>=480"],
            Quality::Hd480 => &["height>=480"],
            Quality::Sd360 => &["height>=360"],
        }
    }
}

/// Height constraints for the requested quality (empty for Best / no quality).
fn quality_heights(quality: Option<&Quality>) -> &'static [&'static str] {
    match quality {
        Some(q) => q.height_filters(),
        None => &[],
    }
}

impl OutputFormat {
    /// Returns the yt-dlp format selector string for this format with optional quality.
    ///
    /// Each `/`-separated element is a single alternative with no internal
    /// fallback, so the chain degrades honestly: a tier is only tried when the
    /// previous one matches nothing. (Nesting `.../best` inside every tier
    /// would short-circuit the whole ladder to bare `best` on any video below
    /// the requested tier.)
    pub fn video_format_selector(&self, quality: Option<&Quality>) -> String {
        match self {
            // Restrict mp4 to h264+aac so the merge into an mp4 container always
            // succeeds — vp9/opus streams are incompatible with mp4 and would
            // make yt-dlp silently fall back to a mkv container.
            OutputFormat::Mp4 => {
                let mut chain: Vec<String> = quality_heights(quality)
                    .iter()
                    .map(|h| format!("bestvideo[vcodec^=avc1][{h}]+bestaudio[acodec^=mp4a]"))
                    .collect();
                chain.push("bestvideo[vcodec^=avc1]+bestaudio[acodec^=mp4a]".to_string());
                chain.push("best".to_string());
                chain.join("/")
            }
            OutputFormat::Webm => {
                let mut chain: Vec<String> = quality_heights(quality)
                    .iter()
                    .map(|h| format!("bestvideo[ext=webm][{h}]+bestaudio[ext=webm]"))
                    .collect();
                chain.push("bestvideo[ext=webm]+bestaudio[ext=webm]".to_string());
                chain.push("best[ext=webm]".to_string());
                chain.push("best".to_string());
                chain.join("/")
            }
            // mkv can hold any codec combination, so no codec restrictions.
            OutputFormat::Mkv => {
                let mut chain: Vec<String> = quality_heights(quality)
                    .iter()
                    .map(|h| format!("bestvideo[{h}]+bestaudio"))
                    .collect();
                chain.push("bestvideo+bestaudio".to_string());
                chain.push("best".to_string());
                chain.join("/")
            }
            // Audio-only formats: `-x --audio-format` handles the target format.
            _ => "bestaudio/best".to_string(),
        }
    }

    /// Returns the merge output format for yt-dlp. Only used for video formats;
    /// audio formats go through `-x --audio-format` instead.
    pub fn merge_output_format(&self) -> &'static str {
        match self {
            OutputFormat::Mp4 => "mp4",
            OutputFormat::Webm => "webm",
            OutputFormat::Mkv => "mkv",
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

    /// Returns the audio format string for yt-dlp.
    /// Only meaningful for audio formats (callers branch on `is_audio` first).
    pub fn audio_format_for_yt_dlp(&self) -> &'static str {
        match self {
            OutputFormat::Mp3 => "mp3",
            OutputFormat::M4a => "m4a",
            OutputFormat::Wav => "wav",
            _ => "mp3",
        }
    }
}

impl fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.extension())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mkv_merges_into_mkv_not_mp4() {
        assert_eq!(OutputFormat::Mkv.merge_output_format(), "mkv");
        assert_eq!(OutputFormat::Mp4.merge_output_format(), "mp4");
        assert_eq!(OutputFormat::Webm.merge_output_format(), "webm");
    }

    #[test]
    fn mp4_defaults_to_mergeable_codecs() {
        let sel = OutputFormat::Mp4.video_format_selector(None);
        assert!(sel.contains("vcodec^=avc1"), "selector: {sel}");
        assert!(sel.contains("acodec^=mp4a"), "selector: {sel}");
        assert_eq!(sel, "bestvideo[vcodec^=avc1]+bestaudio[acodec^=mp4a]/best");
    }

    #[test]
    fn quality_chain_has_no_premature_best_fallback() {
        let sel = OutputFormat::Mkv.video_format_selector(Some(&Quality::Hd1080));
        let elements: Vec<&str> = sel.split('/').collect();
        // Every element before the final one must be a full bestvideo+bestaudio
        // alternative; a bare `best` in the middle would short-circuit the ladder.
        for element in &elements[..elements.len() - 1] {
            assert!(
                element.starts_with("bestvideo"),
                "non-final element `{element}` is not a video+audio alternative: {sel}"
            );
        }
        assert_eq!(elements.last(), Some(&"best"));
        assert!(elements[0].contains("height>=1080"), "selector: {sel}");
        assert!(elements[1].contains("height>=720"), "selector: {sel}");
    }

    #[test]
    fn webm_keeps_ext_constraint_with_quality() {
        let sel = OutputFormat::Webm.video_format_selector(Some(&Quality::Hd720));
        for element in sel.split('/') {
            if element.starts_with("bestvideo") {
                assert!(
                    element.contains("ext=webm"),
                    "element lost ext filter: {sel}"
                );
            }
        }
    }

    #[test]
    fn best_quality_produces_single_tier() {
        assert_eq!(
            OutputFormat::Mkv.video_format_selector(Some(&Quality::Best)),
            "bestvideo+bestaudio/best"
        );
    }

    #[test]
    fn audio_formats_use_audio_selector() {
        for format in [OutputFormat::Mp3, OutputFormat::M4a, OutputFormat::Wav] {
            assert_eq!(
                format.video_format_selector(Some(&Quality::FourK)),
                "bestaudio/best"
            );
            assert!(format.is_audio());
        }
    }
}
