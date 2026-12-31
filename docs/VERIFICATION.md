# Verification and review · 0.18.0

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

## Playback

The existing Zsh accept-line hook launched `world.execute(me) --no-record` with the candidate release first on PATH. The local MP3 was decoded with SDL's dummy audio driver. A 124 × 36 PTY resized to 80 × 24 and back. The complete run emitted 12,340 terminal updates in 222.47 seconds including the opening and timed rescue. The trace contained both purge messages, the final 100% status, OS failure, the rescue prompt, cursor restoration and alternate-screen exit. These are terminal writes, not a measurement of display refresh or audible latency.

The first capture harness used a two-second inactivity timeout and stopped during the static failure screen. Extending the harness timeout allowed the complete run to finish. A separate run through the installed executable started at 202,000 ms and completed the rescue and terminal restoration.

Further review moved the language banners into a bounded surface, lifted counting panels clear of the file log, moved the rhythm targets clear of the editor, and constrained the moving title. The later edits were checked with headless replay and targeted playback. The full real-time run preceded these last adjustments.

## Measurements

The release build passed 21 unit and replay tests, including the optional interpreter check, and two PTY integration tests. The installed executable passed a 240-frame smoke sweep.

A 124 × 36 release replay sampled 2,124 frames at 100 ms intervals and saved 538 full ANSI snapshots. It took 3.613 seconds including writes. The maximum measured frame cost was 3.706 ms at 10,200 ms. The 147,520–176,960 ms section peaked at 3.115 ms at 158,700 ms. Frame costs include simulation, composition and diff encoding and exclude snapshot writes. GNU time reported 3.56 user CPU seconds, 0.02 system seconds and 4,784 KiB peak resident memory. Encoded differences totaled 68,378,253 bytes. Snapshot export invalidates the diff cache, so this number overstates continuous replay traffic. This is a headless sample on one host, not a guarantee for a particular terminal.

## Limits

* Live Hyprland and PulseAudio sockets were unavailable in the verification environment. Actual sound-device latency, audible drift, fullscreen bar behavior, desktop recording and restoration under a real compositor remain unverified.
* The launcher requests a disposable fullscreen window. Compositor rules may override opacity or leave a panel visible. Other desktop settings are deliberately left alone.
* The seven-body model and timeline have deterministic seek behavior. Older fluid, fire and rain layers depend on frame history. Quality control primarily varies point counts.
* Character cell widths and unsupported script glyphs can vary between fonts. The test grid checks geometry and editor output. It does not prove visual quality for every terminal or every frame.
* Not every suggested physical system, cultural reference or failure mode is represented. The uninstaller interfaces are original interpretations. The remaining 91 registry entries have no independent runtime validation in this environment.
