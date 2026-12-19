#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${HOME}/.local/bin"
APPS_DIR="${HOME}/.local/share/applications"

usage() {
  cat <<EOF
Usage: $0 [--install | --uninstall]
  --install     Install antigravity-cli-app to ~/.local/bin and Start Menu (default)
  --uninstall   Remove antigravity-cli-app binary and Start Menu entry
EOF
}

do_install() {
  mkdir -p "$BIN_DIR" "$APPS_DIR"
  install -m 755 "${SCRIPT_DIR}/src/antigravity-cli-app" "${BIN_DIR}/antigravity-cli-app"

  sed "s|^Exec=env GDK_BACKEND=x11 antigravity-cli-app$|Exec=env GDK_BACKEND=x11 ${BIN_DIR}/antigravity-cli-app|" \
    "${SCRIPT_DIR}/desktop/dev.local.AntigravityCLI.desktop" > "${APPS_DIR}/dev.local.AntigravityCLI.desktop"
  chmod 644 "${APPS_DIR}/dev.local.AntigravityCLI.desktop"

  # Remove legacy Konsole-based shortcut and profile if present
  rm -f "${APPS_DIR}/antigravity-cli.desktop"
  rm -f "${HOME}/.local/share/konsole/AntigravityCLI.profile"

  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS_DIR" 2>/dev/null || true
  command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 --noincremental 2>/dev/null || true

  echo "Installed Google Antigravity CLI launcher to ${BIN_DIR}/antigravity-cli-app and Start Menu."
}

do_uninstall() {
  rm -f "${BIN_DIR}/antigravity-cli-app" "${APPS_DIR}/dev.local.AntigravityCLI.desktop"
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS_DIR" 2>/dev/null || true
  command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 --noincremental 2>/dev/null || true
  echo "Uninstalled Google Antigravity CLI launcher."
}

case "${1:---install}" in
  --install) do_install ;;
  --uninstall) do_uninstall ;;
  -h|--help) usage ;;
  *) usage; exit 1 ;;
esac
