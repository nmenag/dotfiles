#!/bin/bash
set -euo pipefail

# ai/adapters/pi.sh - Pi Coding Agent integration adapter

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck disable=SC1091
source "$SCRIPT_DIR/common.sh"
# shellcheck source=../../scripts/lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "=== Installing & Syncing Pi Coding Agent Adapter ==="

export PATH="$HOME/.local/share/mise/shims:$HOME/.asdf/shims:$HOME/.local/bin:$HOME/.pi/agent/bin:$PATH"

# 0. Install Pi Coding Agent CLI binary if not present
if [[ -x "$HOME/.pi/agent/bin/pi" ]] || command -v pi &>/dev/null; then
  echo "Pi Coding Agent CLI is already installed: $(command -v pi 2>/dev/null || echo "$HOME/.pi/agent/bin/pi")"
else
  if ! command -v npm &>/dev/null; then
    echo "ERROR: npm is required to install Pi Coding Agent (@earendil-works/pi-coding-agent)." >&2
    echo "Install Node.js first (e.g. 'mena install mise') and re-run." >&2
    exit 1
  fi
  echo "Installing Pi Coding Agent CLI via npm (@earendil-works/pi-coding-agent)..."
  npm install -g --ignore-scripts @earendil-works/pi-coding-agent
fi

if [[ -x "$HOME/.pi/agent/bin/pi" ]]; then
  ensure_dir "$HOME/.local/bin"
  ln -sfn "$HOME/.pi/agent/bin/pi" "$HOME/.local/bin/pi"
fi

if ! command -v pi &>/dev/null; then
  echo "ERROR: Pi Coding Agent CLI installation failed (pi binary not found in PATH)" >&2
  exit 1
fi

PI_DIR="$HOME/.pi/agent"
ensure_dir "$PI_DIR"
ensure_dir "$PI_DIR/skills"

# 1. Global instructions (Pi reads AGENTS.md in ~/.pi/agent/)
echo "Configuring Pi global AGENTS.md..."
safe_symlink "$AI_DIR/common-instructions.md" "$PI_DIR/AGENTS.md"

# 2. Global skills
echo "Configuring Pi global skills..."
for skill_dir in "$AI_DIR"/skills/*; do
  if [[ -d "$skill_dir" && -f "$skill_dir/SKILL.md" ]]; then
    skill_name="$(basename "$skill_dir")"
    safe_symlink "$skill_dir" "$PI_DIR/skills/$skill_name"
  fi
done

echo "Pi Coding Agent adapter synchronized successfully!"
