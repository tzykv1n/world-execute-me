# world.execute(me); · The Last Goodbye

A Rust terminal performance for the locally supplied *world.execute(me);* by Mili. A universe boots while its uninstaller is already running. The first casualty is a cursor backup. The last is reality.

## Run

In a shell with the existing project hook, type `world.execute(me)`. The hook and its subject argument are unchanged. From a checkout with Rust and Cargo you can also run the binary directly.

```sh
cargo build --locked --release
./target/release/world-execute-me --no-record
```

Use a TrueColor terminal with Braille and block glyphs. Try 124 columns by 36 rows or larger. Below 64 × 20 the program shows a resize prompt. **Flashing imagery and rapid movement occur throughout.** The reduced-motion option suppresses some effects. It does not eliminate flashing.

Use a local copy of the track. The player searches the working directory, then the project data directory under ~/.local/share, ~/Music and ~/Downloads. An explicit path wins. Audio requires ffprobe and ffplay with audio master statistics. No audio file is distributed or fetched. The silent path needs neither tool.

```sh
world-execute-me --audio "$HOME/Downloads/Mili_-_world.execute_me.mp3" --no-record
world-execute-me --mute --no-desktop-theme --reduced-motion --quality low
world-execute-me --list-scenes
world-execute-me --scene 8 --no-record
world-execute-me --seek-ms 147520 --no-record
world-execute-me --seek-ms 203000 --no-record
```

**Press q, Esc or Ctrl+C to exit.** After five seconds of OS failure and a failed reboot, the rescue prompt waits indefinitely. Press Enter to return to your shell. If a terminal is left in raw mode after forcible termination, run `world-execute-me --recover` in that terminal.

## Desktop and recording

The original terminal remains the stage. The player uses its alternate screen. On Hyprland it requests fullscreen only when it can identify the terminal in its process ancestry and read its fullscreen state. It restores that state on exit. Kitty draws the explicit background colours opaquely in typical configurations. The player leaves global opacity, bar processes and notification settings alone. Compositor rules can override fullscreen and opacity. Use `--no-desktop-theme` to skip the compositor request and desktop recording. Use `--no-popups` to hide inset windows.

**Live runs request desktop capture by default.** This may record other visible applications and system audio. Pass `--no-record` to disable it. The default destination is ~/Videos. Choose a new MP4 path with `--record-out`. Capture needs wf-recorder or grim plus FFmpeg with libopenh264. Recording is best effort. The fallback uses the local audio file and a nominal 24 fps capture rate.

## Performance in v0.22.0

The 14 scenes follow the original 102 cues. Each of the 98 nonempty lyrics has a distinct language. v0.22.0 adds edge-to-edge Hyprland takeover (hiding Noctalia, zeroing gaps/border/shadow in one batch, syncing terminal default background via OSC 11/111, and saving a recovery snapshot for `--recover`), unified whole-frame camera shake with overscan edge-clamping, sustainable game-theoretic colony evolution gated to its owned scenes, proper circle + normalized sine tangents, aspect-corrected shapes, balanced opening and 65–95% compositions, and `scripts/record-takeover.sh` to start capture before typing the command. `4K 23fps` is confined strictly to the YouTube playback overlay (`22000–28999 ms`).

Watch the amber ship shed every plank, then look for both ships during the shutdown. The clock rewinds through invention, civilization and geological time. A thread loses its parent and keeps running. See [cue coverage](docs/CUE-COVERAGE.md) for the rhythm and departure sequences.

The three most recent vocal outputs scroll together as the editor changes language. During the first chorus the cherry reverses the pursuit. At 158.790 seconds six windows begin building the count, including 네 and 六 drawn in fixed-width cells. They fold into a first EXECUTION before the whole terminal comes apart at 205.560 seconds.

Watch the gaps between windows. A small solar system loses gravity, an ant changes its own terrain, and a stray letter tries to leave the screen. Low quality limits these scenes to one secondary animation at a time.

The bottom row tracks **uninstallation** from 0% with one year remaining to 100% with zero seconds remaining. It moves through 46 removal interfaces. Debian and Ubuntu retain fictional configuration files after removing their packages and then show a separate purge. Impossible estimates, dependency errors and apparent damage belong to the simulation. The destructive text is never sent to a shell.

The opening globe carries a wave along its surface. Later, two planets approach and their fields generate opposing beams. A small colony seeded during SIMULATION continues evolving through the removals. The [spatial audit](docs/SPATIAL-AUDIT.md) records the cue review.

## Terminal density

For a denser grid, reduce the font size in your terminal before starting. The player leaves your font settings alone. Use `--quality standard`, `--quality dense` or `--quality 4k` for increasing point budgets. Auto adapts to column count. High remains an alias for dense. Low limits secondary activity. Use `--profile` to see loop timing after exit. It measures submission to the terminal, which can differ from display refresh.

## Development

```sh
cargo test --locked
cargo run --locked --release -- --smoke-frames 2124 --grid 384x108 --quality 4k --profile
cargo run --locked --release -- --replay ./frames
```

Replay creates a new directory of full ANSI snapshots. Numeric filenames are song milliseconds. Intro and boot samples have separate prefixes. It runs headless, without audio or screen capture. Turn on the optional interpreter checks with `cargo test --locked -- --include-ignored` on a suitable Linux host. See [architecture](docs/ARCHITECTURE.md), [original audit](docs/AUDIT.md) and [verification](docs/VERIFICATION.md).
