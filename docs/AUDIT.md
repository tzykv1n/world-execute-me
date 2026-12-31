# Pre-change audit · 4073cd55aa5bf39039979e95ff06db91566fffa0

Fedora 45. The existing ZLE accept-line hook in ~/.zshrc expands world.execute(me) into the shell function world.execute, which passes --subject to ~/.local/bin/world-execute-me. Cargo.toml maps that executable to src/main.rs. Leave the hook alone. The repository also ships an installer, Arch package and GitHub release workflow.

The authoritative blueprint is src/lyrics.rs (CUES, WordSlot, scene_start_ms). Its 102 intervals at 130 BPM include four empty cues and 98 lines. cue_at holds the newest start across gaps. The supplied Downloads/Mili_-_world.execute_me.mp3 has ffprobe duration 212.304 s against 212.000 s in source. Preserve all starts, extend the tail. External ffmpeg/pw-play uses elapsed time minus 120 ms, rodio seeks before append, loop resets only synthetic clocks. Recording begins before initialization even when muxing from song zero.

## Reproduction

Extract git archive 4073cd5 into a scratch directory. Append docs/baseline.rs from this revision to that copy's src/main.rs, create a frames directory and run cargo test --release --offline --no-default-features audit_replay -- --nocapture. 2,124 frames sampled every 100 ms with 50 ms integration at 124×36, every fifth frame saved as ANSI. First run 1.859 s including writes, 110,364,497 encoded bytes. This measures headless throughput only. All five original tests passed without default features (progress, references and timing, scene smoke, title, synth). Dependencies clap, crossterm and optional rodio. ALSA crate absent offline. Hyprland and Pulse sockets inaccessible here.

## Frame review and decisions

| Start ms | Scene and baseline observation | Decision |
|---:|---|---|
|0|Power, shield, chess, small class dialog and wire globe. Fedora tip precedes audio.|Keep tip and grid, add mesh construction and stellar ignition.|
|14780|EXECUTE, WORLD, EXECUTE(ME), RUNNING pulse between block and half-block atop rain, torus and HAL iris.|Keep typography, glitch and signature. Add chemical treatment.|
|29280|Point cloud, dimension box and unrolling circle have separate origins.|Bind transformations to a common rotating set.|
|36770|Phasor and tangent read well. Infinity cuts in.|Preserve projection and join with a continuous trace.|
|44040|Scope changes waveform with no bridge. Blinded eye, spiral, Nixie time and union follow.|Show conduction, keep eye and time layers.|
|58650|Neural gauge, inverse silhouette, bars.|Keep contrast and negative space.|
|73530|Fruit and tabby read clearly against dye.|Preserve silhouettes and proof.|
|88340|Numbered targets and piano tiles interrupted by thin solar arc.|Add harmonic orbit in place of the rejected popup and remove sprite, notification and registry entry.|
|103030|Chladni plate and completion arcs.|Keep, pulse composite.|
|110400|Second dye drains and void emerges.|Keep negative space.|
|117950|Overlapping dialogs hide the first exception.|Separate diagnostics.|
|133900|Pendulum and strange attractors against saturated fractal.|Retain, reduce background competition.|
|147520|Fire, fixed-period banners, deletion script and count grid. Words collide and nominal 923 ms period misses cue boundaries.|Use real word starts, virtual files and measured cells.|
|176960|Heart, split, ECG and system teardown lead to static word, CRT, held BIOS.|Keep heart, transform composed cells and time rescue.|

Canvas layers RGB cells, 2×4 Braille masks and text, then rewrites every cell. Physics advances per frame. Pages of short print fragments often disagree with the source lyric. The moss-style footer uses smoothstep knots but disappears before completion. ShellSandbox touches temp files. ThemeDirector reloads Hyprland, clears notifications and assumes bar and nightlight states. Popups use filesystem PIDs for kill. Prefer terminal-local composition and scoped changes. Recording needs overwrite protection.
