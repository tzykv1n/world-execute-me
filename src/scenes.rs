use crate::canvas::{Canvas, Rgb};
use crate::lyrics::{active_word_at, LyricCue, SceneId, BPM};
use crate::math_art::{
    draw_3d_torus, draw_aizawa_attractor, draw_algebraic_heart, draw_apollonian_gasket,
    draw_at_field, draw_barnsley_fern, draw_bloch_sphere, draw_burning_ship_bg, draw_chladni,
    draw_clifford_attractor, draw_crt_collapse, draw_danmaku, draw_double_pendulum,
    draw_double_slit, draw_dragon_curve, draw_edge_spectrum, draw_em_wave_3d,
    draw_epicycloid_cardioid, draw_euler_spiral, draw_fft_bars, draw_fourier_butterfly,
    draw_fourier_circle, draw_fourier_infinity, draw_fourier_wave_synth, draw_fractal_bg,
    draw_gravity_nbody, draw_halvorsen_attractor, draw_harmonograph, draw_hilbert_curve,
    draw_hollow_purple, draw_hopf_fibration, draw_hyperbolic_poincare, draw_hyperspace_stars,
    draw_klein_bottle, draw_klein_mobius, draw_lain_powerlines, draw_lissajous_knot, draw_lorenz,
    draw_magnetic_dipole, draw_maurer_rose, draw_newton_fractal_bg, draw_osu_gameplay,
    draw_phyllotaxis, draw_plasma_metaballs, draw_red_room_floor, draw_rossler_attractor,
    draw_rule110_strip, draw_sierpinski_chaos, draw_sine_tangent, draw_spark_fireworks,
    draw_tesseract, draw_thomas_attractor, draw_trefoil_knot, draw_tron_grid, draw_truchet_bg,
    draw_vector_field, draw_voronoi_bg, draw_wave_3source, GameOfLife, MatrixRain,
};
use crate::physics::FluidWorld;
use crate::sprites::{
    draw_amiga_boing, draw_among_us, draw_analog_clock, draw_aperture_iris,
    draw_bad_apple_apple, draw_barcode_sweep, draw_bongo_cat, draw_card_suit,
    draw_cascade_windows, draw_dino_jump, draw_dvd_bounce, draw_floating_window, draw_hal_eye,
    draw_hornet_mask, draw_kirby_bounce, draw_loss_minimal, draw_matrix_skull,
    draw_maxwell_spin, draw_mdr_grid, draw_meme_kaomoji_flash, draw_nixie_tube,
    draw_nyan_rainbow, draw_pacman_chase, draw_portal_pair, draw_red_blue_pill,
    draw_rick_astley, draw_rubik_mini, draw_soul_heart, draw_space_invader, draw_stonks_rocket,
    draw_tetris_mini, DoomFire,
};
use crate::typography::{draw_exec_multilang_art, draw_styled_banner, BannerStyle};

pub struct SceneEngine {
    pub fluid: FluidWorld,
    pub gol: GameOfLife,
    pub rain: MatrixRain,
    pub fire: DoomFire,
    last_beat: i64,
    last_word_start: u64,
    gol_acc: f32,
}

