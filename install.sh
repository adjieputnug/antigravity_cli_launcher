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
  --install     Install antigravity-cli-app to ~/.local/bin, icon, and application menu (default)
  --uninstall   Remove antigravity-cli-app binary, icon, and application menu entry
EOF
}

print_dep_instructions() {
  cat <<EOF
Could not automatically install required dependencies: python3 with PyGObject (Gtk 3.0, Gdk 3.0, Vte 2.91).

Install them manually for your Linux distribution:
  Debian / Ubuntu / Linux Mint / Pop!_OS:
    sudo apt install python3 python3-gi gir1.2-gtk-3.0 gir1.2-vte-2.91

  Fedora / RHEL / Nobara / Bazzite / Silverblue:
    sudo dnf install python3 python3-gobject gtk3 vte291

  Arch Linux / Manjaro / EndeavourOS / CachyOS:
    sudo pacman -S python python-gobject gtk3 vte3

  openSUSE:
    sudo zypper install python3 python3-gobject typelib-1_0-Gtk-3_0 typelib-1_0-Vte-2_91

  Alpine Linux:
    sudo apk add python3 py3-gobject3 gtk+3.0 vte3

  Void Linux:
    sudo xbps-install -Sy python3 python3-gobject gtk+3 vte3
EOF
}

has_deps() {
  command -v python3 >/dev/null 2>&1 || return 1
  python3 - <<'PY' >/dev/null 2>&1
import gi
gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
gi.require_version("Vte", "2.91")
from gi.repository import Gdk, Gtk, Vte  # noqa: F401
PY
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

  echo "Installing required dependencies (python3, PyGObject, GTK 3, VTE 2.91)..."

  if [[ -f /run/ostree-booted ]] && command -v rpm-ostree >/dev/null 2>&1; then
    if ! ${sudo_cmd} rpm-ostree install --idempotent --apply-live python3-gobject gtk3 vte291; then
      echo "Live apply failed; staging packages with rpm-ostree for next reboot..." >&2
      ${sudo_cmd} rpm-ostree install --idempotent python3-gobject gtk3 vte291
    fi
  elif command -v apt-get >/dev/null 2>&1; then
    ${sudo_cmd} apt-get update
    ${sudo_cmd} apt-get install -y python3 python3-gi gir1.2-gtk-3.0 gir1.2-vte-2.91
  elif command -v dnf >/dev/null 2>&1; then
    ${sudo_cmd} dnf install -y python3 python3-gobject gtk3 vte291
  elif command -v pacman >/dev/null 2>&1; then
    ${sudo_cmd} pacman -Sy --noconfirm --needed python python-gobject gtk3 vte3
  elif command -v zypper >/dev/null 2>&1; then
    ${sudo_cmd} zypper --non-interactive install python3 python3-gobject typelib-1_0-Gtk-3_0 typelib-1_0-Vte-2_91
  elif command -v apk >/dev/null 2>&1; then
    ${sudo_cmd} apk add python3 py3-gobject3 gtk+3.0 vte3
  elif command -v xbps-install >/dev/null 2>&1; then
    ${sudo_cmd} xbps-install -Sy python3 python3-gobject gtk+3 vte3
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

  install -m 755 "${SCRIPT_DIR}/src/antigravity-cli-app" "${BIN_DIR}/antigravity-cli-app"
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
