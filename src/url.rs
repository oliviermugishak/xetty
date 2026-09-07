use url::Url;

/// Hosts that serve YouTube video content.
fn is_youtube_host(host: &str) -> bool {
    matches!(
        host,
        "www.youtube.com"
            | "youtube.com"
            | "m.youtube.com"
            | "music.youtube.com"
            | "youtu.be"
            | "www.youtube-nocookie.com"
    )
}

/// Check if a URL is a valid YouTube video URL
pub fn is_valid_youtube_url(url: &str) -> bool {
    if let Ok(parsed) = Url::parse(url) {
        let host = parsed.host_str().unwrap_or("");
        if !is_youtube_host(host) {
            return false;
        }
        if host == "youtu.be" {
            // youtu.be/<id> — path must be a non-empty single segment
            let path = parsed.path().trim_start_matches('/');
            return !path.is_empty() && !path.contains('/');
        }
        parsed.path().starts_with("/watch")
            || parsed.path().starts_with("/shorts/")
            || parsed.path().starts_with("/embed/")
            || parsed.path().starts_with("/live/")
    } else {
        false
    }
}

/// Check if a URL is a YouTube playlist.
///
/// True for `/playlist?list=...` and `watch?v=...&list=...` URLs (including
/// auto-generated mixes, whose list IDs start with `RD`).
pub fn is_playlist_url(url: &str) -> bool {
    if let Ok(parsed) = Url::parse(url) {
        let has_list_param = parsed
            .query_pairs()
            .any(|(key, value)| key == "list" && !value.is_empty());
        match parsed.path() {
            "/playlist" | "/watch" => has_list_param,
            _ => false,
        }
    } else {
        false
    }
}

/// Extract video ID from URL
pub fn extract_video_id(url: &str) -> Option<String> {
    if let Ok(parsed) = Url::parse(url) {
        let path = parsed.path();
        match parsed.host_str() {
            Some(
                "www.youtube.com"
                | "youtube.com"
                | "m.youtube.com"
                | "music.youtube.com"
                | "www.youtube-nocookie.com",
            ) => {
                if path == "/watch" {
                    parsed.query_pairs().find_map(|(key, value)| {
                        if key == "v" {
                            Some(value.to_string())
                        } else {
                            None
                        }
                    })
                } else if let Some(id) = path
                    .strip_prefix("/shorts/")
                    .or_else(|| path.strip_prefix("/embed/"))
                    .or_else(|| path.strip_prefix("/live/"))
                    .or_else(|| path.strip_prefix("/v/"))
                {
                    let id = id.trim_end_matches('/');
                    if id.is_empty() {
                        None
                    } else {
                        Some(id.to_string())
                    }
                } else {
                    None
                }
            }
            Some("youtu.be") => {
                let id = path.trim_start_matches('/');
                if id.is_empty() {
                    None
                } else {
                    Some(id.to_string())
                }
            }
            _ => None,
        }
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_common_video_url_shapes() {
        for url in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtube.com/watch?v=dQw4w9WgXcQ",
            "https://m.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://music.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/live/dQw4w9WgXcQ",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
            "https://www.youtube-nocookie.com/watch?v=dQw4w9WgXcQ",
        ] {
            assert!(is_valid_youtube_url(url), "should accept: {url}");
        }
    }

    #[test]
    fn rejects_non_youtube_urls() {
        for url in [
            "https://example.com/watch?v=dQw4w9WgXcQ",
            "https://vimeo.com/12345",
            "not a url",
            "https://youtubee.com/watch?v=x",
            "",
        ] {
            assert!(!is_valid_youtube_url(url), "should reject: {url}");
        }
    }

    #[test]
    fn extract_video_id_handles_all_shapes() {
        assert_eq!(
            extract_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
            Some("dQw4w9WgXcQ".to_string())
        );
        assert_eq!(
            extract_video_id("https://youtu.be/dQw4w9WgXcQ?t=42"),
            Some("dQw4w9WgXcQ".to_string())
        );
        assert_eq!(
            extract_video_id("https://www.youtube.com/shorts/dQw4w9WgXcQ"),
            Some("dQw4w9WgXcQ".to_string())
        );
        assert_eq!(extract_video_id("https://youtu.be/"), None);
        assert_eq!(extract_video_id("https://example.com/watch?v=x"), None);
    }

    #[test]
    fn playlist_detection() {
        assert!(is_playlist_url(
            "https://www.youtube.com/playlist?list=PL123"
        ));
        assert!(is_playlist_url(
            "https://www.youtube.com/watch?v=abc&list=PL123"
        ));
        // Mixes (auto-generated playlists)
        assert!(is_playlist_url(
            "https://www.youtube.com/watch?v=abc&list=RDabc"
        ));
        // "watchlist=..." substring must not count as a list param
        assert!(!is_playlist_url(
            "https://www.youtube.com/watch?v=abc&watchlist=x"
        ));
        assert!(!is_playlist_url("https://www.youtube.com/watch?v=abc"));
        assert!(!is_playlist_url("https://youtu.be/abc"));
    }
}
