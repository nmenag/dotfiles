#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

# shellcheck source=../lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "Installing Cursor CLI (cursor-agent)..."

export PATH="$HOME/.local/bin:$PATH"

if command -v cursor-agent &>/dev/null || command -v agent &>/dev/null; then
  echo "Cursor CLI is already installed: $(command -v cursor-agent 2>/dev/null || command -v agent)"
  exit 0
fi

ensure_curl

curl -fsSL https://cursor.com/install | bash

if ! command -v cursor-agent &>/dev/null && ! command -v agent &>/dev/null; then
  echo "ERROR: Cursor CLI installation failed (cursor-agent/agent binary not found in PATH)" >&2
  exit 1
fi

echo "Cursor CLI installed to ~/.local/bin (ensure it is on your PATH)."
