# Xetty

[![CI](https://github.com/oliviermugishak/xetty/actions/workflows/ci.yml/badge.svg)](https://github.com/oliviermugishak/xetty/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/xetty)](https://crates.io/crates/xetty)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Xetty** is a fast Rust CLI tool for downloading YouTube videos and playlists via `yt-dlp`. It wraps `yt-dlp` and `ffmpeg` with a friendly interface — concurrent downloads, quality selection, playlist safety checks, and progress bars.

## Architecture

```
                  ┌─────────────┐
                  │   xetty CLI  │
                  │  (clap args) │
                  └──────┬──────┘
                         │
          ┌──────────────┼──────────────┐
          ▼              ▼              ▼
   ┌──────────┐   ┌──────────┐   ┌──────────┐
   │ download │   │   info   │   │  check   │
   └────┬─────┘   └────┬─────┘   └────┬─────┘
        │              │              │
        ▼              ▼              ▼
   ┌──────────────────────────────────────┐
   │           yt-dlp + ffmpeg            │
   │    (external, installed separately)  │
   └──────────────────────────────────────┘
```

- **`xetty download`** — resolves URLs (single, multi, playlists, auto-generated mixes), spawns concurrent `yt-dlp` workers with progress bars, handles Ctrl+C abort
- **`xetty info`** — dumps `yt-dlp --dump-json` metadata for a video
- **`xetty check`** — verifies `yt-dlp` and `ffmpeg` are installed; `--auto-install` installs them on Arch Linux

## Quick Start

### One-liner (Arch Linux)

```bash
curl -sSL https://raw.githubusercontent.com/oliviermugishak/xetty/main/install.sh | bash
```

### Manual Install

```bash
git clone https://github.com/oliviermugishak/xetty.git
cd xetty
cargo build --release
sudo cp target/release/xetty /usr/local/bin/
```

### Dependencies

Requires **yt-dlp** and **ffmpeg** in `PATH`:

```bash
xetty check                     # see what's missing
xetty check --auto-install      # install on Arch Linux
```

## Usage

```bash
# Download a video
xetty download --url "https://youtube.com/watch?v=VIDEO_ID" --format mp4

# Download audio
xetty download --url "https://youtube.com/watch?v=VIDEO_ID" --format mp3 --path ./music

# Download a playlist (safety check prevents accidental 1000+ item downloads)
xetty download --url "https://youtube.com/playlist?list=PLAYLIST_ID" --max-items 25

# Multiple URLs, concurrent
xetty download \
  --url "https://youtube.com/watch?v=VIDEO_1" \
  --url "https://youtube.com/watch?v=VIDEO_2" \
  --concurrency 3

# Quality selection
xetty download --url "..." --format mp4 --quality hd1080

# Skip all prompts (non-interactive)
xetty download --url "..." --yes

# Get video JSON metadata
xetty info --url "https://youtube.com/watch?v=VIDEO_ID"
```

## CLI Reference

### `xetty download`

| Option                  | Description                                   | Default        |
|-------------------------|-----------------------------------------------|----------------|
| `-u, --url <URL>`       | YouTube video/playlist URL _(repeatable)_     | _(required)_   |
| `-f, --format <FMT>`    | Output format: `mp4`, `mp3`, `webm`, `mkv`, `m4a`, `wav` | `mp4` |
| `-p, --path <PATH>`     | Output directory                              | `./downloads`  |
| `--max-items <N>`       | Max playlist items to download                | unlimited      |
| `-y, --yes`             | Skip confirmation prompts                     | `false`        |
| `--quality <QUAL>`      | `best`, `four-k`, `hd1080`, `hd720`, `hd480`, `sd360` | `best` |
| `-c, --concurrency <N>` | Concurrent download workers                   | `4`            |

### `xetty info`

| Option            | Description              | Default        |
|-------------------|--------------------------|----------------|
| `-u, --url <URL>` | YouTube video URL        | _(required)_   |

### `xetty check`

| Option             | Description                        | Default |
|--------------------|------------------------------------|---------|
| `--auto-install`   | Install missing deps (Arch Linux)  | `false` |

## Features

- Concurrent downloads with semaphore-based worker pool
- Playlist auto-expansion with size safety checks
- Auto-generated mix/radio detection (`RD_` playlists)
- Smart quality fallback (4K → 1080p → 720p)
- Ctrl+C abort with immediate worker cancellation
- Progress bars via `indicatif`
- Arch Linux auto-install of `yt-dlp` and `ffmpeg`

## Project Structure

```
src/
├── main.rs         — Entry point, Ctrl+C handler, command dispatch
├── cli.rs          — Clap argument definitions
├── config.rs       — DownloadConfig builder
├── deps.rs         — Dependency check & install
├── downloader.rs   — Concurrent download orchestration
├── error.rs        — Error types
├── format.rs       — OutputFormat & Quality enums with yt-dlp selectors
├── playlist.rs     — Playlist resolution via yt-dlp
└── url.rs          — URL validation and classification
```

## License

MIT — see [LICENSE](LICENSE).
