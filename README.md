# Xetty

A fast, simple Rust CLI tool for downloading YouTube videos and playlists in multiple formats.

## Features

- ✅ Download single YouTube videos
- ✅ Download multiple URLs
- ✅ Full playlist support with auto-expansion
- ✅ Auto-generated playlist detection (mixes, RD_ playlists)
- ✅ Output formats: `mp4`, `mp3`, `webm`, `mkv`, `m4a`, `wav`
- ✅ Quality selection: `best`, `four-k`, `hd1080`, `hd720`, `hd480`, `sd360`
- ✅ Smart fallback for quality (e.g., 4K → 1080p fallback)
- ✅ Auto-install yt-dlp and ffmpeg on Arch Linux (Omazhmy)
- ✅ Progress tracking
- ✅ Simple terminal output

## Requirements

- **Rust** (for building)
- **yt-dlp** (for downloading)
- **FFmpeg** (for media processing)

## Installation

### One-liner (Arch Linux)

```bash
curl -sSL https://raw.githubusercontent.com/yourname/xetty/main/install.sh | bash
```

### Manual Installation

```bash
# Clone the repo
git clone https://github.com/yourname/xetty.git
cd xetty

# Build and install
cargo build --release
sudo cp target/release/xetty /usr/local/bin/
```

### Install Dependencies (Arch Linux)

```bash
# Install yt-dlp and ffmpeg
sudo pacman -S yt-dlp ffmpeg

# Or use an AUR helper
paru -S yt-dlp ffmpeg
```

Check if dependencies are installed:

```bash
xetty check
```

Auto-install missing dependencies:

```bash
xetty check --auto-install
```

## Usage

### Download a single video

```bash
xetty download --url "https://youtube.com/watch?v=VIDEO_ID" --format mp4 --path ./downloads
```

### Download audio (MP3)

```bash
xetty download --url "https://youtube.com/watch?v=VIDEO_ID" --format mp3 --path ./music
```

### Download multiple videos

```bash
xetty download \
  --url "https://youtube.com/watch?v=VIDEO_1" \
  --url "https://youtube.com/watch?v=VIDEO_2" \
  --format mp4 \
  --path ./downloads
```

### Download a playlist with auto-generated mixes

```bash
# Works with standard playlists
xetty download --url "https://youtube.com/playlist?list=PLAYLIST_ID" --format mp4 --path ./downloads --max-items 25

# Also works with auto-generated mixes (like "Radio" mixes)
xetty download --url "https://youtube.com/watch?v=VIDEO_ID&list=RD_VIDEO_ID" --format mp3 --path ./music --max-items 10 --yes
```

### Download with quality selection

```bash
# 1080p HD video
xetty download --url "https://youtube.com/watch?v=VIDEO_ID" --format mp4 --quality hd1080

# 4K video (falls back to 1080p/720p if 4K not available)
xetty download --url "https://youtube.com/watch?v=VIDEO_ID" --format mp4 --quality four-k
```

### Skip confirmation prompts

```bash
xetty download \
  --url "https://youtube.com/playlist?list=PLAYLIST_ID" \
  --format mp3 \
  --path ./music \
  --max-items 50 \
  --yes
```

### Get video info without downloading

```bash
xetty info --url "https://youtube.com/watch?v=VIDEO_ID"
```

## CLI Options

| Option | Description | Default |
|--------|-------------|---------|
| `-u, --url <URL>` | YouTube video or playlist URL (required, multiple allowed) | - |
| `-f, --format <FORMAT>` | Output format: `mp4`, `mp3`, `webm`, `mkv`, `m4a`, `wav` | `mp4` |
| `-p, --path <PATH>` | Output directory | `./downloads` |
| `--max-items <N>` | Maximum playlist items to download | unlimited |
| `-y, --yes` | Skip confirmation prompts | `false` |
| `--quality <QUALITY>` | Quality: `best`, `four-k`, `hd1080`, `hd720`, `hd480`, `sd360` | `best` |

## Supported Formats

| Format | Type |
|--------|------|
| `mp4` | Video (best quality) |
| `webm` | Video (WebM container) |
| `mkv` | Video (MKV container) |
| `mp3` | Audio only |
| `m4a` | Audio only |
| `wav` | Audio only |

## Playlist Safety

⚠️ Some YouTube playlists can be very large or auto-generated (like mixes, starting with RD_). Use `--max-items` to limit downloads.

Auto-generated mixes (e.g., Radio playlists) are automatically detected and require `--max-items` to proceed.

If a playlist has more than 50 videos, Xetty will prompt for confirmation unless `--yes` is provided.

## License

MIT