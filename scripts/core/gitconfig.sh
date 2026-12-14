#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

# shellcheck source=../lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

if ! command -v git &>/dev/null; then
  echo "Installing Git..."
  pkg_refresh
  pkg_install git
fi

# Source .env if variables are missing
if [[ -z "${EMAIL:-}" || -z "${USERNAME:-}" ]]; then
  if [[ -f "$ROOT_DIR/.env" ]]; then
    echo "Loading environment variables from $ROOT_DIR/.env..."
    # shellcheck disable=SC1091
    source "$ROOT_DIR/.env"
  fi
fi

if [[ -z "${EMAIL:-}" || -z "${USERNAME:-}" ]]; then
  echo "WARNING: EMAIL and USERNAME should be set in .env or exported in your shell."
  echo "Current EMAIL='${EMAIL:-}', USERNAME='${USERNAME:-}'"
fi

echo "Configuring Git..."

set_git_config() {
  local key="$1"
  local val="$2"
  git config --global --replace-all "$key" "$val"
}

# Set user identity if provided
if [[ -n "${USERNAME:-}" ]]; then
  set_git_config user.name "$USERNAME"
  echo "Set git user.name to: $USERNAME"
fi

if [[ -n "${EMAIL:-}" ]]; then
  set_git_config user.email "$EMAIL"
  echo "Set git user.email to: $EMAIL"
fi

# Core Git Settings
set_git_config init.defaultBranch main
set_git_config core.editor "nano -w"

# Color Configuration
set_git_config color.ui auto
set_git_config color.status auto
set_git_config color.branch auto
set_git_config color.diff auto
set_git_config color.interactive auto

set_git_config color.branch.current "yellow reverse"
set_git_config color.branch.local "yellow"
set_git_config color.branch.remote "green"

set_git_config color.diff.meta "yellow bold"
set_git_config color.diff.frag "magenta bold"
set_git_config color.diff.old "red bold"
set_git_config color.diff.new "green bold"

set_git_config color.status.added "yellow"
set_git_config color.status.changed "green"
set_git_config color.status.untracked "cyan"

# Aliases
set_git_config alias.lg "log --color --graph --pretty=format:'%Cred%h%Creset -%C(yellow)%d%Creset %s %Cgreen(%cr) %C(bold blue)<%an>%Creset' --abbrev-commit"

# SSH Key Configuration (Delegated to github-ssh.sh)
if [[ -f "$SCRIPT_DIR/github-ssh.sh" ]]; then
  bash "$SCRIPT_DIR/github-ssh.sh" generate
fi

# Setup Git pre-commit and commit-msg hooks if inside dotfiles git repo
HOOKS_DIR="$ROOT_DIR/.git/hooks"
if [[ -d "$HOOKS_DIR" ]]; then
  echo "Installing Git pre-commit hook..."
  cat <<'EOF' > "$HOOKS_DIR/pre-commit"
#!/bin/bash
set -euo pipefail

ROOT_DIR="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"

echo "Running pre-commit checks..."

# 1. Prevent staging and committing sensitive files or secrets
STAGED_SECRETS="$(git diff --cached --name-only | grep -E '(\.key|\.pem|\.token|\.secret|credentials\.json|auth\.json|\.env)$' || true)"
if [[ -n "$STAGED_SECRETS" ]]; then
  echo -e "\033[0;31m[pre-commit error]\033[0m Attempting to commit sensitive file(s):"
  echo "$STAGED_SECRETS"
  echo "Please unstage these files before committing."
  exit 1
fi

# 2. Syntax check staged shell scripts
STAGED_SCRIPTS="$(git diff --cached --name-only --diff-filter=d | grep -E '\.sh$' || true)"
if [[ -n "$STAGED_SCRIPTS" ]]; then
  for script in $STAGED_SCRIPTS; do
    if [[ -f "$ROOT_DIR/$script" ]]; then
      if ! bash -n "$ROOT_DIR/$script"; then
        echo -e "\033[0;31m[pre-commit error]\033[0m Syntax error in staged script: $script"
        exit 1
      fi
    fi
  done
fi

# 3. Repository verification suite
if [[ -x "$ROOT_DIR/scripts/verify.sh" ]]; then
  "$ROOT_DIR/scripts/verify.sh"
elif [[ -f "$ROOT_DIR/scripts/verify.sh" ]]; then
  bash "$ROOT_DIR/scripts/verify.sh"
fi

# 4. Run mena Rust tests if mena files are staged
for rust_dir in "$HOME/.cargo/bin" "$HOME/.local/share/mise/shims" "$HOME/.asdf/shims"; do
  if [[ -d "$rust_dir" ]] && [[ ":$PATH:" != *":$rust_dir:"* ]]; then
    export PATH="$rust_dir:$PATH"
  fi
done
STAGED_RUST="$(git diff --cached --name-only --diff-filter=d | grep -E '^mena/.*\.(rs|toml)$' || true)"
if [[ -n "$STAGED_RUST" ]] && command -v cargo &>/dev/null; then
  echo "Staged changes detected in mena. Running cargo test..."
  cargo test --manifest-path "$ROOT_DIR/mena/Cargo.toml" --quiet
fi

echo -e "\033[0;32m[pre-commit]\033[0m All pre-commit checks passed successfully!"
EOF
  chmod +x "$HOOKS_DIR/pre-commit"
  echo "Git pre-commit hook active at $HOOKS_DIR/pre-commit"

  echo "Installing Commitlint commit-msg hook..."
  cat <<'EOF' > "$HOOKS_DIR/commit-msg"
#!/bin/bash
set -euo pipefail

COMMIT_MSG_FILE="$1"
FIRST_LINE="$(head -n 1 "$COMMIT_MSG_FILE")"

if [[ "$FIRST_LINE" =~ ^Merge.* || "$FIRST_LINE" =~ ^fixup\!.* || "$FIRST_LINE" =~ ^squash\!.* ]]; then
  exit 0
fi

if npx --version >/dev/null 2>&1; then
  npx --yes @commitlint/cli --edit "$COMMIT_MSG_FILE"
elif commitlint --version >/dev/null 2>&1; then
  commitlint --edit "$COMMIT_MSG_FILE"
else
  PATTERN="^(build|chore|ci|docs|feat|fix|perf|refactor|revert|style|test)(\([a-zA-Z0-9_.-]+\))?: .+"
  if ! echo "$FIRST_LINE" | grep -qE "$PATTERN"; then
    echo -e "\033[0;31m[commitlint error]\033[0m Invalid commit message format:"
    echo "  \"$FIRST_LINE\""
    echo ""
    echo "Commit messages must follow Conventional Commits specification:"
    echo "  <type>(<optional scope>): <subject>"
    echo ""
    echo "Allowed types:"
    echo "  feat, fix, chore, docs, style, refactor, perf, test, build, ci, revert"
    echo ""
    echo "Examples:"
    echo "  feat: add commitlint support"
    echo "  chore(cli): rename dotctl to mena"
    echo "  docs: update CI documentation"
    exit 1
  fi
fi
EOF
  chmod +x "$HOOKS_DIR/commit-msg"
  echo "Commitlint commit-msg hook active at $HOOKS_DIR/commit-msg"
fi

echo "Git configuration completed successfully!"
