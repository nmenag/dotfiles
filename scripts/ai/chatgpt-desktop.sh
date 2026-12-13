#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

# shellcheck source=../lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "=== Installing ChatGPT Desktop ==="

# 1. Check if already installed
if command -v chatgpt &>/dev/null || pkg_installed chatgpt || pkg_installed chatgpt-desktop; then
  echo "ChatGPT Desktop is already installed: $(command -v chatgpt 2>/dev/null || echo 'installed')"
  exit 0
fi

if is_arch; then
  echo "Installing ChatGPT Desktop from AUR (chatgpt-desktop, repackaged official binary)..."
  aur_install chatgpt-desktop
  echo "ChatGPT Desktop installation completed successfully!"
  exit 0
fi

# 2. Resolve architecture (OpenAI publishes amd64 and arm64 builds)
ARCH="$(dpkg --print-architecture)"
case "$ARCH" in
  amd64|arm64) ;;
  *)
    echo "ChatGPT Desktop .deb is only published for amd64/arm64 (detected: $ARCH)." >&2
    exit 1
    ;;
esac

# 3. Download the official .deb (its postinst registers OpenAI's signed apt repo for updates)
ensure_curl

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

DEB_URL="https://persistent.oaistatic.com/codex-app-prod/linux/deb/latest/chatgpt_${ARCH}.deb"
DEB_PATH="$TMP_DIR/chatgpt_${ARCH}.deb"
echo "Downloading $DEB_URL (~500 MB)..."
curl -fSL --progress-bar "$DEB_URL" -o "$DEB_PATH"

# 4. Install (refresh apt cache first so .deb dependencies resolve cleanly)
pkg_refresh
sudo apt-get install -y "$DEB_PATH"

echo "ChatGPT Desktop installation completed successfully!"
echo "NOTE: Launch via 'chatgpt' or the application menu. Updates arrive via 'sudo apt update && sudo apt upgrade'."
