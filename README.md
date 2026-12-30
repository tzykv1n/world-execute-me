# `world.execute(me);`

> *"Switch on the power line. Remember to put on PROTECTION."*

A 60 FPS, 24-bit TrueColor **ASCII / Unicode Braille** terminal visualizer, **2D Eulerian Navier-Stokes fluid physics** engine, procedural **130 BPM D-minor synthesizer**, and **live `GodDrinksJava.java` JVM debugger** for **Mili's *world.execute(me);*** — packed with 50+ curated mainstream and niche references across computer science, anime, games, mathematics, physics, and internet lore.

---

## Install on Any Linux System

### One-line Universal Installer
Works on Arch, Ubuntu, Debian, Fedora, Void, Alpine, NixOS, SteamOS, etc. (installs `world-execute-me`, `world.execute`, and `GodDrinksJava`):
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
# Launch full terminal experience with built-in 130 BPM procedural synth
world.execute

# Sync with your own local audio file (MP3, FLAC, OGG, WAV)
world.execute --audio ~/Music/world.execute.mp3

# Fullscreen Zen mode (pure fluid physics, math art & karaoke lyrics)
world.execute --zen

# Jump directly to a scene (1..14) or loop infinitely
world.execute --scene 12 --loop

# Browse the entire curated Reference Codex in your terminal
world.execute --list-refs
```

> **Note on shell syntax:** POSIX shells (`bash`/`zsh`) parse `(` and `)` as subshell syntax if unquoted, so the installed commands are `world.execute`, `world-execute-me`, and `GodDrinksJava`.

---

## Controls

| Key | Action |
| :--- | :--- |
| `Space` | Play / Pause |
| `←` / `→` | Seek `±5s` |
| `1`–`9`, `[` / `]` | Jump between choreographed scenes |
| `m` | Mute / Unmute audio |
| `r` | Toggle live **Reference Inspector** overlay |
| `f` | Toggle **Zen** fullscreen mode |
| `q` / `Esc` | `world.terminate()` |

---

## Architecture & Highlights

- **2×4 Unicode Braille + RGB Background Hybrid Renderer (`src/canvas.rs`)**: Doubles horizontal and quadruples vertical subpixel resolution with synchronized terminal output (`\x1b[?2026h`) for zero-flicker 60 FPS animation, scanlines, and Sandevistan chromatic glitch tears.
- **2D Eulerian Navier-Stokes Fluid + Wave Solver (`src/physics.rs`)**: Vorticity confinement, Gauss-Seidel divergence projection, semi-Lagrangian dye advection (`me` vs `you`), 1,400 advected tracer particles, and a 2D wave-interference solver.
- **14 Choreographed Scenes (`src/scenes.rs` & `src/math_art.rs`)**:
  - CRT BIOS POST & TRON Construct grid
  - *The Matrix* / *Ghost in the Shell* katakana cascade
  - 4D Tesseract hypercube projection (*Flatland* / *Interstellar*)
  - Fourier Epicycles (*3Blue1Brown*) & *Fullmetal Alchemist* transmutation circle
  - Coupled sine waves + live derivative tangent `df/dx` + *Mandelbrot* / *Gojo Limitless*
  - AC→DC Tesla/Railgun arc, *Uzumaki* spiral, *Steins;Gate* Nixie Divergence Meter (`0617 AD ⇄ 3691 BC`), *EVA* LCL double-helix merger
  - *Touhou* Danmaku curtains, Conway's Game of Life (`B3/S23`), *EVA* Hexagonal AT-Field
  - 3D Lorenz Attractor + 4K *osu!/BMS* 130 BPM rhythm highway
  - Schrödinger's Tabby Cat (`|alive⟩ + |dead⟩`), Gödel's ontological proof
  - *Persona 3* Dark Hour `00:00:00`, *Julia* fractal trance, Chladni acoustic nodal plates, Golden Ratio φ
  - *DDLC* `you.chr` NullPointerException, *Rain World* torrential rain, *SIGNALIS* `ACHTUNG`, *Elden Ring* `[ GOD ]` boss bar, `IllegalArgumentException` Kernel Panic
  - *ULTRAKILL* / *Undertale* `999999` execution slashes & Mili's multilingual countdown (`Ein, Dos, Trois, Ne, Fem, Liu`)
  - Algebraic Heart Cardioid `(x² + y² - 1)³ - x²y³ = 0` & final blinking `me.`

---

## License

MIT — see [LICENSE](LICENSE).
