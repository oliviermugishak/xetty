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
- **`xetty check`** — verifies `yt-dlp` and `ffmpeg` are installed; `--auto-install` fetches yt-dlp via pipx and ffmpeg via your package manager

## Quick Start

### One-liner (Arch Linux)

Piping to bash runs a root-using script straight off the network — skim
[install.sh](install.sh) first if that bothers you.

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
xetty check --auto-install      # install yt-dlp via pipx (requires pipx)
```

## Troubleshooting

### yt-dlp is outdated or missing

xetty uses `pipx` to manage yt-dlp (pacman/repos often have stale versions).

```bash
# Install pipx first (if not installed)

# Arch Linux
sudo pacman -S python-pipx

# Ubuntu/Debian
pip install --user pipx

# macOS
brew install pipx

# Other distros: see https://pipx.pypa.io

# Then install yt-dlp
pipx install yt-dlp

# Update yt-dlp later
pipx upgrade yt-dlp
```

### PO Token warnings, HTTP 403, or downloads timing out

YouTube requires **Proof of Origin (PO) Tokens** from some of its internal
clients to prove requests are genuine. Which clients need a token — and when —
changes over time; yt-dlp's own default client selection tracks that policy,
which is exactly why xetty does not force any client list. If you previously
added a `player_client=...` extractor-arg (in a yt-dlp config file or an old
xetty version), remove it: forcing a client like `mweb` makes yt-dlp demand
GVS PO Tokens that nothing supplies, and downloads fail intermittently with
403s or timeouts.

In order, try:

1. **Update yt-dlp** — most YouTube-side breakage is fixed upstream within days:
   `xetty check --update` (or `pipx upgrade yt-dlp`)
2. **Read the warnings** — xetty now prints yt-dlp's `WARNING:` lines even when
   a download succeeds; they name the exact token/client involved
3. **Install a PO Token provider** — only needed if warnings persist after
   updating ([PO Token Guide](https://github.com/yt-dlp/yt-dlp/wiki/PO-Token-Guide)):
   ```bash
   pipx inject yt-dlp bgutil-ytdlp-pot-provider
   # script-mode provider (no daemon; needs node or deno):
   git clone --single-branch --branch 1.3.2 --depth 1 \
     https://github.com/Brainicism/bgutil-ytdlp-pot-provider.git \
     ~/bgutil-ytdlp-pot-provider
   cd ~/bgutil-ytdlp-pot-provider/server && npm ci && npx tsc
   ```
   `xetty check` reports which providers it detects.

## Usage

```bash
# Download a video
xetty download --url "https://youtube.com/watch?v=VIDEO_ID" --format mp4

# Download audio
xetty download --url "https://youtube.com/watch?v=VIDEO_ID" --format mp3 --path ./music

# Download audio only (no conversion, keeps YouTube's native format)
xetty download --url "https://youtube.com/watch?v=VIDEO_ID" --audio-only

# Download a playlist (safety check prevents accidental 1000+ item downloads)
xetty download --url "https://youtube.com/playlist?list=PLAYLIST_ID" --max-items 25

# Multiple URLs, concurrent
xetty download \
  --url "https://youtube.com/watch?v=VIDEO_1" \
  --url "https://youtube.com/watch?v=VIDEO_2" \
  --concurrency 3

# Quality selection (falls back to lower tiers if the video has no 1080p)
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
| `--audio-only`          | Download audio in default format (no conversion) | `false`      |

### `xetty info`

| Option            | Description              | Default        |
|-------------------|--------------------------|----------------|
| `-u, --url <URL>` | YouTube video URL        | _(required)_   |

### `xetty check`

| Option             | Description                        | Default |
|--------------------|------------------------------------|---------|
| `--auto-install`   | Install missing deps (yt-dlp via pipx, ffmpeg via package manager) | `false` |
| `--update`         | Upgrade yt-dlp to the latest version via pipx       | `false` |

`xetty check` also reports yt-dlp staleness (YouTube breaks old versions often) and whether a PO Token provider plugin is detected.

## Features

- Concurrent downloads with semaphore-based worker pool
- Playlist auto-expansion with an interactive safety prompt (`--max-items` to limit)
- Smart quality fallback (4K → 1440p → 1080p → …)
- Ctrl+C abort kills the underlying yt-dlp processes; press twice to force quit
- Live progress bars parsed from yt-dlp output
- yt-dlp auto-install via pipx
- Audio-only mode (no conversion, keeps YouTube's native format)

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
