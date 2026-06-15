use url::Url;

/// Check if a URL is a valid YouTube video URL
pub fn is_valid_youtube_url(url: &str) -> bool {
    if let Ok(parsed) = Url::parse(url) {
        let host = parsed.host_str().unwrap_or("");
        (host == "www.youtube.com" || host == "youtube.com" || host == "youtu.be")
            && !parsed.path().is_empty()
    } else {
        false
    }
}

/// Check if a URL is a YouTube playlist
/// Also detects auto-generated playlists (mixes) and video URLs with list parameter
pub fn is_playlist_url(url: &str) -> bool {
    if let Ok(parsed) = Url::parse(url) {
        // Standard playlist URLs
        if parsed.path() == "/playlist" {
            return parsed.query().map(|q| q.contains("list=")).unwrap_or(false);
        }
        // Video URLs with list parameter (including auto-generated mixes like RD_...)
        if parsed.path() == "/watch" {
            let has_list = parsed.query().map(|q| q.contains("list=")).unwrap_or(false);
            // Check if it's an auto-generated playlist (mixes start with RD_)
            let is_mix = parsed
                .query_pairs()
                .any(|(key, value)| key == "list" && value.starts_with("RD_"));
            return has_list || is_mix;
        }
        false
    } else {
        false
    }
}

/// Check if a URL is an auto-generated mix/playlist
pub fn is_auto_generated_playlist(url: &str) -> bool {
    if let Ok(parsed) = Url::parse(url) {
        if parsed.path() == "/watch" {
            return parsed
                .query_pairs()
                .any(|(key, value)| key == "list" && value.starts_with("RD_"));
        }
    }
    false
}

/// Extract playlist ID from URL
pub fn extract_playlist_id(url: &str) -> Option<String> {
    if let Ok(parsed) = Url::parse(url) {
        if parsed.path() == "/playlist" || parsed.path() == "/watch" {
            parsed.query_pairs().find_map(|(key, value)| {
                if key == "list" {
                    Some(value.to_string())
                } else {
                    None
                }
            })
        } else {
            None
        }
    } else {
        None
    }
}

/// Extract video ID from URL
pub fn extract_video_id(url: &str) -> Option<String> {
    if let Ok(parsed) = Url::parse(url) {
        match parsed.host_str() {
            Some("www.youtube.com") | Some("youtube.com") => {
                if parsed.path() == "/watch" {
                    parsed.query_pairs().find_map(|(key, value)| {
                        if key == "v" {
                            Some(value.to_string())
                        } else {
                            None
                        }
                    })
                } else {
                    None
                }
            }
            Some("youtu.be") => {
                let path = parsed.path().trim_start_matches('/');
                if !path.is_empty() {
                    Some(path.to_string())
                } else {
                    None
                }
            }
            _ => None,
        }
    } else {
        None
    }
}
