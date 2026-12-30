use crate::canvas::{Canvas, Rgb};
use crate::lyrics::{LyricCue, SceneId, BPM};
use crate::math_art::{
    draw_3d_torus, draw_algebraic_heart, draw_at_field, draw_bad_apple, draw_chladni,
    draw_danmaku, draw_fourier_circle, draw_fractal_bg, draw_hollow_purple, draw_lain_powerlines,
    draw_lorenz, draw_sine_tangent, draw_tesseract, draw_tron_grid, GameOfLife, MatrixRain,
};
use crate::physics::FluidWorld;
use crate::typography::draw_block_banner;

pub struct SceneEngine {
    pub fluid: FluidWorld,
    pub gol: GameOfLife,
    pub rain: MatrixRain,
    last_beat: i64,
    gol_acc: f32,
}

impl SceneEngine {
    pub fn new(cols: usize) -> Self {
        Self {
            fluid: FluidWorld::new(),
            gol: GameOfLife::new(),
            rain: MatrixRain::new(cols),
            last_beat: -1,
            gol_acc: 0.0,
        }
    }

    pub fn update_and_render(
        &mut self,
        canvas: &mut Canvas,
        ms: u64,
        dt: f32,
        frame: u64,
        cue: &LyricCue,
    ) {
        self.rain.resize(canvas.cols);
        let t = ms as f32 / 1000.0;
        let beat_f = t * (BPM / 60.0);
        let beat_idx = beat_f.floor() as i64;
        let beat_phase = beat_f.fract();
        let beat_pulse = (1.0 - beat_phase * 2.2).max(0.0);
        let on_beat = beat_idx != self.last_beat;
        if on_beat {
            self.last_beat = beat_idx;
        }

        // Determine dynamic multi-spectrum fluid palette & behavior per scene
        let hue_shift = (t * 0.08) % 1.0;
        let (col_a, col_b, base_bg, you_alive, attraction) = match cue.scene {
            SceneId::BootPowerOn => (
                Rgb::CYAN,
                Rgb::MATRIX_GREEN,
                Rgb::new(4, 9, 16),
                true,
                0.0,
            ),
            SceneId::WorldExecuteDrop => (
                Rgb::hsv(0.50 + hue_shift * 0.25, 0.95, 1.0),
                Rgb::CRIMSON,
                Rgb::new(5, 7, 18),
                true,
                0.4,
            ),
            SceneId::GeometryDim | SceneId::SineAndLimits => (
                Rgb::hsv(0.52 + hue_shift, 0.92, 1.0),
                Rgb::hsv(0.78 + hue_shift, 0.90, 1.0),
                Rgb::new(6, 7, 18),
                true,
                0.2,
            ),
            SceneId::PolarityTimeTravel => (
                Rgb::GOLD,
                Rgb::hsv(0.55 + hue_shift, 0.95, 1.0),
                Rgb::new(8, 7, 18),
                true,
                if ms >= 55_083 { 2.4 } else { 0.3 },
            ),
            SceneId::ChorusOne => (
                Rgb::CRIMSON,
                Rgb::hsv(0.48 + hue_shift, 0.95, 1.0),
                Rgb::new(10, 5, 18),
                true,
                0.8,
            ),
            SceneId::SoloRhythmShred => (
                Rgb::hsv(hue_shift, 0.95, 1.0),
                Rgb::hsv((hue_shift + 0.5) % 1.0, 0.95, 1.0),
                Rgb::new(6, 8, 20),
                true,
                0.5,
            ),
            SceneId::TaxonomyOntology => (
                Rgb::MATRIX_GREEN,
                Rgb::hsv(0.80 + hue_shift * 0.3, 0.90, 1.0),
                Rgb::new(6, 10, 16),
                true,
                0.3,
            ),
            SceneId::ToggleTrance => (
                Rgb::hsv((0.76 + t * 0.22) % 1.0, 0.95, 1.0),
                Rgb::hsv((0.92 + t * 0.22) % 1.0, 0.95, 1.0),
                Rgb::new(12, 5, 22),
                true,
                1.1,
            ),
            SceneId::VibrationComplete => (
                Rgb::CYAN,
                Rgb::GOLD,
                Rgb::new(5, 10, 20),
                true,
                1.4,
            ),
            SceneId::YouHaveLeft => (
                Rgb::new(85, 125, 175),
                Rgb::new(45, 50, 75),
                Rgb::new(4, 5, 10),
                false,
                -0.3,
            ),
            SceneId::ChallengeIllegal => (
                Rgb::CRIMSON,
                Rgb::GOLD,
                Rgb::new(18, 4, 10),
                false,
                0.2,
            ),
            SceneId::ExecutionCount => (
                Rgb::CRIMSON,
                Rgb::GOLD,
                if on_beat {
                    Rgb::new(42, 4, 16)
                } else {
                    Rgb::new(14, 3, 10)
                },
                false,
                1.8,
            ),
            SceneId::AlgebraicLoveEnd => (
                Rgb::CRIMSON,
                Rgb::CYAN,
                Rgb::new(8, 4, 16),
                false,
                1.6,
            ),
        };

        // Drive fluid emitters
        let orb1_x = 0.5 + (t * 1.9).cos() * 0.28;
        let orb1_y = 0.5 + (t * 2.4).sin() * 0.24;
        let orb2_x = 0.5 - (t * 1.9).cos() * 0.28;
        let orb2_y = 0.5 - (t * 2.4).sin() * 0.24;
        self.fluid.inject(
            orb1_x,
            orb1_y,
            -(t * 2.4).sin() * 1.4,
            (t * 1.9).cos() * 1.4,
            0.35 * cue.energy,
            0.0,
            2,
        );
        if you_alive {
            self.fluid.inject(
                orb2_x,
                orb2_y,
                (t * 2.4).sin() * 1.4,
                -(t * 1.9).cos() * 1.4,
                0.0,
                0.35 * cue.energy,
                2,
            );
        } else {
            self.fluid.clear_you_dye();
        }

        if on_beat && cue.energy > 0.65 {
            self.fluid.impulse_ring(
                0.5,
                0.5,
                1.6 * cue.energy,
                0.55,
                if you_alive { 0.55 } else { 0.0 },
            );
            self.fluid.drop_wave(0.5, 0.5, 1.8 * cue.energy);
        }

        self.fluid.step(dt, cue.energy, attraction, you_alive);
        self.rain.step(dt, canvas.rows);
        self.gol_acc += dt;
        if self.gol_acc > 0.12 {
            self.gol_acc = 0.0;
            self.gol.step();
        }

        // Base fluid + wave background
        let wave_tint = match cue.scene {
            SceneId::VibrationComplete | SceneId::YouHaveLeft => Some(col_a),
            _ => None,
        };
        canvas.clear(base_bg);
        self.fluid
            .render_fluid_bg(canvas, col_a, col_b, base_bg, wave_tint);

        // Scene-specific visual choreography
        let info_y = canvas.rows.saturating_sub(5) as isize;
        let mut glitch = 0.0f32;
        match cue.scene {
            SceneId::BootPowerOn => {
                // CRT BIOS POST + Lain power-lines + Tron grid awakening
                draw_tron_grid(canvas, t, Rgb::CYAN.scale(0.65));
                draw_lain_powerlines(canvas, t);
                self.fluid.render_particles(canvas, col_a, col_b, true);
                canvas.draw_text_centered(
                    info_y,
                    "PRESENT DAY, PRESENT TIME // MAGI-01: MELCHIOR · BALTHASAR · CASPER",
                    Rgb::MATRIX_GREEN,
                    Some(Rgb::new(4, 8, 14)),
                    true,
                );
                if ms < 1_740 {
                    let y = canvas.px_h as f32 * 0.5;
                    let half = (ms as f32 / 1_740.0) * (canvas.px_w as f32 * 0.5);
                    canvas.draw_line(
                        canvas.px_w as f32 * 0.5 - half,
                        y,
                        canvas.px_w as f32 * 0.5 + half,
                        y,
                        Rgb::WHITE,
                    );
                }
            }

            SceneId::WorldExecuteDrop => {
                // Matrix / GITS katakana rain + 3D shaded torus + AT-field + fluid trails
                self.rain.render(canvas, Rgb::WHITE, Rgb::MATRIX_GREEN, 2, frame);
                draw_tron_grid(canvas, t * 1.8, Rgb::CYAN.scale(0.45));
                draw_3d_torus(canvas, t, Rgb::CYAN, Rgb::CRIMSON);
                self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::CRIMSON, true);
                draw_at_field(canvas, t, beat_pulse, Rgb::GOLD.scale(0.7));
                glitch = if ms < 18_200 { 0.85 } else { beat_pulse * 0.35 };
            }

            SceneId::GeometryDim => {
                self.fluid.render_particles(canvas, col_a, col_b, true);
                if ms < 33_412 {
                    // 4D Tesseract projecting dimensions
                    let scale = (canvas.px_h as f32 * 0.32).min(canvas.px_w as f32 * 0.25);
                    draw_tesseract(canvas, t, scale, Rgb::CYAN, Rgb::VIOLET);
                    canvas.draw_text_centered(info_y, "dim(me) -> R^4  [INTERSTELLAR // FLATLAND]", Rgb::CYAN, None, false);
                } else {
                    // Fourier Epicycles + FMA hexagram ring
                    draw_fourier_circle(canvas, t, Rgb::GOLD, Rgb::CYAN);
                    canvas.draw_text_centered(info_y, "C = 2πr  [3BLUE1BROWN EPICYCLES // FMA TRANSMUTATION]", Rgb::GOLD, None, false);
                }
            }

            SceneId::SineAndLimits => {
                if ms >= 40_706 {
                    draw_fractal_bg(canvas, t - 40.7, false);
                    draw_hollow_purple(canvas, t);
                    self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::GOLD, true);
                    canvas.draw_text_centered(
                        info_y,
                        "HOLLOW PURPLE // lim_{n->∞} z_{n+1} = z_n² + c  [GOJO LIMITLESS]",
                        Rgb::GOLD,
                        Some(Rgb::new(8, 6, 16)),
                        true,
                    );
                } else {
                    self.fluid.render_particles(canvas, col_a, col_b, false);
                    draw_sine_tangent(canvas, t, Rgb::CYAN, Rgb::GOLD);
                    canvas.draw_text_centered(
                        info_y,
                        "y = sin(ωx + φ)  |  dy/dx = ω·cos(ωx + φ)  [TANGENT SLOPE]",
                        Rgb::CYAN,
                        None,
                        false,
                    );
                }
            }

