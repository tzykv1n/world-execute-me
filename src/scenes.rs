use crate::canvas::{Canvas, Rgb};
use crate::lyrics::{active_word_at, LyricCue, SceneId, BPM};
use crate::math_art::{
    draw_3d_torus, draw_aizawa_attractor, draw_algebraic_heart, draw_chladni, draw_crt_collapse,
    draw_danmaku, draw_double_pendulum, draw_edge_spectrum, draw_fft_bars, draw_fractal_bg,
    draw_halvorsen_attractor, draw_lorenz, draw_osu_gameplay, draw_red_room_floor,
    draw_rossler_attractor, draw_spark_fireworks, draw_tron_grid, GameOfLife, MatrixRain,
};
use crate::physics::FluidWorld;
use crate::shell_fs::ShellSandbox;
use crate::song_visuals::{
    draw_ac_dc_switch, draw_am_pm_arc, draw_blinded_eye, draw_boss_deity_vs_illegal,
    draw_chess_pieces, draw_circle_unroll, draw_completion_arcs, draw_cracked_heart,
    draw_dim_morph, draw_dizzy_spiral, draw_eggplant_braille, draw_erase_fragments,
    draw_free_vs_trapped, draw_gender_glyph, draw_ghost_reach, draw_god_proof,
    draw_happy_face_pulse, draw_infinity_asymptote, draw_isolation_fade, draw_object_creation,
    draw_parameter_bars, draw_phasor_sine_tangent, draw_point_cloud, draw_power_switch,
    draw_prison_bars_slam, draw_protection_shield, draw_role_swap, draw_simulation_cage,
    draw_study_and_questions, draw_synapse_gauge, draw_tabby_cat_braille, draw_tomato_braille,
    draw_trance_mandala, draw_union_orbits, draw_wireframe_globe,
};
use crate::sprites::{
    draw_aperture_iris, draw_bad_apple_apple, draw_dino_once, draw_floating_window, draw_hal_eye,
    draw_invader_once, draw_konami_flash, draw_matrix_skull, draw_nixie_tube, draw_nyan_once,
    draw_pacman_cars_once, draw_red_blue_pill, draw_rm_french_pack, draw_twitch_chat,
    draw_youtube_bar, DoomFire,
};
use crate::typography::{
    draw_exec_multilang_art_at, draw_styled_banner_at, BannerStyle,
};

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

