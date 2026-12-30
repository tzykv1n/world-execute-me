# `world.execute(me);`

> *"Switch on the power line. Remember to put on PROTECTION."*

A 60 FPS terminal visualizer in Rust for Mili's *world.execute(me);* (`ESx_hy1n7HA`, 130 BPM): 2D Navier-Stokes fluid physics with falling lyric letters splashing into live currents, 2×4 Braille math & fractal shaders (Fourier wave synthesis & infinity, Tesseract, Klein bottle, Hopf fibration, Trefoil knot, Maurer rose, modular cardioid, Harmonograph, 3-body figure-8 orbit, Lorenz/Aizawa/Rössler/Halvorsen/Thomas/Clifford attractors, Barnsley fern, Dragon & Hilbert curves, Sierpiński, Apollonian circles, Poincaré disk, Phyllotaxis, Euler spiral, Double-Slit, 3D EM wave, Magnetic Dipole, 3-Source caustics, Burning Ship, Newton `z³−1`, Voronoi, Truchet, Doom fire), 16 ASCII/Unicode banner styles over dark readability plates, 25+ execution scripts/languages, a syntax-highlighted line-by-line typewriter code-lyric pane (polyglot obfuscated code across Rust/Java/C/Python/SQL/Bash/Haskell/TS/JS/GLSL/ASM), osu!std gameplay with falling piano-tile lyrics, unlabeled pixel cameos, live `/tmp/` sandbox logs, full reversible Hyprland Lua + Noctalia system takeover (hides top bar/gaps/blur/transparency, flips wallpaper/theme/nightlight/OSD), synchronized fast `kitty -1` recursive popup terminals, and automatic MP4 recording.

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

# Disable Hyprland / GTK theme, notifications & popups (keep terminal colors):
world.execute(me) --no-desktop-theme

# Keep Hyprland border/theme effects but disable floating popup terminals:
world.execute(me) --no-popups

# List all 14 scenes or the reference codex:
world.execute(me) --list-scenes
world.execute(me) --list-refs
```

`Ctrl+C` or `q` exits cleanly, closes any spawned popup terminals, and restores your terminal palette (`OSC 110/111/112`), Hyprland configuration (`reload_config()` / `hyprctl reload`), and GTK `color-scheme`.

---

## Safety & Desktop Behavior

- **Bounded, non-focus-stealing Hyprland popups:** On Hyprland, choreographed mini-visualizer terminals (`kitty`/`foot`/`alacritty`) open with `float = true` and `no_initial_focus = true`, capped at 10 simultaneous windows. Each popup auto-exits when its cue ends or if the parent exits, and all PIDs are terminated on exit. Pass `--no-popups` or `--no-desktop-theme` to keep everything inside one window.
- **No destructive filesystem commands:** All file creation/read/unlink/wipe events run inside an isolated temporary directory `/tmp/world.execute(me)-<pid>` (removed on exit).
- **In-memory Hyprland effects only:** Uses `hyprctl eval 'hl.config(...)'` on Hyprland `0.57+` Lua mode (or `hyprctl --batch "keyword ..."` on classic configs) and restores your Hyprland config on exit via reload without writing config files on disk.
- **Optional Hyprland opacity rule:** If your compositor applies transparency to terminals, keeping opacity at `1.0` for `title:^(world\.execute\(.*)$` preserves crisp neon contrast.
