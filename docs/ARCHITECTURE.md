# Runtime and uninstallation

## Time

The live path in main.rs checks the registry, probes the supplied file, enters the alternate screen and draws the host-specific prologue. Playback begins after the prologue. audio.rs reads time reports from the local ffplay audio master on a worker thread. The renderer uses the latest report with up to 55 ms of interpolation and prevents backward jumps. A clock timeout or early player exit returns an error through the terminal guard. Silent runs use Instant. A loop creates a fresh player and scene state.

lyrics.rs is authoritative for every line and word start. Its last empty cue extends to 212,304 ms to match the measured local file. The visual finale starts at 205,560 ms, compression at 206,850 ms, and failure at 208,100 ms. Rescue begins after both audio completion and 213,100 ms. It lasts eight seconds at most. The original installation-time shell hook still passes the chosen subject into the rescue prompt.

## One world

stage::Show owns one SceneEngine, in-memory machine, reusable inset surface and finale for a run. Scene changes retain the fluid grid, particles, cellular automaton, matrix rain, point set and seven-body simulation. Projection uses square Braille dots, then maps to terminal cells. The cube is split into quads with selected faces extruded, transformed with a quaternion, triangulated and depth-tested. The face patches converge on glyph cells. The lens uses a signed-distance field. The Fourier renderer computes complex coefficients from sampled paths and sorts them by energy before reconstructing the curve.

The seven bodies use a 120 Hz step, softened attraction, neighbor springs and normal impulses. They can replay from the beginning on seek. The older fluid solver uses bounded substeps and retains frame history. Seeking reconstructs the timed layers immediately. It cannot reproduce the exact path of every older fluid particle without replaying previous frames.

The bridge has two AC terminals, two DC rails and four directed diodes. Positive input selects left → positive and negative → right. Negative input selects right → positive and negative → left. The waveform display uses an idealized peak follower with exponential decay. It is a visualization, not an electrical design.

## Removal state

timeline.rs separates the work curve, presentation style, package sequence and intensity. Work uses piecewise smoothstep segments including deliberate holds. Each style owns one contiguous time range. Footer errors only change presentation. The execution burst takes work from 61% at 147,520 ms to 88% at 158,790 ms.

The machine in shell_fs.rs records live packages, residual configurations, simulated process counters and an ordered path list. A deletion cursor defines the removed prefix. Rewinding rebuilds the virtual state. The first two execution deletions are the French locale and its language package. The next dependency is left-pad. Rendering loses the spectrum, stars, gravity, timed notifications and secondary windows in stages. At 205,560 ms the cursor reaches the end. The compositor samples the pre-collapse cells, including the final source window, and attracts them to a shaded EXECUTION mask. The completed footer stays visible until CRT shutdown.

| Interface | Package removal | Configuration purge | End |
|---|---:|---:|---:|
| Debian dpkg | 36,770 | 40,360 | 44,040 |
| Ubuntu apt | 73,530 | 80,930 | 88,340 |

Times are milliseconds. The package is absent during the purge while its configuration remains until the end of that phase. The distinction follows the [Debian dpkg manual](https://manpages.debian.org/bookworm/dpkg/dpkg.1.en.html) and [Ubuntu apt manual](https://manpages.ubuntu.com/manpages/jammy/en/man8/apt.8.html). The Arch sequence draws on [pacman removal operations](https://man.archlinux.org/man/pacman.8). The other designs are artistic interpretations.

## Editor and composition

languages.txt stores the identity, filename, tool and source template per cue in blueprint order. The Rust registry checks the row count and identity uniqueness, substitutes payloads and verifies their transformations. Some fragments assume imports, an interpreter prompt or an enclosing function. Compiler messages, typing errors and repairs are simulated overlays. The player never runs the snippets.

The editor, inset and footer have separate bounds. The six counting windows take word starts directly from cues 79 through 81. Complex banners use a secondary canvas so script silhouettes stay within the stage. Nested processes share a parent rectangle. Source glyphs are preserved separately from background glitches. Canvas stores prior resolved cells and writes changed runs inside synchronized terminal updates. A resize invalidates that cache.

## Host boundary

The application can launch its own fullscreen Kitty client, local playback and capture helpers. It never uses popup PID files. The terminal guard handles raw mode, wrapping, cursor, alternate screen and synchronized output. Catchable termination signals set an atomic flag for normal unwinding. The recovery command resets terminal defaults. No persistent compositor or shell configuration is written during playback.