/// Pick a non-overlapping horizontal center strictly inside the open stage (`pane_w..cols`).
fn stage_x_slot(cols: usize, pane_w: usize, slot: usize) -> isize {
    let left = (pane_w + 6).min(cols.saturating_sub(6)) as isize;
    let right = cols.saturating_sub(8) as isize;
    let span = (right - left).max(1);
    let frac = match slot % 5 {
        0 => 0.48,
        1 => 0.66,
        2 => 0.34,
        3 => 0.60,
        _ => 0.40,
    };
    left + (span as f32 * frac) as isize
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
        let bad_apple_now = cue.scene == SceneId::ChorusOne && ms >= 67_990 && ms < 70_020;
        let pane_w = ShellSandbox::pane_width(canvas.cols, ms);
        let min_banner_y = if pane_w > 0 {
            (ShellSandbox::pane_height(canvas.rows) + 1) as isize
        } else {
            2isize
        };

        // =========================================================================
        // SONG-ACCURATE HERO VISUAL PER LYRIC BEAT (zero generic filler!)
        // =========================================================================
        let frac = |a: u64, b: u64| -> f32 {
            ((ms.saturating_sub(a)) as f32 / (b.saturating_sub(a)).max(1) as f32).clamp(0.0, 1.0)
        };
        match cue.scene {
            SceneId::BootPowerOn => {
                draw_tron_grid(canvas, t, Rgb::CYAN.scale(0.30));
                if ms < 1_330 {
                    draw_power_switch(canvas, pane_w, t, frac(0, 1_330));
                } else if ms < 3_580 {
                    draw_protection_shield(canvas, pane_w, t, frac(1_330, 3_580));
                } else if ms < 5_160 {
                    draw_chess_pieces(canvas, pane_w, t, frac(3_580, 5_160));
                } else if ms < 7_190 {
                    draw_object_creation(canvas, pane_w, t, frac(5_160, 7_190));
                } else if ms < 9_750 {
                    draw_parameter_bars(canvas, pane_w, t, frac(7_190, 9_750));
                } else if ms < 10_900 {
                    let r = (canvas.px_h as f32 * 0.24).clamp(10.0, 28.0);
                    let cx = if pane_w > 0 && canvas.cols >= 92 { (pane_w + canvas.cols) as f32 } else { canvas.cols as f32 };
                    draw_aperture_iris(canvas, cx, canvas.px_h as f32 * 0.44, r, t, frac(9_750, 10_900));
                } else if ms < 12_470 {
                    draw_wireframe_globe(canvas, pane_w, t, frac(10_900, 12_470), 0.15);
                } else {
                    draw_wireframe_globe(canvas, pane_w, t, 1.0, frac(12_470, 14_780));
                }
                // Brief single-pass Chrome Dino sprint along bottom floor (plays once & exits!)
                if ms >= 1_500 && ms < 3_500 {
                    draw_dino_once(canvas, canvas.rows.saturating_sub(4) as isize, frac(1_500, 3_500));
                }
                draw_magic_sparkles(canvas, t, 12, Rgb::CYAN, Rgb::MATRIX_GREEN);
            }

            SceneId::WorldExecuteDrop => {
                // UNMISTAKABLE, TRANSPARENT NEON `world.execute(me);` jumping dynamically around open stage!
                self.rain.render(canvas, Rgb::WHITE.scale(0.50), Rgb::MATRIX_GREEN.scale(0.42), 3, frame);
                draw_3d_torus(canvas, t * 0.85, Rgb::CYAN.scale(0.42), Rgb::CRIMSON.scale(0.42));
                draw_magic_sparkles(canvas, t, 26, Rgb::CYAN, Rgb::GOLD);
                if ms >= 19_000 && canvas.cols >= 60 {
                    draw_hal_eye(
                        canvas,
                        canvas.px_w as f32 * 0.86,
                        canvas.px_h as f32 * 0.25,
                        (canvas.px_h as f32 * 0.13).clamp(7.0, 16.0),
                        t,
                    );
                }
                if ms >= 23_000 && ms < 26_500 {
                    draw_red_blue_pill(canvas, (canvas.cols as isize * 3) / 4, canvas.rows.saturating_sub(7) as isize, t);
                }
                if ms >= 15_200 && ms < 18_200 {
                    draw_konami_flash(canvas, (pane_w + 4) as isize, canvas.rows.saturating_sub(4) as isize, frac(15_200, 18_200));
                }
                if ms >= 22_000 && ms < 29_000 && canvas.cols >= 84 {
                    let yt_w = 40usize.min(canvas.cols.saturating_sub(pane_w + 6));
                    draw_youtube_bar(canvas, (canvas.cols - yt_w - 2) as isize, canvas.rows.saturating_sub(5) as isize, yt_w, ms, ms as f32 / 212_000.0);
                }
                let phase = if ms < 18_500 { 0 } else if ms < 22_000 { 1 } else if ms < 25_500 { 2 } else { 3 };
                let big_word = match phase {
                    0 => "EXECUTE",
                    1 => "WORLD",
                    2 => "EXECUTE(ME)",
                    _ => "RUNNING",
                };
                let cx = stage_x_slot(canvas.cols, pane_w, phase);
                let cy = match phase {
                    0 => ((canvas.rows as f32 * 0.38) as isize).max(min_banner_y),
                    1 => ((canvas.rows as f32 * 0.50) as isize).max(min_banner_y),
                    2 => ((canvas.rows as f32 * 0.42) as isize).max(min_banner_y),
                    _ => ((canvas.rows as f32 * 0.56) as isize).max(min_banner_y),
                };
                let reveal_frac = ((ms.saturating_sub(14_780)) as f32 / 1_450.0).clamp(0.0, 1.0);
                let full_sig = "world.execute(me);";
                let typed = (reveal_frac * full_sig.len() as f32).ceil() as usize;
                let cur_sig = &full_sig[..typed.min(full_sig.len())];
                let style = if beat_pulse > 0.65 { BannerStyle::HalfBlock3D } else { BannerStyle::BlockNeon };
                draw_styled_banner_at(canvas, cx, cy - 1, big_word, style, Rgb::CYAN.lerp(Rgb::WHITE, beat_pulse * 0.5), Rgb::CRIMSON, if beat_pulse > 0.78 { 1 } else { 0 });
                let cursor = if (ms / 240) % 2 == 0 { "█" } else { " " };
                let sig_line = format!("> {}{}", cur_sig, cursor);
                canvas.draw_text((cx - sig_line.len() as isize / 2).max(pane_w as isize + 2), cy + 5, &sig_line, Rgb::GOLD, None, true);
                glitch = if ms < 15_600 { 0.65 } else { beat_pulse * 0.18 };
            }

            SceneId::GeometryDim => {
                if ms < 30_890 {
                    // "If I'm a set of points"
                    draw_point_cloud(canvas, pane_w, t);
                } else if ms < 33_010 {
                    // "Then I will give you my dimension" (0D -> 1D -> 2D -> 3D -> 4D!)
                    draw_dim_morph(canvas, pane_w, t, frac(30_890, 33_010));
                } else if ms < 34_540 {
                    // "If I'm a circle"
                    draw_circle_unroll(canvas, pane_w, t, 0.0);
                } else {
                    // "Then I will give you my circumference" (circle literally unrolls 2πr!)
                    draw_circle_unroll(canvas, pane_w, t, frac(34_540, 36_770));
                }
                draw_magic_sparkles(canvas, t, 10, Rgb::CYAN, Rgb::VIOLET);
            }

            SceneId::SineAndLimits => {
                if ms < 38_270 {
                    // "If I'm a sine wave"
                    draw_phasor_sine_tangent(canvas, pane_w, t, false);
                } else if ms < 40_360 {
                    // "Then you can sit on all my tangents"
                    draw_phasor_sine_tangent(canvas, pane_w, t, true);
                } else if ms < 41_920 {
                    // "If I approach infinity"
                    draw_infinity_asymptote(canvas, pane_w, t, false);
                } else {
                    // "Then you can be my limitations"
                    draw_infinity_asymptote(canvas, pane_w, t, true);
                }
            }

            SceneId::PolarityTimeTravel => {
                if ms < 46_300 {
                    // "Switch my current / To AC"
                    draw_ac_dc_switch(canvas, pane_w, t, false);
                } else if ms < 47_270 {
                    // "to DC"
                    draw_ac_dc_switch(canvas, pane_w, t, true);
                } else if ms < 49_110 {
                    // "And then blind my vision"
                    draw_blinded_eye(canvas, pane_w, t, frac(47_270, 49_110));
                    glitch = 0.25;
                } else if ms < 50_950 {
                    // "So dizzy, so dizzy" + brief single-pass Nyan Cat streak (once & exits!)
                    draw_dizzy_spiral(canvas, pane_w, t);
                    if ms < 50_750 {
                        draw_nyan_once(canvas, canvas.rows.saturating_sub(7) as isize, frac(49_110, 50_750));
                    }
                    glitch = 0.32;
                } else if ms < 54_740 {
                    // "Oh, we can travel / To AD, to BC" (transparent moving neon banner!)
                    let is_bc = ms >= 53_770 || (ms < 52_990 && (ms / 340) % 2 == 1);
                    let era_str = if is_bc { "3691 BC" } else { "0617 AD" };
                    let div = if is_bc { "1.048596" } else { "0.571024" };
                    let era_x = stage_x_slot(canvas.cols, pane_w, if is_bc { 1 } else { 2 });
                    let era_y = ((canvas.rows / 2) as isize - 4).max(min_banner_y);
                    draw_styled_banner_at(canvas, era_x, era_y, era_str, BannerStyle::HalfBlock3D, Rgb::GOLD, Rgb::new(90, 40, 10), 1);
                    draw_nixie_tube(canvas, era_x, era_y + 7, div);
                } else if ms < 56_790 {
                    // "And we can unite"
                    draw_union_orbits(canvas, pane_w, t, frac(54_740, 56_790), false);
                } else {
                    // "So deeply, so deeply"
                    draw_union_orbits(canvas, pane_w, t, frac(56_790, 58_650), true);
                }
            }

            SceneId::ChorusOne => {
                if bad_apple_now {
                    // "I will run the execution" -> hard cut to Bad Apple!!
                    draw_bad_apple_apple(canvas, t);
                } else if ms < 62_410 {
                    // "If I can give you all the stimulations" + PLAY-ONCE Pac-Man chased by cars -> chases BLUE cars!
                    self.gol.render(canvas, Rgb::MATRIX_GREEN.scale(0.32));
                    draw_synapse_gauge(canvas, pane_w, t, frac(58_650, 62_410), false);
                    draw_danmaku(canvas, t, 10, Rgb::CRIMSON.scale(0.55), Rgb::CYAN.scale(0.55));
                } else if ms < 66_170 {
                    // "Then I can be your only satisfaction"
                    draw_synapse_gauge(canvas, pane_w, t, frac(62_410, 66_170), true);
                } else if ms < 67_990 {
                    // "If I can make you happy"
                    draw_happy_face_pulse(canvas, pane_w, t);
                } else {
                    // "Though we are trapped in this strange, strange simulation"
                    draw_red_room_floor(canvas, t);
                    draw_simulation_cage(canvas, pane_w, t, frac(70_020, 73_530));
                }
                // Snappy single-pass Pac-Man chased by ghost-CARS -> pellet -> blue cars flee -> CHERRY +100!
                if !bad_apple_now && ms >= 59_200 && ms < 63_600 {
                    draw_pacman_cars_once(canvas, canvas.rows.saturating_sub(7) as isize, frac(59_200, 63_600));
                }
                // Live scrolling Twitch chat cameo on the far right rail!
                if !bad_apple_now && ms >= 60_000 && ms < 65_900 && canvas.cols >= 100 && canvas.rows >= 24 {
                    draw_twitch_chat(canvas, (canvas.cols - 26) as isize, 2, 25, 10, ms);
                }
                glitch = beat_pulse * 0.24;
            }

            SceneId::TaxonomyOntology => {
                if ms < 77_160 {
                    // "If I'm an eggplant / Then I will give you my nutrients"
                    draw_eggplant_braille(canvas, pane_w, t, ms >= 75_290);
                } else if ms < 80_930 {
                    // "If I'm a tomato / Then I will give you antioxidants"
                    draw_tomato_braille(canvas, pane_w, t, ms >= 78_930);
                } else if ms < 84_600 {
                    // "If I'm a tabby cat / Then I will purr for your enjoyment"
                    draw_tabby_cat_braille(canvas, pane_w, t, ms >= 82_560);
                } else {
                    // "If I'm the only God / Then you're the proof of my existence"
                    draw_god_proof(canvas, pane_w, t, ms >= 86_210);
                }
            }

            SceneId::SoloRhythmShred => {
                // Rick Astley now shines in his own dedicated iconic right-rail subshell popup!
                if ms < 91_440 {
                    draw_osu_gameplay(canvas, ms, t, BPM);
                    draw_gender_glyph(canvas, pane_w, t, ms >= 90_650);
                } else if ms < 95_280 {
                    draw_am_pm_arc(canvas, pane_w, t, ms >= 94_340);
                } else if ms < 98_930 {
                    draw_osu_gameplay(canvas, ms, t, BPM);
                    draw_role_swap(canvas, pane_w, t, ms >= 98_080);
                    if ms < 97_600 {
                        draw_invader_once(canvas, canvas.rows.saturating_sub(7) as isize, frac(95_280, 97_600), Rgb::MATRIX_GREEN);
                    }
                } else {
                    draw_trance_mandala(canvas, pane_w, t);
                    draw_osu_gameplay(canvas, ms, t, BPM);
                }
            }

            SceneId::VibrationComplete => {
                if ms < 106_840 {
                    // "If I can feel your vibrations"
                    draw_chladni(canvas, t, Rgb::CYAN.scale(0.65), Rgb::GOLD.scale(0.65));
                    self.fluid.render_particles(canvas, Rgb::CYAN.scale(0.65), Rgb::GOLD.scale(0.65), true);
                } else {
                    // "Then I can finally be completion"
                    draw_chladni(canvas, t, Rgb::CYAN.scale(0.28), Rgb::GOLD.scale(0.28));
                    draw_completion_arcs(canvas, pane_w, t, frac(106_840, 110_400));
                }
            }

            SceneId::YouHaveLeft => {
                // "Though you have left (x5) / You have left me in isolation"
                self.rain.render(canvas, Rgb::new(110, 145, 195), Rgb::new(35, 52, 78), 4, frame);
                let left_count = match ms {
                    0..=111_980 => 1,
                    111_981..=112_890 => 2,
                    112_891..=113_750 => 3,
                    113_751..=114_750 => 4,
                    114_751..=115_600 => 5,
                    _ => 6,
                };
                draw_isolation_fade(canvas, pane_w, t, left_count, frac(110_400, 117_950));
            }

            SceneId::ChallengeIllegal => {
                if ms < 121_800 {
                    // "If I can erase all the pointless fragments"
                    draw_erase_fragments(canvas, pane_w, t, frac(117_950, 121_800));
                } else if ms < 125_330 {
                    // "Then maybe you won't leave me so disheartened"
                    draw_cracked_heart(canvas, pane_w, t, frac(121_800, 125_330), false);
                } else {
                    // "Challenging your God / You have made some illegal arguments"
                    let illegal = ms >= 128_420;
                    draw_boss_deity_vs_illegal(canvas, pane_w, t, illegal);
                    if illegal && canvas.cols >= 96 {
                        // Intentional chaotic overlapping STOP / ARG error codes!
                        draw_floating_window(
                            canvas,
                            (pane_w + 4) as isize,
                            ((canvas.rows / 2) as isize - 4).max(min_banner_y),
                            34,
                            "STOP 0x4D494C49",
                            &["0x4C4F5645 // 0x02690E6B", "ERR_ARG_ILLEGAL (0x02D7)"],
                            Rgb::new(0, 32, 160),
                            Rgb::new(0, 18, 96),
                            Rgb::WHITE,
                        );
                        draw_floating_window(
                            canvas,
                            (pane_w + 18) as isize,
                            ((canvas.rows / 2) as isize - 1).max(min_banner_y + 2),
                            35,
                            "IllegalArgumentException",
                            &["at GodDrinksJava.java:154", "b64:dGhlX2NhZ2U= [EINVAL]"],
                            Rgb::CRIMSON,
                            Rgb::new(24, 4, 12),
                            Rgb::GOLD,
                        );
                    }
                    let bar_w = canvas.cols.saturating_sub(pane_w + 18).max(12);
                    let hp_frac = (1.0 - ((ms - 125_330) as f32 / 8500.0)).clamp(0.04, 1.0);
                    let filled = (bar_w as f32 * hp_frac) as usize;
                    let bar = format!("[{}{}]", "█".repeat(filled), "░".repeat(bar_w.saturating_sub(filled)));
                    canvas.draw_text_centered(info_y, &bar, Rgb::CRIMSON, Some(Rgb::new(8, 2, 4)), true);
                    glitch = if illegal { 0.55 } else { 0.25 };
                }
            }

            SceneId::ToggleTrance => {
                // Guitar & Synth Solo — showcase rotating chaos attractors cleanly!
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
                glitch = beat_pulse * 0.28;
            }

            SceneId::ExecutionCount => {
                if ms >= 169_610 && ms < 173_110 {
                    // "If I can have you back / I will run the execution"
                    draw_ghost_reach(canvas, pane_w, t, frac(169_610, 173_110));
                    if ms >= 171_770 {
                        let cy = ((canvas.rows / 2) as isize - 2).max(min_banner_y);
                        let cx = stage_x_slot(canvas.cols, pane_w, (ms / 923) as usize);
                        draw_exec_multilang_art_at(canvas, Some(cx), cy, (ms / 923) as usize, ms);
                    }
                    glitch = if ms >= 171_770 { 0.65 } else { 0.18 };
                } else if ms >= 173_110 {
                    // "Though we are trapped / We are trapped, ah"
                    draw_prison_bars_slam(canvas, pane_w, t, frac(173_110, 176_960));
                    glitch = 0.22;
                } else {
                    draw_danmaku(canvas, t * 1.4, 14, Rgb::CRIMSON.scale(0.55), Rgb::GOLD.scale(0.55));
                    if ms < 158_790 && (ms / 923) % 4 == 2 && canvas.cols >= 52 {
                        draw_matrix_skull(canvas, (canvas.cols - 18) as isize, canvas.rows.saturating_sub(14) as isize, if (ms / 160) % 2 == 0 { Rgb::CRIMSON } else { Rgb::WHITE });
                    }
                    self.fire.render_bottom(canvas, (canvas.rows / 3).max(6));

                    // Extra chaotic radial shockwave & cross-slashes on every EXECUTION hit!
                    let beat_burst = ((ms.saturating_sub(147_520)) % 923) as f32 / 923.0;
                    if beat_burst < 0.35 {
                        let cx_px = canvas.px_w as f32 * 0.52;
                        let cy_px = canvas.px_h as f32 * 0.48;
                        let rad = (beat_burst / 0.35) * (canvas.px_h as f32 * 0.55);
                        canvas.draw_circle(cx_px, cy_px, rad, Rgb::CRIMSON.lerp(Rgb::WHITE, 1.0 - beat_burst * 2.5));
                    }
                    for s_off in [0.0f32, 0.33, 0.66] {
                        let slash_prog = (t * 4.8 + s_off) % 1.0;
                        let x0 = canvas.px_w as f32 * (0.08 + 0.84 * slash_prog);
                        canvas.draw_line(x0, 0.0, canvas.px_w as f32 - x0, canvas.px_h as f32, Rgb::CRIMSON.lerp(Rgb::WHITE, 0.55));
                    }
                    glitch = 0.72;

                    let v_idx = ((ms.saturating_sub(147_520)) / 923) as usize;
                    if ms >= 158_790 && ms < 162_230 {
                        // Clean FIXED 2x3 non-overlapping grid for 1 EIN .. 6 LIU!
                        let slots: &[(&str, BannerStyle, u64)] = &[
                            ("1 EIN", BannerStyle::BlockNeon, 158_790),
                            ("2 DOS", BannerStyle::CyberSlant, 159_230),
                            ("3 TROIS", BannerStyle::HalfBlock3D, 159_660),
                            ("4 NE", BannerStyle::DoubleStroke, 160_080),
                            ("5 FEM", BannerStyle::SparkleStars, 160_450),
                            ("6 LIU", BannerStyle::CircuitBoard, 160_910),
                        ];
                        let stage_l = (pane_w + 2) as isize;
                        let stage_w = (canvas.cols.saturating_sub(pane_w + 4)).max(24) as isize;
                        let col_w = stage_w / 3;
                        let top_y = min_banner_y;
                        let bot_y = (min_banner_y + 8).min(canvas.rows.saturating_sub(8) as isize);
                        for (i, &(txt, style, start)) in slots.iter().enumerate() {
                            if ms >= start {
                                let gx = stage_l + (i as isize % 3) * col_w + col_w / 2;
                                let gy = if i < 3 { top_y } else { bot_y };
                                let col = if i == 5 { Rgb::GOLD } else { Rgb::WHITE };
                                draw_styled_banner_at(canvas, gx, gy, txt, style, col, Rgb::CRIMSON, 0);
                            }
                        }
                        if ms >= 161_510 {
                            let ex = stage_l + stage_w / 2;
                            draw_styled_banner_at(canvas, ex, (top_y + bot_y) / 2 + 1, "EXECUTION", BannerStyle::GlitchSlice, Rgb::CRIMSON, Rgb::WHITE, 1);
                        }
                    } else {
                        // Popups stay on the LEFT; simulate `sudo rm -fr /*` removing the French pack on the RIGHT!
                        if canvas.cols >= 94 && canvas.rows >= 18 {
                            let rw = 39usize.min(canvas.cols / 3);
                            let rh = 12usize.min(canvas.rows.saturating_sub(6));
                            draw_rm_french_pack(canvas, (canvas.cols - rw - 1) as isize, 2, rw, rh, ms);
                        }
                        let cx = stage_x_slot(canvas.cols, pane_w, v_idx % 3);
                        let cy = ((canvas.rows / 2) as isize - 2).max(min_banner_y);
                        draw_exec_multilang_art_at(canvas, Some(cx), cy, v_idx, ms);
                    }
                }
            }

            SceneId::AlgebraicLoveEnd => {
                if ms < 184_330 {
                    // "I've studied how to properly love / Question me / I can answer all love"
                    draw_study_and_questions(canvas, pane_w, t, ms >= 180_780 && ms < 182_430);
                } else if ms < 187_970 {
                    // "I know the algebraic expression of lo-o-ove"
                    draw_algebraic_heart(canvas, t, beat_pulse, Rgb::CRIMSON, Rgb::CYAN);
                    draw_magic_sparkles(canvas, t, 20, Rgb::CRIMSON, Rgb::CYAN);
                    canvas.draw_text_centered(info_y, "(x²+y²-1)³ = x²y³", Rgb::GOLD, Some(Rgb::new(4, 2, 8)), true);
                } else if ms < 193_460 {
                    // "Though you are free / I am trapped / Trapped in lo-o-ove"
                    draw_free_vs_trapped(canvas, pane_w, t, frac(187_970, 193_460), ms >= 189_260);
                } else if ms < 205_560 {
                    // Cinematic pre-end shutdown: cracked heart embers + decelerating ECG -> flatline + systemd teardown!
                    let p = frac(193_460, 205_560);
                    draw_cracked_heart(canvas, pane_w, t, p, true);

                    // Rising glowing embers drifting away from heart
                    for i in 0..24 {
                        let fi = i as f32;
                        let ex = canvas.px_w as f32 * (0.34 + 0.42 * ((fi * 0.618).fract()));
                        let ey = (canvas.px_h as f32 * (0.72 - ((t * 0.25 + fi * 0.13).fract()) * 0.58)).clamp(4.0, canvas.px_h as f32 - 4.0);
                        canvas.plot_glow(ex + (t * 2.0 + fi).sin() * 4.0, ey, Rgb::CRIMSON.lerp(Rgb::GOLD, (i % 3) as f32 * 0.4).scale(1.0 - p * 0.5));
                    }

                    // Decelerating ECG heartbeat trace slowing into flatline!
                    let ecg_y = canvas.px_h as f32 * 0.78;
                    let x0 = (pane_w as f32 * 2.0 + 12.0).min(canvas.px_w as f32 * 0.4);
                    let x1 = canvas.px_w as f32 - 12.0;
                    let amp = (1.0 - p * 1.15).max(0.0) * 18.0;
                    let mut prev = (x0, ecg_y);
                    for s in 1..=120 {
                        let u = s as f32 / 120.0;
                        let px = x0 + u * (x1 - x0);
                        let ph = (u * (5.0 - p * 2.5) - t * (1.6 - p * 1.2)).rem_euclid(1.0);
                        let spike = if ph > 0.45 && ph < 0.48 { -amp * 0.9 } else if ph >= 0.48 && ph < 0.51 { amp * 0.55 } else if ph > 0.53 && ph < 0.56 { -amp * 0.22 } else { 0.0 };
                        let py = ecg_y + spike;
                        canvas.draw_line(prev.0, prev.1, px, py, if p > 0.78 { Rgb::CRIMSON } else { Rgb::CYAN });
                        prev = (px, py);
                    }

                    // Soft shutdown log lines appearing sequentially
                    const SD: &[&str] = &[
                        "[  OK  ] Stopped target Love.",
                        "[  OK  ] Unmounted /home/you.",
                        "[  OK  ] Stopped memory.service.",
                        "[  OK  ] Reached target Final Execution.",
                    ];
                    let shown = ((p * 5.0).ceil() as usize).min(SD.len());
                    for (i, ln) in SD.iter().enumerate().take(shown) {
                        let ly = (canvas.rows as isize - 7 + i as isize).max(2);
                        canvas.draw_text((pane_w + 4) as isize, ly, ln, if i == 3 { Rgb::CRIMSON } else { Rgb::new(140, 165, 198) }, None, i == 3);
                    }
                } else if ms < 206_850 {
                    // Final shattering EXECUTION impact + radial fracture lines!
                    for i in 0..10 {
                        let a = i as f32 * 0.628 + t * 0.4;
                        let cx = canvas.px_w as f32 * 0.55;
                        let cy = canvas.px_h as f32 * 0.48;
                        canvas.draw_line(cx, cy, cx + a.cos() * 140.0, cy + a.sin() * 100.0, Rgb::CRIMSON.lerp(Rgb::WHITE, 0.5));
                    }
                    draw_danmaku(canvas, t * 2.0, 20, Rgb::WHITE, Rgb::CRIMSON);
                    let end_y = ((canvas.rows / 2) as isize - 3).max(min_banner_y);
                    let end_x = stage_x_slot(canvas.cols, pane_w, 0);
                    draw_styled_banner_at(canvas, end_x, end_y, "EXECUTION", BannerStyle::GlitchSlice, Rgb::WHITE, Rgb::CRIMSON, 2);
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

        // Falling lyric letters splashing into lower open fluid (paused during 1..6 grid & Bad Apple!)
        if !bad_apple_now && !(ms >= 158_790 && ms < 162_230) && ms < 206_850 {
            self.fluid.render_glyphs(canvas);
            draw_edge_spectrum(canvas, ms, cue.energy, col_a, col_b);
            draw_fft_bars(canvas, ms, cue.energy, col_a, col_b);
        }

        // Pure show-don't-tell visual storytelling: lyrics live in the left code editor pane,
        // and giant typographic banners fire explicitly on drop/era/count/EXECUTION beats so
        // literal song visuals are never obscured by a box in the middle of the art!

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
