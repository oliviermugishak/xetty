# Contributing

## Development Setup

**Requirements:**
- Rust 1.75+
- `yt-dlp` and `ffmpeg` in `PATH` (or run `cargo run check`)

```bash
git clone https://github.com/oliviermugishak/xetty.git
cd xetty
cargo build
```

## Running

```bash
# Check dependencies
cargo run -- check

# Download a test video
cargo run -- download --url "https://youtu.be/dQw4w9WgXcQ" --format mp4
```

## Code Style

- Rust edition 2021
- Run `cargo fmt` before committing
- Keep clippy clean: `cargo clippy -- -D warnings`
- No `unwrap()` or `expect()` in production code
- Use `tracing` for structured logging
- Async via `tokio` with full features

## Testing

```bash
cargo test
```

Uses `assert_cmd` for integration tests against the built binary.

## Pull Requests

1. Tests pass and clippy is clean
2. Update README CLI reference if arguments change
3. Keep commits focused; rebase onto `main` before submitting

## CI

GitHub Actions on push/PR:
- Build, test, clippy, fmt-check, MSRV check, dependency audit
- Release workflow on tag push builds binary and creates GitHub release
