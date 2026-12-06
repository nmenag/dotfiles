#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

# shellcheck source=../lib/pkg.sh
source "$ROOT_DIR/scripts/lib/pkg.sh"

echo "Setting up Kotlin CLI and ADB (Android device config)..."

# --- Kotlin CLI (kotlinc) ---
if command -v kotlinc &>/dev/null; then
  echo "Kotlin CLI already installed."
elif [[ -f "$HOME/.asdf/asdf.sh" ]]; then
  # shellcheck disable=SC1091
  . "$HOME/.asdf/asdf.sh"
  if ! asdf plugin list 2>/dev/null | grep -q "^kotlin$"; then
    echo "Adding ASDF kotlin plugin..."
    asdf plugin add kotlin
  fi
  echo "Installing Kotlin via ASDF..."
  asdf install kotlin latest
  asdf global kotlin latest
elif is_arch; then
  echo "Installing Kotlin via pacman..."
  pkg_install kotlin
elif command -v snap &>/dev/null; then
  echo "Installing Kotlin via snap..."
  sudo snap install kotlin --classic
else
  echo "Warning: neither ASDF nor snap found; skipping Kotlin CLI."
fi

# --- ADB + udev rules ---
if is_arch; then
  if command -v adb &>/dev/null && pkg_installed android-tools && pkg_installed android-udev; then
    echo "ADB and android-udev rules already installed."
  else
    echo "Installing android-tools (ADB/fastboot) and android-udev via pacman..."
    pkg_install android-tools android-udev
  fi
else
  if command -v adb &>/dev/null && dpkg -s android-sdk-platform-tools-common &>/dev/null; then
    echo "ADB and udev rules already installed."
  else
    echo "Installing ADB, fastboot and udev rules..."
    sudo apt-get update -y
    sudo apt-get install -y adb fastboot android-sdk-platform-tools-common
  fi
fi

# Device access: add user to adbusers (Arch) / plugdev (Debian) if group exists
TARGET_USER="${SUDO_USER:-${USER:-$(id -un)}}"
for grp in adbusers plugdev; do
  if getent group "$grp" &>/dev/null; then
    if id -nG "$TARGET_USER" | tr ' ' '\n' | grep -qx "$grp"; then
      echo "User '$TARGET_USER' already in $grp group."
    else
      echo "Adding '$TARGET_USER' to $grp group (re-login required)..."
      sudo usermod -aG "$grp" "$TARGET_USER"
    fi
  fi
done

if command -v udevadm &>/dev/null; then
  sudo udevadm control --reload-rules 2>/dev/null || true
  sudo udevadm trigger 2>/dev/null || true
fi

# Restart adb server so it picks up the new permissions
adb kill-server 2>/dev/null || true
adb start-server 2>/dev/null || true

echo "Connected devices:"
adb devices || true

echo "Kotlin CLI and ADB setup completed! Log out/in for plugdev group changes to apply."
