#!/bin/bash
# scripts/lib/pkg.sh - Cross-distro package and OS-family abstraction (Debian/Ubuntu + Arch/Omarchy).
# Intended to be sourced by installer scripts, not executed directly.

os_family() {
  local id="" id_like="" release_file=""
  if [[ -r /etc/os-release ]]; then
    release_file="/etc/os-release"
  elif [[ -r /usr/lib/os-release ]]; then
    release_file="/usr/lib/os-release"
  fi

  if [[ -n "$release_file" ]]; then
    # shellcheck disable=SC1090
    id="$(
      . "$release_file"
      echo "${ID:-}"
    )"
    # shellcheck disable=SC1090
    id_like="$(
      . "$release_file"
      echo "${ID_LIKE:-}"
    )"
    id="${id,,}"
    id_like="${id_like,,}"
  fi

  case " $id $id_like " in
    *" arch "*)
      echo "arch"
      ;;
    *" debian "* | *" ubuntu "*)
      echo "debian"
      ;;
    *)
      if command -v pacman &>/dev/null; then
        echo "arch"
      elif command -v apt-get &>/dev/null; then
        echo "debian"
      else
        echo "unknown"
      fi
      ;;
  esac
}

is_arch() {
  [[ "$(os_family)" == "arch" ]]
}

is_debian() {
  [[ "$(os_family)" == "debian" ]]
}

is_omarchy() {
  [[ -d "$HOME/.local/share/omarchy" ]] || command -v omarchy-version &>/dev/null
}

pkg_installed() {
  local pkg="$1"
  if is_arch; then
    pacman -Qq "$pkg" &>/dev/null
  else
    [[ "$(dpkg-query -W -f='${Status}' "$pkg" 2>/dev/null || true)" == "install ok installed" ]]
  fi
}

pkg_refresh() {
  if is_arch; then
    return 0
  fi
  sudo apt-get update -y
}

pkg_install() {
  if [[ $# -eq 0 ]]; then
    return 0
  fi
  if is_arch; then
    sudo pacman -S --needed --noconfirm "$@"
  else
    sudo apt-get install -y "$@"
  fi
}

ensure_yay() {
  if command -v yay &>/dev/null; then
    return 0
  fi

  if [[ ${EUID:-$(id -u)} -eq 0 ]]; then
    echo "[ERROR] Cannot bootstrap 'yay' as root because makepkg refuses to run as root. Run as a normal user with sudo." >&2
    return 1
  fi

  echo "Bootstrapping AUR helper (yay-bin)..."
  pkg_install git base-devel

  local tmp_dir
  tmp_dir="$(mktemp -d)"
  if ! git clone --depth=1 https://aur.archlinux.org/yay-bin.git "$tmp_dir/yay-bin"; then
    rm -rf "$tmp_dir"
    return 1
  fi

  if ! (cd "$tmp_dir/yay-bin" && makepkg -si --noconfirm); then
    rm -rf "$tmp_dir"
    return 1
  fi

  rm -rf "$tmp_dir"
}

aur_install() {
  if [[ $# -eq 0 ]]; then
    return 0
  fi
  ensure_yay
  yay -S --needed --noconfirm "$@"
}

ensure_curl() {
  if ! command -v curl &>/dev/null; then
    echo "Installing curl..."
    pkg_refresh
    pkg_install curl
  fi
}

core_packages() {
  if is_arch; then
    echo "base-devel openssl zlib bzip2 readline sqlite libyaml ncurses wget curl git llvm ca-certificates gnupg"
  else
    echo "make build-essential libssl-dev zlib1g-dev libbz2-dev libreadline-dev libsqlite3-dev libyaml-dev wget curl git llvm snapd ca-certificates gnupg lsb-release"
  fi
}
