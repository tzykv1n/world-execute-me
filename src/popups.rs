use crate::canvas::{Canvas, Rgb};
use crate::math_art::{
    draw_aizawa_attractor, draw_algebraic_heart, draw_barnsley_fern, draw_clifford_attractor,
    draw_double_pendulum, draw_em_wave_3d, draw_epicycloid_cardioid, draw_fourier_infinity,
    draw_fourier_wave_synth, draw_fractal_bg, draw_gravity_nbody, draw_halvorsen_attractor,
    draw_harmonograph, draw_hilbert_curve, draw_hopf_fibration, draw_hyperbolic_poincare,
    draw_klein_bottle, draw_lissajous_knot, draw_phyllotaxis, draw_rossler_attractor,
    draw_tesseract, draw_trefoil_knot,
};
use crate::sprites::{
    draw_amiga_boing, draw_among_us, draw_bad_apple_apple, draw_bongo_cat, draw_hal_eye,
    draw_hornet_moving, draw_matrix_skull, draw_maxwell_spin, draw_nixie_tube, draw_nyan_rainbow,
    draw_pacman_chase, draw_red_blue_pill, draw_soul_heart,
    draw_tetris_mini, DoomFire,
};

use crate::typography::{draw_exec_multilang_art, draw_styled_banner, BannerStyle};



#[derive(Clone, Copy)]
struct PopupCue {
    open_ms: u64,
    close_ms: u64,
    kind: &'static str,
    seed: u64,
}

