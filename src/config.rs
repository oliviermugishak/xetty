use crate::format::{OutputFormat, Quality};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct DownloadConfig {
    pub urls: Vec<String>,
    pub output_format: OutputFormat,
    pub output_dir: PathBuf,
    pub quality: Option<Quality>,
    pub max_items: Option<usize>,
    pub concurrency: usize,
    pub audio_only: bool,
}

impl Default for DownloadConfig {
    fn default() -> Self {
        Self {
            urls: Vec::new(),
            output_format: OutputFormat::Mp4,
            output_dir: PathBuf::from("./downloads"),
            quality: None,
            max_items: None,
            concurrency: 4,
            audio_only: false,
        }
    }
}

impl DownloadConfig {
    pub fn builder() -> DownloadConfigBuilder {
        DownloadConfigBuilder::default()
    }
}

#[derive(Default)]
pub struct DownloadConfigBuilder {
    urls: Vec<String>,
    output_format: OutputFormat,
    output_dir: PathBuf,
    quality: Option<Quality>,
    max_items: Option<usize>,
    concurrency: usize,
    audio_only: bool,
}

impl DownloadConfigBuilder {
    pub fn urls(mut self, urls: Vec<String>) -> Self {
        self.urls = urls;
        self
    }

    pub fn output_format(mut self, format: OutputFormat) -> Self {
        self.output_format = format;
        self
    }

    pub fn output_dir(mut self, dir: PathBuf) -> Self {
        self.output_dir = dir;
        self
    }

    pub fn quality(mut self, quality: Option<Quality>) -> Self {
        self.quality = quality;
        self
    }

    pub fn max_items(mut self, max: Option<usize>) -> Self {
        self.max_items = max;
        self
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    pub fn audio_only(mut self, audio_only: bool) -> Self {
        self.audio_only = audio_only;
        self
    }

    pub fn build(self) -> DownloadConfig {
        DownloadConfig {
            urls: self.urls,
            output_format: self.output_format,
            output_dir: self.output_dir,
            quality: self.quality,
            max_items: self.max_items,
            concurrency: self.concurrency,
            audio_only: self.audio_only,
        }
    }
}
