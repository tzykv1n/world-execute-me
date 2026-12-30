# `world.execute(me);`

> *"Switch on the power line. Remember to put on PROTECTION."*

A 60 FPS terminal visualizer in Rust for Mili's *world.execute(me);* (`ESx_hy1n7HA`, 130 BPM): 2D Navier-Stokes fluid physics, 2×4 Braille math and fractal shaders, osu!std gameplay with falling piano-tile lyrics, live sandbox file creation/deletion/error logs in `/tmp/`, non-linear glitching progress telemetry, optional Piper neural vocoder vocals, and non-destructive Hyprland / terminal color reactivity ending in a simulated `rm -rf /*` OS wipe (`Operating System Not Found`).

---

## Install on Linux

```sh
curl -fsSL https://raw.githubusercontent.com/tzykv1n/world-execute-me/main/install.sh | sh
```

Or build via Cargo / Arch Linux `PKGBUILD`:

```sh
cargo install --git https://github.com/tzykv1n/world-execute-me
# or: makepkg -si
```

### Runtime & Build Dependencies

- **Runtime (audio + notifications):** `ffmpeg`, `pw-play` (`pipewire-utils`), and `notify-send` (`libnotify`):
  ```sh
  # Fedora:
  sudo dnf install -y curl ffmpeg pipewire-utils libnotify
  ```
- **Building from source on Fedora:**
  ```sh
  sudo dnf install -y gcc cargo rust alsa-lib-devel pkgconf-pkg-config
  ```
- **Recommended terminals:** `foot`, `kitty`, `alacritty`, or `wezterm` (24-bit TrueColor + OSC 10/11/12 support).

---

## Usage

```sh
# Run directly in zsh/bash (installed hook lets you type world.execute(me) unquoted):
world.execute(me)

# Or pass another subject:
world.execute(you)

# Sync with a local audio file (auto-discovers *world*execute* audio in ~/Downloads or ~/Music):
world.execute(me) --audio ~/Downloads/world.execute_me.mp3

# Download & pre-render Piper neural singing vocals (en_US-kristin-medium):
world.execute(me) --setup-voice

# Jump to a scene (1..14) or loop:
world.execute(me) --scene 8 --loop

# Disable Hyprland / GTK theme & notification reactions (keep terminal colors):
world.execute(me) --no-desktop-theme

# List all 14 scenes or the reference codex:
world.execute(me) --list-scenes
world.execute(me) --list-refs
```

`Ctrl+C` or `q` exits cleanly and restores your terminal palette (`OSC 110/111/112`), Hyprland configuration (`hyprctl reload`), and GTK `color-scheme`.

---

## Safety & Desktop Behavior

- **No recursive desktop windows / no fork bombs:** Multiplying BSOD, `SCP-079`, `HAL 9000`, and `rm -rf /*` windows are drawn strictly inside the terminal canvas. Nothing calls `hyprctl dispatch exec` or spawns child OS windows.
- **No destructive filesystem commands:** All file creation/read/unlink/wipe events run inside an isolated temporary directory `/tmp/world.execute(me)-<pid>` (removed on exit).
- **In-memory Hyprland effects only:** Uses `hyprctl --batch` (`general:col.active_border`, `border_size`, `rounding`, `gaps_out`, `dim_strength`) and restores your Hyprland config on exit via `hyprctl reload` without writing to config files on disk.
- **Optional Hyprland opacity rule:** If your compositor applies transparency to terminals, keeping opacity at `1.0` for `title:^(world\.execute\(.*)$` preserves crisp neon contrast.
