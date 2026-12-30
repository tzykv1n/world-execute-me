# `world.execute(me);`

> *"Switch on the power line. Remember to put on PROTECTION."*

A 60 FPS terminal visualizer in Rust for Mili's *world.execute(me);*: Navier-Stokes fluid physics, 2×4 Braille math & silhouette rendering, real sandbox file creation/deletion/error lyrics, a 24-band ERB singing vocoder (`--setup-voice`), and exact beat/lyric sync ending in a simulated `rm -rf /*` OS wipe (`Operating System Not Found`).

---

## Install on Linux

```sh
curl -fsSL https://raw.githubusercontent.com/tzykv1n/world-execute-me/main/install.sh | sh
```

Or via Cargo / Arch Linux `PKGBUILD`:
```sh
cargo install --git https://github.com/tzykv1n/world-execute-me
# or: makepkg -si
```

---

## Usage

```sh
# Run directly in zsh/bash (installed hook lets you type it unquoted):
world.execute(me)

# Sync with a local audio file (MP3, FLAC, OGG, OPUS, M4A, WAV):
world.execute(me) --audio ~/Downloads/world.execute_me.mp3

# Download & pre-render Piper neural singing vocals (en_US-kristin-medium):
world.execute(me) --setup-voice

# Jump to a scene (1..14) or loop:
world.execute(me) --scene 13 --loop

# Print all references or scenes:
world.execute(me) --list-refs
world.execute(me) --list-scenes
```

Runs borderless across your whole terminal with an opaque `#04060e` background (`Ctrl+C` or `q` exits cleanly).
