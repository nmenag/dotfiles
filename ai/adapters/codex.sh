#!/bin/bash
set -euo pipefail

# ai/adapters/codex.sh - OpenAI Codex CLI integration adapter

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck disable=SC1091
source "$SCRIPT_DIR/common.sh"
# shellcheck source=../../scripts/lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "=== Installing & Syncing Codex CLI Adapter ==="

export PATH="$HOME/.local/bin:$HOME/.local/share/mise/shims:$HOME/.asdf/shims:$PATH"

# 0. Install Codex CLI binary if not present
if [[ -x "$HOME/.local/bin/codex" ]] || command -v codex &>/dev/null; then
  echo "Codex CLI is already installed: $(command -v codex 2>/dev/null || echo "$HOME/.local/bin/codex")"
else
  ensure_curl
  echo "Downloading and installing Codex CLI via official installer (https://chatgpt.com/codex/install.sh)..."
  curl -fsSL https://chatgpt.com/codex/install.sh | CODEX_NON_INTERACTIVE=1 sh
fi

if ! command -v codex &>/dev/null; then
  echo "ERROR: Codex CLI installation failed (codex binary not found in PATH)" >&2
  exit 1
fi

CODEX_DIR="$HOME/.codex"
ensure_dir "$CODEX_DIR"
ensure_dir "$CODEX_DIR/skills"

# 1. Global instructions
echo "Configuring Codex global AGENTS.md..."
safe_symlink "$AI_DIR/common-instructions.md" "$CODEX_DIR/AGENTS.md"

# 2. Skills
echo "Configuring Codex global skills..."
for skill_dir in "$AI_DIR"/skills/*; do
  if [[ -d "$skill_dir" && -f "$skill_dir/SKILL.md" ]]; then
    skill_name="$(basename "$skill_dir")"
    safe_symlink "$skill_dir" "$CODEX_DIR/skills/$skill_name"
  fi
done

echo "Codex adapter synchronized successfully!"
