# Verification and review · 0.20.0

The original and revised performances were compared at 124 × 36 using ANSI frames. The [original audit](AUDIT.md) records earlier design decisions. This release builds on 3fbf045.

## Automated checks

```sh
cargo test --locked --offline --release -- --include-ignored
cargo build --locked --offline --release
/usr/bin/time -v target/release/world-execute-me --replay /tmp/world-review
```

The suite covers contiguous lyric intervals, word bounds, unique programming identities, distinct execution labels, reference IDs, uninstallation continuity, residual configuration, purge, replay and resize, cell differencing, the title, final mask and blackout. Numerical checks cover projection, rotation, extrusion, mesh subdivision, Fourier reconstruction, signed distance, diode conduction, spring collisions, fixed-step replay and bounded fluid particles.

Four Linux pseudoterminal tests cover resize, q, SIGTERM, a nine-second rescue hold followed by Enter and rescue interruption. They require setsid. The opt-in source test uses Bubblewrap with a read-only /usr, a private PID namespace and a disposable /tmp. It requires an environment where user namespaces are available. It compiles or runs the following rows and compares exact output bytes.

| Checked | Method |
|---|---|
| Python, JavaScript, Bash, Perl, Tcl, AWK | Local interpreter |
| C | GCC and ld.bfd with a stdio wrapper |
| SQL | SQLite in memory through Python |
| PostScript, dc, bc | Ghostscript, dc and bc |

All other rows in src/languages.txt have transformation and identity checks only. They are display fragments, often with assumed context. The registry check alone cannot establish that a particular compiler version accepts them. The extended test is independent of the live player.

## Playback and visual review

37 release tests and four PTY tests passed, including the optional source check. The installed binary passed a 240-frame sweep. The final replay rendered 2,124 frames. Sampled comparisons covered the 14 scenes, the prologue and reboot. Review led to changes in the hat brim, sphere sampling, rhythm layout and letter contrast. A separate count surface now preserves the fire between letters during convergence. A regression test and the 161900 and 162000 ms frames check this transition. See [cue coverage](CUE-COVERAGE.md).

The existing Zsh hook launched `world.execute(me) --no-record --profile` with the release candidate first on PATH. The supplied 212.304 s MP3 played through an SDL dummy sink. The terminal resized from 124 × 36 to 80 × 24 and back. The complete run emitted 12,605 synchronized writes in 230.70 s including initialization, reboot and ten seconds at rescue. The trace included both purge phases, 100% uninstalled, OS not found, the rescue prompt and restoration of cursor, wrapping and alternate screen. Final visual fixes were checked separately by replay and tests. A second PTY run started at 147520 ms with 384 × 108 cells, simulated 3840 × 2160 pixel metadata and 4k quality. It also returned to the shell after Enter.

## Measurements

Active loop statistics measure submission to a drained pseudoterminal. Minimum is the slowest 24-frame window. Execution covers 147520–176960 ms. Neither test measures physical display refresh or speaker drift.

| PTY | Mean FPS | Median | Minimum | p95 ms | p99 ms | Execution FPS | Bytes/s |
|---|---:|---:|---:|---:|---:|---:|---:|
| Full with resize | 59.72 | 59.77 | 55.43 | 16.754 | 16.998 | 59.75 | 1,032,628 |
| Dense ending | 59.30 | 59.78 | 27.31 | 16.738 | 16.768 | 59.78 | 2,057,131 |

Unpaced release runs with `--smoke-frames 2124 --profile --grid COLSxROWS` include simulation, drawing and differential encoding. GNU time reported 99% CPU for each. Each used about one core at maximum throughput.

| Grid | Seconds | User CPU s | Peak KiB | Draw s | Encode s | p95 ms | p99 ms | Encoded bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 124 × 36 | 3.165 | 3.13 | 5000 | 2.937 | 0.228 | 1.855 | 2.476 | 50,452,065 |
| 200 × 56 | 4.138 | 4.11 | 5768 | 3.611 | 0.526 | 2.685 | 2.997 | 90,385,929 |
| 384 × 108 | 7.520 | 7.47 | 8668 | 6.133 | 1.387 | 5.972 | 7.144 | 194,827,620 |

The v0.19.0 baseline took 3.409 s at 124 × 36 and encoded 65,555,270 bytes. Output fell about 23%. Single-run timings cannot establish a sustained speedup. Drawing dominated headless costs. The capture fallback had a separate 12 FPS limit, now set to 24. The original desktop bottleneck and the 23 FPS target remain open for hardware measurement.

## Limits

* Live Hyprland and PulseAudio sockets were unavailable in the verification environment. Actual sound-device latency, audible drift, fullscreen bar behavior, desktop recording and restoration under a real compositor remain unverified.
* The existing window uses best-effort fullscreen with explicit cell backgrounds. Compositor rules may override opacity or leave a panel visible. Other desktop settings are deliberately left alone.
* The seven-body model and timeline have deterministic seek behavior. Older fluid, fire and rain layers depend on frame history. Quality control primarily varies point counts.
* Character cell widths and unsupported script glyphs can vary between fonts. The test grid checks geometry and editor output. It does not prove visual quality for every terminal or every frame.
* Not every suggested physical system, cultural reference or failure mode is represented. The uninstaller interfaces are original interpretations. The remaining 91 registry entries have no independent runtime validation in this environment.