/// Inset timeline. The latest active cue owns the slot.
const POPUP_CUES: &[PopupCue] = &[
    // Boot & initialization (outer right edge + bottom-left only!)
    PopupCue { open_ms: 1_200, close_ms: 6_500, kind: "emwave", seed: 1 },
    PopupCue { open_ms: 5_050, close_ms: 12_800, kind: "magi", seed: 2 },
    PopupCue { open_ms: 9_650, close_ms: 14_400, kind: "htop", seed: 3 },
    // world.execute(me); drop!
    PopupCue { open_ms: 14_660, close_ms: 28_600, kind: "hal", seed: 4 },
    PopupCue { open_ms: 16_500, close_ms: 27_900, kind: "pill", seed: 5 },
    PopupCue { open_ms: 21_500, close_ms: 28_600, kind: "hexdump", seed: 6 },
    // Geometry & Calculus (perimeter rail only)
    PopupCue { open_ms: 29_180, close_ms: 36_400, kind: "tesseract", seed: 7 },
    PopupCue { open_ms: 31_300, close_ms: 36_400, kind: "klein", seed: 8 },
    PopupCue { open_ms: 33_000, close_ms: 36_600, kind: "fourier", seed: 9 },
    PopupCue { open_ms: 36_680, close_ms: 43_600, kind: "mandelbrot", seed: 10 },
    PopupCue { open_ms: 38_400, close_ms: 43_600, kind: "hilbert", seed: 11 },
    PopupCue { open_ms: 40_300, close_ms: 43_900, kind: "hopf", seed: 12 },
    // Polarity / Time Travel
    PopupCue { open_ms: 43_940, close_ms: 49_800, kind: "emwave", seed: 13 },
    PopupCue { open_ms: 50_850, close_ms: 54_700, kind: "div_ad", seed: 15 },
    PopupCue { open_ms: 51_250, close_ms: 54_700, kind: "div_bc", seed: 16 },
    PopupCue { open_ms: 54_950, close_ms: 58_400, kind: "trefoil", seed: 17 },
    // Chorus 1 + Bad Apple!! (no duplicate pacman!)
    PopupCue { open_ms: 60_500, close_ms: 65_600, kind: "clifford", seed: 19 },
    PopupCue { open_ms: 67_900, close_ms: 70_020, kind: "badapple", seed: 20 },
    PopupCue { open_ms: 67_960, close_ms: 70_020, kind: "badapple", seed: 21 },
    PopupCue { open_ms: 68_020, close_ms: 70_020, kind: "badapple", seed: 22 },
    PopupCue { open_ms: 68_080, close_ms: 70_020, kind: "badapple", seed: 23 },
    // Taxonomy
    PopupCue { open_ms: 73_430, close_ms: 80_400, kind: "fern", seed: 24 },
    PopupCue { open_ms: 80_830, close_ms: 84_500, kind: "maxwell", seed: 25 },
    PopupCue { open_ms: 84_500, close_ms: 88_100, kind: "poincare", seed: 27 },
    PopupCue { open_ms: 88_240, close_ms: 91_200, kind: "tetris", seed: 28 },
    PopupCue { open_ms: 88_500, close_ms: 91_200, kind: "bongo", seed: 29 },
    PopupCue { open_ms: 91_350, close_ms: 95_200, kind: "harmonic", seed: 30 },
    PopupCue { open_ms: 96_000, close_ms: 102_500, kind: "bongo", seed: 31 },
    // You have left -> moving Hornet / Silksong Void!
    PopupCue { open_ms: 110_300, close_ms: 117_600, kind: "void", seed: 34 },
    // Illegal Arguments / BSOD perimeter swarm (NO overlap on center crown or top-left code!)
    PopupCue { open_ms: 125_200, close_ms: 133_600, kind: "bsod", seed: 35 },
    PopupCue { open_ms: 126_200, close_ms: 133_200, kind: "lsblk", seed: 36 },
    PopupCue { open_ms: 127_100, close_ms: 132_800, kind: "forkbomb", seed: 37 },
    PopupCue { open_ms: 128_000, close_ms: 132_400, kind: "guru", seed: 38 },
    PopupCue { open_ms: 128_900, close_ms: 132_000, kind: "dmesg", seed: 39 },
    // Guitar / Synth Solo quartet on outer edges!
    PopupCue { open_ms: 133_800, close_ms: 147_000, kind: "pendulum", seed: 40 },
    PopupCue { open_ms: 135_100, close_ms: 147_000, kind: "aizawa", seed: 41 },
    PopupCue { open_ms: 136_600, close_ms: 147_000, kind: "halvorsen", seed: 42 },
    PopupCue { open_ms: 138_000, close_ms: 147_000, kind: "rossler", seed: 43 },
    // PER-"EXECUTION" LEFT-SIDE open/close bursts (keeps RIGHT side open for rm -fr /* French pack!)
    PopupCue { open_ms: 147_420, close_ms: 158_700, kind: "rmrf", seed: 44 },
    PopupCue { open_ms: 147_420, close_ms: 149_450, kind: "exec", seed: 0 },
    PopupCue { open_ms: 148_340, close_ms: 150_400, kind: "exec", seed: 1 },
    PopupCue { open_ms: 149_260, close_ms: 151_350, kind: "exec", seed: 2 },
    PopupCue { open_ms: 150_180, close_ms: 152_300, kind: "exec", seed: 3 },
    PopupCue { open_ms: 150_600, close_ms: 158_700, kind: "htop", seed: 49 },
    PopupCue { open_ms: 151_180, close_ms: 153_200, kind: "exec", seed: 4 },
    PopupCue { open_ms: 152_320, close_ms: 154_200, kind: "exec", seed: 5 },
    PopupCue { open_ms: 153_200, close_ms: 155_100, kind: "exec", seed: 6 },
    PopupCue { open_ms: 154_200, close_ms: 156_080, kind: "doomfire", seed: 53 },
    PopupCue { open_ms: 155_080, close_ms: 157_020, kind: "exec", seed: 7 },
    PopupCue { open_ms: 156_060, close_ms: 158_000, kind: "skull", seed: 55 },
    PopupCue { open_ms: 157_000, close_ms: 158_700, kind: "exec", seed: 8 },
    // 6-beat Ein / Dos / Trois / Ne / Fem / Liu: clean low bottom strip only (ZERO overlap on 2x3 grid!)
    PopupCue { open_ms: 158_690, close_ms: 162_230, kind: "count", seed: 1 },
    PopupCue { open_ms: 159_560, close_ms: 162_230, kind: "count", seed: 3 },
    PopupCue { open_ms: 160_810, close_ms: 162_230, kind: "count", seed: 6 },
    // Poweroff countdown on outer edge
    PopupCue { open_ms: 173_200, close_ms: 176_800, kind: "poweroff", seed: 63 },
    // Algebraic Love serene outer frame
    PopupCue { open_ms: 177_400, close_ms: 205_400, kind: "heart", seed: 64 },
    PopupCue { open_ms: 180_700, close_ms: 205_400, kind: "threebody", seed: 65 },
    // Final perimeter burst -> slam shut to OS Not Found
    PopupCue { open_ms: 205_460, close_ms: 206_850, kind: "exec", seed: 0 },
    PopupCue { open_ms: 205_460, close_ms: 206_850, kind: "exec", seed: 1 },
    PopupCue { open_ms: 205_460, close_ms: 206_850, kind: "exec", seed: 2 },
    PopupCue { open_ms: 205_560, close_ms: 206_850, kind: "poweroff", seed: 69 },
    PopupCue { open_ms: 205_560, close_ms: 206_850, kind: "rmrf", seed: 70 },
];


