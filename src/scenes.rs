use crate::canvas::{Canvas, Rgb};
use crate::lyrics::{active_word_at, LyricCue, SceneId, BPM};
use crate::math_art::{
    draw_3d_torus, draw_algebraic_heart, draw_at_field, draw_bloch_sphere, draw_chladni,
    draw_danmaku, draw_double_pendulum, draw_fourier_butterfly, draw_fourier_circle,
    draw_fractal_bg, draw_hollow_purple, draw_lain_powerlines, draw_lorenz, draw_osu_gameplay,
    draw_plasma_metaballs, draw_sine_tangent, draw_tesseract, draw_tron_grid, GameOfLife,
    MatrixRain,
};
use crate::physics::FluidWorld;
use crate::sprites::{
    draw_bad_apple_apple, draw_floating_window, draw_hornet_mask, draw_rick_astley,
};
use crate::typography::{draw_exec_multilang_art, draw_styled_banner, BannerStyle};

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

        let hue_shift = (t * 0.09) % 1.0;
        let (col_a, col_b, base_bg, you_alive, attraction) = match cue.scene {
            SceneId::BootPowerOn => (Rgb::CYAN, Rgb::MATRIX_GREEN, Rgb::new(4, 9, 16), true, 0.0),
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
                if ms >= 55_080 { 2.4 } else { 0.3 },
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
            SceneId::VibrationComplete => (Rgb::CYAN, Rgb::GOLD, Rgb::new(5, 10, 20), true, 1.4),
            SceneId::YouHaveLeft => (
                Rgb::new(85, 125, 175),
                Rgb::new(45, 50, 75),
                Rgb::new(4, 5, 10),
                false,
                -0.3,
            ),
            SceneId::ChallengeIllegal => (Rgb::CRIMSON, Rgb::GOLD, Rgb::new(18, 4, 10), false, 0.3),
            SceneId::ExecutionCount => (
                Rgb::CRIMSON,
                Rgb::GOLD,
                if on_beat { Rgb::new(44, 4, 16) } else { Rgb::new(14, 3, 10) },
                false,
                2.0,
            ),
            SceneId::AlgebraicLoveEnd => (Rgb::CRIMSON, Rgb::CYAN, Rgb::new(8, 4, 16), false, 1.6),
        };

        let orb1_x = 0.5 + (t * 1.9).cos() * 0.28;
        let orb1_y = 0.5 + (t * 2.4).sin() * 0.24;
        let orb2_x = 0.5 - (t * 1.9).cos() * 0.28;
        let orb2_y = 0.5 - (t * 2.4).sin() * 0.24;
        self.fluid.inject(
            orb1_x,
            orb1_y,
            -(t * 2.4).sin() * 1.4,
            (t * 1.9).cos() * 1.4,
            0.38 * cue.energy,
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
                0.38 * cue.energy,
                2,
            );
        } else {
            self.fluid.clear_you_dye();
        }

        if on_beat && cue.energy > 0.60 {
            self.fluid.impulse_ring(
                0.5,
                0.5,
                1.7 * cue.energy,
                0.58,
                if you_alive { 0.58 } else { 0.0 },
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

        let wave_tint = match cue.scene {
            SceneId::VibrationComplete | SceneId::YouHaveLeft => Some(col_a),
            _ => None,
        };
        canvas.clear(base_bg);
        self.fluid.render_fluid_bg(canvas, col_a, col_b, base_bg, wave_tint);

        let info_y = canvas.rows.saturating_sub(3) as isize;
        let mut glitch = 0.0f32;

        match cue.scene {
            SceneId::BootPowerOn => {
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
                draw_plasma_metaballs(canvas, t);
                self.rain.render(canvas, Rgb::WHITE, Rgb::MATRIX_GREEN, 2, frame);
                draw_tron_grid(canvas, t * 1.8, Rgb::CYAN.scale(0.45));
                draw_3d_torus(canvas, t, Rgb::CYAN, Rgb::CRIMSON);
                self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::CRIMSON, true);
                draw_at_field(canvas, t, beat_pulse, Rgb::GOLD.scale(0.7));
                if ms >= 19_000 && canvas.cols >= 50 {
                    draw_floating_window(
                        canvas,
                        (canvas.cols as isize - 40).max(2),
                        2,
                        37,
                        "HAL 9000 // DISCOVERY ONE",
                        &[
                            "I'm sorry, Dave.",
                            "I'm afraid I can't do that.",
                            "PID: 1998 | fsociety00.dat",
                        ],
                        Rgb::CRIMSON,
                        Rgb::new(16, 4, 8),
                        Rgb::WHITE,
                    );
                }
                glitch = if ms < 16_500 { 0.85 } else { beat_pulse * 0.35 };
            }

            SceneId::GeometryDim => {
                self.fluid.render_particles(canvas, col_a, col_b, true);
                if ms < 33_010 {
                    let scale = (canvas.px_h as f32 * 0.32).min(canvas.px_w as f32 * 0.25);
                    draw_tesseract(canvas, t, scale, Rgb::CYAN, Rgb::VIOLET);
                    canvas.draw_text_centered(
                        info_y,
                        "dim(me) -> R^4  |  F(ω) = ∫ f(t)e^{-iωt} dt  [TESSERACT // FOURIER]",
                        Rgb::CYAN,
                        None,
                        false,
                    );
                } else {
                    if ms < 34_800 {
                        draw_fourier_circle(canvas, t, Rgb::GOLD, Rgb::CYAN);
                    } else {
                        draw_fourier_butterfly(canvas, t);
                    }
                    canvas.draw_text_centered(
                        info_y,
                        "C = 2πr = Σ c_n e^{inωt}  [FOURIER EPICYCLES // FMA TRANSMUTATION]",
                        Rgb::GOLD,
                        None,
                        false,
                    );
                }
            }

            SceneId::SineAndLimits => {
                if ms >= 40_360 {
                    draw_fractal_bg(canvas, t - 40.36, false);
                    draw_hollow_purple(canvas, t);
                    self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::GOLD, true);
                    canvas.draw_text_centered(
                        info_y,
                        "HOLLOW PURPLE // lim_{n->∞} z_{n+1} = z_n² + c  |  ζ(s) = Σ n^{-s}",
                        Rgb::GOLD,
                        Some(Rgb::new(8, 6, 16)),
                        true,
                    );
                } else {
                    self.fluid.render_particles(canvas, col_a, col_b, false);
                    draw_sine_tangent(canvas, t, Rgb::CYAN, Rgb::GOLD);
                    canvas.draw_text_centered(
                        info_y,
                        "y = sin(ωx + φ)  |  dy/dx = ω·cos(ωx + φ)  |  ∇×B = μ₀J + μ₀ε₀ ∂E/∂t",
                        Rgb::CYAN,
                        None,
                        false,
                    );
                }
            }

            SceneId::PolarityTimeTravel => {
                self.fluid.render_particles(canvas, col_a, col_b, true);
                if ms < 47_270 {
                    let ph = canvas.px_h as f32;
                    let cy = ph * 0.5;
                    let dc_blend = ((ms - 44_040) as f32 / 2500.0).clamp(0.0, 1.0);
                    for x in 0..canvas.px_w {
                        let xf = x as f32;
                        let ac = (xf * 0.08 + t * 8.0).sin() * ph * 0.25;
                        let dc = -ph * 0.18 + ((xf * 0.3 + t * 12.0).sin() * 2.0) * (1.0 - dc_blend);
                        let y = cy + ac * (1.0 - dc_blend) + dc * dc_blend;
                        canvas.plot_glow(xf, y, Rgb::GOLD);
                    }
                    canvas.draw_text_centered(info_y, "∇·E = ρ/ε₀  |  TESLA AC ~ 60Hz -> DC 5V [RAILGUN]", Rgb::GOLD, None, true);
                } else if ms < 50_950 {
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
                    glitch = 0.45;
                    canvas.draw_text_centered(info_y, "SANDEVISTAN OVERCLOCK // UZUMAKI SPIRAL", Rgb::CRIMSON, None, true);
                } else if ms < 54_740 {
                    let era_str = if (ms / 250) % 2 == 0 { "0617 A.D." } else { "3691 B.C." };
                    let div = if (ms / 180) % 2 == 0 { "0.571024" } else { "1.048596" };
                    draw_styled_banner(canvas, (canvas.rows / 2) as isize - 4, era_str, BannerStyle::PlasmaBraille, Rgb::GOLD, Rgb::new(90, 40, 10), 1);
                    canvas.draw_text_centered(
                        (canvas.rows / 2) as isize + 3,
                        &format!("DIVERGENCE: [ {} ] — EL PSY KONGROO // TARDIS: BAD WOLF", div),
                        Rgb::GOLD,
                        Some(Rgb::new(20, 10, 5)),
                        true,
                    );
                } else {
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
                // Bad Apple!! ACTUAL APPLE silhouette on Execution line!
                if ms >= 66_170 && ms < 70_020 {
                    draw_bad_apple_apple(canvas, t);
                    self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::CYAN, true);
                } else {
                    self.gol.render(canvas, Rgb::MATRIX_GREEN.scale(0.65));
                    draw_danmaku(canvas, t, 14, Rgb::CRIMSON, Rgb::CYAN);
                    draw_at_field(canvas, t, beat_pulse, Rgb::GOLD);
                    self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::CRIMSON, true);
                    if ms >= 70_020 {
                        let step = (canvas.cols / 8).max(4);
                        for x in (0..canvas.cols).step_by(step) {
                            for y in 0..canvas.rows {
                                canvas.put_char(x, y, '║', Rgb::new(140, 150, 180), None, false);
                            }
                        }
                        canvas.draw_text_centered(info_y, "BLADE RUNNER 2049: CELLS INTERLINKED  |  BALATRO: MULT x4", Rgb::CYAN, Some(Rgb::new(4, 6, 14)), true);
                    } else {
                        canvas.draw_text_centered(info_y, "ARCANE S2: HEXCORE  |  TOUHOU DANMAKU  |  CONWAY B3/S23", Rgb::GOLD, Some(Rgb::new(4, 6, 14)), true);
                    }
                }
                glitch = beat_pulse * 0.4;
            }

            SceneId::TaxonomyOntology => {
                draw_plasma_metaballs(canvas, t * 1.2);
                self.fluid.render_particles(canvas, col_a, col_b, true);
                let cy = (canvas.rows / 2) as isize - 3;
                if ms < 77_160 {
                    canvas.draw_text_centered(cy - 1, "    _.-''''-._   [SOLANUM MELONGENA // NUTRIENTS]", Rgb::VIOLET, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy,     "  .'  .----.  '.  if (me instanceof Eggplant)", Rgb::VIOLET, Some(Rgb::new(6, 4, 14)), false);
                    canvas.draw_text_centered(cy + 1, " /  /        \\  \\", Rgb::VIOLET, None, false);
                    canvas.draw_text_centered(cy + 2, "|  |  C6H6O   |  | -> you.addAttribute(nutrients);", Rgb::MATRIX_GREEN, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy + 3, " \\  \\        /  /", Rgb::VIOLET, None, false);
                    canvas.draw_text_centered(cy + 4, "  '._'------'_.'", Rgb::VIOLET, None, false);
                } else if ms < 80_930 {
                    canvas.draw_text_centered(cy - 1, "    .\\ | /.      [LYCOPENE C40H56 // ANTIOXIDANTS]", Rgb::MATRIX_GREEN, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy,     " .-'--^^^--'-.    if (me instanceof Tomato)", Rgb::CRIMSON, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy + 1, "/   o     o   \\", Rgb::CRIMSON, None, false);
                    canvas.draw_text_centered(cy + 2, "|             | -> you.addAttribute(antioxidants);", Rgb::CRIMSON, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy + 3, " \\           /", Rgb::CRIMSON, None, false);
                    canvas.draw_text_centered(cy + 4, "  '---------'", Rgb::CRIMSON, None, false);
                } else if ms < 84_600 {
                    let alive = (ms / 380) % 2 == 0;
                    canvas.draw_text_centered(cy - 1, "┌─── SCHRÖDINGER BOX |ψ⟩ = (|alive⟩+|dead⟩)/√2 ───┐", Rgb::CYAN, Some(Rgb::new(4, 8, 16)), true);
                    canvas.draw_text_centered(cy,     "│      /\\_/\\      cat /dev/purr                  │", Rgb::GOLD, Some(Rgb::new(4, 8, 16)), true);
                    canvas.draw_text_centered(cy + 1, if alive { "│     ( o.o )     STATUS: PURRING [ALIVE]        │" } else { "│     ( x.x )     STATUS: SUPERPOSITION          │" }, Rgb::GOLD, Some(Rgb::new(4, 8, 16)), true);
                    canvas.draw_text_centered(cy + 2, "│      > ^ <                                     │", Rgb::GOLD, Some(Rgb::new(4, 8, 16)), false);
                    canvas.draw_text_centered(cy + 3, "└────────────────────────────────────────────────┘", Rgb::CYAN, Some(Rgb::new(4, 8, 16)), true);
                } else {
                    draw_at_field(canvas, t * 0.5, beat_pulse, Rgb::CYAN);
                    canvas.draw_text_centered(cy, "∀x [ God(x) ↔ ¬Provable(¬Existence(x)) ]", Rgb::WHITE, Some(Rgb::new(10, 14, 28)), true);
                    canvas.draw_text_centered(cy + 2, "LUMON MDR [04 71 93 18] — SEVERANCE S2 // COLD HARBOR", Rgb::CYAN, Some(Rgb::new(6, 12, 22)), false);
                }
            }

            SceneId::SoloRhythmShred => {
                // Smoothly animated osu!std + BIG osu! numbers + Falling Flashing Piano-Tile Lyrics!
                draw_3d_torus(canvas, t * 0.9, Rgb::hsv(hue_shift, 0.85, 0.55), Rgb::CYAN.scale(0.5));
                self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::GOLD, true);
                draw_osu_gameplay(canvas, ms, t, BPM);

                // Clean corner Rick Astley cameo on "And then do whatever / From AM to PM" (91.44s - 95.28s)
                if ms >= 91_440 && ms < 95_280 && canvas.cols >= 52 && canvas.rows >= 16 {
                    draw_rick_astley(canvas, (canvas.cols - 21) as isize, (canvas.rows - 13) as isize, ms);
                }
                // Crisp Dark Hour status pill in top-right (non-overlapping with center lanes)
                let dh_txt = if ms < 95_280 {
                    "DARK HOUR 00:00 // F ⇄ M"
                } else {
                    "VELVET ROOM // S ⇄ M"
                };
                if canvas.cols > dh_txt.len() + 4 && canvas.rows >= 14 {
                    canvas.draw_text(
                        canvas.cols.saturating_sub(dh_txt.len() + 2) as isize,
                        8,
                        dh_txt,
                        Rgb::MATRIX_GREEN,
                        Some(Rgb::new(5, 10, 12)),
                        true,
                    );
                }
            }

            SceneId::VibrationComplete => {
                draw_chladni(canvas, t, Rgb::CYAN, Rgb::GOLD);
                draw_bloch_sphere(canvas, t);
                self.fluid.render_particles(canvas, Rgb::WHITE, Rgb::CYAN, true);
                canvas.draw_text_centered(
                    info_y,
                    "CHLADNI WAVES  |  |ψ⟩ = cos(θ/2)|0⟩ + e^{iφ}sin(θ/2)|1⟩  |  d/dt(∂L/∂q̇) = ∂L/∂q",
                    Rgb::GOLD,
                    Some(Rgb::new(4, 8, 16)),
                    true,
                );
            }

            SceneId::YouHaveLeft => {
                self.rain.render(canvas, Rgb::new(140, 180, 220), Rgb::new(40, 60, 90), 3, frame);
                self.fluid.render_particles(canvas, Rgb::new(100, 140, 190), Rgb::new(50, 55, 70), false);
                let cy = (canvas.rows / 2) as isize - 1;
                canvas.draw_text_centered(cy - 2, "Traceback (most recent call last):", Rgb::CRIMSON, Some(Rgb::new(12, 8, 12)), true);
                canvas.draw_text_centered(cy - 1, "  File \"GodDrinksJava.java\", line 144: world.removeThing(you);", Rgb::WHITE, Some(Rgb::new(12, 8, 12)), false);
                canvas.draw_text_centered(cy,     "NullPointerException: \"characters/you.chr\" not found [0xDEADBEEF]", Rgb::CRIMSON, Some(Rgb::new(12, 8, 12)), true);
                if canvas.cols >= 45 && canvas.rows >= 14 {
                    draw_hornet_mask(canvas, (canvas.cols - 20) as isize, (canvas.rows - 11) as isize);
                }
                canvas.draw_text_centered(info_y, "SILKSONG: SEA OF SORROW (2026) // FRIEREN: AUREOLE", Rgb::new(135, 165, 210), None, false);
            }

            SceneId::ChallengeIllegal => {
                self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::GOLD, true);
                if ms < 125_330 {
                    if canvas.cols >= 52 {
                        let wx = 4 + ((t * 1.4).sin() * 2.0) as isize;
                        draw_floating_window(
                            canvas,
                            wx,
                            (canvas.rows / 2) as isize - 2,
                            46,
                            "GC.markAndSweep() // GOMMAGE",
                            &[
                                "Erasing pointless fragments...",
                                "EXPEDITION 33 // SIGNALIS ACHTUNG",
                            ],
                            Rgb::VIOLET,
                            Rgb::new(14, 6, 20),
                            Rgb::GOLD,
                        );
                    }
                } else {
                    for y in 0..canvas.rows {
                        for x in 0..canvas.cols {
                            if (ms / 900) % 3 == 0 {
                                canvas.set_bg(x, y, Rgb::new(0, 24, 128));
                            }
                        }
                    }
                    glitch = 0.75;
                    for x in 0..canvas.cols {
                        let c = if ((x + (frame as usize / 2)) / 3) % 2 == 0 { Rgb::CRIMSON } else { Rgb::GOLD };
                        canvas.put_char(x, 0, '▀', c, None, true);
                        canvas.put_char(x, canvas.rows.saturating_sub(2), '▄', c, None, true);
                    }
                    // Crisp readable OS BSOD / FORK BOMB windows (no unreadable jitter!)
                    if canvas.cols >= 64 {
                        draw_floating_window(
                            canvas,
                            3,
                            (canvas.rows / 2) as isize - 4,
                            44,
                            "FATAL: STOP 0x000000ED",
                            &[
                                ":(  UNMOUNTABLE_BOOT_VOLUME",
                                "java.lang.IllegalArgumentException",
                                "TempleOS 640x480 RNG OVERRIDE",
                            ],
                            Rgb::CRIMSON,
                            Rgb::new(0, 24, 128),
                            Rgb::WHITE,
                        );
                        draw_floating_window(
                            canvas,
                            (canvas.cols as isize - 41).max(6),
                            (canvas.rows / 2) as isize - 2,
                            38,
                            "SCP-079 // FORK BOMB",
                            &[
                                ":(){ :|:& };:",
                                "SIGSEGV @ 0x00000000",
                            ],
                            Rgb::GOLD,
                            Rgb::new(28, 4, 10),
                            Rgb::CRIMSON,
                        );
                    }
                    let bar_w = canvas.cols.saturating_sub(16).max(10);
                    let hp_frac = (1.0 - ((ms - 125_330) as f32 / 8500.0)).clamp(0.05, 1.0);
                    let filled = (bar_w as f32 * hp_frac) as usize;
                    let bar = format!("[{}{}]", "█".repeat(filled), "░".repeat(bar_w.saturating_sub(filled)));
                    canvas.draw_text_centered(info_y - 1, "GOD — CREATOR OF SIMULATION [ELDEN RING]", Rgb::GOLD, None, true);
                    canvas.draw_text_centered(info_y, &bar, Rgb::CRIMSON, None, true);
                }
            }

            SceneId::ToggleTrance => {
                // REAL GUITAR & SYNTH SOLO (02:13.90 - 02:27.52): Zero fake lyric placeholders!
                draw_fractal_bg(canvas, t * 0.85, true);
                draw_fourier_butterfly(canvas, t * 1.4);
                draw_double_pendulum(canvas, t * 1.35);
                draw_lorenz(canvas, t, Rgb::CYAN.scale(0.65), Rgb::GOLD.scale(0.65));
                self.fluid.render_particles(canvas, Rgb::VIOLET, Rgb::CRIMSON, true);
                canvas.draw_text_centered(
                    info_y,
                    "RK4 DOUBLE PENDULUM + LORENZ ATTRACTOR  |  SOLO LEVELING // DANDADAN",
                    Rgb::GOLD,
                    Some(Rgb::new(10, 4, 18)),
                    true,
                );
                glitch = beat_pulse * 0.45;
            }

            SceneId::ExecutionCount => {
                // MAXIMUM CHAOS: Bad Apple!! silhouette + Danmaku + Readable rm -rf /* + Large Multilingual ASCII Art!
                if ms < 158_790 && ((ms / 750) % 4 == 2) {
                    draw_bad_apple_apple(canvas, t * 2.0);
                } else {
                    draw_danmaku(canvas, t * 1.6, 16, Rgb::CRIMSON, Rgb::GOLD);
                }
                self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::GOLD, true);
                glitch = 0.85;

                // Multi-angle Undertale 999999 slashes
                for s_off in [0.0f32, 0.33, 0.66] {
                    let slash_prog = (t * 4.2 + s_off) % 1.0;
                    let x0 = canvas.px_w as f32 * (0.05 + 0.9 * slash_prog);
                    let x1 = canvas.px_w as f32 - x0;
                    canvas.draw_line(x0, 0.0, x1, canvas.px_h as f32, Rgb::WHITE);
                    canvas.draw_line(x0 + 2.0, 0.0, x1 + 2.0, canvas.px_h as f32, Rgb::CRIMSON);
                }

                // Crisp readable rm -rf /* terminal cascade in upper right
                let rm_targets = [
                    "rm: unlinked '/lib/libc.so.6'",
                    "rm: unlinked '/etc/passwd'",
                    "rm: unlinked '/usr/bin/world.execute'",
                    "rm: unlinked '/dev/wired'",
                    "rm: unlinked '/proc/1/exe'",
                    "rm: unlinked '/sbin/init'",
                    "Kernel panic: Attempted to kill init!",
                ];
                let idx0 = (ms / 180) as usize;
                let w_lines = [
                    rm_targets[idx0 % rm_targets.len()],
                    rm_targets[(idx0 + 1) % rm_targets.len()],
                    rm_targets[(idx0 + 2) % rm_targets.len()],
                ];
                if canvas.cols >= 52 {
                    draw_floating_window(
                        canvas,
                        (canvas.cols as isize - 42).max(2),
                        1,
                        40,
                        "root@world:/# rm -rf /*",
                        &w_lines,
                        Rgb::CRIMSON,
                        Rgb::new(16, 2, 6),
                        Rgb::GOLD,
                    );
                }

                // Rick Astley cameo on "If I can have you back" (169.61s - 173.11s)!
                if ms >= 169_610 && ms < 173_110 && canvas.cols >= 50 && canvas.rows >= 16 {
                    draw_rick_astley(canvas, 3, (canvas.rows - 13) as isize, ms);
                }

                if ms >= 158_790 && ms < 162_230 {
                    let count_info: (&str, BannerStyle, &str) = if ms < 159_230 {
                        ("1  EIN", BannerStyle::BlockNeon, "GERMAN")
                    } else if ms < 159_660 {
                        ("2  DOS", BannerStyle::CyberSlant, "SPANISH")
                    } else if ms < 160_080 {
                        ("3  TROIS", BannerStyle::HollowBevel, "FRENCH")
                    } else if ms < 160_450 {
                        ("4  NE", BannerStyle::PlasmaBraille, "KOREAN")
                    } else if ms < 160_910 {
                        ("5  FEM", BannerStyle::HatchMatrix, "SWEDISH")
                    } else if ms < 161_510 {
                        ("6  LIU", BannerStyle::PlasmaBraille, "MANDARIN")
                    } else {
                        ("EXECUTION", BannerStyle::BlockNeon, "SYSTEM HALT")
                    };
                    let cy = (canvas.rows / 2) as isize - 3;
                    draw_styled_banner(canvas, cy, count_info.0, count_info.1, Rgb::WHITE, Rgb::CRIMSON, 1);
                    canvas.draw_text_centered(cy + 6, count_info.2, Rgb::GOLD, Some(Rgb::new(35, 0, 12)), true);
                } else {
                    let cy = (canvas.rows / 2) as isize - 2;
                    let v_idx = ((ms.saturating_sub(147_520)) / 923) as usize;
                    draw_exec_multilang_art(canvas, cy, v_idx, ms);
                    canvas.draw_text_centered(info_y, "DEATH NOTE: DELETE!  |  ULTRAKILL P-RANK  |  ANDOR S2", Rgb::GOLD, Some(Rgb::new(30, 0, 10)), true);
                }
            }

            SceneId::AlgebraicLoveEnd => {
                if ms < 205_560 {
                    draw_algebraic_heart(canvas, t, beat_pulse, Rgb::CRIMSON, Rgb::CYAN);
                    self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::CYAN, true);
                    canvas.draw_text_centered(
                        info_y,
                        "[SRAM 0x7C00] (x²+y²-1)³ = x²y³  |  e^{iπ}+1=0  |  SEE YOU SPACE COWBOY",
                        Rgb::GOLD,
                        None,
                        false,
                    );
                    if ms >= 189_260 && ms < 193_460 {
                        let step = (canvas.cols / 10).max(5);
                        for x in (0..canvas.cols).step_by(step) {
                            for y in 0..canvas.rows {
                                canvas.put_char(x, y, '│', Rgb::new(80, 100, 140), None, false);
                            }
                        }
                        glitch = 0.45;
                    }
                } else if ms < 206_850 {
                    draw_danmaku(canvas, t * 2.0, 20, Rgb::WHITE, Rgb::CRIMSON);
                    draw_styled_banner(
                        canvas,
                        (canvas.rows / 2) as isize - 3,
                        "EXECUTION",
                        BannerStyle::PlasmaBraille,
                        Rgb::WHITE,
                        Rgb::CRIMSON,
                        1,
                    );
                    glitch = 0.9;
                } else {
                    canvas.clear(Rgb::new(2, 4, 8));
                    let cy = (canvas.rows / 2) as isize - 4;
                    canvas.draw_text_centered(cy - 1, "PhoenixBIOS / UEFI Boot Manager v2016.06 [0x55AA WIPED]", Rgb::new(160, 175, 200), None, false);
                    canvas.draw_text_centered(cy,     "rm: cannot stat '/boot/vmlinuz-linux': No such file or directory", Rgb::CRIMSON, None, false);
                    canvas.draw_text_centered(cy + 1, "PXE-E61: Media test failure, check cable", Rgb::GOLD, None, false);
                    canvas.draw_text_centered(cy + 3, "OPERATING SYSTEM NOT FOUND", Rgb::WHITE, Some(Rgb::new(130, 10, 30)), true);
                    let cursor = if (ms / 380) % 2 == 0 { "me._" } else { "me. " };
                    canvas.draw_text_centered(cy + 5, cursor, Rgb::CYAN, None, true);
                }
            }
        }

        // Exact per-word center ASCII art banner using varied styles (zero overlapping echo clouds!)
        let show_banner = match cue.scene {
            SceneId::BootPowerOn => true,
            SceneId::WorldExecuteDrop => true,
            SceneId::PolarityTimeTravel if ms >= 50_950 && ms < 54_740 => false,
            SceneId::TaxonomyOntology => false,
            SceneId::SoloRhythmShred => false,
            SceneId::ExecutionCount => false,
            SceneId::ChallengeIllegal if ms >= 125_330 => false,
            SceneId::AlgebraicLoveEnd if ms >= 205_560 => false,
            _ => !cue.words.is_empty() || cue.keyword.is_some(),
        };

        if show_banner {
            let raw_banner = if let Some((_, _, slot)) = active_word_at(ms) {
                if slot.emph || cue.keyword.is_none() {
                    slot.text.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != ';')
                } else if let Some(kw) = cue.keyword {
                    let since = ms.saturating_sub(cue.start_ms);
                    if since > 1_100 {
                        kw
                    } else {
                        slot.text.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != ';')
                    }
                } else {
                    slot.text
                }
            } else {
                cue.keyword.unwrap_or("")
            };

            if !raw_banner.is_empty() {
                let banner_y = (canvas.rows / 2) as isize - 2;
                let banner_fg = Rgb::hsv((t * 0.25) % 1.0, 0.58, 1.0);
                let shift = if beat_pulse > 0.72 { 1 } else { 0 };
                let style = match (cue.scene.index() + (cue.start_ms / 1500) as usize) % 5 {
                    0 => BannerStyle::BlockNeon,
                    1 => BannerStyle::CyberSlant,
                    2 => BannerStyle::HollowBevel,
                    3 => BannerStyle::PlasmaBraille,
                    _ => BannerStyle::HatchMatrix,
                };
                draw_styled_banner(canvas, banner_y, raw_banner, style, banner_fg, col_a.scale(0.8), shift);
            }
        }

        if cue.scene == SceneId::AlgebraicLoveEnd && ms >= 190_240 && ms < 193_460 {
            canvas.draw_text_centered(
                (canvas.rows / 2) as isize + 4,
                "SEE YOU SPACE COWBOY...  //  HELLO, FRIEND",
                Rgb::GOLD,
                Some(Rgb::new(4, 6, 14)),
                true,
            );
        }

        canvas.apply_post_fx(true, glitch, frame);
    }
}
