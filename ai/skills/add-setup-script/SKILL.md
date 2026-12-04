---
name: add-setup-script
description: >-
  Use this skill when adding a new program, CLI tool, or service installer script
  to the dotfiles repository (in the scripts/ directory).
---

# Adding a New Setup Script

Follow this runbook to author a new modular setup script for a software package, development tool, or service in `scripts/`.

## Step-by-Step Procedure

### 1. Determine Installation Source
Choose the preferred distribution mechanism in order of priority:
1. **Native Distribution Repositories**: APT on Debian/Ubuntu, `pacman` (`pkg_install`) on Arch/Omarchy.
2. **Official Vendor Repo / AUR**: Signed APT keyrings (`/etc/apt/keyrings/`) on Debian/Ubuntu; verified AUR package (`aur_install`) via `yay` on Arch/Omarchy.
3. **Mise / ASDF Plugin**: Preferred for programming languages and CLI version managers.
4. **Official Snap / Flatpak**: For Debian/Ubuntu desktop suites lacking APT packages (skip `snap` on Arch).
5. **Direct Release Archive / Official Installer**: Preferred for standalone tools with cross-distro support.

### 2. Use the Standard Script Boilerplate
Select the appropriate category folder under `scripts/` (e.g. `editors/`, `browsers/`, `database/`, `api/`, `version-managers/`, `tools/`, `terminal/`, `core/`, `ai/`) and create `scripts/<category>/<tool-name>.sh` using this template:

```bash
#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

# shellcheck source=../lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "Installing <Tool Name>..."

# Check if already installed
if command -v <tool-binary> &>/dev/null || pkg_installed <pkg-name>; then
  echo "<Tool Name> is already installed."
  exit 0
fi

if is_arch; then
  pkg_install <arch-pkg> # or: aur_install <aur-pkg>
  echo "<Tool Name> installation completed successfully!"
  exit 0
fi

# Debian/Ubuntu path: official apt keyring and repository
# ensure_curl
# sudo install -m 0755 -d /etc/apt/keyrings
# CODENAME="${UBUNTU_CODENAME:-$(lsb_release -cs)}"
# curl -fsSL https://vendor.example.com/gpg.key | sudo gpg --dearmor --yes -o /etc/apt/keyrings/<tool-name>.gpg
# echo "deb [signed-by=/etc/apt/keyrings/<tool-name>.gpg] https://vendor.example.com/apt ${CODENAME} main" | sudo tee /etc/apt/sources.list.d/<tool-name>.list > /dev/null
# pkg_refresh
# pkg_install <deb-package-name>

echo "<Tool Name> installation completed successfully!"
```

### 3. Grant Executable Permissions
```bash
chmod +x scripts/<category>/<tool-name>.sh
```

### 4. Wire into Orchestration (Optional)
If registering in `mena`:
1. Add entry in `mena/src/catalog/registry.rs` pointing to `scripts/<category>/<tool-name>.sh`.
2. Add the tool to the table in `README.md`.

### 5. Validate the Script
Run:
```bash
bash -n scripts/<category>/<tool-name>.sh
./scripts/verify.sh
```
