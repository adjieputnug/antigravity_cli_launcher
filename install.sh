#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_ID="dev.local.AntigravityCLI"
BIN_DIR="${HOME}/.local/bin"
APPS_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/scalable/apps"
ICON_FILE="${ICON_DIR}/${APP_ID}.svg"
DESKTOP_FILE="${APPS_DIR}/${APP_ID}.desktop"

usage() {
  cat <<EOF
Usage: $0 [--install | --uninstall]
  --install     Build and install antigravity-cli-app to ~/.local/bin, icon, and application menu (default)
  --uninstall   Remove antigravity-cli-app binary, icon, and application menu entry
EOF
}

print_dep_instructions() {
  cat <<EOF
Could not automatically install required dependencies: Rust toolchain (cargo), GTK 3 runtime, and VTE 2.91 runtime.

Install them manually for your Linux distribution:
  Debian / Ubuntu / Linux Mint / Pop!_OS:
    sudo apt install cargo rustc libgtk-3-0 libvte-2.91-0

  Fedora / RHEL / Nobara / Bazzite / Silverblue:
    sudo dnf install cargo rust gtk3 vte291

  Arch Linux / Manjaro / EndeavourOS / CachyOS:
    sudo pacman -S rust gtk3 vte3

  openSUSE:
    sudo zypper install cargo rust libgtk-3-0 libvte-2_91-0

  Alpine Linux:
    sudo apk add cargo rust gtk+3.0 vte3

  Void Linux:
    sudo xbps-install -Sy cargo rust gtk+3 vte3
EOF
}

has_shared_lib() {
  local lib="$1"
  if command -v ldconfig >/dev/null 2>&1; then
    if ldconfig -p 2>/dev/null | grep -Fq "$lib"; then
      return 0
    fi
  fi

  local dir
  for dir in /usr/lib64 /usr/lib /usr/lib/x86_64-linux-gnu /usr/lib/aarch64-linux-gnu /lib64 /lib; do
    if [[ -e "${dir}/${lib}" ]]; then
      return 0
    fi
  done
  return 1
}

has_deps() {
  command -v cargo >/dev/null 2>&1 || return 1
  has_shared_lib "libgtk-3.so.0" || return 1
  has_shared_lib "libvte-2.91.so.0" || return 1
}

install_deps() {
  local sudo_cmd=""
  if [[ "${EUID}" -ne 0 ]]; then
    if command -v sudo >/dev/null 2>&1; then
      sudo_cmd="sudo"
    else
      echo "Error: missing dependencies and 'sudo' is not available. Please re-run as root." >&2
      print_dep_instructions >&2
      exit 1
    fi
  fi

  echo "Installing required dependencies (Rust/Cargo, GTK 3, VTE 2.91)..."

  if [[ -f /run/ostree-booted ]] && command -v rpm-ostree >/dev/null 2>&1; then
    if ! ${sudo_cmd} rpm-ostree install --idempotent --apply-live cargo rust gtk3 vte291; then
      echo "Live apply failed; staging packages with rpm-ostree for next reboot..." >&2
      ${sudo_cmd} rpm-ostree install --idempotent cargo rust gtk3 vte291
    fi
  elif command -v apt-get >/dev/null 2>&1; then
    ${sudo_cmd} apt-get update
    ${sudo_cmd} apt-get install -y cargo rustc libgtk-3-0 libvte-2.91-0
  elif command -v dnf >/dev/null 2>&1; then
    ${sudo_cmd} dnf install -y cargo rust gtk3 vte291
  elif command -v pacman >/dev/null 2>&1; then
    ${sudo_cmd} pacman -Sy --noconfirm --needed rust gtk3 vte3
  elif command -v zypper >/dev/null 2>&1; then
    ${sudo_cmd} zypper --non-interactive install cargo rust libgtk-3-0 libvte-2_91-0
  elif command -v apk >/dev/null 2>&1; then
    ${sudo_cmd} apk add cargo rust gtk+3.0 vte3
  elif command -v xbps-install >/dev/null 2>&1; then
    ${sudo_cmd} xbps-install -Sy cargo rust gtk+3 vte3
  else
    print_dep_instructions >&2
    exit 1
  fi
}

check_deps() {
  if ! has_deps; then
    install_deps
    if ! has_deps; then
      if [[ -f /run/ostree-booted ]]; then
        echo "Error: dependencies were staged via rpm-ostree. Please reboot and re-run ./install.sh --install." >&2
      else
        echo "Error: dependencies are still missing after automatic installation." >&2
        print_dep_instructions >&2
      fi
      exit 1
    fi
  fi

  if ! command -v agy >/dev/null 2>&1; then
    echo "Warning: 'agy' was not found in PATH. Install Google Antigravity CLI or set ANTIGRAVITY_CMD before launching." >&2
  fi
}

refresh_caches() {
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS_DIR" 2>/dev/null || true
  command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" 2>/dev/null || true
  command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 --noincremental 2>/dev/null || true
  command -v kbuildsycoca5 >/dev/null 2>&1 && kbuildsycoca5 --noincremental 2>/dev/null || true
}

do_install() {
  check_deps
  mkdir -p "$BIN_DIR" "$APPS_DIR" "$ICON_DIR"

  echo "Building antigravity-cli-app (release)..."
  cargo build --release --manifest-path "${SCRIPT_DIR}/Cargo.toml"

  install -m 755 "${SCRIPT_DIR}/target/release/antigravity-cli-app" "${BIN_DIR}/antigravity-cli-app"
  install -m 644 "${SCRIPT_DIR}/assets/${APP_ID}.svg" "$ICON_FILE"

  sed "s|^Exec=antigravity-cli-app$|Exec=${BIN_DIR}/antigravity-cli-app|" \
    "${SCRIPT_DIR}/desktop/${APP_ID}.desktop" > "$DESKTOP_FILE"
  chmod 644 "$DESKTOP_FILE"

  refresh_caches
  echo "Installed Google Antigravity CLI launcher:"
  echo "  Binary:  ${BIN_DIR}/antigravity-cli-app"
  echo "  Icon:    ${ICON_FILE}"
  echo "  Desktop: ${DESKTOP_FILE}"
}

do_uninstall() {
  rm -f "${BIN_DIR}/antigravity-cli-app" "$ICON_FILE" "$DESKTOP_FILE"
  refresh_caches
  echo "Uninstalled Google Antigravity CLI launcher."
}

case "${1:---install}" in
  --install) do_install ;;
  --uninstall) do_uninstall ;;
  -h|--help) usage ;;
  *) usage; exit 1 ;;
esac
