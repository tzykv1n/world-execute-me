# Verification and review · 0.19.0

The original and revised performances were compared at 124 × 36 using ANSI frames. The [audit](AUDIT.md) records the baseline command, revision and decisions.

## Automated checks

```sh
cargo test --locked --offline --release -- --include-ignored
cargo build --locked --offline --release
/usr/bin/time -v target/release/world-execute-me --replay /tmp/world-review
```

The suite covers contiguous lyric intervals, word bounds, unique programming identities, distinct execution labels, reference IDs, uninstallation continuity, residual configuration, purge, replay and resize, cell differencing, the title, final mask and blackout. Numerical checks cover projection, rotation, extrusion, mesh subdivision, Fourier reconstruction, signed distance, diode conduction, spring collisions, fixed-step replay and bounded fluid particles.

Two Linux pseudoterminal tests compare terminal flags and output sequences after resize followed by q or SIGTERM. They require setsid. The opt-in source test uses Bubblewrap with a read-only /usr, a private PID namespace and a disposable /tmp. It requires an environment where user namespaces are available. It compiles or runs the following rows and compares exact output bytes.

| Checked | Method |
|---|---|
| Python, JavaScript, Bash, Perl, Tcl, AWK | Local interpreter |
| C | GCC and ld.bfd with a stdio wrapper |
| SQL | SQLite in memory through Python |
| PostScript, dc, bc | Ghostscript, dc and bc |

All other rows in src/languages.txt have transformation and identity checks only. They are display fragments, often with assumed context. The registry check alone cannot establish that a particular compiler version accepts them. The extended test is independent of the live player.

## Playback and visual review

The baseline was the release executable from fc3e878. I compared sampled ANSI frames across the show at 124 × 36. I checked the pursuit before contact, at contact and during retreat, the six count entries and their convergence, the transition from the last small actor to the final word, and the CRT contraction. Replay now saves 100 ms samples during the chase and count alongside the existing title and finale samples.

The first comparison exposed fire showing through the count convergence. The revised banner dims its backing band. At 140 seconds the old Rössler inset was almost empty. The new integration shows a folded spiral in the same space. The 66-column layout also needs a seven-column stencil to avoid a partial native glyph.

The existing Zsh hook launched `world.execute(me) --no-record` in a PTY with the candidate first on PATH. The supplied MP3 played through the SDL dummy device. The terminal resized from 124 × 36 to 80 × 24 and back. The run emitted 12,350 synchronized terminal updates over 222.52 seconds including initialization and rescue. The trace included both purge phases, 100% uninstalled, OS not found, the rescue prompt and restoration of cursor, wrapping and alternate screen. These counts measure terminal writes. The compact stencil fix, brighter fifth count and Rössler adjustment were verified by tests and replay after the full run started. A second run from 204,000 ms used the installed executable and completed terminal restoration in 21.05 seconds.

## Measurements

All 28 release unit and replay tests passed with the optional source check enabled. Both PTY tests passed. The installed executable passed a 240-frame smoke sweep. Additional tests cover cherry contact, cue-index history, native stencils, actor placement over occupied cells, Rule 110, loss of gravity, the Rössler fold and the surviving letter in the final particle set.

Three alternating runs per executable with `--smoke-frames 2124` gave median times of 3.405 s for fc3e878 and 3.397 s for v0.19.0. Individual times ranged from 3.313 to 3.515 s. The difference between medians is smaller than the variation between runs. The encoded differences grew from 65,150,803 to 65,555,270 bytes. These measurements include simulation, composition and encoding without terminal presentation.

A separate 2,124-frame release replay at 124 × 36 saved 602 snapshots in 3.508 s. Peak frame cost was 3.871 ms at 6,200 ms. The 147,520–176,960 ms section peaked at 1.733 ms at 166,500 ms. GNU time reported 3.46 user CPU seconds, 0.02 system seconds and 4,820 KiB peak resident memory. Snapshot export invalidates the diff cache, so the paired comparison above uses the smoke path.

## Limits

* Live Hyprland and PulseAudio sockets were unavailable in the verification environment. Actual sound-device latency, audible drift, fullscreen bar behavior, desktop recording and restoration under a real compositor remain unverified.
* The launcher requests a disposable fullscreen window. Compositor rules may override opacity or leave a panel visible. Other desktop settings are deliberately left alone.
* The seven-body model and timeline have deterministic seek behavior. Older fluid, fire and rain layers depend on frame history. Quality control primarily varies point counts.
* Character cell widths and unsupported script glyphs can vary between fonts. The test grid checks geometry and editor output. It does not prove visual quality for every terminal or every frame.
* Not every suggested physical system, cultural reference or failure mode is represented. The uninstaller interfaces are original interpretations. The remaining 91 registry entries have no independent runtime validation in this environment.