impl SceneEngine {
    pub fn new(cols: usize) -> Self {
        Self {
            fluid: FluidWorld::new(),
            gol: GameOfLife::new(),
            rain: MatrixRain::new(cols),
            fire: DoomFire::new(cols.max(8), 28),
            last_beat: -1,
            last_word_start: u64::MAX,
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
        self.fire.resize(canvas.cols, (canvas.rows / 2).max(12) * 2);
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
            SceneId::BootPowerOn => (Rgb::CYAN, Rgb::MATRIX_GREEN, Rgb::new(2, 5, 10), true, 0.0),
            SceneId::WorldExecuteDrop => (
                Rgb::hsv(0.50 + hue_shift * 0.25, 0.95, 1.0),
                Rgb::CRIMSON,
                Rgb::new(3, 4, 12),
                true,
                0.4,
            ),
            SceneId::GeometryDim | SceneId::SineAndLimits => (
                Rgb::hsv(0.52 + hue_shift, 0.92, 1.0),
                Rgb::hsv(0.78 + hue_shift, 0.90, 1.0),
                Rgb::new(4, 4, 14),
                true,
                0.2,
            ),
            SceneId::PolarityTimeTravel => (
                Rgb::GOLD,
                Rgb::hsv(0.55 + hue_shift, 0.95, 1.0),
                Rgb::new(6, 4, 12),
                true,
                if ms >= 55_080 { 2.4 } else { 0.3 },
            ),
            SceneId::ChorusOne => (
                Rgb::CRIMSON,
                Rgb::hsv(0.48 + hue_shift, 0.95, 1.0),
                Rgb::new(8, 3, 14),
                true,
                0.8,
            ),
            SceneId::SoloRhythmShred => (
                Rgb::hsv(hue_shift, 0.95, 1.0),
                Rgb::hsv((hue_shift + 0.5) % 1.0, 0.95, 1.0),
                Rgb::new(4, 6, 16),
                true,
                0.5,
            ),
            SceneId::TaxonomyOntology => (
                Rgb::MATRIX_GREEN,
                Rgb::hsv(0.80 + hue_shift * 0.3, 0.90, 1.0),
                Rgb::new(4, 8, 12),
                true,
                0.3,
            ),
            SceneId::ToggleTrance => (
                Rgb::hsv((0.76 + t * 0.22) % 1.0, 0.95, 1.0),
                Rgb::hsv((0.92 + t * 0.22) % 1.0, 0.95, 1.0),
                Rgb::new(10, 3, 18),
                true,
                1.1,
            ),
            SceneId::VibrationComplete => (Rgb::CYAN, Rgb::GOLD, Rgb::new(3, 7, 14), true, 1.4),
            SceneId::YouHaveLeft => (
                Rgb::new(85, 125, 175),
                Rgb::new(45, 50, 75),
                Rgb::new(2, 3, 8),
                false,
                -0.3,
            ),
            SceneId::ChallengeIllegal => (Rgb::CRIMSON, Rgb::GOLD, Rgb::new(16, 2, 8), false, 0.3),
            SceneId::ExecutionCount => (
                Rgb::CRIMSON,
                Rgb::GOLD,
                if on_beat { Rgb::new(42, 3, 14) } else { Rgb::new(12, 2, 8) },
                false,
                2.0,
            ),
            SceneId::AlgebraicLoveEnd => (Rgb::CRIMSON, Rgb::CYAN, Rgb::new(6, 2, 12), false, 1.6),
        };

        let orb1_x = 0.5 + (t * 1.9).cos() * 0.28;
        let orb1_y = 0.5 + (t * 2.4).sin() * 0.24;
        let orb2_x = 0.5 - (t * 1.9).cos() * 0.28;
        let orb2_y = 0.5 - (t * 2.4).sin() * 0.24;
        self.fluid.inject(orb1_x, orb1_y, -(t * 2.4).sin() * 1.4, (t * 1.9).cos() * 1.4, 0.42 * cue.energy, 0.0, 2);
        if you_alive {
            self.fluid.inject(orb2_x, orb2_y, (t * 2.4).sin() * 1.4, -(t * 1.9).cos() * 1.4, 0.0, 0.42 * cue.energy, 2);
        } else {
            self.fluid.clear_you_dye();
        }

        if on_beat && cue.energy > 0.55 {
            self.fluid.impulse_ring(0.5, 0.5, 1.8 * cue.energy, 0.62, if you_alive { 0.62 } else { 0.0 });
            self.fluid.drop_wave(0.5, 0.5, 2.0 * cue.energy);
        }

        // Spawn falling lyric letters right into the live Navier-Stokes fluid!
        if let Some((_, _, slot)) = active_word_at(ms) {
            if slot.start_ms != self.last_word_start && ms < 206_850 {
                self.last_word_start = slot.start_ms;
                let gcol = if slot.emph { Rgb::GOLD } else { col_a };
                self.fluid.spawn_falling_word(slot.text, gcol);
            }
        }

        self.fluid.step(dt, cue.energy, attraction, you_alive);
        self.fluid.step_glyphs(dt);
        self.rain.step(dt, canvas.rows);
        self.gol_acc += dt;
        if self.gol_acc > 0.11 {
            self.gol_acc = 0.0;
            self.gol.step();
        }
        if cue.scene == SceneId::ExecutionCount {
            self.fire.step(0.96);
        }

        let wave_tint = match cue.scene {
            SceneId::VibrationComplete | SceneId::YouHaveLeft => Some(col_a),
            _ => None,
        };
        canvas.clear(base_bg);
        self.fluid.render_fluid_bg(canvas, col_a, col_b, base_bg, wave_tint);

        let info_y = canvas.rows.saturating_sub(4) as isize;
        let mut glitch = 0.0f32;
        let bad_apple_now = cue.scene == SceneId::ChorusOne && ms >= 66_170 && ms < 70_020;
        let rick_1 = cue.scene == SceneId::SoloRhythmShred && ms >= 91_440 && ms < 95_280;
        let rick_2 = cue.scene == SceneId::ExecutionCount && ms >= 169_610 && ms < 173_110;

        match cue.scene {
            SceneId::BootPowerOn => {
                draw_truchet_bg(canvas, t, Rgb::MATRIX_GREEN);
                draw_tron_grid(canvas, t, Rgb::CYAN.scale(0.7));
                draw_lain_powerlines(canvas, t);
                self.fluid.render_particles(canvas, col_a, col_b, true);
                if ms >= 5_160 && canvas.cols >= 50 {
                    draw_dvd_bounce(canvas, t);
                    draw_dino_jump(canvas, canvas.rows.saturating_sub(5) as isize, t);
                }
                if ms >= 9_750 {
                    let r = (canvas.px_h as f32 * 0.24).clamp(10.0, 28.0);
                    draw_aperture_iris(canvas, canvas.px_w as f32 * 0.5, canvas.px_h as f32 * 0.5, r, t, 0.28 + 0.52 * beat_pulse);
                }
                if ms < 1_740 {
                    let y = canvas.px_h as f32 * 0.5;
                    let half = (ms as f32 / 1_740.0) * (canvas.px_w as f32 * 0.5);
                    canvas.draw_line(canvas.px_w as f32 * 0.5 - half, y, canvas.px_w as f32 * 0.5 + half, y, Rgb::WHITE);
                }
                draw_rule110_strip(canvas, canvas.rows.saturating_sub(3), frame, Rgb::MATRIX_GREEN.scale(0.6));
                draw_barcode_sweep(canvas, 1, t, Rgb::CYAN);
            }

            SceneId::WorldExecuteDrop => {
                draw_wave_3source(canvas, t, Rgb::CYAN, Rgb::CRIMSON);
                draw_hyperspace_stars(canvas, t, 1.0, Rgb::CYAN);
                draw_plasma_metaballs(canvas, t);
                self.rain.render(canvas, Rgb::WHITE, Rgb::MATRIX_GREEN, 2, frame);
                draw_tron_grid(canvas, t * 1.9, Rgb::CYAN.scale(0.5));
                draw_3d_torus(canvas, t, Rgb::CYAN, Rgb::CRIMSON);
                self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::CRIMSON, true);
                draw_at_field(canvas, t, beat_pulse, Rgb::GOLD.scale(0.7));
                draw_portal_pair(canvas, t);
                if ms >= 17_500 && ms < 22_000 {
                    draw_red_blue_pill(canvas, (canvas.cols / 2) as isize, (canvas.rows - 6) as isize, t);
                }
                if ms >= 19_000 && canvas.cols >= 50 {
                    draw_hal_eye(canvas, canvas.px_w as f32 * 0.84, canvas.px_h as f32 * 0.28, (canvas.px_h as f32 * 0.14).clamp(7.0, 18.0), t);
                }
                if ms >= 22_000 {
                    draw_stonks_rocket(canvas, t);
                }
                glitch = if ms < 16_500 { 0.88 } else { beat_pulse * 0.38 };
            }

            SceneId::GeometryDim => {
                draw_voronoi_bg(canvas, t);
                self.fluid.render_particles(canvas, col_a, col_b, true);
                if ms < 31_100 {
                    let scale = (canvas.px_h as f32 * 0.33).min(canvas.px_w as f32 * 0.26);
                    draw_tesseract(canvas, t, scale, Rgb::CYAN, Rgb::VIOLET);
                    canvas.draw_text_centered(info_y, "ℝ⁴", Rgb::CYAN, None, true);
                } else if ms < 32_900 {
                    draw_klein_bottle(canvas, t, Rgb::CYAN, Rgb::VIOLET);
                    draw_trefoil_knot(canvas, t, 2.0, 3.0, Rgb::CRIMSON, Rgb::GOLD);
                } else if ms < 34_800 {
                    draw_fourier_wave_synth(canvas, t, (ms / 900) as usize, Rgb::CYAN, Rgb::GOLD);
                    draw_epicycloid_cardioid(canvas, t, 2.0, Rgb::VIOLET, Rgb::GOLD);
                } else {
                    draw_fourier_circle(canvas, t, Rgb::GOLD, Rgb::CYAN);
                    draw_maurer_rose(canvas, t, 6.0, 71.0, Rgb::CYAN, Rgb::CRIMSON);
                    draw_apollonian_gasket(canvas, t, Rgb::GOLD.scale(0.65), Rgb::VIOLET.scale(0.65));
                    draw_fourier_butterfly(canvas, t);
                }
            }

            SceneId::SineAndLimits => {
                if ms >= 40_360 {
                    draw_fractal_bg(canvas, t - 40.36, false);
                    draw_euler_spiral(canvas, t, Rgb::CYAN, Rgb::GOLD);
                    draw_fourier_infinity(canvas, t, Rgb::GOLD, Rgb::CYAN);
                    draw_hilbert_curve(canvas, t, 3, Rgb::VIOLET.scale(0.65), Rgb::CYAN.scale(0.65));
                    draw_hollow_purple(canvas, t);
                    self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::GOLD, true);
                } else {
                    draw_double_slit(canvas, t, Rgb::CYAN, Rgb::VIOLET);
                    draw_vector_field(canvas, t, Rgb::VIOLET.scale(0.6), Rgb::CYAN.scale(0.6));
                    draw_dragon_curve(canvas, t, 9, Rgb::VIOLET, Rgb::CYAN);
                    draw_sierpinski_chaos(canvas, t, Rgb::GOLD.scale(0.75), Rgb::CYAN.scale(0.75));
                    self.fluid.render_particles(canvas, col_a, col_b, false);
                    draw_sine_tangent(canvas, t, Rgb::CYAN, Rgb::GOLD);
                    draw_fourier_wave_synth(canvas, t, 2, Rgb::MATRIX_GREEN.scale(0.7), Rgb::GOLD.scale(0.7));
                }
            }