            SceneId::PolarityTimeTravel => {
                self.fluid.render_particles(canvas, col_a, col_b, true);
                if ms < 47_672 {
                    // AC to DC Rectifier + Tesla / Railgun arcs
                    let ph = canvas.px_h as f32;
                    let cy = ph * 0.5;
                    let dc_blend = ((ms - 44_452) as f32 / 2500.0).clamp(0.0, 1.0);
                    for x in 0..canvas.px_w {
                        let xf = x as f32;
                        let ac = (xf * 0.08 + t * 8.0).sin() * ph * 0.25;
                        let dc = -ph * 0.18 + ((xf * 0.3 + t * 12.0).sin() * 2.0) * (1.0 - dc_blend);
                        let y = cy + ac * (1.0 - dc_blend) + dc * dc_blend;
                        canvas.plot_glow(xf, y, Rgb::GOLD);
                    }
                    canvas.draw_text_centered(info_y, "TESLA AC ~ 60Hz  ===>  RECTIFIED DC 5V  [RAILGUN ARC]", Rgb::GOLD, None, true);
                } else if ms < 51_363 {
                    // Uzumaki dizzy logarithmic spiral + Sandevistan chromatic tear
                    let cx = canvas.px_w as f32 * 0.5;
                    let cy = canvas.px_h as f32 * 0.5;
                    for arm in 0..3 {
                        for k in 0..160 {
                            let th = k as f32 * 0.12 - t * 6.0 + arm as f32 * 2.094;
                            let r = k as f32 * 0.45;
                            let x = cx + th.cos() * r;
                            let y = cy + th.sin() * r * 0.85;
                            canvas.plot_px(x.round() as i32, y.round() as i32, Rgb::CRIMSON.lerp(Rgb::CYAN, k as f32 / 160.0));
                        }
                    }
                    glitch = 0.6;
                    canvas.draw_text_centered(info_y, "SANDEVISTAN OVERCLOCK // UZUMAKI SPIRAL", Rgb::CRIMSON, None, true);
                } else if ms < 55_083 {
                    // Steins;Gate Nixie Tube Divergence Meter: AD 617 <-> BC 3691
                    let era_str = if (ms / 250) % 2 == 0 { "0617 A.D." } else { "3691 B.C." };
                    let div = if (ms / 180) % 2 == 0 { "0.571024" } else { "1.048596" };
                    draw_block_banner(canvas, (canvas.rows / 2) as isize - 4, era_str, Rgb::GOLD, Rgb::new(90, 40, 10), 1);
                    canvas.draw_text_centered(
                        (canvas.rows / 2) as isize + 2,
                        &format!("DIVERGENCE METER: [ {} ] — EL PSY KONGROO", div),
                        Rgb::GOLD,
                        Some(Rgb::new(20, 10, 5)),
                        true,
                    );
                } else {
                    // Unite so deeply -> LCL DNA double helix merger
                    let cy = canvas.px_h as f32 * 0.5;
                    for x in (0..canvas.px_w).step_by(2) {
                        let ang = x as f32 * 0.06 - t * 4.5;
                        let y1 = cy + ang.sin() * (canvas.px_h as f32 * 0.25);
                        let y2 = cy - ang.sin() * (canvas.px_h as f32 * 0.25);
                        canvas.plot_glow(x as f32, y1, Rgb::CYAN);
                        canvas.plot_glow(x as f32, y2, Rgb::CRIMSON);
                        if x % 10 == 0 {
                            canvas.draw_line(x as f32, y1, x as f32, y2, Rgb::GOLD.scale(0.6));
                        }
                    }
                    canvas.draw_text_centered(info_y, "INSTRUMENTALITY // world.unite(me, you);", Rgb::GOLD, None, true);
                }
            }

