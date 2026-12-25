# Google Antigravity CLI Launcher

A lightweight, fast, distro-agnostic GTK 3 + VTE 2.91 terminal launcher written in **Rust** for **Google Antigravity CLI (`agy`)** on Linux.

It runs `agy` inside a native compiled window (`dev.local.AntigravityCLI`) with a bundled SVG icon and desktop entry, integrating cleanly with application menus, docks, and taskbars across Linux distributions and desktop environments (KDE Plasma, GNOME, XFCE, Cinnamon, MATE, Hyprland, Sway, COSMIC, and more).

Because it loads the system's GTK 3 and VTE 2.91 shared libraries dynamically at runtime via FFI, it builds with **zero external Rust crates** and **no `-devel` / `-dev` header packages required**.

## Features

- **Native Rust binary**: Zero external crate dependencies, fast startup, low memory footprint, and no `-devel` header packages needed to compile.
- **Distro-agnostic**: Works across Linux distributions (Debian/Ubuntu, Fedora/RHEL/Bazzite/Silverblue, Arch/Manjaro/EndeavourOS, openSUSE, Alpine, Void, and others).
- **Multi-window / multi-instance support**: Launch as many independent sessions as you need from your app menu, taskbar (**New Window**), CLI, or `Ctrl+Shift+N`.
- **Dedicated window identity (`dev.local.AntigravityCLI`)** with a bundled scalable SVG icon.
- **Automatic KDE taskbar fix**: Automatically sets `GDK_BACKEND=x11` on KDE Plasma when `DISPLAY` is available for reliable taskbar icon matching, while keeping native Wayland/X11 behavior on other desktop environments.
- **Login shell auto-detection**: Uses `$SHELL` (falling back to `bash` or `/bin/sh`) and supports custom commands via `ANTIGRAVITY_CMD`.
- **Breeze Dark palette**: `Monospace 11` font and 10,000-line scrollback.
- **Keyboard shortcuts**: `Ctrl+Shift+N` (New Window), `Ctrl+Shift+C` (Copy), `Ctrl+Shift+V` (Paste), `Ctrl++` / `Ctrl+-` / `Ctrl+0` (Zoom).
- **Right-click context menu** for Copy/Paste.
- **Auto-exit**: Automatically closes the window when the CLI exits.

## Requirements

- Rust toolchain (`cargo` / `rustc`) and system GTK 3 + VTE 2.91 runtime libraries (`libgtk-3.so.0`, `libvte-2.91.so.0`) — **installed automatically** by `./install.sh --install` if missing (it will prompt for `sudo` only when needed).
- `agy` CLI installed in `PATH` (or customized via `ANTIGRAVITY_CMD`).

Supported package managers for automatic dependency installation: `rpm-ostree` (Bazzite / Silverblue / Kinoite), `apt-get` (Debian / Ubuntu / Mint / Pop!_OS), `dnf` (Fedora / RHEL / Nobara), `pacman` (Arch / Manjaro / EndeavourOS / CachyOS), `zypper` (openSUSE), `apk` (Alpine), and `xbps-install` (Void).

<details>
<summary>Manual dependency installation (optional reference)</summary>

**Debian / Ubuntu / Linux Mint / Pop!_OS:**
```bash
sudo apt install cargo rustc libgtk-3-0 libvte-2.91-0
```

**Fedora / RHEL / Nobara / Bazzite / Silverblue:**
```bash
sudo dnf install cargo rust gtk3 vte291
```

**Arch Linux / Manjaro / EndeavourOS / CachyOS:**
```bash
sudo pacman -S rust gtk3 vte3
```

**openSUSE:**
```bash
sudo zypper install cargo rust libgtk-3-0 libvte-2_91-0
```

**Alpine Linux:**
```bash
sudo apk add cargo rust gtk+3.0 vte3
```

**Void Linux:**
```bash
sudo xbps-install -Sy cargo rust gtk+3 vte3
```

</details>

## Installation

```bash
git clone https://github.com/adjieputnug/antigravity_cli_launcher.git
cd antigravity_cli_launcher
chmod +x install.sh
./install.sh --install
```

Then open **Google Antigravity CLI** from your application menu and pin it to your dock or taskbar if desired.

### Building manually with Cargo

```bash
cargo build --release
./target/release/antigravity-cli-app --help
```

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