            SceneId::PolarityTimeTravel => {
                self.fluid.render_particles(canvas, col_a, col_b, true);
                if ms < 47_270 {
                    draw_magnetic_dipole(canvas, t, Rgb::GOLD, Rgb::CYAN);
                    draw_em_wave_3d(canvas, t, Rgb::GOLD, Rgb::CYAN);
                    draw_lissajous_knot(canvas, t, Rgb::GOLD, Rgb::CYAN);
                    canvas.draw_text_centered(info_y, "∇·E = ρ/ε₀", Rgb::GOLD, None, true);
                } else if ms < 50_950 {
                    draw_hyperspace_stars(canvas, t * 1.5, 1.4, Rgb::CRIMSON);
                    let cx = canvas.px_w as f32 * 0.5;
                    let cy = canvas.px_h as f32 * 0.5;
                    for arm in 0..4 {
                        for k in 0..175 {
                            let th = k as f32 * 0.12 - t * 6.8 + arm as f32 * std::f32::consts::FRAC_PI_2;
                            let r = k as f32 * 0.49;
                            canvas.plot_px((cx + th.cos() * r).round() as i32, (cy + th.sin() * r * 0.85).round() as i32, Rgb::CRIMSON.lerp(Rgb::CYAN, k as f32 / 175.0));
                        }
                    }
                    draw_nyan_rainbow(canvas, canvas.rows.saturating_sub(8) as isize, t);
                    glitch = 0.48;
                } else if ms < 54_740 {
                    let era_str = if (ms / 250) % 2 == 0 { "0617 AD" } else { "3691 BC" };
                    let div = if (ms / 180) % 2 == 0 { "0.571024" } else { "1.048596" };
                    draw_hopf_fibration(canvas, t, Rgb::GOLD.scale(0.65), Rgb::CYAN.scale(0.65));
                    draw_styled_banner(canvas, (canvas.rows / 2) as isize - 5, era_str, BannerStyle::HalfBlock3D, Rgb::GOLD, Rgb::new(90, 40, 10), 1);
                    draw_nixie_tube(canvas, (canvas.cols / 2) as isize, (canvas.rows / 2) as isize + 2, div);
                } else {
                    draw_klein_mobius(canvas, t, Rgb::CYAN.scale(0.7), Rgb::CRIMSON.scale(0.7));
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
                }
            }

