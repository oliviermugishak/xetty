use crate::format::{OutputFormat, Quality};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct DownloadConfig {
    pub urls: Vec<String>,
    pub output_format: OutputFormat,
    pub output_dir: PathBuf,
    pub quality: Option<Quality>,
    pub max_items: Option<usize>,
    pub skip_confirmation: bool,
    pub concurrency: usize,
}

impl Default for DownloadConfig {
    fn default() -> Self {
        Self {
            urls: Vec::new(),
            output_format: OutputFormat::Mp4,
            output_dir: PathBuf::from("./downloads"),
            quality: None,
            max_items: None,
            skip_confirmation: false,
            concurrency: 4,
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
    skip_confirmation: bool,
    concurrency: usize,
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

    pub fn skip_confirmation(mut self, skip: bool) -> Self {
        self.skip_confirmation = skip;
        self
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    pub fn build(self) -> DownloadConfig {
        DownloadConfig {
            urls: self.urls,
            output_format: self.output_format,
            output_dir: self.output_dir,
            quality: self.quality,
            max_items: self.max_items,
            skip_confirmation: self.skip_confirmation,
            concurrency: self.concurrency,
        }
    }
}
