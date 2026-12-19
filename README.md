# Google Antigravity CLI Launcher

A lightweight, standalone GTK 3 + VTE 2.91 terminal application that launches **Google Antigravity CLI (`agy`)** with its own native Wayland/KDE identity (`dev.local.AntigravityCLI`), so its Start Menu and Task Manager icon never reverts to Konsole.

## Features

- Dedicated window (`dev.local.AntigravityCLI`) completely independent of Konsole.
- Breeze Dark color palette with `Monospace 11` font and 10,000-line scrollback.
- Keyboard shortcuts: `Ctrl+Shift+C` (Copy), `Ctrl+Shift+V` (Paste), `Ctrl++` / `Ctrl+-` / `Ctrl+0` (Zoom).
- Right-click context menu for Copy/Paste.
- Automatically closes when `agy` exits.

## Requirements

- Python 3 with PyGObject (`Gtk 3.0`, `Gdk 3.0`, `Vte 2.91`)
- `agy` CLI installed in PATH

## Installation

```bash
chmod +x install.sh src/antigravity-cli-app
./install.sh --install
```

Then open **Google Antigravity CLI** from your Start Menu and pin it to Task Manager.

## Uninstall

```bash
./install.sh --uninstall
```