pub fn inset(ms:u64)->Option<(&'static str,u64,u64,u64)>{
    POPUP_CUES.iter().rev().find(|p|p.open_ms<=ms && ms<p.close_ms)
    .map(|p|(p.kind,ms-p.open_ms,p.close_ms-p.open_ms,p.seed))
}
pub fn paint(mut canvas:&mut Canvas,kind:&str,elapsed_ms:u64,duration_ms:u64,seed:u64){
    let mut fire=DoomFire::new(canvas.cols,canvas.rows*2);
    let t = elapsed_ms as f32 / 1000.0 + seed as f32 * 0.7;
            let cols = canvas.cols;
            let rows = canvas.rows;
            let cx = canvas.px_w as f32 * 0.5;
            let cy = canvas.px_h as f32 * 0.5;
            let r = (canvas.px_h as f32 * 0.36).min(canvas.px_w as f32 * 0.36);

            match kind {
                "hal" => {
                    canvas.clear(Rgb::new(8, 2, 5));
                    draw_hal_eye(&mut canvas, cx, cy, r, t);
                }
                "magi" => {
                    canvas.clear(Rgb::new(3, 8, 12));
                    let on = (elapsed_ms / 240) % 3;
                    for (i, &(ox, oy)) in [(0.5, 0.25), (0.28, 0.70), (0.72, 0.70)].iter().enumerate() {
                        let px = canvas.px_w as f32 * ox;
                        let py = canvas.px_h as f32 * oy;
                        let col = if i as u64 == on { Rgb::GOLD } else { Rgb::CYAN.scale(0.6) };
                        canvas.draw_circle(px, py, r * 0.42, col);
                        canvas.draw_line(cx, cy, px, py, col.scale(0.5));
                    }
                    canvas.draw_text_centered((rows / 2) as isize, "01 · 02 · 03", Rgb::GOLD, None, true);
                }
                "tesseract" => {
                    canvas.clear(Rgb::new(4, 6, 16));
                    draw_tesseract(&mut canvas, t * 1.4, r * 0.85, Rgb::CYAN, Rgb::VIOLET);
                }
                "mandelbrot" => {
                    canvas.clear(Rgb::new(5, 4, 14));
                    draw_fractal_bg(&mut canvas, t * 1.2, (seed % 2) == 0);
                }
                "lissajous" => {
                    canvas.clear(Rgb::new(5, 5, 14));
                    draw_lissajous_knot(&mut canvas, t * 1.3, Rgb::GOLD, Rgb::CYAN);
                }
                "fourier" => {
                    canvas.clear(Rgb::new(4, 6, 16));
                    draw_fourier_wave_synth(&mut canvas, t * 1.2, (elapsed_ms / 1800) as usize, Rgb::CYAN, Rgb::GOLD);
                }
                "klein" => {
                    canvas.clear(Rgb::new(4, 5, 16));
                    draw_klein_bottle(&mut canvas, t * 1.3, Rgb::VIOLET, Rgb::CYAN);
                }
                "hopf" => {
                    canvas.clear(Rgb::new(4, 6, 16));
                    draw_hopf_fibration(&mut canvas, t * 1.2, Rgb::CYAN, Rgb::CRIMSON);
                }
                "emwave" => {
                    canvas.clear(Rgb::new(4, 6, 14));
                    draw_em_wave_3d(&mut canvas, t * 1.4, Rgb::GOLD, Rgb::CYAN);
                }
                "clifford" => {
                    canvas.clear(Rgb::new(5, 4, 16));
                    draw_clifford_attractor(&mut canvas, t * 1.2, Rgb::CRIMSON, Rgb::CYAN);
                }
                "div_ad" => {
                    canvas.clear(Rgb::new(14, 6, 2));
                    let txt = if (elapsed_ms / 200) % 2 == 0 { "0617 AD" } else { "0.571024" };
                    draw_nixie_tube(&mut canvas, (cols / 2) as isize, (rows / 2) as isize, txt);
                }
                "div_bc" => {
                    canvas.clear(Rgb::new(14, 6, 2));
                    let txt = if (elapsed_ms / 200) % 2 == 0 { "3691 BC" } else { "1.048596" };
                    draw_nixie_tube(&mut canvas, (cols / 2) as isize, (rows / 2) as isize, txt);
                }
                "badapple" => draw_bad_apple_apple(&mut canvas, t * 1.4),
                "fern" => {
                    canvas.clear(Rgb::new(3, 9, 6));
                    draw_barnsley_fern(&mut canvas, t, Rgb::MATRIX_GREEN);
                }
                "cat" => {
                    canvas.clear(Rgb::new(4, 8, 14));
                    let alive = (elapsed_ms / 340) % 2 == 0;
                    let mid = (rows / 2) as isize - 1;
                    canvas.draw_text_centered(mid - 1, "/\\_/\\", Rgb::GOLD, None, true);
                    canvas.draw_text_centered(mid, if alive { "( o.o )" } else { "( -.- )" }, Rgb::GOLD, None, true);
                    canvas.draw_text_centered(mid + 1, " > ^ < ", Rgb::CYAN, None, false);
                    canvas.draw_text_centered(mid + 3, if alive { "|1⟩" } else { "|0⟩" }, Rgb::MATRIX_GREEN, None, true);
                }
                "maxwell" => {
                    canvas.clear(Rgb::new(5, 7, 16));
                    draw_maxwell_spin(&mut canvas, (cols / 2) as isize, (rows as isize - 3) / 2, t * 1.4);
                }
                "bongo" => {
                    canvas.clear(Rgb::new(6, 8, 18));
                    draw_bongo_cat(&mut canvas, (cols as isize - 12) / 2, (rows as isize - 4) / 2, elapsed_ms);
                }
                "amongus" => {
                    canvas.clear(Rgb::new(2, 3, 8));
                    draw_among_us(&mut canvas, (cols as isize - 10) / 2, (rows as isize - 5) / 2, t);
                }
                "pill" => {
                    canvas.clear(Rgb::new(3, 5, 10));
                    draw_red_blue_pill(&mut canvas, (cols / 2) as isize, (rows / 2) as isize, t);
                }
                "amiga" => {
                    canvas.clear(Rgb::new(6, 6, 14));
                    draw_amiga_boing(&mut canvas, t * 1.3);
                }
                "phyllotaxis" => {
                    canvas.clear(Rgb::new(3, 7, 14));
                    draw_phyllotaxis(&mut canvas, t * 1.2, Rgb::CYAN, Rgb::GOLD);
                }
                "void" => {
                    canvas.clear(Rgb::new(3, 2, 8));
                    draw_hornet_moving(&mut canvas, t);
                }
                "bsod" => {
                    canvas.clear(Rgb::new(0, 28, 148));
                    let mid = (rows / 2) as isize - 1;
                    canvas.draw_text_centered(mid - 1, ":(", Rgb::WHITE, None, true);
                    canvas.draw_text_centered(mid + 1, "STOP 0x000000ED", Rgb::WHITE, None, true);
                }
                "forkbomb" => {
                    canvas.clear(Rgb::new(22, 2, 8));
                    let mid = (rows / 2) as isize - 1;
                    canvas.draw_text_centered(mid - 1, "fork(2) → EAGAIN", Rgb::CRIMSON, None, true);
                    let bars = ((elapsed_ms / 70) % (cols.max(4) as u64)) as usize;
                    let bar = "█".repeat(bars.min(cols.saturating_sub(4)));
                    canvas.draw_text(2, mid + 1, &bar, Rgb::GOLD, None, false);
                    canvas.draw_text_centered(mid + 2, &format!("PID {}", 1000 + (elapsed_ms * 13) % 89999), Rgb::WHITE, None, false);
                }
                "guru" => {
                    let flash = (elapsed_ms / 220) % 2 == 0;
                    canvas.clear(Rgb::new(3, 2, 4));
                    let bc = if flash { Rgb::CRIMSON } else { Rgb::new(80, 10, 20) };
                    for x in 0..cols {
                        canvas.put_char(x, 0, '█', bc, None, true);
                        canvas.put_char(x, rows.saturating_sub(1), '█', bc, None, true);
                    }
                    let mid = (rows / 2) as isize;
                    canvas.draw_text_centered(mid - 1, "#00000004.0000AAE0", Rgb::CRIMSON, None, true);
                    canvas.draw_text_centered(mid + 1, "0xDEAD_BEEF", Rgb::GOLD, None, false);
                }
                "dmesg" => {
                    canvas.clear(Rgb::new(4, 6, 10));
                    let lines = [
                        "[ 0.001] ACPI: teardown start",
                        "[ 0.420] irq 42: detached",
                        "[ 0.910] drm: releasing CRTC",
                        "[ 1.337] nvme0n1: read-only",
                        "[ 1.880] slab: freeing caches",
                        "[ 2.012] OOM: kill PID 1",
                        "[ 2.404] Kernel panic!",
                        "[ 2.999] syncing disks... fail",
                    ];
                    let base = (elapsed_ms / 110) as usize;
                    for y in 0..rows {
                        let ln = lines[(base + y) % lines.len()];
                        let col = if ln.contains("panic") || ln.contains("kill") { Rgb::CRIMSON } else { Rgb::MATRIX_GREEN.scale(0.85) };
                        canvas.draw_text(1, y as isize, ln, col, None, ln.contains("panic"));
                    }
                }
                "htop" => {
                    canvas.clear(Rgb::new(4, 8, 12));
                    let load = (0.35 + 0.65 * (t * 2.1).sin().abs()).clamp(0.1, 1.0);
                    let w = cols.saturating_sub(10).max(4);
                    for c in 0..4usize.min(rows.saturating_sub(3)) {
                        let f = ((load + (c as f32 * 0.13).sin() * 0.25).clamp(0.05, 1.0) * w as f32) as usize;
                        let bar = format!("[{}{}]", "|".repeat(f), " ".repeat(w.saturating_sub(f)));
                        canvas.draw_text(1, c as isize + 1, &format!("CPU{}", c), Rgb::CYAN, None, true);
                        canvas.draw_text(6, c as isize + 1, &bar, if load > 0.75 { Rgb::CRIMSON } else { Rgb::MATRIX_GREEN }, None, false);
                    }
                    let mid = (rows / 2 + 1) as isize;
                    canvas.draw_text(1, mid, "  PID  COMMAND", Rgb::GOLD, Some(Rgb::new(14, 24, 34)), true);
                    canvas.draw_text(1, mid + 1, "    1  systemd [Z]", Rgb::CRIMSON, None, true);
                    canvas.draw_text(1, mid + 2, " 1337  me.java [R]", Rgb::CYAN, None, false);
                }
                "lsblk" => {
                    canvas.clear(Rgb::new(8, 5, 10));
                    let lines = [
                        "umount /boot/efi",
                        "umount /home",
                        "umount /var/log",
                        "umount /proc",
                        "umount /dev/wired",
                        "umount /sys",
                        "umount /",
                    ];
                    let k = (elapsed_ms / 220) as usize;
                    for (i, ln) in lines.iter().enumerate().take(rows) {
                        let done = i <= (k % (lines.len() + 2));
                        let tag = if done { "[OK]" } else { "[..]" };
                        let col = if done { Rgb::CRIMSON } else { Rgb::GOLD };
                        canvas.draw_text(1, i as isize, &format!("{} {}", tag, ln), col, None, done);
                    }
                }
                "hexdump" => {
                    canvas.clear(Rgb::new(4, 4, 10));
                    let base = (elapsed_ms / 45) as u64;
                    for y in 0..rows {
                        let addr = 0x7C00_0000u64.wrapping_add((base + y as u64) * 16);
                        let h1 = ((addr.wrapping_mul(2654435761)) >> 16) & 0xFFFF;
                        let h2 = ((addr.wrapping_mul(40503)) >> 8) & 0xFFFF;
                        let line = format!("{:08x}: {:04x} {:04x} DEAD BEEF", addr as u32, h1, h2);
                        canvas.draw_text(1, y as isize, &line, Rgb::CYAN.lerp(Rgb::CRIMSON, y as f32 / rows.max(1) as f32), None, false);
                    }
                }
                "poweroff" => {
                    canvas.clear(Rgb::new(22, 2, 6));
                    let rem = duration_ms.saturating_sub(elapsed_ms);
                    let secs = (rem / 1000).min(9);
                    let frac = (rem % 1000) / 10;
                    let mid = (rows / 2) as isize - 1;
                    canvas.draw_text_centered(mid - 1, "SHUTDOWN", Rgb::CRIMSON, None, true);
                    canvas.draw_text_centered(mid + 1, &format!("T-00:0{}.{:02}", secs, frac), Rgb::GOLD, None, true);
                    canvas.draw_text_centered(mid + 3, "SIGTERM -> SIGKILL", Rgb::WHITE, None, false);
                }
                "pendulum" => {
                    canvas.clear(Rgb::new(6, 3, 16));
                    draw_double_pendulum(&mut canvas, t * 1.4);
                }
                "aizawa" => {
                    canvas.clear(Rgb::new(5, 4, 14));
                    draw_aizawa_attractor(&mut canvas, t * 1.4, Rgb::CYAN, Rgb::CRIMSON);
                }
                "doomfire" => {
                    canvas.clear(Rgb::new(10, 2, 6));
                    fire.step(0.96);
                    fire.render_bottom(&mut canvas, rows.saturating_sub(1));
                }
                "rmrf" => {
                    canvas.clear(Rgb::new(18, 2, 6));
                    let files = [
                        "/lib/libc.so.6",
                        "/etc/passwd",
                        "/bin/sh",
                        "/usr/bin/world.execute",
                        "/proc/1/exe",
                        "/sbin/init",
                        "/boot/vmlinuz",
                        "/dev/wired",
                    ];
                    let base = (elapsed_ms / 85) as usize;
                    for y in 0..rows {
                        let f = files[(base + y) % files.len()];
                        canvas.draw_text(1, y as isize, &format!("rm: {}", f), Rgb::CRIMSON, None, y == rows / 2);
                    }
                }
                "exec" => {
                    let flash = (elapsed_ms / 160) % 2 == 0;
                    canvas.clear(if flash { Rgb::new(40, 2, 12) } else { Rgb::new(8, 2, 5) });
                    draw_exec_multilang_art(&mut canvas, (rows / 2) as isize - 1, (seed as usize) * 3 + (elapsed_ms / 480) as usize, elapsed_ms);
                }
                "count" => {
                    let labels = ["1", "2", "3", "4", "5", "6"];
                    let lbl = labels[(seed.saturating_sub(1) as usize) % 6];
                    canvas.clear(Rgb::new(36, 4, 14));
                    draw_styled_banner(&mut canvas, (rows / 2) as isize - 2, lbl, BannerStyle::from_idx(seed as usize * 2), Rgb::WHITE, Rgb::CRIMSON, 1);
                }
                "heart" => {
                    canvas.clear(Rgb::new(10, 3, 14));
                    let beat = (1.0 - (t * (130.0 / 60.0)).fract() * 2.4).max(0.0);
                    draw_algebraic_heart(&mut canvas, t, beat, Rgb::CRIMSON, Rgb::CYAN);
                    draw_soul_heart(&mut canvas, (cols as isize - 13) / 2, (rows as isize - 6) / 2, false);
                }
                "cardioid" => {
                    canvas.clear(Rgb::new(4, 7, 16));
                    draw_epicycloid_cardioid(&mut canvas, t * 1.4, 2.0, Rgb::CYAN, Rgb::CRIMSON);
                }
                "hilbert" => {
                    canvas.clear(Rgb::new(4, 6, 14));
                    draw_hilbert_curve(&mut canvas, t, 3, Rgb::CYAN, Rgb::GOLD);
                }
                "nyan" => {
                    canvas.clear(Rgb::new(6, 12, 30));
                    draw_nyan_rainbow(&mut canvas, (rows as isize - 4) / 2, t * 1.3);
                }
                "trefoil" => {
                    canvas.clear(Rgb::new(5, 5, 16));
                    draw_trefoil_knot(&mut canvas, t * 1.2, 2.0, 3.0, Rgb::GOLD, Rgb::CYAN);
                }
                "pacman" => {
                    canvas.clear(Rgb::new(4, 5, 14));
                    draw_pacman_chase(&mut canvas, (rows as isize - 4) / 2, t * 1.2);
                }
                "poincare" => {
                    canvas.clear(Rgb::new(4, 7, 16));
                    draw_hyperbolic_poincare(&mut canvas, t * 1.2, Rgb::CYAN, Rgb::VIOLET);
                }
                "tetris" => {
                    canvas.clear(Rgb::new(5, 7, 16));
                    draw_tetris_mini(&mut canvas, (cols as isize - 16) / 2, (rows as isize - 11).max(1) / 2, t * 1.3);
                }
                "harmonograph" => {
                    canvas.clear(Rgb::new(5, 6, 16));
                    draw_harmonograph(&mut canvas, t * 1.2, Rgb::CYAN, Rgb::GOLD);
                }
                "halvorsen" => {
                    canvas.clear(Rgb::new(6, 3, 14));
                    draw_halvorsen_attractor(&mut canvas, t * 1.4, Rgb::MATRIX_GREEN, Rgb::VIOLET);
                }
                "rossler" => {
                    canvas.clear(Rgb::new(5, 5, 16));
                    draw_rossler_attractor(&mut canvas, t * 1.3, Rgb::GOLD, Rgb::CRIMSON);
                }
                "skull" => {
                    let flash = (elapsed_ms / 180) % 2 == 0;
                    canvas.clear(if flash { Rgb::new(28, 3, 10) } else { Rgb::new(8, 2, 6) });
                    draw_matrix_skull(&mut canvas, (cols as isize - 14) / 2, (rows as isize - 5) / 2, if flash { Rgb::WHITE } else { Rgb::CRIMSON });
                }
                "threebody" => {
                    canvas.clear(Rgb::new(4, 5, 16));
                    draw_gravity_nbody(&mut canvas, t * 1.2, Rgb::CYAN, Rgb::CRIMSON);
                }
                _ => {
                    canvas.clear(Rgb::new(4, 6, 14));
                    draw_fourier_infinity(&mut canvas, t, Rgb::CYAN, Rgb::GOLD);
                }
            }

}

