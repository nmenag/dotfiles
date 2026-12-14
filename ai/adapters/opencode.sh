#!/bin/bash
set -euo pipefail

# ai/adapters/opencode.sh - OpenCode CLI integration adapter

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck disable=SC1091
source "$SCRIPT_DIR/common.sh"
# shellcheck source=../../scripts/lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "=== Installing & Syncing OpenCode Adapter ==="

export PATH="$HOME/.opencode/bin:$HOME/.local/bin:$PATH"

# 0. Install OpenCode CLI binary if not present
if [[ -x "$HOME/.opencode/bin/opencode" ]] || command -v opencode &>/dev/null; then
  echo "OpenCode CLI is already installed: $(command -v opencode 2>/dev/null || echo "$HOME/.opencode/bin/opencode")"
else
  ensure_curl
  echo "Downloading and installing OpenCode CLI via official installer (https://opencode.ai/install)..."
  curl -fsSL https://opencode.ai/install | bash -s -- --no-modify-path
fi

if [[ -x "$HOME/.opencode/bin/opencode" ]]; then
  ensure_dir "$HOME/.local/bin"
  ln -sfn "$HOME/.opencode/bin/opencode" "$HOME/.local/bin/opencode"
fi

if ! command -v opencode &>/dev/null; then
  echo "ERROR: OpenCode CLI installation failed (opencode binary not found in PATH)" >&2
  exit 1
fi

OPENCODE_DIR="$HOME/.config/opencode"
ensure_dir "$OPENCODE_DIR"
ensure_dir "$OPENCODE_DIR/skills"

# 1. Global instructions
echo "Configuring OpenCode global AGENTS.md..."
safe_symlink "$AI_DIR/common-instructions.md" "$OPENCODE_DIR/AGENTS.md"

# 2. Skills
echo "Configuring OpenCode global skills..."
for skill_dir in "$AI_DIR"/skills/*; do
  if [[ -d "$skill_dir" && -f "$skill_dir/SKILL.md" ]]; then
    skill_name="$(basename "$skill_dir")"
    safe_symlink "$skill_dir" "$OPENCODE_DIR/skills/$skill_name"
  fi
done

echo "OpenCode adapter synchronized successfully!"
