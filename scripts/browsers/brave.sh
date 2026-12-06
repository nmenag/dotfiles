#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

# shellcheck source=../lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "=== Installing Brave Browser ==="

# 1. Check if already installed
if command -v brave-browser &>/dev/null || command -v brave &>/dev/null; then
  echo "Brave Browser is already installed: $(command -v brave-browser 2>/dev/null || command -v brave)"
  exit 0
fi

if is_arch; then
  echo "Installing Brave Browser from AUR (brave-bin)..."
  aur_install brave-bin
  echo "Brave Browser installation completed successfully!"
  exit 0
fi

# 2. Ensure prerequisites
ensure_curl

# 3. Install Brave Browser via official installer
echo "Installing Brave Browser via official installer (https://dl.brave.com/install.sh)..."
curl -fsS https://dl.brave.com/install.sh | sh

echo "Brave Browser installation completed successfully!"
