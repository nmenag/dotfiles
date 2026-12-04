#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

# shellcheck source=../lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "=== Installing VLC Media Player ==="

# 1. Check if already installed
if command -v vlc &>/dev/null; then
  echo "VLC Media Player is already installed: $(command -v vlc)"
  exit 0
fi

if is_arch; then
  echo "Installing VLC Media Player via pacman..."
  pkg_install vlc
  echo "VLC Media Player installed successfully!"
  exit 0
fi

# 2. Install VLC via APT
echo "Updating APT package index..."
sudo apt-get update -y

echo "Installing VLC Media Player..."
sudo apt-get install -y vlc

echo "VLC Media Player installed successfully!"