// Three processes hand the same virtual camera to one another. The horizon
// is shared by the lane projection, skyline and phase-shifted setting sun.
pub fn boulevard(c: &mut Canvas, ms: u64) {
    let t = ms.saturating_sub(22000) as f32 / 1000.;
    let driver = (t / 2.35) as usize % 3;
    let w = c.px_w as f32;
    let h = c.px_h as f32;
    let horizon = h * 0.56;
    let bend = (t * 1.3).sin() * w * 0.22;
    let x0 = w * 0.5 + bend;
    let pink = Rgb::new(255, 48, 141);
    for y in 0..c.rows {
        for x in 0..c.cols {
            let sky = (y as f32 / c.rows as f32 * 1.8).min(1.);
            c.set_bg(x, y, if y*4 < horizon as usize {
                Rgb::new(28, 5, 66).lerp(pink.scale(0.55), sky)
            } else { Rgb::new(8, 7, 24) });
        }
    }
    for j in -8i32..=8 {
        if j > 0 && j%3 == 0 { continue }
        let r = ((64-j*j) as f32).sqrt();
        let y = horizon-7.+j as f32;
        c.draw_line(x0-r,y,x0+r,y,Rgb::GOLD);
    }
    for lane in -3..=3 {
        let x = w * 0.5 + lane as f32 * w * 0.24;
        c.draw_line(x0,horizon,x,h,Rgb::CYAN);
    }
    for i in 0..8 {
        let z = ((i as f32+t*5.)/8.).fract().powi(2);
        let y = horizon + z*(h-horizon);
        c.draw_line(0.,y,w,y,pink.scale(z));
    }
    for i in 0..3 {
        let x = ((i as f32+1.)*w/4.) as usize/2;
        c.put_char(x,c.rows-2,(b'A'+i) as char,if driver==i as usize{Rgb::GOLD}else{Rgb::CYAN},None,true);
    }
    c.draw_text(1,0,&format!("1986 / PID {}  {}",[4,8,15][driver],"*".repeat(1+(t*0.7)as usize)),Rgb::WHITE,None,true);
}

