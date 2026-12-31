# Runtime and uninstallation

## Time

The live path in main.rs checks the registry, probes the supplied file, enters the alternate screen and draws the host-specific prologue. Playback begins after the prologue. audio.rs reads time reports from the local ffplay audio master on a worker thread. The renderer uses the latest report with up to 55 ms of interpolation and prevents backward jumps. A clock timeout or early player exit returns an error through the terminal guard. Silent runs use Instant. A loop creates a fresh player and scene state.

lyrics.rs is authoritative for every line and word start. Its last empty cue extends to 212,304 ms to match the measured local file. The visual finale starts at 205,560 ms, compression at 206,850 ms, and failure at 208,100 ms. After audio completion and 213,100 ms the failed reboot runs for 4,400 ms. The rescue prompt waits for Enter or an emergency exit. The settled screen only repaints after a resize. The original installation-time shell hook still passes the chosen subject into the rescue prompt.

## One world

stage::Show owns one SceneEngine, in-memory machine, reusable inset surface and finale for a run. Scene changes retain the fluid grid, particles, cellular automaton, matrix rain, point set and seven-body simulation. Projection uses square Braille dots, then maps to terminal cells. The shipyard caches 13 serial groups of quad faces. Each group follows a staggered trajectory between the original and reconstructed hulls, with replacement material arriving at the old station. Quaternion rotation, perspective and a per-cell depth buffer resolve their surfaces. The lens uses a signed-distance field. The Fourier renderer computes complex coefficients from sampled paths and sorts them by energy before reconstructing the curve.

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

The three-line history is a view of the last three nonempty cue indices. Equal lyrics have distinct identities. Non-vocal programs go to the status strip. Wrapped output takes space from the source viewport, with a separate diagnostic row above it. A 190 ms colour and gutter animation accompanies a one-cell lift. Seeking only needs the cue index and the song clock.

The pursuit uses one approach curve for the runner and both cars. The fruit enters at 60,460 ms. At 61,400 ms both cars reverse at their current coordinates, then the runner turns 105 ms later. The inset shrinks to reserve their lane. The count uses word timestamps from 158,790 to 161,510 ms. Its two native stencils use terminal block halves, keeping wide characters out of the cell cache. The source transcript stays unchanged. At cue 82 the compositor samples the six panels into a separate, short-lived EXECUTION banner below the editor.

## Margins and motion

micro.rs schedules 22 kinds of small actors. Their clocks derive from song time. A reusable tile holds each local drawing. The placer scores eight candidate rectangles and favours the previous position until the region becomes crowded. It rejects overlaps between actors and skips occupied cells including opaque spaces. It leaves the last three rows alone. Reduced motion quantizes local time and low quality limits concurrency.

The ant and Rule 110 run on periodic boundaries. A pendulum fan integrates five independent trajectories. The virtual deletion cursor accelerates falling blocks, and removing gravity at 169,610 ms sends orbiters along their tangents. The escape animation remains active at 205,559 ms so the finale captures its letters with the other cells. The larger Rössler trace in math_art.rs uses a cached fourth-order Runge–Kutta trajectory with a discarded transient and moving observation interval.

## Host boundary

The existing terminal enters an alternate screen. The player can launch local playback and capture helpers. desktop.rs consults [Hyprland fullscreen dispatchers](https://wiki.hypr.land/0.54.0/configuring/dispatchers/) and the active window PID. If the terminal can be identified and both modes read, the guard saves the address, PID, internal and client modes. It rechecks identity before restoration. A closed compositor or forced kill can prevent cleanup. Explicit non-default background colours exploit [Kitty background opacity behaviour](https://sw.kovidgoyal.net/kitty/conf) without writing to a config file. It never uses popup PID files. The terminal guard handles raw mode, wrapping, cursor, alternate screen and synchronized output. Catchable termination signals set an atomic flag for normal unwinding. The recovery command resets terminal defaults. No persistent compositor or shell configuration is written during playback.


## Density and performance

The ANSI encoder compares resolved cells after background quantization and reuses decimal colour strings. Terminal pixel dimensions, when reported, give a correction factor for the eye and circular geometry. Most legacy art assumes a 1:2 cell. The normal path uses truecolour, with an indexed fallback for 256-colour terminals lacking a truecolour declaration. Sparse layers skip empty cells and adapt contrast against the underlying scene. Editor and deliberate window surfaces remain framed.

The live adaptive controller drops point density and simultaneous peripheral actors when frame cost repeatedly exceeds budget. The last frame of a scene can be missed on a slow terminal. Audio time remains authoritative. The finale samples bounded fragments from earlier visits, so a direct seek includes fewer memories than a complete run.

The chronological ribbon uses selected historical anchors. Background reading includes the [Computer History Museum transistor timeline](https://www.computerhistory.org/siliconengine/invention-of-the-point-contact-transistor/), [USGS geologic time chart](https://pubs.usgs.gov/bul/1701b/report.pdf#page=22) and [NASA Golden Record history](https://science.nasa.gov/mission/voyager/making-of-the-golden-record/).
