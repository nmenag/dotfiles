#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

# shellcheck source=../lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "=== Installing Stacer ==="

# 1. Check if already installed
if command -v stacer &>/dev/null; then
  echo "Stacer is already installed: $(command -v stacer)"
  exit 0
fi

if is_arch; then
  echo "Installing Stacer from AUR (stacer-bin)..."
  aur_install stacer-bin
  echo "Stacer installed successfully!"
  exit 0
fi

# 2. Install Stacer via APT
echo "Updating APT package index..."
sudo apt-get update -y

echo "Installing Stacer..."
sudo apt-get install -y stacer

echo "Stacer installed successfully!"
