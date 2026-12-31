# world.execute(me);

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

**Press q, Esc or Ctrl+C to exit.** Enter also dismisses the rescue screen. It closes automatically after eight seconds. If a terminal is left in raw mode after forcible termination, run `world-execute-me --recover` in that terminal.

## Desktop and recording

On a responsive Hyprland session the launcher requests one opaque, fullscreen Kitty client. The performance renders its own notification panels and virtual windows. No wallpaper changes, compositor reloads, notification clearing or changes to system packages are involved. Use `--no-desktop-theme` to stay in your terminal and skip desktop recording. Use `--no-popups` to hide secondary inset windows.

**Live runs request desktop capture by default.** This may record other visible applications and system audio. Pass `--no-record` to disable it. The default destination is ~/Videos. Choose a new MP4 path with `--record-out`. Capture needs wf-recorder or grim plus FFmpeg with libopenh264. Recording is best effort. The fallback uses the local audio file and a nominal 12 fps capture rate.

## Performance in v0.19.0

The 14 scenes follow the original 102 cues. Each of the 98 nonempty lyrics has a distinct language. The editor shows simulated execution and preserves the supplied output. The four other slots carry visual or system events. The stage combines the existing fluid, rhythm, eye and title animation with a depth-buffered mesh, Fourier paths, an electrical bridge, spring-linked bodies and a character collapse.

The three most recent vocal outputs scroll together as the editor changes language. During the first chorus the cherry reverses the pursuit. At 158.790 seconds six windows begin building the count, including 네 and 六 drawn in fixed-width cells. They fold into a first EXECUTION before the whole terminal comes apart at 205.560 seconds.

Watch the gaps between windows. A small solar system loses gravity, an ant changes its own terrain, and a stray letter tries to leave the screen. Low quality limits these scenes to one secondary animation at a time.

The bottom row tracks **uninstallation** from 0% with one year remaining to 100% with zero seconds remaining. It moves through 33 removal interfaces. Debian and Ubuntu retain fictional configuration files after removing their packages and then show a separate purge. Impossible estimates, dependency errors and apparent damage belong to the simulation. The destructive text is never sent to a shell.

## Development

```sh
cargo test --locked
cargo run --locked --release -- --smoke-frames 240
cargo run --locked --release -- --replay ./frames
```

Replay creates a new directory of full ANSI snapshots. Filenames are song milliseconds. It runs headless, without audio or screen capture. Turn on the optional interpreter checks with `cargo test --locked -- --include-ignored` on a suitable Linux host. See [architecture](docs/ARCHITECTURE.md), [original audit](docs/AUDIT.md) and [verification](docs/VERIFICATION.md).
