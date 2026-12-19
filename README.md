# Google Antigravity CLI Launcher

A lightweight, distro-agnostic GTK 3 + VTE 2.91 terminal launcher for **Google Antigravity CLI (`agy`)** on Linux.

It runs `agy` inside its own dedicated window (`dev.local.AntigravityCLI`) with a bundled SVG icon and desktop entry, so it integrates cleanly with application menus, docks, and taskbars across Linux distributions and desktop environments (KDE Plasma, GNOME, XFCE, Cinnamon, MATE, Hyprland, Sway, COSMIC, and more).

## Features

- Works across Linux distributions (Debian/Ubuntu, Fedora/RHEL/Bazzite/Silverblue, Arch/Manjaro/EndeavourOS, openSUSE, and others).
- Dedicated window identity (`dev.local.AntigravityCLI`) with bundled scalable SVG icon.
- Automatically uses X11 backend (`GDK_BACKEND=x11`) on KDE Plasma when `DISPLAY` is available for reliable taskbar icon matching, while keeping native Wayland/X11 behavior on other desktop environments.
- Detects the user's login shell (`$SHELL`, falling back to `bash` or `/bin/sh`).
- Breeze Dark color palette with `Monospace 11` font and 10,000-line scrollback.
- Multi-window / multi-instance support: launch as many independent sessions as you need from your app menu, CLI, or `Ctrl+Shift+N`.
- Keyboard shortcuts: `Ctrl+Shift+N` (New Window), `Ctrl+Shift+C` (Copy), `Ctrl+Shift+V` (Paste), `Ctrl++` / `Ctrl+-` / `Ctrl+0` (Zoom).
- Right-click context menu for Copy/Paste.
- Automatically closes when the CLI exits.

## Requirements

- Python 3 with PyGObject (`Gtk 3.0`, `Gdk 3.0`, `Vte 2.91`) — **installed automatically** by `./install.sh --install` if missing (it will prompt for `sudo` only when needed).
- `agy` CLI installed in `PATH` (or customized via `ANTIGRAVITY_CMD`).

Supported package managers for automatic dependency installation: `rpm-ostree` (Bazzite / Silverblue / Kinoite), `apt-get` (Debian / Ubuntu / Mint / Pop!_OS), `dnf` (Fedora / RHEL / Nobara), `pacman` (Arch / Manjaro / EndeavourOS / CachyOS), `zypper` (openSUSE), `apk` (Alpine), and `xbps-install` (Void).

<details>
<summary>Manual dependency installation (optional reference)</summary>

**Debian / Ubuntu / Linux Mint / Pop!_OS:**
```bash
sudo apt install python3 python3-gi gir1.2-gtk-3.0 gir1.2-vte-2.91
```

**Fedora / RHEL / Nobara / Bazzite / Silverblue:**
```bash
sudo dnf install python3 python3-gobject gtk3 vte291
```

**Arch Linux / Manjaro / EndeavourOS / CachyOS:**
```bash
sudo pacman -S python python-gobject gtk3 vte3
```

**openSUSE:**
```bash
sudo zypper install python3 python3-gobject typelib-1_0-Gtk-3_0 typelib-1_0-Vte-2_91
```

**Alpine Linux:**
```bash
sudo apk add python3 py3-gobject3 gtk+3.0 vte3
```

**Void Linux:**
```bash
sudo xbps-install -Sy python3 python3-gobject gtk+3 vte3
```

</details>

## Installation

```bash
git clone https://github.com/adjieputnug/antigravity_cli_launcher.git
cd antigravity_cli_launcher
chmod +x install.sh src/antigravity-cli-app
./install.sh --install
```

Then open **Google Antigravity CLI** from your application menu and pin it to your dock or taskbar if desired.

## Configuration

You can customize launcher behavior with optional flags or environment variables:

- `--workdir <dir>`: Launch the CLI in a specific working directory (overrides `ANTIGRAVITY_WORKDIR`).
- `ANTIGRAVITY_WORKDIR`: Default working directory when `--workdir` is not provided (defaults to `$HOME`).
- `ANTIGRAVITY_CMD`: Command executed inside the terminal (defaults to `agy`).
- `GDK_BACKEND`: Override the GTK display backend (for example, `GDK_BACKEND=wayland antigravity-cli-app`).

## Uninstall

```bash
./install.sh --uninstall
```

## License & Disclaimer

Released under the [MIT License](LICENSE).

This is an unofficial community launcher for Google Antigravity CLI (`agy`). It is not affiliated with, endorsed by, or sponsored by Google.