            SceneId::ChorusOne => {
                // Bad Apple!! stark contrast drop on final lines, plus Touhou Danmaku + Conway + AT-Field
                if ms >= 69_000 && ms < 73_200 {
                    draw_bad_apple(canvas, t);
                    self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::CYAN, true);
                } else {
                    self.gol.render(canvas, Rgb::MATRIX_GREEN.scale(0.65));
                    draw_danmaku(canvas, t, 14, Rgb::CRIMSON, Rgb::CYAN);
                    draw_at_field(canvas, t, beat_pulse, Rgb::GOLD);
                    self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::CRIMSON, true);
                    if ms >= 73_200 {
                        let step = (canvas.cols / 8).max(4);
                        for x in (0..canvas.cols).step_by(step) {
                            for y in 0..canvas.rows {
                                canvas.put_char(x, y, '║', Rgb::new(140, 150, 180), None, false);
                            }
                        }
                    }
                }
                glitch = beat_pulse * 0.45;
            }

            SceneId::SoloRhythmShred => {
                // 3D Lorenz Attractor + 3D Rainbow Torus + 4K Mania / osu! falling rhythm notes!
                draw_3d_torus(canvas, t * 1.3, Rgb::hsv(hue_shift, 1.0, 1.0), Rgb::CYAN);
                draw_lorenz(canvas, t, Rgb::CYAN, Rgb::GOLD);
                self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::GOLD, true);

                // 4K Rhythm Game highway on the right side of canvas!
                if canvas.cols >= 48 {
                    let lane_w = 5usize;
                    let hx = canvas.cols - lane_w * 4 - 3;
                    let judge_y = canvas.rows.saturating_sub(5);
                    for l in 0..=4 {
                        for y in 1..canvas.rows.saturating_sub(1) {
                            canvas.put_char(hx + l * lane_w, y, '│', Rgb::new(50, 65, 95), None, false);
                        }
                    }
                    // Judgment bar
                    for x in hx..hx + lane_w * 4 {
                        canvas.put_char(x, judge_y, '═', Rgb::WHITE, None, true);
                    }
                    // Falling 130 BPM notes
                    let note_cols = [Rgb::CYAN, Rgb::CRIMSON, Rgb::CRIMSON, Rgb::CYAN];
                    for n in 0..16 {
                        let lane = (n * 7 + 3) % 4;
                        let note_beat = ((t * (BPM / 60.0) * 2.0 + n as f32 * 0.5) % 8.0) / 8.0;
                        let ny = (note_beat * judge_y as f32) as usize;
                        if ny > 1 && ny < canvas.rows.saturating_sub(2) {
                            let lx = hx + lane * lane_w + 1;
                            canvas.draw_text(lx as isize, ny as isize, "████", note_cols[lane], None, true);
                        }
                    }
                    canvas.draw_text(hx as isize, info_y, "4K MANIA // 130 BPM", Rgb::GOLD, None, true);
                }
            }

            SceneId::TaxonomyOntology => {
                self.fluid.render_particles(canvas, col_a, col_b, true);
                let cy = (canvas.rows / 2) as isize - 4;
                if ms < 108_600 {
                    canvas.draw_text_centered(cy, "   _.._   [C6H6 NUTRIENT VECTOR]", Rgb::VIOLET, None, true);
                    canvas.draw_text_centered(cy + 1, " .'    '.  if (me instanceof Eggplant)", Rgb::VIOLET, None, false);
                    canvas.draw_text_centered(cy + 2, "/  .--.  \\", Rgb::VIOLET, None, false);
                    canvas.draw_text_centered(cy + 3, "|  |  |  | -> you.addAttribute(nutrients);", Rgb::MATRIX_GREEN, None, false);
                    canvas.draw_text_centered(cy + 4, " \\ '--' /", Rgb::VIOLET, None, false);
                } else if ms < 112_300 {
                    canvas.draw_text_centered(cy, "   .\\/.   [LYCOPENE C40H56]", Rgb::MATRIX_GREEN, None, true);
                    canvas.draw_text_centered(cy + 1, " .-'--'-.  if (me instanceof Tomato)", Rgb::CRIMSON, None, true);
                    canvas.draw_text_centered(cy + 2, "/        \\", Rgb::CRIMSON, None, false);
                    canvas.draw_text_centered(cy + 3, "\\        / -> ANTIOXIDANTS", Rgb::CRIMSON, None, false);
                    canvas.draw_text_centered(cy + 4, " '------'", Rgb::CRIMSON, None, false);
                } else if ms < 116_000 {
                    // Schrödinger's Tabby Cat in Quantum Box
                    let alive = (ms / 400) % 2 == 0;
                    canvas.draw_text_centered(cy - 1, "┌─── SCHRÖDINGER BOX |ψ⟩ = (|alive⟩+|dead⟩)/√2 ───┐", Rgb::CYAN, None, true);
                    canvas.draw_text_centered(cy,     "│      /\\_/\\      cat /dev/purr                  │", Rgb::GOLD, None, true);
                    canvas.draw_text_centered(cy + 1, if alive { "│     ( o.o )     STATUS: PURRING [ALIVE]        │" } else { "│     ( x.x )     STATUS: SUPERPOSITION          │" }, Rgb::GOLD, None, true);
                    canvas.draw_text_centered(cy + 2, "│      > ^ <                                     │", Rgb::GOLD, None, false);
                    canvas.draw_text_centered(cy + 3, "└────────────────────────────────────────────────┘", Rgb::CYAN, None, true);
                } else {
                    // Gödel Incompleteness & Haruhi Closed Space
                    draw_at_field(canvas, t * 0.5, beat_pulse, Rgb::CYAN);
                    canvas.draw_text_centered(cy, "∀x [ God(x) ↔ ¬Provable(¬Existence(x)) ]", Rgb::WHITE, Some(Rgb::new(10, 14, 28)), true);
                    canvas.draw_text_centered(cy + 2, "\"Execute, ergo sum.\" — Gödel / Descartes / Haruhi", Rgb::CYAN, None, false);
                }
            }

            SceneId::ToggleTrance => {
                draw_fractal_bg(canvas, t, true);
                self.fluid.render_particles(canvas, Rgb::VIOLET, Rgb::CRIMSON, true);
                let cy = (canvas.rows / 2) as isize;
                if ms < 123_700 {
                    // Dark Hour 00:00:00 + XX <-> XY
                    canvas.draw_text_centered(cy - 3, "DARK HOUR // 00:00:00 [PERSONA 3]", Rgb::MATRIX_GREEN, Some(Rgb::new(5, 12, 8)), true);
                    canvas.draw_text_centered(cy - 1, "me.toggleGender():  XX  ⇄  XY   |   AM  ⇄  PM", Rgb::CYAN, None, true);
                } else {
                    canvas.draw_text_centered(cy - 3, "VELVET ROOM // me.toggleRoleBDSM(): S ⇄ M", Rgb::VIOLET, Some(Rgb::new(15, 5, 25)), true);
                }
                glitch = beat_pulse * 0.45;
            }

            SceneId::VibrationComplete => {
                draw_chladni(canvas, t, Rgb::CYAN, Rgb::GOLD);
                self.fluid.render_particles(canvas, Rgb::WHITE, Rgb::CYAN, true);
                // Golden Ratio Fibonacci spiral
                let cx = canvas.px_w as f32 * 0.5;
                let cy = canvas.px_h as f32 * 0.5;
                let mut prev: Option<(f32, f32)> = None;
                for k in 0..180 {
                    let th = k as f32 * 0.14 - t * 2.0;
                    let r = (0.04 * k as f32).exp() * 1.4;
                    if r > canvas.px_w as f32 * 0.6 {
                        break;
                    }
                    let px = cx + th.cos() * r;
                    let py = cy + th.sin() * r * 0.85;
                    if let Some((lx, ly)) = prev {
                        canvas.draw_line(lx, ly, px, py, Rgb::GOLD);
                    }
                    prev = Some((px, py));
                }
                canvas.draw_text_centered(info_y, "CHLADNI NODAL WAVES  |  φ = 1.6180339887", Rgb::GOLD, None, true);
            }

            SceneId::YouHaveLeft => {
                // Stark lonely rain (Rain World / Ghost in the Shell) + DDLC traceback + Hollow Knight Void
                self.rain.render(canvas, Rgb::new(140, 180, 220), Rgb::new(40, 60, 90), 3, frame);
                self.fluid.render_particles(canvas, Rgb::new(100, 140, 190), Rgb::new(50, 55, 70), false);
                let cy = (canvas.rows / 2) as isize - 2;
                canvas.draw_text_centered(cy - 2, "Traceback (most recent call last):", Rgb::CRIMSON, Some(Rgb::new(12, 8, 12)), true);
                canvas.draw_text_centered(cy - 1, "  File \"GodDrinksJava.java\", line 144: world.removeThing(you);", Rgb::WHITE, Some(Rgb::new(12, 8, 12)), false);
                canvas.draw_text_centered(cy,     "NullPointerException: \"characters/you.chr\" not found [0xDEADBEEF]", Rgb::CRIMSON, Some(Rgb::new(12, 8, 12)), true);
            }

            SceneId::ChallengeIllegal => {
                self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::GOLD, true);
                if ms < 165_500 {
                    // OMORI White Space / GC Mark & Sweep
                    canvas.draw_text_centered(info_y, "JVM GC.markAndSweep() // SIGNALIS ACHTUNG", Rgb::GOLD, None, true);
                } else {
                    // KERNEL PANIC + ELDEN RING BOSS BAR + GURREN DRILL
                    glitch = 0.95;
                    let cy = (canvas.rows / 2) as isize;
                    // Warning hazard stripes top & bottom
                    for x in 0..canvas.cols {
                        let c = if ((x + (frame as usize / 2)) / 3) % 2 == 0 {
                            Rgb::CRIMSON
                        } else {
                            Rgb::GOLD
                        };
                        canvas.put_char(x, 0, '▀', c, None, true);
                        canvas.put_char(x, canvas.rows.saturating_sub(1), '▄', c, None, true);
                    }
                    canvas.draw_text_centered(cy - 3, "!! KERNEL PANIC: java.lang.IllegalArgumentException !!", Rgb::WHITE, Some(Rgb::CRIMSON), true);
                    canvas.draw_text_centered(cy - 2, ":(){ :|:& };:  [SCP-079 COGNITOHAZARD]  SIGSEGV 0x00000000", Rgb::GOLD, Some(Rgb::new(30, 0, 8)), true);
                    // Elden Ring Boss HP Bar
                    let bar_w = canvas.cols.saturating_sub(16).max(10);
                    let hp_frac = (1.0 - ((ms - 165_500) as f32 / 5000.0)).clamp(0.05, 1.0);
                    let filled = (bar_w as f32 * hp_frac) as usize;
                    let bar: String = format!(
                        "[{}{}]",
                        "█".repeat(filled),
                        "░".repeat(bar_w.saturating_sub(filled))
                    );
                    canvas.draw_text_centered(info_y - 1, "GOD — CREATOR OF SIMULATION", Rgb::GOLD, None, true);
                    canvas.draw_text_centered(info_y, &bar, Rgb::CRIMSON, None, true);
                }
            }

            SceneId::ExecutionCount => {
                // SIMULATED `rm -rf /*` LINUX SELF-DESTRUCTION + Bad Apple!! strobe + Death Note + Multilingual 1..6!
                if ms < 184_500 && ((ms / 900) % 4 == 2) {
                    draw_bad_apple(canvas, t * 2.0);
                }
                self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::GOLD, true);
                glitch = if on_beat { 1.0 } else { 0.55 };

                // Diagonal Undertale 999999 crimson execution slash
                let slash_prog = (t * 3.5) % 1.0;
                let x0 = canvas.px_w as f32 * (0.1 + 0.8 * slash_prog);
                let y0 = 0.0;
                let x1 = canvas.px_w as f32 - x0;
                let y1 = canvas.px_h as f32;
                canvas.draw_line(x0, y0, x1, y1, Rgb::WHITE);
                canvas.draw_line(x0 + 2.0, y0, x1 + 2.0, y1, Rgb::CRIMSON);

                // Simulated rm -rf /* execution log stream cascading on right side
                let rm_targets = [
                    "rm: executed '/boot/vmlinuz-linux'",
                    "rm: executed '/lib/libc.so.6'",
                    "rm: executed '/etc/passwd'",
                    "rm: executed '/usr/bin/world.execute(me)'",
                    "rm: executed '/dev/wired'",
                    "rm: executed '/proc/1/exe'",
                    "rm: executed '/sys/class/heart'",
                    "rm: executed '/usr/lib/jvm/GodDrinksJava'",
                    "[FAILED] Stopped target Simulation.",
                    "Kernel panic: Attempted to kill init!",
                ];
                let rx = (canvas.cols / 2).max(2) as isize;
                for i in 0..6 {
                    let idx = ((ms / 180) as usize + i) % rm_targets.len();
                    canvas.draw_text(
                        rx,
                        (canvas.rows / 3) as isize + i as isize,
                        rm_targets[idx],
                        if i == 5 { Rgb::GOLD } else { Rgb::CRIMSON },
                        Some(Rgb::new(14, 2, 6)),
                        true,
                    );
                }

                if ms >= 184_500 {
                    let idx = (((ms - 184_500) / 720) as usize).min(5);
                    let labels = [
                        ("1 // EIN", "GERMAN"),
                        ("2 // DOS", "SPANISH"),
                        ("3 // TROIS", "FRENCH"),
                        ("4 // NE (네)", "KOREAN"),
                        ("5 // FEM", "SWEDISH"),
                        ("6 // LIU (六)", "MANDARIN"),
                    ];
                    let (big, lang) = labels[idx];
                    draw_block_banner(canvas, (canvas.rows / 2) as isize - 4, big, Rgb::WHITE, Rgb::CRIMSON, 1);
                    canvas.draw_text_centered((canvas.rows / 2) as isize + 2, &format!("MILI MULTILINGUAL LOOP [{}] — +EXECUTION", lang), Rgb::GOLD, Some(Rgb::new(35, 0, 12)), true);
                } else {
                    canvas.draw_text_centered(info_y, "root@world:/# rm -rf --no-preserve-root /*   |   DEATH NOTE: DELETE!   |   P-RANK", Rgb::GOLD, Some(Rgb::new(30, 0, 10)), true);
                }
            }

            SceneId::AlgebraicLoveEnd => {
                if ms < 210_500 {
                    draw_algebraic_heart(canvas, t, beat_pulse, Rgb::CRIMSON, Rgb::CYAN);
                    self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::CYAN, true);
                    canvas.draw_text_centered(info_y, "(x² + y² - 1)³ - x²y³ = 0   |   e^{iπ} + 1 = 0   |   α⁻¹ ≈ 137.036", Rgb::GOLD, None, false);
                    if ms >= 206_500 {
                        // Delicate glowing code cage around the heart
                        let step = (canvas.cols / 10).max(5);
                        for x in (0..canvas.cols).step_by(step) {
                            for y in 0..canvas.rows {
                                canvas.put_char(x, y, '│', Rgb::new(80, 100, 140), None, false);
                            }
                        }
                    }
                } else {
                    // Final CRT shutdown dot + blinking `me.`
                    canvas.clear(Rgb::BLACK);
                    let cx = canvas.px_w as f32 * 0.5;
                    let cy = canvas.px_h as f32 * 0.5;
                    let r = ((213_000 - ms) as f32 / 2500.0).clamp(0.0, 1.0) * 8.0;
                    if r > 0.3 {
                        canvas.draw_circle(cx, cy, r, Rgb::WHITE);
                    }
                    let cursor = if (ms / 400) % 2 == 0 { "me._" } else { "me. " };
                    canvas.draw_text_centered((canvas.rows / 2) as isize, cursor, Rgb::CYAN, None, true);
                    canvas.draw_text_centered((canvas.rows / 2) as isize + 2, "// PROCESS TERMINATED WITH EXIT CODE 0xLOVE", Rgb::new(110, 120, 150), None, false);
                }
            }
        }

        // Explosive kinetic word-by-word banners + drifting full-phrase echo words (more words & colors!)
        let words: Vec<&str> = cue.text.split_whitespace().collect();
        if !words.is_empty() && !(cue.scene == SceneId::AlgebraicLoveEnd && ms >= 210_500) {
            let dur = cue.end_ms.saturating_sub(cue.start_ms).max(1);
            let prog = ((ms.saturating_sub(cue.start_ms)) as f32 / dur as f32).clamp(0.0, 1.0);
            let active_idx = ((words.len() as f32 * prog).floor() as usize).min(words.len() - 1);

            // Drifting colorful echoes of ALL words in the lyric line across the canvas!
            for (wi, w) in words.iter().enumerate() {
                if wi > active_idx {
                    continue;
                }
                let wx = ((wi * 19 + 7) % canvas.cols.saturating_sub(14).max(1)) as isize;
                let wy = (3 + ((wi * 5 + (ms / 900) as usize) % canvas.rows.saturating_sub(10).max(1))) as isize;
                let wcol = Rgb::hsv(((wi as f32 * 0.17) + t * 0.12) % 1.0, 0.9, 0.95);
                canvas.draw_text(wx, wy, w, wcol, Some(Rgb::new(4, 6, 14)), wi == active_idx);
            }

            // Big block banner cycles across significant words OR the cue keyword!
            let show_banner = match cue.scene {
                SceneId::PolarityTimeTravel if ms >= 51_363 && ms < 55_083 => false,
                SceneId::ExecutionCount if ms >= 184_500 => false,
                _ => true,
            };
            if show_banner {
                let banner_word = if let Some(kw) = cue.keyword {
                    let since = ms.saturating_sub(cue.start_ms);
                    if since < 1_700 {
                        kw
                    } else {
                        words[active_idx].trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != ';')
                    }
                } else {
                    words[active_idx].trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != ';')
                };
                if !banner_word.is_empty() {
                    let banner_y = (canvas.rows / 2) as isize - 3;
                    let banner_fg = Rgb::hsv((t * 0.25) % 1.0, 0.55, 1.0);
                    let shift = if beat_pulse > 0.7 { 1 } else { 0 };
                    draw_block_banner(canvas, banner_y, banner_word, banner_fg, col_a.scale(0.75), shift);
                }
            }
        }

        // Cowboy Bebop / Show finale whisper right before shutdown
        if cue.scene == SceneId::AlgebraicLoveEnd && ms >= 206_500 && ms < 210_500 {
            canvas.draw_text_centered(
                (canvas.rows / 2) as isize + 4,
                "SEE YOU SPACE COWBOY...  //  HELLO, FRIEND",
                Rgb::GOLD,
                Some(Rgb::new(4, 6, 14)),
                true,
            );
        }

        // Apply scanlines + glitch tear
        canvas.apply_post_fx(true, glitch, frame);
    }
}
