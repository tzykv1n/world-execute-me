# `world.execute(me);`

> *"Switch on the power line. Remember to put on PROTECTION."*

A 60 FPS, 24-bit TrueColor **free-shell ASCII / Unicode Braille** visualizer, **2D Eulerian Navier-Stokes fluid physics** engine, **live sandbox filesystem choreography** (creating, reading, deleting real files & triggering real `ENOENT` errors as lyrics), and **130 BPM D-minor stereo synthesizer** for **Mili's *world.execute(me);*** — packed with 53 curated mainstream and niche references.

---

## Install on Any Linux System

### One-line Universal Installer
Works on Arch, Ubuntu, Debian, Fedora, Void, Alpine, NixOS, SteamOS, etc. Installs the binary + symlinks (`world.execute(me)`, `world.execute`, `world-execute-me`, `GodDrinksJava`) AND adds an interactive `zsh`/`bash` line hook so typing **`world.execute(me)`** unquoted works directly in your shell:
```sh
curl -fsSL https://raw.githubusercontent.com/tzykv1n/world-execute-me/main/install.sh | sh
```

### Via Cargo (Rust)
```sh
cargo install --git https://github.com/tzykv1n/world-execute-me
```

### Arch Linux (`PKGBUILD`)
```sh
makepkg -si
```

---

## Usage

```sh
# Just type it directly in your free shell (zsh / bash):
world.execute(me)

# Or sync with your own local audio file (MP3, FLAC, OGG, WAV):
world.execute(me) --audio ~/Music/world.execute.mp3

# Download & pre-render neural female singing vocals (Piper TTS + 24-band ERB Vocoder):
world.execute(me) --setup-voice

# Jump to a specific scene (1..14) or loop infinitely:
world.execute(me) --scene 11 --loop

# Print the entire Reference Codex (53 mainstream & niche references):
world.execute(me) --list-refs
```

No boxed control menus — it runs pure and borderless across your whole terminal (`Ctrl+C` or `q` exits cleanly).

---

## What Happens During Execution

- **Live Filesystem Lyrics (`src/shell_fs.rs`)**: Real files are created, written, read back (`cat`), mutated (`mv`), and unlinked (`rm`) inside `/tmp/world.execute(me)-<pid>/` in lockstep with the song — deleting `Thing_you.java` on *"Though you have left"* so real OS `No such file or directory` errors render as lyrics!
- **2×4 Unicode Braille + RGB Fluid Renderer (`src/canvas.rs`, `src/physics.rs`)**: 64×36 Eulerian Navier-Stokes fluid with vorticity confinement, 1,400 advected particles, and a 2D wave solver.
- **Phase-Continuous Stereo PipeWire/PulseAudio/ALSA Synth (`src/audio.rs`)**: 44.1 kHz stereo 130 BPM D-minor FM piano + sub-bass + drums via `pw-play` / `paplay` / `aplay` / `rodio`.
- **14 Choreographed Scenes & 53 References (`src/scenes.rs`, `src/math_art.rs`, `src/references.rs`)**: *GodDrinksJava.java*, *Serial Experiments Lain*, *Steins;Gate*, *Evangelion*, *Ghost in the Shell*, *DDLC*, *NieR:Automata*, *Portal*, *Undertale*, *ULTRAKILL*, *Elden Ring*, *SIGNALIS*, *Rain World*, *OMORI*, *Hollow Knight*, *Touhou*, *4D Tesseract*, *Fourier Epicycles*, *Mandelbrot/Julia*, *Lorenz Attractor*, *Chladni Plates*, *Conway's Game of Life*, *Schrödinger's Cat*, *Gödel's Proof*, and more.

---

## License

MIT — see [LICENSE](LICENSE).
