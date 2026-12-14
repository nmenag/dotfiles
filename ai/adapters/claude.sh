#!/bin/bash
set -euo pipefail

# ai/adapters/claude.sh - Claude Code integration adapter

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck disable=SC1091
source "$SCRIPT_DIR/common.sh"
# shellcheck source=../../scripts/lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "=== Installing & Syncing Claude Code Adapter ==="

export PATH="$HOME/.local/bin:$HOME/.claude/local:$PATH"

# 0. Install Claude Code CLI binary if not present
if [[ -x "$HOME/.local/bin/claude" ]] || command -v claude &>/dev/null; then
  echo "Claude Code CLI is already installed: $(command -v claude 2>/dev/null || echo "$HOME/.local/bin/claude")"
else
  ensure_curl
  echo "Downloading and installing Claude Code CLI via official installer (https://claude.ai/install.sh)..."
  curl -fsSL https://claude.ai/install.sh | bash
fi

if ! command -v claude &>/dev/null; then
  echo "ERROR: Claude Code CLI installation failed (claude binary not found in PATH)" >&2
  exit 1
fi

CLAUDE_DIR="$HOME/.claude"
ensure_dir "$CLAUDE_DIR"
ensure_dir "$CLAUDE_DIR/rules"
ensure_dir "$CLAUDE_DIR/skills"

# 1. Global instructions / memory
echo "Configuring Claude Code global instructions..."
safe_symlink "$AI_DIR/common-instructions.md" "$CLAUDE_DIR/CLAUDE.md"

# 2. Workspace root CLAUDE.md relative link (DRY)
echo "Configuring workspace root CLAUDE.md..."
ln -sfn "AGENTS.md" "$ROOT_DIR/CLAUDE.md"

# 3. Rules
echo "Configuring Claude Code global rules..."
for rule_file in "$AI_DIR"/rules/*.md; do
  if [[ -f "$rule_file" ]]; then
    rule_name="$(basename "$rule_file")"
    safe_symlink "$rule_file" "$CLAUDE_DIR/rules/$rule_name"
  fi
done

# 4. Skills
echo "Configuring Claude Code global skills..."
for skill_dir in "$AI_DIR"/skills/*; do
  if [[ -d "$skill_dir" && -f "$skill_dir/SKILL.md" ]]; then
    skill_name="$(basename "$skill_dir")"
    safe_symlink "$skill_dir" "$CLAUDE_DIR/skills/$skill_name"
  fi
done

echo "Claude Code adapter synchronized successfully!"
