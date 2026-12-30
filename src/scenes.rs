use crate::canvas::{Canvas, Rgb};
use crate::lyrics::{active_word_at, LyricCue, SceneId, BPM};
use crate::math_art::{
    draw_3d_torus, draw_aizawa_attractor, draw_algebraic_heart, draw_at_field,
    draw_barnsley_fern, draw_bloch_sphere, draw_burning_ship_bg, draw_chladni, draw_crt_collapse,
    draw_danmaku, draw_double_pendulum, draw_double_slit, draw_dragon_curve, draw_edge_spectrum,
    draw_em_wave_3d, draw_fft_bars, draw_fourier_circle, draw_fourier_infinity,
    draw_fourier_wave_synth, draw_fractal_bg, draw_gravity_nbody, draw_halvorsen_attractor,
    draw_harmonograph, draw_hollow_purple, draw_hopf_fibration, draw_hyperspace_stars,
    draw_klein_bottle, draw_klein_mobius, draw_lain_powerlines, draw_lorenz, draw_magnetic_dipole,
    draw_maurer_rose, draw_newton_fractal_bg, draw_osu_gameplay, draw_phyllotaxis,
    draw_red_room_floor, draw_rossler_attractor, draw_rule110_strip, draw_sine_tangent,
    draw_spark_fireworks, draw_tesseract, draw_tron_grid, draw_voronoi_bg, GameOfLife, MatrixRain,
};
use crate::physics::FluidWorld;
use crate::shell_fs::ShellSandbox;
use crate::sprites::{
    draw_amiga_boing, draw_among_us, draw_analog_clock, draw_aperture_iris,
    draw_bad_apple_apple, draw_bongo_cat, draw_card_suit, draw_cascade_windows, draw_dino_jump,
    draw_dvd_bounce, draw_floating_window, draw_hal_eye, draw_hornet_mask, draw_kirby_bounce,
    draw_loss_minimal, draw_matrix_skull, draw_maxwell_spin, draw_mdr_grid,
    draw_meme_kaomoji_flash, draw_nixie_tube, draw_nyan_rainbow, draw_pacman_chase,
    draw_red_blue_pill, draw_rick_astley, draw_rubik_mini, draw_soul_heart, draw_tetris_mini,
    DoomFire,
};
use crate::typography::{draw_exec_multilang_art, draw_styled_banner, BannerStyle};

pub struct SceneEngine {
    pub fluid: FluidWorld,
    pub gol: GameOfLife,
    pub rain: MatrixRain,
    pub fire: DoomFire,
    last_beat: i64,
    last_word_start: u64,
    last_scene: Option<SceneId>,
    scene_enter_ms: u64,
    gol_acc: f32,
}

/// Magical orbiting sparkle dust giving scenes extra life without cluttering text
fn draw_magic_sparkles(canvas: &mut Canvas, t: f32, count: usize, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.56;
    let cy = canvas.px_h as f32 * 0.50;
    let rx = canvas.px_w as f32 * 0.36;
    let ry = canvas.px_h as f32 * 0.36;
    for i in 0..count {
        let fi = i as f32;
        let ang = fi * 2.39996 + t * (0.35 + (i % 4) as f32 * 0.12);
        let rad = 0.25 + 0.72 * ((t * 0.4 + fi * 0.31).sin() * 0.5 + 0.5);
        let px = cx + ang.cos() * rx * rad;
        let py = cy + ang.sin() * ry * rad;
        let twinkle = ((t * 5.0 + fi * 1.9).sin() * 0.5 + 0.5).powf(2.0);
        if twinkle > 0.35 {
            let c = col_a.lerp(col_b, (i % 5) as f32 / 4.0).scale(twinkle);
            canvas.plot_glow(px, py, c);
        }
    }
}

