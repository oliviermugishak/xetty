#!/bin/bash
set -euo pipefail

APP_NAME="Xetty"
BIN_DIR="/usr/local/bin"
REPO_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

usage() {
  cat <<EOF
Install $APP_NAME.

Usage:
  ./install.sh
  ./install.sh --uninstall

Options:
  -u, --uninstall   Uninstall (removes binary).
  -h, --help        Show this help.
EOF
}

as_root() {
  if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
    "$@"
  else
    sudo "$@"
  fi
}

do_install() {
  echo "Installing $APP_NAME..."

  # Check if we're on Arch Linux
  if ! command -v pacman &> /dev/null; then
    echo "Warning: This script is designed for Arch Linux-based systems."
    echo "Proceeding anyway..."
  fi

  # Install dependencies
  echo "Installing dependencies..."

  if ! command -v cargo &> /dev/null; then
    echo "Installing Rust..."
    if command -v paru &> /dev/null; then
      paru -S rust --noconfirm
    elif command -v yay &> /dev/null; then
      yay -S rust --noconfirm
    else
      sudo pacman -S rust --noconfirm
    fi
  fi

  if ! command -v yt-dlp &> /dev/null; then
    echo "Installing yt-dlp via pipx..."
    if command -v pipx &> /dev/null; then
      pipx install yt-dlp
    else
      echo "Error: pipx is required but not installed."
      echo "Install pipx first:"
      echo "  Arch Linux:  sudo pacman -S python-pipx"
      echo "  Other distros: pip install --user pipx"
      echo "  See: https://pipx.pypa.io"
      exit 1
    fi
  fi

  if ! command -v ffmpeg &> /dev/null; then
    echo "Installing ffmpeg..."
    if command -v paru &> /dev/null; then
      paru -S ffmpeg --noconfirm
    elif command -v yay &> /dev/null; then
      yay -S ffmpeg --noconfirm
    else
      sudo pacman -S ffmpeg --noconfirm
    fi
  fi

  # Build
  echo "Building $APP_NAME..."
  cd "$REPO_DIR"
  cargo build --release

  # Install binary
  echo "Installing binary to $BIN_DIR..."
  if [[ -e "$BIN_DIR/xetty" ]] && ! as_root test -f "$BIN_DIR/xetty"; then
    echo "error: $BIN_DIR/xetty exists and is not a regular file; refusing to overwrite" >&2
    exit 1
  fi
  as_root install -d -m 0755 "$BIN_DIR"
  as_root install -m 0755 target/release/xetty "$BIN_DIR/xetty"

  echo "$APP_NAME installed successfully!"
  echo ""
  echo "Usage:"
  echo "  xetty download --url 'https://youtube.com/watch?v=...' --format mp4 --path ./downloads"
  echo "  xetty check --auto-install"
  echo ""
  echo "Run 'xetty --help' for more information."
}

do_uninstall() {
  echo "Uninstalling $APP_NAME..."
  as_root rm -f "$BIN_DIR/xetty"
  echo "$APP_NAME uninstalled."
}

main() {
  if [[ $# -eq 0 ]]; then
    do_install
    return
  fi

  case "$1" in
    -u|--uninstall)
      do_uninstall
      ;;
    -h|--help)
      usage
      ;;
    *)
      echo "error: unknown option: $1" >&2
      usage
      exit 1
      ;;
  esac
}

main "$@"