            SceneId::ChorusOne => {
                if bad_apple_now {
                    draw_bad_apple_apple(canvas, t);
                    self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::CYAN, true);
                } else {
                    if ms >= 70_020 {
                        draw_red_room_floor(canvas, t);
                    } else {
                        draw_wave_3source(canvas, t, Rgb::CRIMSON, Rgb::VIOLET);
                    }
                    self.gol.render(canvas, Rgb::MATRIX_GREEN.scale(0.65));
                    draw_danmaku(canvas, t, 18, Rgb::CRIMSON, Rgb::CYAN);
                    draw_at_field(canvas, t, beat_pulse, Rgb::GOLD);
                    draw_spark_fireworks(canvas, t, Rgb::CYAN, Rgb::CRIMSON);
                    self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::CRIMSON, true);
                    if ms >= 70_020 {
                        let step = (canvas.cols / 8).max(4);
                        for x in (0..canvas.cols).step_by(step) {
                            for y in 0..canvas.rows {
                                canvas.put_char(x, y, '║', Rgb::new(140, 150, 180), None, false);
                            }
                        }
                    } else if canvas.cols >= 56 && canvas.rows >= 18 {
                        let card_idx = (ms / 462) as usize;
                        draw_card_suit(canvas, 3, (canvas.rows / 2) as isize - 2, card_idx, (card_idx % 4) + 2);
                        draw_card_suit(canvas, (canvas.cols - 9) as isize, (canvas.rows / 2) as isize - 2, card_idx + 1, ((card_idx + 2) % 4) + 2);
                        draw_pacman_chase(canvas, canvas.rows.saturating_sub(7) as isize, t);
                    }
                }
                glitch = beat_pulse * 0.42;
            }

            SceneId::TaxonomyOntology => {
                draw_plasma_metaballs(canvas, t * 1.2);
                draw_clifford_attractor(canvas, t, col_a.scale(0.6), col_b.scale(0.6));
                self.fluid.render_particles(canvas, col_a, col_b, true);
                let cy = (canvas.rows / 2) as isize - 3;
                if ms < 77_160 {
                    draw_barnsley_fern(canvas, t, Rgb::MATRIX_GREEN.scale(0.8));
                    canvas.draw_text_centered(cy - 1, "    _.-''''-._", Rgb::VIOLET, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy,     "  .'  .----.  '.", Rgb::VIOLET, Some(Rgb::new(6, 4, 14)), false);
                    canvas.draw_text_centered(cy + 1, " /  /        \\  \\", Rgb::VIOLET, None, false);
                    canvas.draw_text_centered(cy + 2, "|  |  C6H6O   |  |", Rgb::MATRIX_GREEN, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy + 3, " \\  \\        /  /", Rgb::VIOLET, None, false);
                    canvas.draw_text_centered(cy + 4, "  '._'------'_.'", Rgb::VIOLET, None, false);
                } else if ms < 80_930 {
                    draw_phyllotaxis(canvas, t, Rgb::CRIMSON, Rgb::MATRIX_GREEN);
                    canvas.draw_text_centered(cy - 1, "    .\\ | /.", Rgb::MATRIX_GREEN, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy,     " .-'--^^^--'-.", Rgb::CRIMSON, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy + 1, "/   o     o   \\", Rgb::CRIMSON, None, false);
                    canvas.draw_text_centered(cy + 2, "|   C40H56    |", Rgb::GOLD, Some(Rgb::new(6, 4, 14)), true);
                    canvas.draw_text_centered(cy + 3, " \\           /", Rgb::CRIMSON, None, false);
                    canvas.draw_text_centered(cy + 4, "  '---------'", Rgb::CRIMSON, None, false);
                } else if ms < 84_600 {
                    let alive = (ms / 380) % 2 == 0;
                    let inv_x = ((t * 14.0) as isize) % (canvas.cols.saturating_sub(14).max(1) as isize);
                    if canvas.cols >= 50 && canvas.rows >= 18 {
                        draw_space_invader(canvas, inv_x, (canvas.rows - 7) as isize, alive, Rgb::MATRIX_GREEN.scale(0.8));
                        draw_maxwell_spin(canvas, (canvas.cols - 12) as isize, (canvas.rows - 7) as isize, t);
                    }
                    canvas.draw_text_centered(cy - 1, "┌─── |ψ⟩ = (|1⟩+|0⟩)/√2 ───┐", Rgb::CYAN, Some(Rgb::new(4, 8, 16)), true);
                    canvas.draw_text_centered(cy,     "│         /\\_/\\            │", Rgb::GOLD, Some(Rgb::new(4, 8, 16)), true);
                    canvas.draw_text_centered(cy + 1, if alive { "│        ( o.o )           │" } else { "│        ( x.x )           │" }, Rgb::GOLD, Some(Rgb::new(4, 8, 16)), true);
                    canvas.draw_text_centered(cy + 2, "│         > ^ <            │", Rgb::GOLD, Some(Rgb::new(4, 8, 16)), false);
                    canvas.draw_text_centered(cy + 3, "└──────────────────────────┘", Rgb::CYAN, Some(Rgb::new(4, 8, 16)), true);
                } else {
                    draw_hyperbolic_poincare(canvas, t, Rgb::CYAN.scale(0.65), Rgb::VIOLET.scale(0.65));
                    draw_mdr_grid(canvas, t);
                    draw_at_field(canvas, t * 0.5, beat_pulse, Rgb::CYAN);
                    if canvas.cols >= 70 && canvas.rows >= 20 {
                        draw_rubik_mini(canvas, 4, (canvas.rows - 7) as isize, t);
                        draw_loss_minimal(canvas, (canvas.cols - 10) as isize, (canvas.rows - 7) as isize, Rgb::WHITE.scale(0.55));
                    }
                    canvas.draw_text_centered(cy, "∀x [ God(x) ↔ ¬Provable(¬x) ]", Rgb::WHITE, Some(Rgb::new(10, 14, 28)), true);
                }
            }

            SceneId::SoloRhythmShred => {
                if rick_1 {
                    draw_hyperspace_stars(canvas, t * 0.6, 0.5, Rgb::GOLD.scale(0.5));
                    draw_red_room_floor(canvas, t * 0.8);
                    draw_osu_gameplay(canvas, ms, t, BPM);
                    let ox = (canvas.cols as isize - 16) / 2;
                    let oy = ((canvas.rows as isize / 4) - 2).max(2);
                    draw_rick_astley(canvas, ox, oy, ms);
                } else {
                    draw_3d_torus(canvas, t * 0.9, Rgb::hsv(hue_shift, 0.85, 0.55), Rgb::CYAN.scale(0.5));
                    self.fluid.render_particles(canvas, Rgb::CYAN, Rgb::GOLD, true);
                    draw_osu_gameplay(canvas, ms, t, BPM);
                    if ms >= 96_000 && canvas.cols >= 58 {
                        draw_amiga_boing(canvas, t);
                    }
                    if canvas.cols >= 96 && canvas.rows >= 24 {
                        draw_tetris_mini(canvas, 4, 10, t);
                        draw_bongo_cat(canvas, (canvas.cols - 18) as isize, (canvas.rows - 9) as isize, ms);
                        draw_kirby_bounce(canvas, 22, (canvas.rows - 9) as isize, t);
                    }
                    if canvas.cols >= 54 && canvas.rows >= 18 {
                        draw_analog_clock(canvas, canvas.px_w as f32 * 0.86, canvas.px_h as f32 * 0.25, (canvas.px_h as f32 * 0.12).clamp(6.0, 16.0), t, Rgb::MATRIX_GREEN);
                    }
                }
            }

            SceneId::VibrationComplete => {
                draw_chladni(canvas, t, Rgb::CYAN, Rgb::GOLD);
                draw_harmonograph(canvas, t, Rgb::GOLD.scale(0.65), Rgb::CYAN.scale(0.65));
                draw_thomas_attractor(canvas, t, Rgb::VIOLET.scale(0.75), Rgb::CYAN.scale(0.75));
                draw_phyllotaxis(canvas, t, Rgb::GOLD.scale(0.7), Rgb::CYAN.scale(0.7));
                draw_bloch_sphere(canvas, t);
                self.fluid.render_particles(canvas, Rgb::WHITE, Rgb::CYAN, true);
                canvas.draw_text_centered(info_y, "|ψ⟩ = cos(θ/2)|0⟩ + e^{iφ}sin(θ/2)|1⟩", Rgb::GOLD, Some(Rgb::new(4, 8, 16)), true);
            }

            SceneId::YouHaveLeft => {
                self.rain.render(canvas, Rgb::new(140, 180, 220), Rgb::new(40, 60, 90), 3, frame);
                self.fluid.render_particles(canvas, Rgb::new(100, 140, 190), Rgb::new(50, 55, 70), false);
                let cy = (canvas.rows / 2) as isize - 1;
                canvas.draw_text_centered(cy - 1, "world.removeThing(you);", Rgb::WHITE, Some(Rgb::new(12, 8, 12)), false);
                canvas.draw_text_centered(cy, "ENOENT: you.chr [0xDEADBEEF]", Rgb::CRIMSON, Some(Rgb::new(12, 8, 12)), true);
                if canvas.cols >= 45 && canvas.rows >= 14 {
                    canvas.draw_line(canvas.px_w as f32 * 0.65, 0.0, canvas.px_w as f32, canvas.px_h as f32 * 0.72, Rgb::WHITE.scale(0.55));
                    canvas.draw_line(canvas.px_w as f32 * 0.78, 0.0, canvas.px_w as f32 * 0.92, canvas.px_h as f32, Rgb::WHITE.scale(0.35));
                    draw_hornet_mask(canvas, (canvas.cols - 20) as isize, (canvas.rows - 12) as isize);
                    draw_among_us(canvas, 6 + ((t * 5.0) as isize % (canvas.cols as isize / 3).max(1)), (canvas.rows / 2) as isize + 4, t);
                }
            }

            SceneId::ChallengeIllegal => {
                draw_newton_fractal_bg(canvas, t);
                draw_burning_ship_bg(canvas, t);
                self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::GOLD, true);
                if ms < 125_330 {
                    if canvas.cols >= 52 {
                        let wx = 4 + ((t * 1.4).sin() * 2.0) as isize;
                        draw_cascade_windows(canvas, wx, (canvas.rows / 2) as isize - 4, 38, 4, "GC.sweep()", &["0xDEADBEEF", "free()"], Rgb::VIOLET, Rgb::new(14, 6, 20), Rgb::GOLD);
                    }
                    draw_soul_heart(canvas, (canvas.cols as isize - 13) / 2, (canvas.rows / 2) as isize + 4, false);
                } else {
                    if (ms / 900) % 3 == 0 {
                        for y in 0..canvas.rows {
                            for x in 0..canvas.cols {
                                canvas.set_bg(x, y, Rgb::new(0, 24, 128));
                            }
                        }
                    }
                    glitch = 0.85;
                    if (ms / 700) % 4 == 0 {
                        draw_meme_kaomoji_flash(canvas, (canvas.rows / 2) as isize + 5, (ms / 350) as usize);
                    }
                    for x in 0..canvas.cols {
                        let c = if ((x + (frame as usize / 2)) / 3) % 2 == 0 { Rgb::CRIMSON } else { Rgb::GOLD };
                        canvas.put_char(x, 0, '▀', c, None, true);
                        canvas.put_char(x, canvas.rows.saturating_sub(3), '▄', c, None, true);
                    }
                    if canvas.cols >= 64 {
                        draw_cascade_windows(canvas, 3, (canvas.rows / 2) as isize - 5, 40, 4, "STOP 0x000000ED", &[":(  UNMOUNTABLE_BOOT_VOLUME", "IllegalArgumentException"], Rgb::CRIMSON, Rgb::new(0, 24, 128), Rgb::WHITE);
                        draw_floating_window(canvas, (canvas.cols as isize - 40).max(6), (canvas.rows / 2) as isize - 2, 36, "SCP-079", &[":(){ :|:& };:", "SIGSEGV @ 0x0"], Rgb::GOLD, Rgb::new(28, 4, 10), Rgb::CRIMSON);
                    }
                    draw_soul_heart(canvas, (canvas.cols as isize - 13) / 2, (canvas.rows / 2) as isize - 9, (ms / 240) % 2 == 0);
                    let bar_w = canvas.cols.saturating_sub(16).max(10);
                    let hp_frac = (1.0 - ((ms - 125_330) as f32 / 8500.0)).clamp(0.05, 1.0);
                    let filled = (bar_w as f32 * hp_frac) as usize;
                    let bar = format!("[{}{}]", "█".repeat(filled), "░".repeat(bar_w.saturating_sub(filled)));
                    canvas.draw_text_centered(info_y, &bar, Rgb::CRIMSON, None, true);
                }
            }

            SceneId::ToggleTrance => {
                draw_fractal_bg(canvas, t * 0.85, true);
                draw_wave_3source(canvas, t * 1.3, Rgb::VIOLET, Rgb::CYAN);
                draw_maurer_rose(canvas, t * 1.1, 5.0, 97.0, Rgb::CYAN, Rgb::VIOLET);
                draw_rossler_attractor(canvas, t * 1.15, Rgb::GOLD.scale(0.7), Rgb::CYAN.scale(0.7));
                draw_halvorsen_attractor(canvas, t * 1.25, Rgb::MATRIX_GREEN.scale(0.65), Rgb::VIOLET.scale(0.65));
                draw_hopf_fibration(canvas, t * 1.2, Rgb::CYAN.scale(0.6), Rgb::CRIMSON.scale(0.6));
                draw_double_pendulum(canvas, t * 1.35);
                draw_lorenz(canvas, t, Rgb::CYAN.scale(0.65), Rgb::GOLD.scale(0.65));
                draw_aizawa_attractor(canvas, t * 1.2, Rgb::CRIMSON.scale(0.75), Rgb::GOLD.scale(0.75));
                draw_spark_fireworks(canvas, t * 1.2, Rgb::GOLD, Rgb::CRIMSON);
                self.fluid.render_particles(canvas, Rgb::VIOLET, Rgb::CRIMSON, true);
                glitch = beat_pulse * 0.48;
            }

            SceneId::ExecutionCount => {
                if ms < 158_790 && ((ms / 750) % 4 == 2) {
                    draw_bad_apple_apple(canvas, t * 2.0);
                } else {
                    draw_danmaku(canvas, t * 1.6, 20, Rgb::CRIMSON, Rgb::GOLD);
                    if (ms / 923) % 3 == 1 && canvas.cols >= 48 && !rick_2 {
                        draw_matrix_skull(canvas, 3, canvas.rows.saturating_sub(15) as isize, if (ms / 160) % 2 == 0 { Rgb::CRIMSON } else { Rgb::WHITE });
                    }
                }
                self.fire.render_bottom(canvas, (canvas.rows / 3).max(7));
                self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::GOLD, true);
                glitch = 0.88;

                for s_off in [0.0f32, 0.33, 0.66] {
                    let slash_prog = (t * 4.2 + s_off) % 1.0;
                    let x0 = canvas.px_w as f32 * (0.05 + 0.9 * slash_prog);
                    let x1 = canvas.px_w as f32 - x0;
                    canvas.draw_line(x0, 0.0, x1, canvas.px_h as f32, Rgb::WHITE);
                    canvas.draw_line(x0 + 2.0, 0.0, x1 + 2.0, canvas.px_h as f32, Rgb::CRIMSON);
                }

                let rm_targets = ["rm /lib/libc.so.6", "rm /etc/passwd", "rm /usr/bin/world.execute", "rm /dev/wired", "rm /proc/1/exe", "rm /sbin/init"];
                let idx0 = (ms / 160) as usize;
                let w_lines = [rm_targets[idx0 % rm_targets.len()], rm_targets[(idx0 + 1) % rm_targets.len()], rm_targets[(idx0 + 2) % rm_targets.len()]];
                if canvas.cols >= 52 && !rick_2 {
                    draw_floating_window(canvas, (canvas.cols as isize - 38).max(2), 1, 36, "rm -rf /*", &w_lines, Rgb::CRIMSON, Rgb::new(16, 2, 6), Rgb::GOLD);
                }

                if rick_2 && canvas.cols >= 40 && canvas.rows >= 14 {
                    draw_rick_astley(canvas, (canvas.cols as isize - 16) / 2, (canvas.rows as isize - 8) / 2, ms);
                } else if ms >= 158_790 && ms < 162_230 {
                    let (txt, style) = if ms < 159_230 {
                        ("1  EIN", BannerStyle::BlockNeon)
                    } else if ms < 159_660 {
                        ("2  DOS", BannerStyle::CyberSlant)
                    } else if ms < 160_080 {
                        ("3  TROIS", BannerStyle::HalfBlock3D)
                    } else if ms < 160_450 {
                        ("4  NE", BannerStyle::DoubleStroke)
                    } else if ms < 160_910 {
                        ("5  FEM", BannerStyle::SparkleStars)
                    } else if ms < 161_510 {
                        ("6  LIU", BannerStyle::CircuitBoard)
                    } else {
                        ("EXECUTION", BannerStyle::GlitchSlice)
                    };
                    draw_styled_banner(canvas, (canvas.rows / 2) as isize - 3, txt, style, Rgb::WHITE, Rgb::CRIMSON, 1);
                } else {
                    let v_idx = ((ms.saturating_sub(147_520)) / 923) as usize;
                    draw_exec_multilang_art(canvas, (canvas.rows / 2) as isize - 2, v_idx, ms);
                }
            }

            SceneId::AlgebraicLoveEnd => {
                if ms < 205_560 {
                    draw_phyllotaxis(canvas, t * 0.6, Rgb::CRIMSON.scale(0.35), Rgb::CYAN.scale(0.35));
                    draw_gravity_nbody(canvas, t, Rgb::CYAN.scale(0.7), Rgb::CRIMSON.scale(0.7));
                    draw_fourier_infinity(canvas, t, Rgb::CYAN.scale(0.55), Rgb::CRIMSON.scale(0.55));
                    draw_algebraic_heart(canvas, t, beat_pulse, Rgb::CRIMSON, Rgb::CYAN);
                    self.fluid.render_particles(canvas, Rgb::CRIMSON, Rgb::CYAN, true);
                    canvas.draw_text_centered(info_y, "(x²+y²-1)³ = x²y³    e^{iπ}+1=0", Rgb::GOLD, None, false);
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
                    draw_danmaku(canvas, t * 2.0, 22, Rgb::WHITE, Rgb::CRIMSON);
                    draw_styled_banner(canvas, (canvas.rows / 2) as isize - 3, "EXECUTION", BannerStyle::GlitchSlice, Rgb::WHITE, Rgb::CRIMSON, 2);
                    glitch = 0.94;
                } else if ms < 208_100 {
                    draw_crt_collapse(canvas, (ms - 206_850) as f32 / 1_250.0);
                } else {
                    canvas.clear(Rgb::new(1, 2, 4));
                    let cy = (canvas.rows / 2) as isize - 2;
                    canvas.draw_text_centered(cy - 1, "PXE-E61", Rgb::GOLD, None, false);
                    canvas.draw_text_centered(cy + 1, "OPERATING SYSTEM NOT FOUND", Rgb::WHITE, Some(Rgb::new(130, 10, 30)), true);
                    let cursor = if (ms / 380) % 2 == 0 { "me._" } else { "me. " };
                    canvas.draw_text_centered(cy + 3, cursor, Rgb::CYAN, None, true);
                }
            }
        }

        // Falling lyric letters splashing & swirling inside the live Navier-Stokes fluid!
        if !bad_apple_now && !rick_1 && !rick_2 && ms < 206_850 {
            self.fluid.render_glyphs(canvas);
            draw_edge_spectrum(canvas, ms, cue.energy, col_a, col_b);
            draw_fft_bars(canvas, ms, cue.energy, col_a, col_b);
        }

        // Per-word center ASCII banner rotating across ALL 16 BannerStyles
        let show_banner = match cue.scene {
            SceneId::BootPowerOn => true,
            SceneId::WorldExecuteDrop => true,
            SceneId::PolarityTimeTravel if ms >= 50_950 && ms < 54_740 => false,
            SceneId::TaxonomyOntology => false,
            SceneId::SoloRhythmShred => false,
            SceneId::ExecutionCount => false,
            SceneId::ChallengeIllegal if ms >= 125_330 => false,
            SceneId::AlgebraicLoveEnd if ms >= 205_560 => false,
            _ if bad_apple_now || rick_1 || rick_2 => false,
            _ => !cue.words.is_empty() || cue.keyword.is_some(),
        };

        if show_banner {
            let raw_banner = if let Some((_, _, slot)) = active_word_at(ms) {
                if slot.emph || cue.keyword.is_none() {
                    slot.text.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != ';')
                } else if let Some(kw) = cue.keyword {
                    let since = ms.saturating_sub(cue.start_ms);
                    if since > 1_100 { kw } else { slot.text.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != ';') }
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
                let style = BannerStyle::from_idx(cue.scene.index() * 3 + (cue.start_ms / 1100) as usize);
                draw_styled_banner(canvas, banner_y, raw_banner, style, banner_fg, col_a.scale(0.8), shift);
            }
        }

        canvas.apply_post_fx(!bad_apple_now && ms < 206_850, glitch, frame);
    }
}