/// Darken a crisp readability plate behind the center ASCII banner so letters ALWAYS pop!
fn prepare_banner_plate(canvas: &mut Canvas, cy: isize, text_len: usize, height: isize) {
    let est_w = ((text_len * 6) + 6).min(canvas.cols) as isize;
    let x0 = (canvas.cols as isize - est_w) / 2;
    let x1 = x0 + est_w;
    canvas.dim_rect(x0, cy - 1, x1, cy + height, 0.22);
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
            last_scene: None,
            scene_enter_ms: 0,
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
        if self.last_scene != Some(cue.scene) {
            self.last_scene = Some(cue.scene);
            self.scene_enter_ms = ms;
        }

        let hue_shift = (t * 0.08) % 1.0;
        // Soft, deep background palettes so hero vectors, code editor, and banners stay RAZOR-SHARP!
        let (col_a, col_b, base_bg, you_alive, attraction) = match cue.scene {
            SceneId::BootPowerOn => (Rgb::CYAN, Rgb::MATRIX_GREEN, Rgb::new(2, 5, 10), true, 0.0),
            SceneId::WorldExecuteDrop => (Rgb::CYAN, Rgb::CRIMSON, Rgb::new(2, 4, 10), true, 0.35),
            SceneId::GeometryDim | SceneId::SineAndLimits => (
                Rgb::hsv(0.54 + hue_shift * 0.4, 0.85, 0.95),
                Rgb::hsv(0.78 + hue_shift * 0.4, 0.85, 0.95),
                Rgb::new(3, 4, 12),
                true,
                0.2,
            ),
            SceneId::PolarityTimeTravel => (Rgb::GOLD, Rgb::CYAN, Rgb::new(5, 4, 10), true, if ms >= 55_080 { 2.2 } else { 0.3 }),
            SceneId::ChorusOne => (Rgb::CRIMSON, Rgb::CYAN, Rgb::new(6, 3, 12), true, 0.7),
            SceneId::SoloRhythmShred => (Rgb::hsv(hue_shift, 0.9, 1.0), Rgb::hsv((hue_shift + 0.5) % 1.0, 0.9, 1.0), Rgb::new(4, 5, 14), true, 0.5),
            SceneId::TaxonomyOntology => (Rgb::MATRIX_GREEN, Rgb::VIOLET, Rgb::new(3, 7, 10), true, 0.3),
            SceneId::ToggleTrance => (Rgb::VIOLET, Rgb::CYAN, Rgb::new(7, 3, 14), true, 1.0),
            SceneId::VibrationComplete => (Rgb::CYAN, Rgb::GOLD, Rgb::new(3, 6, 12), true, 1.3),
            SceneId::YouHaveLeft => (Rgb::new(85, 125, 175), Rgb::new(45, 50, 75), Rgb::new(2, 3, 8), false, -0.3),
            SceneId::ChallengeIllegal => (Rgb::CRIMSON, Rgb::GOLD, Rgb::new(14, 2, 7), false, 0.3),
            SceneId::ExecutionCount => (Rgb::CRIMSON, Rgb::GOLD, if on_beat { Rgb::new(30, 3, 10) } else { Rgb::new(10, 2, 6) }, false, 1.8),
            SceneId::AlgebraicLoveEnd => (Rgb::CRIMSON, Rgb::CYAN, Rgb::new(5, 2, 10), false, 1.5),
        };

        // Calm, controlled fluid injection (never blows out contrast!)
        let orb1_x = 0.55 + (t * 1.5).cos() * 0.25;
        let orb1_y = 0.55 + (t * 1.9).sin() * 0.22;
        let orb2_x = 0.55 - (t * 1.5).cos() * 0.25;
        let orb2_y = 0.55 - (t * 1.9).sin() * 0.22;
        self.fluid.inject(orb1_x, orb1_y, -(t * 1.9).sin() * 1.1, (t * 1.5).cos() * 1.1, 0.26 * cue.energy, 0.0, 2);
        if you_alive {
            self.fluid.inject(orb2_x, orb2_y, (t * 1.9).sin() * 1.1, -(t * 1.5).cos() * 1.1, 0.0, 0.26 * cue.energy, 2);
        } else {
            self.fluid.clear_you_dye();
        }
        if on_beat && cue.energy > 0.62 {
            self.fluid.impulse_ring(0.58, 0.55, 1.3 * cue.energy, 0.4, if you_alive { 0.4 } else { 0.0 });
            self.fluid.drop_wave(0.58, 0.55, 1.5 * cue.energy);
        }

        // Spawn falling lyric letters strictly into the open lower-right fluid zone
        if let Some((_, _, slot)) = active_word_at(ms) {
            if slot.start_ms != self.last_word_start && ms < 206_850 {
                self.last_word_start = slot.start_ms;
                self.fluid.spawn_falling_word(slot.text, if slot.emph { Rgb::GOLD } else { col_a });
            }
        }

        self.fluid.step(dt, cue.energy * 0.8, attraction, you_alive);
        self.fluid.step_glyphs(dt);
        self.rain.step(dt, canvas.rows);
        self.gol_acc += dt;
        if self.gol_acc > 0.12 {
            self.gol_acc = 0.0;
            self.gol.step();
        }
        if cue.scene == SceneId::ExecutionCount {
            self.fire.step(0.95);
        }

        let wave_tint = match cue.scene {
            SceneId::VibrationComplete | SceneId::YouHaveLeft => Some(col_a.scale(0.6)),
            _ => None,
        };
        canvas.clear(base_bg);
        self.fluid.render_fluid_bg(canvas, col_a.scale(0.55), col_b.scale(0.55), base_bg, wave_tint);

        let info_y = canvas.rows.saturating_sub(4) as isize;
        let mut glitch = 0.0f32;
        let bad_apple_now = cue.scene == SceneId::ChorusOne && ms >= 66_170 && ms < 70_020;
        let rick_1 = cue.scene == SceneId::SoloRhythmShred && ms >= 91_440 && ms < 95_280;
        let rick_2 = cue.scene == SceneId::ExecutionCount && ms >= 169_610 && ms < 173_110;
        let pane_w = ShellSandbox::pane_width(canvas.cols, ms);
        let min_banner_y = if pane_w > 0 {
            if canvas.rows >= 26 { 14isize } else { 11isize }
        } else {
            2isize
        };

        // =========================================================================
        // ONE CLEAR HERO VISUAL + 1-2 SOFT BACKGROUND LAYERS PER BEAT!
        // =========================================================================
        match cue.scene {
            SceneId::BootPowerOn => {
                draw_tron_grid(canvas, t, Rgb::CYAN.scale(0.42));
                draw_lain_powerlines(canvas, t);
                if ms >= 9_750 {
                    let r = (canvas.px_h as f32 * 0.22).clamp(10.0, 26.0);
                    draw_aperture_iris(canvas, canvas.px_w as f32 * 0.62, canvas.px_h as f32 * 0.50, r, t, 0.3 + 0.45 * beat_pulse);
                } else if ms >= 5_160 && canvas.cols >= 60 {
                    draw_dvd_bounce(canvas, t);
                }
                if ms < 1_740 {
                    let y = canvas.px_h as f32 * 0.5;
                    let half = (ms as f32 / 1_740.0) * (canvas.px_w as f32 * 0.5);
                    canvas.draw_line(canvas.px_w as f32 * 0.5 - half, y, canvas.px_w as f32 * 0.5 + half, y, Rgb::WHITE);
                }
                draw_dino_jump(canvas, canvas.rows.saturating_sub(5) as isize, t);
                draw_rule110_strip(canvas, canvas.rows.saturating_sub(3), frame, Rgb::MATRIX_GREEN.scale(0.55));
                draw_magic_sparkles(canvas, t, 18, Rgb::CYAN, Rgb::MATRIX_GREEN);
            }

            SceneId::WorldExecuteDrop => {
                // UNMISTAKABLE, CRYSTAL-CLEAR HERO REVEAL OF `world.execute(me);`!
                self.rain.render(canvas, Rgb::WHITE.scale(0.55), Rgb::MATRIX_GREEN.scale(0.45), 3, frame);
                draw_3d_torus(canvas, t * 0.85, Rgb::CYAN.scale(0.48), Rgb::CRIMSON.scale(0.48));
                draw_magic_sparkles(canvas, t, 28, Rgb::CYAN, Rgb::GOLD);
                if ms >= 19_000 && canvas.cols >= 60 {
                    draw_hal_eye(
                        canvas,
                        canvas.px_w as f32 * 0.86,
                        canvas.px_h as f32 * 0.25,
                        (canvas.px_h as f32 * 0.13).clamp(7.0, 16.0),
                        t,
                    );
                }
                if ms >= 23_000 {
                    draw_red_blue_pill(canvas, (canvas.cols as isize * 3) / 4, canvas.rows.saturating_sub(7) as isize, t);
                }
                // Giant crystal-clear dark-plated `WORLD.EXECUTE(ME);` title card!
                let cy = ((canvas.rows / 2) as isize - 3).max(min_banner_y);
                let reveal_frac = ((ms.saturating_sub(14_780)) as f32 / 1_450.0).clamp(0.0, 1.0);
                let full_sig = "world.execute(me);";
                let typed = (reveal_frac * full_sig.len() as f32).ceil() as usize;
                let cur_sig = &full_sig[..typed.min(full_sig.len())];
                let big_word = if ms < 18_500 {
                    "EXECUTE"
                } else if ms < 22_000 {
                    "WORLD"
                } else if ms < 25_500 {
                    "EXECUTE(ME)"
                } else {
                    "RUNNING"
                };
                prepare_banner_plate(canvas, cy - 1, big_word.len(), 9);
                let style = if beat_pulse > 0.65 { BannerStyle::HalfBlock3D } else { BannerStyle::BlockNeon };
                draw_styled_banner(canvas, cy - 1, big_word, style, Rgb::CYAN.lerp(Rgb::WHITE, beat_pulse * 0.5), Rgb::CRIMSON, if beat_pulse > 0.78 { 1 } else { 0 });
                let cursor = if (ms / 240) % 2 == 0 { "█" } else { " " };
                let sig_line = format!("> {}{}", cur_sig, cursor);
                canvas.draw_text_centered(cy + 6, &sig_line, Rgb::GOLD, Some(Rgb::new(4, 7, 15)), true);
                glitch = if ms < 15_600 { 0.7 } else { beat_pulse * 0.2 };
            }

            SceneId::GeometryDim => {
                draw_voronoi_bg(canvas, t * 0.6);
                if ms < 31_100 {
                    let scale = (canvas.px_h as f32 * 0.34).min(canvas.px_w as f32 * 0.26);
                    draw_tesseract(canvas, t, scale, Rgb::CYAN, Rgb::VIOLET);
                } else if ms < 32_900 {
                    draw_klein_bottle(canvas, t, Rgb::CYAN, Rgb::VIOLET);
                } else if ms < 34_800 {
                    draw_fourier_wave_synth(canvas, t, (ms / 950) as usize, Rgb::CYAN, Rgb::GOLD);
                } else {
                    draw_maurer_rose(canvas, t, 6.0, 71.0, Rgb::CYAN, Rgb::CRIMSON);
                    draw_fourier_circle(canvas, t, Rgb::GOLD.scale(0.6), Rgb::CYAN.scale(0.6));
                }
                draw_magic_sparkles(canvas, t, 14, Rgb::CYAN, Rgb::VIOLET);
            }

            SceneId::SineAndLimits => {
                if ms >= 40_360 {
                    draw_fractal_bg(canvas, t - 40.36, false);
                    draw_hollow_purple(canvas, t);
                    draw_fourier_infinity(canvas, t, Rgb::GOLD.scale(0.75), Rgb::CYAN.scale(0.75));
                } else if ms >= 38_270 {
                    draw_double_slit(canvas, t, Rgb::CYAN.scale(0.6), Rgb::VIOLET.scale(0.6));
                    draw_sine_tangent(canvas, t, Rgb::CYAN, Rgb::GOLD);
                } else {
                    draw_dragon_curve(canvas, t, 9, Rgb::VIOLET, Rgb::CYAN);
                    draw_sine_tangent(canvas, t, Rgb::CYAN, Rgb::GOLD);
                }
            }

            SceneId::PolarityTimeTravel => {
                if ms < 47_270 {
                    draw_magnetic_dipole(canvas, t, Rgb::GOLD.scale(0.55), Rgb::CYAN.scale(0.55));
                    draw_em_wave_3d(canvas, t, Rgb::GOLD, Rgb::CYAN);
                } else if ms < 50_950 {
                    draw_hyperspace_stars(canvas, t * 1.4, 1.2, Rgb::CRIMSON.scale(0.75));
                    let cx = canvas.px_w as f32 * 0.55;
                    let cy = canvas.px_h as f32 * 0.5;
                    for arm in 0..3 {
                        for k in 0..150 {
                            let th = k as f32 * 0.12 - t * 6.0 + arm as f32 * 2.094;
                            let r = k as f32 * 0.45;
                            canvas.plot_px((cx + th.cos() * r).round() as i32, (cy + th.sin() * r * 0.85).round() as i32, Rgb::CRIMSON.lerp(Rgb::CYAN, k as f32 / 150.0));
                        }
                    }
                    draw_nyan_rainbow(canvas, canvas.rows.saturating_sub(8) as isize, t);
                    glitch = 0.35;
                } else if ms < 54_740 {
                    draw_hopf_fibration(canvas, t, Rgb::GOLD.scale(0.5), Rgb::CYAN.scale(0.5));
                    let era_str = if (ms / 260) % 2 == 0 { "0617 AD" } else { "3691 BC" };
                    let div = if (ms / 180) % 2 == 0 { "0.571024" } else { "1.048596" };
                    let era_y = ((canvas.rows / 2) as isize - 5).max(min_banner_y);
                    prepare_banner_plate(canvas, era_y, era_str.len(), 6);
                    draw_styled_banner(canvas, era_y, era_str, BannerStyle::HalfBlock3D, Rgb::GOLD, Rgb::new(90, 40, 10), 1);
                    draw_nixie_tube(canvas, (canvas.cols / 2) as isize, era_y + 7, div);
                } else {
                    draw_klein_mobius(canvas, t, Rgb::CYAN.scale(0.55), Rgb::CRIMSON.scale(0.55));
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
                } else {
                    if ms >= 70_020 {
                        draw_red_room_floor(canvas, t);
                    }
                    self.gol.render(canvas, Rgb::MATRIX_GREEN.scale(0.45));
                    draw_danmaku(canvas, t, 14, Rgb::CRIMSON.scale(0.8), Rgb::CYAN.scale(0.8));
                    draw_at_field(canvas, t, beat_pulse, Rgb::GOLD.scale(0.65));
                    if ms >= 70_020 {
                        let step = (canvas.cols / 8).max(4);
                        for x in (pane_w + 4..canvas.cols).step_by(step) {
                            for y in 0..canvas.rows {
                                canvas.put_char(x, y, '║', Rgb::new(130, 140, 170), None, false);
                            }
                        }
                    } else if canvas.cols >= 68 && canvas.rows >= 18 {
                        let card_idx = (ms / 462) as usize;
                        draw_card_suit(canvas, (canvas.cols - 9) as isize, (canvas.rows / 2) as isize - 2, card_idx, (card_idx % 4) + 2);
                        draw_pacman_chase(canvas, canvas.rows.saturating_sub(7) as isize, t);
                    }
                }
                glitch = beat_pulse * 0.28;
            }

            SceneId::TaxonomyOntology => {
                let cy = ((canvas.rows / 2) as isize - 2).max(min_banner_y);
                let cx = if pane_w > 0 { ((pane_w + canvas.cols) / 2) as isize } else { (canvas.cols / 2) as isize };
                if ms < 77_160 {
                    draw_barnsley_fern(canvas, t, Rgb::MATRIX_GREEN.scale(0.7));
                    let art = ["    _.-''''-._    ", "  .'  .----.  '.  ", " /  /        \\  \\ ", "|  |  C6H6O   |  |", " \\  \\        /  / ", "  '._'------'_.'  "];
                    for (i, ln) in art.iter().enumerate() {
                        canvas.draw_text(cx - 9, cy - 2 + i as isize, ln, Rgb::VIOLET, Some(Rgb::new(4, 3, 10)), i == 3);
                    }
                } else if ms < 80_930 {
                    draw_phyllotaxis(canvas, t, Rgb::CRIMSON.scale(0.7), Rgb::MATRIX_GREEN.scale(0.7));
                    let art = ["    .\\ | /.      ", " .-'--^^^--'-.   ", "/   o     o   \\  ", "|   C40H56    |  ", " \\           /   ", "  '---------'    "];
                    for (i, ln) in art.iter().enumerate() {
                        canvas.draw_text(cx - 8, cy - 2 + i as isize, ln, Rgb::CRIMSON, Some(Rgb::new(6, 3, 10)), i == 3);
                    }
                } else if ms < 84_600 {
                    let alive = (ms / 380) % 2 == 0;
                    canvas.draw_text(cx - 14, cy - 2, "┌─── |ψ⟩ = (|1⟩+|0⟩)/√2 ───┐", Rgb::CYAN, Some(Rgb::new(4, 8, 16)), true);
                    canvas.draw_text(cx - 14, cy - 1, "│         /\\_/\\            │", Rgb::GOLD, Some(Rgb::new(4, 8, 16)), true);
                    canvas.draw_text(cx - 14, cy, if alive { "│        ( o.o )           │" } else { "│        ( x.x )           │" }, Rgb::GOLD, Some(Rgb::new(4, 8, 16)), true);
                    canvas.draw_text(cx - 14, cy + 1, "│         > ^ <            │", Rgb::GOLD, Some(Rgb::new(4, 8, 16)), false);
                    canvas.draw_text(cx - 14, cy + 2, "└──────────────────────────┘", Rgb::CYAN, Some(Rgb::new(4, 8, 16)), true);
                    if canvas.cols >= 68 {
                        draw_maxwell_spin(canvas, (canvas.cols - 12) as isize, (canvas.rows - 8) as isize, t);
                    }
                } else {
                    draw_mdr_grid(canvas, t);
                    if canvas.cols >= 74 {
                        draw_rubik_mini(canvas, (canvas.cols - 14) as isize, (canvas.rows - 8) as isize, t);
                        draw_loss_minimal(canvas, (canvas.cols - 22) as isize, (canvas.rows - 8) as isize, Rgb::WHITE.scale(0.55));
                    }
                    canvas.draw_text(cx - 15, cy, "∀x [ God(x) ↔ ¬Provable(¬x) ]", Rgb::WHITE, Some(Rgb::new(8, 12, 24)), true);
                }
            }

            SceneId::SoloRhythmShred => {
                if rick_1 {
                    draw_red_room_floor(canvas, t * 0.8);
                    draw_osu_gameplay(canvas, ms, t, BPM);
                    draw_rick_astley(canvas, (canvas.cols as isize - 16) / 2, ((canvas.rows as isize / 4) - 2).max(2), ms);
                } else {
                    draw_3d_torus(canvas, t * 0.8, Rgb::hsv(hue_shift, 0.8, 0.35), Rgb::CYAN.scale(0.32));
                    draw_osu_gameplay(canvas, ms, t, BPM);
                    if ms >= 96_000 && canvas.cols >= 68 {
                        draw_amiga_boing(canvas, t);
                    }
                    if canvas.cols >= 104 && canvas.rows >= 26 {
                        draw_tetris_mini(canvas, (canvas.cols - 22) as isize, 10, t);
                        draw_bongo_cat(canvas, (canvas.cols - 18) as isize, (canvas.rows - 9) as isize, ms);
                        draw_kirby_bounce(canvas, 4, (canvas.rows - 9) as isize, t);
                    }
                    if canvas.cols >= 68 && canvas.rows >= 18 {
                        draw_analog_clock(canvas, canvas.px_w as f32 * 0.88, canvas.px_h as f32 * 0.22, (canvas.px_h as f32 * 0.11).clamp(6.0, 15.0), t, Rgb::MATRIX_GREEN);
                    }
                }
            }

            SceneId::VibrationComplete => {
                draw_chladni(canvas, t, Rgb::CYAN.scale(0.55), Rgb::GOLD.scale(0.55));
                self.fluid.render_particles(canvas, Rgb::CYAN.scale(0.65), Rgb::GOLD.scale(0.65), true);
                draw_bloch_sphere(canvas, t);
                draw_harmonograph(canvas, t, Rgb::GOLD.scale(0.55), Rgb::CYAN.scale(0.55));
                canvas.draw_text_centered(info_y, "|ψ⟩ = cos(θ/2)|0⟩ + e^{iφ}sin(θ/2)|1⟩", Rgb::GOLD, Some(Rgb::new(4, 8, 16)), true);
            }

            SceneId::YouHaveLeft => {
                self.rain.render(canvas, Rgb::new(130, 165, 210), Rgb::new(40, 58, 86), 3, frame);
                let cx = if pane_w > 0 { ((pane_w + canvas.cols) / 2) as isize } else { (canvas.cols / 2) as isize };
                let cy = (canvas.rows / 2) as isize - 1;
                canvas.draw_text(cx - 12, cy - 1, "world.removeThing(you);", Rgb::WHITE, Some(Rgb::new(10, 6, 12)), false);
                canvas.draw_text(cx - 14, cy, "ENOENT: you.chr [0xDEADBEEF]", Rgb::CRIMSON, Some(Rgb::new(10, 6, 12)), true);
                if canvas.cols >= 50 && canvas.rows >= 16 {
                    canvas.draw_line(canvas.px_w as f32 * 0.68, 0.0, canvas.px_w as f32, canvas.px_h as f32 * 0.72, Rgb::WHITE.scale(0.45));
                    draw_hornet_mask(canvas, (canvas.cols - 20) as isize, (canvas.rows - 12) as isize);
                    draw_among_us(canvas, (pane_w + 4) as isize + ((t * 5.0) as isize % 18), (canvas.rows - 10) as isize, t);
                }
            }

            SceneId::ChallengeIllegal => {
                draw_newton_fractal_bg(canvas, t);
                if ms < 125_330 {
                    if canvas.cols >= 74 {
                        draw_cascade_windows(canvas, (pane_w + 4) as isize, (canvas.rows / 2) as isize - 4, 38, 3, "GC.sweep()", &["0xDEADBEEF", "free()"], Rgb::VIOLET, Rgb::new(14, 6, 20), Rgb::GOLD);
                    }
                    draw_soul_heart(canvas, (canvas.cols as isize - 13) / 2, (canvas.rows / 2) as isize + 4, false);
                } else {
                    draw_burning_ship_bg(canvas, t);
                    if (ms / 900) % 3 == 0 {
                        for y in 0..canvas.rows {
                            for x in 0..canvas.cols {
                                canvas.set_bg(x, y, Rgb::new(0, 24, 128));
                            }
                        }
                    }
                    glitch = 0.65;
                    if (ms / 700) % 4 == 0 {
                        draw_meme_kaomoji_flash(canvas, (canvas.rows / 2) as isize + 6, (ms / 350) as usize);
                    }
                    if canvas.cols >= 84 {
                        draw_cascade_windows(canvas, (pane_w + 3) as isize, (canvas.rows / 2) as isize - 3, 36, 2, "STOP 0x000000ED", &[":( UNMOUNTABLE_BOOT_VOLUME", "IllegalArgumentException"], Rgb::CRIMSON, Rgb::new(0, 24, 128), Rgb::WHITE);
                        draw_floating_window(canvas, (canvas.cols as isize - 38).max(pane_w as isize + 4), (canvas.rows / 2) as isize - 1, 35, "SCP-079", &[":(){ :|:& };:", "SIGSEGV @ 0x0"], Rgb::GOLD, Rgb::new(28, 4, 10), Rgb::CRIMSON);
                    }
                    draw_soul_heart(canvas, (canvas.cols as isize - 13) / 2, (canvas.rows / 2) as isize - 9, (ms / 240) % 2 == 0);
                    let bar_w = canvas.cols.saturating_sub(24).max(12);
                    let hp_frac = (1.0 - ((ms - 125_330) as f32 / 8500.0)).clamp(0.05, 1.0);
                    let filled = (bar_w as f32 * hp_frac) as usize;
                    let bar = format!("[{}{}]", "█".repeat(filled), "░".repeat(bar_w.saturating_sub(filled)));
                    canvas.draw_text_centered(info_y, &bar, Rgb::CRIMSON, Some(Rgb::new(8, 2, 4)), true);
                }
            }

            SceneId::ToggleTrance => {
                // Spotlight ONE hero chaos attractor at a time over soft Julia fractal (crystal clear!)
                draw_fractal_bg(canvas, t * 0.7, true);
                let sub = ((ms.saturating_sub(133_900)) / 2700) % 5;
                match sub {
                    0 => draw_double_pendulum(canvas, t * 1.35),
                    1 => draw_lorenz(canvas, t * 1.2, Rgb::CYAN, Rgb::GOLD),
                    2 => draw_aizawa_attractor(canvas, t * 1.2, Rgb::CRIMSON, Rgb::GOLD),
                    3 => draw_rossler_attractor(canvas, t * 1.2, Rgb::GOLD, Rgb::CYAN),
                    _ => draw_halvorsen_attractor(canvas, t * 1.25, Rgb::MATRIX_GREEN, Rgb::VIOLET),
                }
                draw_spark_fireworks(canvas, t * 1.1, Rgb::GOLD, Rgb::CRIMSON);
                glitch = beat_pulse * 0.3;
            }

            SceneId::ExecutionCount => {
                if ms < 158_790 && ((ms / 750) % 4 == 2) {
                    draw_bad_apple_apple(canvas, t * 2.0);
                } else {
                    draw_danmaku(canvas, t * 1.4, 16, Rgb::CRIMSON.scale(0.65), Rgb::GOLD.scale(0.65));
                    if (ms / 923) % 3 == 1 && canvas.cols >= 52 && !rick_2 {
                        draw_matrix_skull(canvas, (canvas.cols - 18) as isize, canvas.rows.saturating_sub(14) as isize, if (ms / 160) % 2 == 0 { Rgb::CRIMSON } else { Rgb::WHITE });
                    }
                }
                self.fire.render_bottom(canvas, (canvas.rows / 3).max(6));
                glitch = 0.65;

                // Clean crimson slash streaks
                for s_off in [0.0f32, 0.5] {
                    let slash_prog = (t * 4.0 + s_off) % 1.0;
                    let x0 = canvas.px_w as f32 * (0.1 + 0.8 * slash_prog);
                    canvas.draw_line(x0, 0.0, canvas.px_w as f32 - x0, canvas.px_h as f32, Rgb::CRIMSON.lerp(Rgb::WHITE, 0.5));
                }

                let cy = ((canvas.rows / 2) as isize - 2).max(min_banner_y);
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
                    prepare_banner_plate(canvas, cy - 1, txt.len(), 7);
                    draw_styled_banner(canvas, cy - 1, txt, style, Rgb::WHITE, Rgb::CRIMSON, 1);
                } else {
                    prepare_banner_plate(canvas, cy - 2, 11, 9);
                    let v_idx = ((ms.saturating_sub(147_520)) / 923) as usize;
                    draw_exec_multilang_art(canvas, cy, v_idx, ms);
                }
            }

            SceneId::AlgebraicLoveEnd => {
                if ms < 205_560 {
                    draw_gravity_nbody(canvas, t, Rgb::CYAN.scale(0.6), Rgb::CRIMSON.scale(0.6));
                    draw_algebraic_heart(canvas, t, beat_pulse, Rgb::CRIMSON, Rgb::CYAN);
                    draw_magic_sparkles(canvas, t, 20, Rgb::CRIMSON, Rgb::CYAN);
                    canvas.draw_text_centered(info_y, "(x²+y²-1)³ = x²y³    e^{iπ}+1=0", Rgb::GOLD, Some(Rgb::new(4, 2, 8)), false);
                    if ms >= 189_260 && ms < 193_460 {
                        let step = (canvas.cols / 10).max(5);
                        for x in (pane_w + 4..canvas.cols).step_by(step) {
                            for y in 0..canvas.rows {
                                canvas.put_char(x, y, '│', Rgb::new(80, 100, 140), None, false);
                            }
                        }
                        glitch = 0.35;
                    }
                } else if ms < 206_850 {
                    draw_danmaku(canvas, t * 2.0, 20, Rgb::WHITE, Rgb::CRIMSON);
                    let end_y = ((canvas.rows / 2) as isize - 3).max(min_banner_y);
                    prepare_banner_plate(canvas, end_y, 9, 7);
                    draw_styled_banner(canvas, end_y, "EXECUTION", BannerStyle::GlitchSlice, Rgb::WHITE, Rgb::CRIMSON, 2);
                    glitch = 0.85;
                } else if ms < 208_100 {
                    draw_crt_collapse(canvas, (ms - 206_850) as f32 / 1_250.0);
                } else {
                    canvas.clear(Rgb::new(1, 2, 4));
                    let cy = ((canvas.rows / 2) as isize - 2).max(min_banner_y);
                    canvas.draw_text_centered(cy - 1, "PXE-E61", Rgb::GOLD, None, false);
                    canvas.draw_text_centered(cy + 1, "OPERATING SYSTEM NOT FOUND", Rgb::WHITE, Some(Rgb::new(130, 10, 30)), true);
                    let cursor = if (ms / 380) % 2 == 0 { "me._" } else { "me. " };
                    canvas.draw_text_centered(cy + 3, cursor, Rgb::CYAN, None, true);
                }
            }
        }

        // Falling lyric letters splashing into lower open fluid + subtle spectrum rails
        if !bad_apple_now && !rick_1 && !rick_2 && ms < 206_850 {
            self.fluid.render_glyphs(canvas);
            draw_edge_spectrum(canvas, ms, cue.energy, col_a, col_b);
            draw_fft_bars(canvas, ms, cue.energy, col_a, col_b);
        }

        // Clean dark-backed per-word ASCII banner (suppressed on WorldExecuteDrop where our hero title shines!)
        let show_banner = match cue.scene {
            SceneId::BootPowerOn => true,
            SceneId::WorldExecuteDrop => false,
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
                    if ms.saturating_sub(cue.start_ms) > 1_100 { kw } else { slot.text.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != ';') }
                } else {
                    slot.text
                }
            } else {
                cue.keyword.unwrap_or("")
            };

            if !raw_banner.is_empty() {
                let banner_y = ((canvas.rows / 2) as isize - 2).max(min_banner_y);
                prepare_banner_plate(canvas, banner_y, raw_banner.len(), 6);
                let banner_fg = Rgb::hsv((t * 0.22) % 1.0, 0.48, 1.0);
                let shift = if beat_pulse > 0.78 { 1 } else { 0 };
                let style = BannerStyle::from_idx(cue.scene.index() * 3 + (cue.start_ms / 1100) as usize);
                draw_styled_banner(canvas, banner_y, raw_banner, style, banner_fg, col_a.scale(0.85), shift);
            }
        }

        // Subtle scene-entry magic glow decay (first 160ms of each scene)
        let since_scene = ms.saturating_sub(self.scene_enter_ms);
        if since_scene < 160 && ms < 206_850 && !bad_apple_now {
            let flash = (1.0 - since_scene as f32 / 160.0) * 0.22;
            let tint = col_a.scale(flash);
            for y in 0..canvas.rows {
                for x in 0..canvas.cols {
                    canvas.add_bg(x, y, tint);
                }
            }
        }

        canvas.apply_post_fx(!bad_apple_now && ms < 206_850, glitch, frame);
    }
}
