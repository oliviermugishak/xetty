#!/bin/bash
# Xetty Installation Script for Arch Linux (Omazhmy)

set -e

echo "🚀 Installing Xetty - YouTube Downloader CLI"

# Check if we're on Arch Linux
if ! command -v pacman &> /dev/null; then
    echo "⚠ Warning: This script is designed for Arch Linux-based systems (Omazhmy)"
    echo "Proceeding anyway..."
fi

# Install dependencies
echo "📦 Installing dependencies..."

# Install Rust if not present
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

# Install yt-dlp
if ! command -v yt-dlp &> /dev/null; then
    echo "Installing yt-dlp..."
    if command -v pipx &> /dev/null; then
        pipx install yt-dlp
    elif python3 -m pip --version &> /dev/null; then
        python3 -m pip install --user yt-dlp
    else
        echo "Installing pipx first..."
        sudo pacman -S python-pipx --noconfirm || {
            # Fallback: download yt-dlp directly
            sudo curl -L https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp -o /usr/local/bin/yt-dlp
            sudo chmod a+rx /usr/local/bin/yt-dlp
        }
    fi
fi

# Install ffmpeg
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

# Build Xetty
echo "🔨 Building Xetty..."
cd "$(dirname "$0")"
cargo build --release

# Install binary
echo "📋 Installing xetty binary..."
sudo cp target/release/xetty /usr/local/bin/

# Make it executable
sudo chmod a+rx /usr/local/bin/xetty

echo "✅ Xetty installed successfully!"
echo ""
echo "Usage:"
echo "  xetty download --url 'https://youtube.com/watch?v=...' --format mp4 --path ./downloads"
echo "  xetty check --auto-install  # Install missing dependencies"
echo ""
echo "Run 'xetty --help' for more information."