// A decoy leads the pursuers around the ridge while the convoy reaches
// the undefended resource. No collision or attrition is needed.
pub fn pass(c: &mut Canvas, ms: u64) {
    use crate::timeline::ramp;
    let w = c.px_w as f32;
    let h = c.px_h as f32;
    let route = |u:f32, side:f32| {
        let x = u.clamp(0.,1.);
        (w*(0.08+0.84*x),h*(0.5+side*0.36*(x*std::f32::consts::PI).sin()))
    };
    for i in 0..6 {c.draw_circle(w*0.5,h*0.5,h*(0.11+0.027*i as f32),Rgb::VIOLET.scale(0.5))}
    let bait = ramp(ms,117950,120900);
    let convoy = ramp(ms,119200,121800);
    let (x,y)=route(bait,-1.);
    c.plot_glow(x,y,Rgb::GOLD);
    for j in 0..7 {
        let delay=j as f32*0.028;
        let (x,y)=route((bait*0.75-delay).max(0.04),-1.);
        c.plot_glow(x,y,Rgb::CRIMSON);
        let (x,y)=route(convoy-delay,1.);
        c.plot_glow(x,y,Rgb::CYAN);
    }
    c.draw_circle(w*0.92,h*0.5,4.,if convoy>0.94{Rgb::CYAN}else{Rgb::GOLD});
}
