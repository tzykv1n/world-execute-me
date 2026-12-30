use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, size, EnterAlternateScreen, LeaveAlternateScreen, SetTitle},
};

use crate::canvas::{Canvas, Rgb};
use crate::math_art::{
    draw_aizawa_attractor, draw_algebraic_heart, draw_barnsley_fern, draw_double_pendulum,
    draw_epicycloid_cardioid, draw_fractal_bg, draw_gravity_nbody, draw_halvorsen_attractor,
    draw_harmonograph, draw_hilbert_curve, draw_hyperbolic_poincare, draw_lissajous_knot,
    draw_phyllotaxis, draw_rossler_attractor, draw_tesseract, draw_trefoil_knot,
};
use crate::sprites::{
    draw_amiga_boing, draw_bad_apple_apple, draw_hal_eye, draw_hornet_mask, draw_matrix_skull,
    draw_nixie_tube, draw_nyan_rainbow, draw_pacman_chase, draw_rick_astley, draw_soul_heart,
    draw_tetris_mini, DoomFire,
};
use crate::theme::detect_hypr_lua;
use crate::typography::{draw_exec_multilang_art, draw_styled_banner, BannerStyle};

const MAX_POPUPS: usize = 7;

#[derive(Clone, Copy)]
struct PopupCue {
    id: usize,
    open_ms: u64,
    close_ms: u64,
    kind: &'static str,
    // Fractional screen coordinates (0.0..1.0) on usable monitor area
    fx: f32,
    fy: f32,
    w: u32,
    h: u32,
    seed: u64,
}

/// Choreographed recursive opening/closing floating terminal timeline (synced to 130 BPM!)
const POPUP_CUES: &[PopupCue] = &[
    // Boot
    PopupCue { id: 1, open_ms: 5_160, close_ms: 14_200, kind: "magi", fx: 0.78, fy: 0.06, w: 320, h: 200, seed: 1 },
    // world.execute(me); drop!
    PopupCue { id: 2, open_ms: 14_780, close_ms: 28_800, kind: "hal", fx: 0.79, fy: 0.05, w: 300, h: 220, seed: 2 },
    PopupCue { id: 3, open_ms: 19_000, close_ms: 28_800, kind: "magi", fx: 0.03, fy: 0.05, w: 310, h: 195, seed: 3 },
    // Geometry & Calculus
    PopupCue { id: 4, open_ms: 29_280, close_ms: 36_400, kind: "tesseract", fx: 0.02, fy: 0.34, w: 310, h: 240, seed: 4 },
    PopupCue { id: 44, open_ms: 32_900, close_ms: 36_600, kind: "cardioid", fx: 0.79, fy: 0.34, w: 300, h: 240, seed: 44 },
    PopupCue { id: 5, open_ms: 36_770, close_ms: 43_800, kind: "mandelbrot", fx: 0.79, fy: 0.34, w: 310, h: 230, seed: 5 },
    PopupCue { id: 45, open_ms: 38_500, close_ms: 43_800, kind: "hilbert", fx: 0.02, fy: 0.34, w: 300, h: 230, seed: 45 },
    // Polarity / Time Travel
    PopupCue { id: 6, open_ms: 44_040, close_ms: 50_600, kind: "lissajous", fx: 0.03, fy: 0.08, w: 300, h: 210, seed: 6 },
    PopupCue { id: 46, open_ms: 47_270, close_ms: 50_800, kind: "nyan", fx: 0.74, fy: 0.08, w: 380, h: 165, seed: 46 },
    PopupCue { id: 7, open_ms: 50_950, close_ms: 55_000, kind: "div_ad", fx: 0.02, fy: 0.38, w: 320, h: 155, seed: 7 },
    PopupCue { id: 8, open_ms: 51_400, close_ms: 55_000, kind: "div_bc", fx: 0.78, fy: 0.38, w: 320, h: 155, seed: 8 },
    PopupCue { id: 47, open_ms: 55_080, close_ms: 58_500, kind: "trefoil", fx: 0.79, fy: 0.32, w: 300, h: 240, seed: 47 },
    // Chorus 1 + Bad Apple!!
    PopupCue { id: 48, open_ms: 58_800, close_ms: 65_900, kind: "pacman", fx: 0.02, fy: 0.68, w: 380, h: 165, seed: 48 },
    PopupCue { id: 9, open_ms: 66_170, close_ms: 70_020, kind: "badapple", fx: 0.02, fy: 0.06, w: 300, h: 220, seed: 9 },
    PopupCue { id: 10, open_ms: 66_400, close_ms: 70_020, kind: "badapple", fx: 0.79, fy: 0.68, w: 300, h: 220, seed: 10 },
    // Taxonomy
    PopupCue { id: 11, open_ms: 73_530, close_ms: 80_500, kind: "fern", fx: 0.02, fy: 0.62, w: 280, h: 250, seed: 11 },
    PopupCue { id: 12, open_ms: 80_930, close_ms: 84_600, kind: "cat", fx: 0.79, fy: 0.66, w: 300, h: 205, seed: 12 },
    PopupCue { id: 49, open_ms: 84_600, close_ms: 88_200, kind: "poincare", fx: 0.02, fy: 0.34, w: 300, h: 240, seed: 49 },
    // Solo / Rickroll (pure dance, zero lyrics!) + Amiga Boing + Tetris
    PopupCue { id: 50, open_ms: 88_340, close_ms: 91_400, kind: "tetris", fx: 0.02, fy: 0.56, w: 270, h: 280, seed: 50 },
    PopupCue { id: 13, open_ms: 91_440, close_ms: 95_280, kind: "rick", fx: 0.79, fy: 0.56, w: 290, h: 270, seed: 13 },
    PopupCue { id: 14, open_ms: 96_000, close_ms: 102_800, kind: "amiga", fx: 0.02, fy: 0.60, w: 300, h: 230, seed: 14 },
    // Vibration
    PopupCue { id: 15, open_ms: 103_030, close_ms: 110_100, kind: "phyllotaxis", fx: 0.79, fy: 0.34, w: 300, h: 240, seed: 15 },
    PopupCue { id: 51, open_ms: 103_500, close_ms: 110_100, kind: "harmonograph", fx: 0.02, fy: 0.34, w: 300, h: 240, seed: 51 },
    // You have left
    PopupCue { id: 16, open_ms: 110_400, close_ms: 117_800, kind: "void", fx: 0.78, fy: 0.60, w: 300, h: 230, seed: 16 },
    // Recursive Cascade #1: Illegal Arguments / BSOD / Fork Bomb (LIFO close!)
    PopupCue { id: 17, open_ms: 125_330, close_ms: 133_900, kind: "bsod", fx: 0.04, fy: 0.08, w: 420, h: 220, seed: 17 },
    PopupCue { id: 18, open_ms: 126_250, close_ms: 133_450, kind: "forkbomb", fx: 0.14, fy: 0.18, w: 390, h: 205, seed: 18 },
    PopupCue { id: 19, open_ms: 127_170, close_ms: 133_000, kind: "guru", fx: 0.24, fy: 0.28, w: 360, h: 190, seed: 19 },
    PopupCue { id: 20, open_ms: 128_100, close_ms: 132_550, kind: "forkbomb", fx: 0.62, fy: 0.12, w: 350, h: 185, seed: 20 },
    PopupCue { id: 21, open_ms: 129_020, close_ms: 132_100, kind: "bsod", fx: 0.68, fy: 0.62, w: 320, h: 175, seed: 21 },
    // Guitar / Synth Solo quartet of chaos math!
    PopupCue { id: 22, open_ms: 133_900, close_ms: 147_200, kind: "pendulum", fx: 0.02, fy: 0.08, w: 310, h: 250, seed: 22 },
    PopupCue { id: 23, open_ms: 135_200, close_ms: 147_200, kind: "aizawa", fx: 0.79, fy: 0.08, w: 310, h: 250, seed: 23 },
    PopupCue { id: 52, open_ms: 136_800, close_ms: 147_200, kind: "halvorsen", fx: 0.02, fy: 0.64, w: 300, h: 230, seed: 52 },
    PopupCue { id: 24, open_ms: 138_500, close_ms: 147_200, kind: "rossler", fx: 0.79, fy: 0.64, w: 300, h: 230, seed: 24 },
    // Recursive Cascade #2: EXECUTION spiral opening/closing storm
    PopupCue { id: 25, open_ms: 147_520, close_ms: 158_600, kind: "rmrf", fx: 0.73, fy: 0.05, w: 400, h: 220, seed: 25 },
    PopupCue { id: 53, open_ms: 148_000, close_ms: 152_400, kind: "skull", fx: 0.02, fy: 0.34, w: 280, h: 230, seed: 53 },
    PopupCue { id: 26, open_ms: 148_440, close_ms: 153_000, kind: "exec", fx: 0.03, fy: 0.08, w: 310, h: 190, seed: 1 },
    PopupCue { id: 27, open_ms: 149_360, close_ms: 154_000, kind: "exec", fx: 0.04, fy: 0.62, w: 310, h: 190, seed: 2 },
    PopupCue { id: 28, open_ms: 150_280, close_ms: 155_000, kind: "doomfire", fx: 0.76, fy: 0.64, w: 340, h: 210, seed: 28 },
    PopupCue { id: 29, open_ms: 152_430, close_ms: 158_600, kind: "exec", fx: 0.10, fy: 0.22, w: 290, h: 180, seed: 3 },
    PopupCue { id: 30, open_ms: 154_310, close_ms: 158_600, kind: "forkbomb", fx: 0.68, fy: 0.34, w: 330, h: 185, seed: 30 },
    PopupCue { id: 31, open_ms: 155_500, close_ms: 158_600, kind: "exec", fx: 0.14, fy: 0.56, w: 280, h: 175, seed: 4 },
    // 6-beat Ein / Dos / Trois / Ne / Fem / Liu grid burst!
    PopupCue { id: 32, open_ms: 158_790, close_ms: 162_230, kind: "count", fx: 0.03, fy: 0.06, w: 280, h: 190, seed: 1 },
    PopupCue { id: 33, open_ms: 159_230, close_ms: 162_230, kind: "count", fx: 0.40, fy: 0.06, w: 280, h: 190, seed: 2 },
    PopupCue { id: 34, open_ms: 159_660, close_ms: 162_230, kind: "count", fx: 0.77, fy: 0.06, w: 280, h: 190, seed: 3 },
    PopupCue { id: 35, open_ms: 160_080, close_ms: 162_230, kind: "count", fx: 0.03, fy: 0.66, w: 280, h: 190, seed: 4 },
    PopupCue { id: 36, open_ms: 160_450, close_ms: 162_230, kind: "count", fx: 0.40, fy: 0.66, w: 280, h: 190, seed: 5 },
    PopupCue { id: 37, open_ms: 160_910, close_ms: 162_230, kind: "count", fx: 0.77, fy: 0.66, w: 280, h: 190, seed: 6 },
    // Rick Astley corner reprise (pure dance!)
    PopupCue { id: 38, open_ms: 169_610, close_ms: 173_110, kind: "rick", fx: 0.02, fy: 0.56, w: 290, h: 270, seed: 38 },
    // Algebraic Love serene heart + 3-body figure-8 choreography!
    PopupCue { id: 39, open_ms: 177_500, close_ms: 205_400, kind: "heart", fx: 0.79, fy: 0.34, w: 300, h: 240, seed: 39 },
    PopupCue { id: 54, open_ms: 180_800, close_ms: 205_400, kind: "threebody", fx: 0.02, fy: 0.34, w: 310, h: 240, seed: 54 },
    // Final 4-corner Execution flash -> slam shut to Operating System Not Found
    PopupCue { id: 40, open_ms: 205_560, close_ms: 206_850, kind: "exec", fx: 0.02, fy: 0.05, w: 300, h: 190, seed: 0 },
    PopupCue { id: 41, open_ms: 205_560, close_ms: 206_850, kind: "exec", fx: 0.78, fy: 0.05, w: 300, h: 190, seed: 1 },
    PopupCue { id: 42, open_ms: 205_560, close_ms: 206_850, kind: "exec", fx: 0.02, fy: 0.68, w: 300, h: 190, seed: 2 },
    PopupCue { id: 43, open_ms: 205_560, close_ms: 206_850, kind: "exec", fx: 0.78, fy: 0.68, w: 300, h: 190, seed: 3 },
];

struct ActivePopup {
    close_ms: u64,
    pid_file: PathBuf,
}

pub struct PopupDirector {
    enabled: bool,
    hypr_lua: bool,
    term_bin: Option<&'static str>,
    exe_path: PathBuf,
    pid_dir: PathBuf,
    mon_w: u32,
    mon_h: u32,
    reserved_top: u32,
    active: Vec<ActivePopup>,
    triggered: Vec<bool>,
    last_ms: u64,
    rule_installed: bool,
}

fn find_terminal() -> Option<&'static str> {
    for bin in ["kitty", "foot", "alacritty"] {
        let ok = Command::new("sh")
            .args(["-c", &format!("command -v {} >/dev/null 2>&1", bin)])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Some(bin);
        }
    }
    None
}

fn detect_monitor_geometry() -> (u32, u32, u32) {
    let out = Command::new("hyprctl")
        .args(["-j", "monitors"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    if let Ok(o) = out {
        if o.status.success() {
            let txt = String::from_utf8_lossy(&o.stdout);
            let mut w = 1920u32;
            let mut h = 1080u32;
            let mut top = 30u32;
            for line in txt.lines() {
                let tr = line.trim();
                if let Some(rest) = tr.strip_prefix("\"width\":") {
                    if let Ok(v) = rest.trim().trim_end_matches(',').parse::<u32>() {
                        if v >= 640 {
                            w = v;
                        }
                    }
                } else if let Some(rest) = tr.strip_prefix("\"height\":") {
                    if let Ok(v) = rest.trim().trim_end_matches(',').parse::<u32>() {
                        if v >= 480 {
                            h = v;
                        }
                    }
                } else if let Some(rest) = tr.strip_prefix("\"reserved\":") {
                    let nums: Vec<u32> = rest
                        .trim_matches(|c: char| !c.is_ascii_digit() && c != ',' && c != ' ')
                        .split(',')
                        .filter_map(|p| p.trim().parse::<u32>().ok())
                        .collect();
                    if nums.len() >= 2 {
                        top = nums[1].min(120);
                    }
                    break;
                }
            }
            return (w, h, top);
        }
    }
    (1920, 1080, 30)
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn lua_quote(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\").replace('"', "\\\"")
    )
}

impl PopupDirector {
    pub fn enter(enabled: bool) -> Self {
        let has_hypr = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some();
        let term_bin = if enabled && has_hypr {
            find_terminal()
        } else {
            None
        };
        let actual_enabled = enabled && has_hypr && term_bin.is_some();
        let hypr_lua = actual_enabled && detect_hypr_lua();
        let (mon_w, mon_h, reserved_top) = if actual_enabled {
            detect_monitor_geometry()
        } else {
            (1920, 1080, 30)
        };
        let exe_path = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("world-execute-me"));
        let pid_dir = std::env::temp_dir().join(format!("wem-popups-{}", std::process::id()));
        if actual_enabled {
            let _ = fs::create_dir_all(&pid_dir);
        }

        Self {
            enabled: actual_enabled,
            hypr_lua,
            term_bin,
            exe_path,
            pid_dir,
            mon_w,
            mon_h,
            reserved_top,
            active: Vec::new(),
            triggered: vec![false; POPUP_CUES.len()],
            last_ms: 0,
            rule_installed: false,
        }
    }

    fn ensure_lua_rule(&mut self) {
        if !self.hypr_lua || self.rule_installed {
            return;
        }
        self.rule_installed = true;
        let lua = "hl.window_rule({ name = \"wem-popup-rule\", match = { class = \"^wem-popup.*\" }, float = true, no_initial_focus = true, opacity = 1.0 })";
        let _ = Command::new("hyprctl")
            .args(["eval", lua])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }

    fn kill_popup(p: &ActivePopup) {
        if let Ok(txt) = fs::read_to_string(&p.pid_file) {
            if let Ok(pid) = txt.trim().parse::<i32>() {
                if pid > 1 {
                    let _ = Command::new("kill")
                        .args(["-TERM", &pid.to_string()])
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                }
            }
        }
        let _ = fs::remove_file(&p.pid_file);
    }

    fn spawn_popup(&mut self, cue: &PopupCue, cur_ms: u64) {
        let Some(term) = self.term_bin else {
            return;
        };
        if self.active.len() >= MAX_POPUPS {
            // Reclaim oldest popup to keep recursive storm crisp & bounded
            let old = self.active.remove(0);
            Self::kill_popup(&old);
        }

        self.ensure_lua_rule();

        let remaining = cue.close_ms.saturating_sub(cur_ms).max(400);
        let pid_file = self.pid_dir.join(format!("p{}.pid", cue.id));
        let cls = format!("wem-popup-{}", cue.id);
        let title = match cue.kind {
            "hal" => "HAL 9000",
            "magi" => "MAGI-01",
            "bsod" => "0x000000ED",
            "forkbomb" => ":(){ :|:& };:",
            "guru" => "#00000004",
            "rmrf" => "rm -rf /*",
            "rick" => "rick",
            "badapple" => "apple",
            "cat" => "|psi>",
            "div_ad" => "0617 AD",
            "div_bc" => "3691 BC",
            "void" => "ENOENT",
            _ => "world.execute()",
        };

        let parent_pid = std::process::id();
        let inner_cmd = format!(
            "{} --popup {} --duration {} --seed {} --parent-pid {} --pid-file {}",
            shell_quote(&self.exe_path.to_string_lossy()),
            shell_quote(cue.kind),
            remaining,
            cue.seed,
            parent_pid,
            shell_quote(&pid_file.to_string_lossy()),
        );

        let full_cmd = match term {
            "kitty" => format!(
                "kitty --class {} --title {} -o background_opacity=0.96 -o font_size=9 -o window_padding_width=2 -o confirm_os_window_close=0 -o hide_window_decorations=yes -e sh -c {}",
                shell_quote(&cls),
                shell_quote(title),
                shell_quote(&inner_cmd),
            ),
            "foot" => format!(
                "foot --app-id={} --title={} -o pad=2x2 -e sh -c {}",
                shell_quote(&cls),
                shell_quote(title),
                shell_quote(&inner_cmd),
            ),
            _ => format!(
                "alacritty --class {} --title {} -e sh -c {}",
                shell_quote(&cls),
                shell_quote(title),
                shell_quote(&inner_cmd),
            ),
        };

        let usable_h = self.mon_h.saturating_sub(self.reserved_top).max(400);
        let scale_x = self.mon_w as f32 / 1920.0;
        let scale_y = usable_h as f32 / 1050.0;
        let w = ((cue.w as f32 * scale_x).round() as u32).clamp(220, self.mon_w / 3);
        let h = ((cue.h as f32 * scale_y).round() as u32).clamp(130, usable_h / 2);
        let max_x = self.mon_w.saturating_sub(w + 10);
        let max_y = usable_h.saturating_sub(h + 10);
        let x = ((cue.fx * self.mon_w as f32).round() as u32).min(max_x);
        let y = self.reserved_top + ((cue.fy * usable_h as f32).round() as u32).min(max_y);

        if self.hypr_lua {
            let lua = format!(
                "hl.exec_cmd({}, {{ float = true, no_initial_focus = true, opacity = 1.0, move = \"{} {}\", size = \"{} {}\" }})",
                lua_quote(&full_cmd),
                x,
                y,
                w,
                h,
            );
            let _ = Command::new("hyprctl")
                .args(["eval", &lua])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        } else {
            let spec = format!(
                "[float; noinitialfocus; move {} {}; size {} {}; opacity 1.0] {}",
                x, y, w, h, full_cmd
            );
            let _ = Command::new("hyprctl")
                .args(["dispatch", "exec", &spec])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }

        self.active.push(ActivePopup {
            close_ms: cue.close_ms,
            pid_file,
        });
    }

    pub fn sync_to(&mut self, ms: u64) {
        if !self.enabled {
            return;
        }
        // Reset cleanly if looping backwards
        if ms + 2000 < self.last_ms {
            for p in self.active.drain(..) {
                Self::kill_popup(&p);
            }
            self.triggered.fill(false);
        }
        self.last_ms = ms;

        // Close any expired popups
        let mut i = 0;
        while i < self.active.len() {
            if ms >= self.active[i].close_ms {
                let p = self.active.remove(i);
                Self::kill_popup(&p);
            } else {
                i += 1;
            }
        }

        // Open newly reached popups (skip cues that already expired so --scene jumps don't flood!)
        for idx in 0..POPUP_CUES.len() {
            let cue = POPUP_CUES[idx];
            if !self.triggered[idx] && ms >= cue.open_ms {
                self.triggered[idx] = true;
                if ms + 250 < cue.close_ms {
                    self.spawn_popup(&cue, ms);
                }
            }
        }
    }

    pub fn close_all(&mut self) {
        for p in self.active.drain(..) {
            Self::kill_popup(&p);
        }
    }
}

impl Drop for PopupDirector {
    fn drop(&mut self) {
        if !self.enabled {
            return;
        }
        self.close_all();
        // Also sweep any leftover pid files in pid_dir
        if let Ok(entries) = fs::read_dir(&self.pid_dir) {
            for e in entries.flatten() {
                if let Ok(txt) = fs::read_to_string(e.path()) {
                    if let Ok(pid) = txt.trim().parse::<i32>() {
                        if pid > 1 {
                            let _ = Command::new("kill")
                                .args(["-KILL", &pid.to_string()])
                                .stdin(Stdio::null())
                                .stdout(Stdio::null())
                                .stderr(Stdio::null())
                                .status();
                        }
                    }
                }
            }
        }
        let _ = fs::remove_dir_all(&self.pid_dir);
    }
}

fn parent_alive(parent_pid: Option<u32>) -> bool {
    let Some(ppid) = parent_pid else {
        return true;
    };
    PathBuf::from(format!("/proc/{}", ppid)).exists()
}

/// Self-contained 60 FPS mini-app rendered inside a spawned floating Hyprland terminal!
pub fn run_popup(
    kind: &str,
    duration_ms: u64,
    seed: u64,
    parent_pid: Option<u32>,
    pid_file: Option<PathBuf>,
) -> io::Result<()> {
    if let Some(ref pf) = pid_file {
        let _ = fs::write(pf, format!("{}\n", std::process::id()));
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, Hide, SetTitle(kind))?;
    let _ = stdout.write_all(b"\x1b]11;#050710\x07");
    let _ = stdout.flush();

    let (tw, th) = size().unwrap_or((36, 16));
    let mut canvas = Canvas::new(tw as usize, th as usize);
    let mut fire = DoomFire::new(tw as usize, (th as usize).max(4) * 2);
    let mut frame_buf = String::with_capacity(16_384);
    let origin = Instant::now();
    let frame_dur = Duration::from_millis(24);
    let mut frame = 0u64;

    let res = (|| -> io::Result<()> {
        loop {
            let elapsed_ms = origin.elapsed().as_millis() as u64;
            if elapsed_ms >= duration_ms || !parent_alive(parent_pid) {
                break;
            }
            while event::poll(Duration::from_millis(0))? {
                match event::read()? {
                    Event::Resize(nw, nh) => {
                        canvas.resize(nw as usize, nh as usize);
                        fire.resize(nw as usize, (nh as usize).max(4) * 2);
                    }
                    Event::Key(k) if matches!(k.code, KeyCode::Char('q') | KeyCode::Esc) => {
                        return Ok(());
                    }
                    _ => {}
                }
            }

            let t = elapsed_ms as f32 / 1000.0 + seed as f32 * 0.7;
            let cols = canvas.cols;
            let rows = canvas.rows;
            let cx = canvas.px_w as f32 * 0.5;
            let cy = canvas.px_h as f32 * 0.5;
            let r = (canvas.px_h as f32 * 0.36).min(canvas.px_w as f32 * 0.36);

            match kind {
                "hal" => {
                    canvas.clear(Rgb::new(8, 3, 6));
                    draw_hal_eye(&mut canvas, cx, cy, r, t);
                }
                "magi" => {
                    canvas.clear(Rgb::new(4, 10, 14));
                    let on = (elapsed_ms / 260) % 3;
                    for (i, &(ox, oy)) in [(0.5, 0.25), (0.28, 0.70), (0.72, 0.70)].iter().enumerate() {
                        let px = canvas.px_w as f32 * ox;
                        let py = canvas.px_h as f32 * oy;
                        let col = if i as u64 == on { Rgb::GOLD } else { Rgb::CYAN.scale(0.6) };
                        canvas.draw_circle(px, py, r * 0.42, col);
                        canvas.draw_line(cx, cy, px, py, col.scale(0.5));
                    }
                    let mid = (canvas.rows / 2) as isize;
                    canvas.draw_text_centered(mid, "01 · 02 · 03", Rgb::GOLD, None, true);
                }
                "tesseract" => {
                    canvas.clear(Rgb::new(5, 7, 18));
                    draw_tesseract(&mut canvas, t * 1.4, r * 0.85, Rgb::CYAN, Rgb::VIOLET);
                }
                "mandelbrot" => {
                    canvas.clear(Rgb::new(6, 5, 16));
                    draw_fractal_bg(&mut canvas, t * 1.2, (seed % 2) == 0);
                }
                "lissajous" => {
                    canvas.clear(Rgb::new(6, 6, 16));
                    draw_lissajous_knot(&mut canvas, t * 1.3, Rgb::GOLD, Rgb::CYAN);
                }
                "div_ad" => {
                    canvas.clear(Rgb::new(14, 7, 4));
                    let txt = if (elapsed_ms / 220) % 2 == 0 { "0617 AD" } else { "0.571024" };
                    draw_nixie_tube(&mut canvas, (cols / 2) as isize, (rows / 2) as isize, txt);
                }
                "div_bc" => {
                    canvas.clear(Rgb::new(14, 7, 4));
                    let txt = if (elapsed_ms / 220) % 2 == 0 { "3691 BC" } else { "1.048596" };
                    draw_nixie_tube(&mut canvas, (cols / 2) as isize, (rows / 2) as isize, txt);
                }
                "badapple" => {
                    draw_bad_apple_apple(&mut canvas, t * 1.3);
                }
                "fern" => {
                    canvas.clear(Rgb::new(4, 10, 8));
                    draw_barnsley_fern(&mut canvas, t, Rgb::MATRIX_GREEN);
                }
                "cat" => {
                    canvas.clear(Rgb::new(5, 9, 16));
                    let alive = (elapsed_ms / 340) % 2 == 0;
                    let mid = (canvas.rows / 2) as isize - 1;
                    canvas.draw_text_centered(mid - 1, "/\\_/\\", Rgb::GOLD, None, true);
                    canvas.draw_text_centered(mid, if alive { "( o.o )" } else { "( -.- )" }, Rgb::GOLD, None, true);
                    canvas.draw_text_centered(mid + 1, " > ^ < ", Rgb::CYAN, None, false);
                    canvas.draw_text_centered(mid + 3, if alive { "|1⟩" } else { "|0⟩" }, Rgb::MATRIX_GREEN, None, true);
                }
                "rick" => {
                    // Pure dancing Rick Astley — ZERO captions / ZERO lyrics!
                    canvas.clear(Rgb::new(6, 8, 16));
                    let ox = (canvas.cols as isize - 16) / 2;
                    let oy = (canvas.rows as isize - 8) / 2;
                    draw_rick_astley(&mut canvas, ox, oy, elapsed_ms);
                }
                "amiga" => {
                    canvas.clear(Rgb::new(8, 8, 16));
                    draw_amiga_boing(&mut canvas, t * 1.3);
                }
                "phyllotaxis" => {
                    canvas.clear(Rgb::new(4, 8, 16));
                    draw_phyllotaxis(&mut canvas, t * 1.2, Rgb::CYAN, Rgb::GOLD);
                }
                "void" => {
                    canvas.clear(Rgb::new(2, 3, 7));
                    let ox = (canvas.cols as isize - 16) / 2;
                    let oy = (canvas.rows as isize - 6) / 2;
                    draw_hornet_mask(&mut canvas, ox, oy);
                }
                "bsod" => {
                    canvas.clear(Rgb::new(0, 28, 148));
                    let mid = (canvas.rows / 2) as isize - 1;
                    canvas.draw_text_centered(mid - 1, ":(", Rgb::WHITE, None, true);
                    canvas.draw_text_centered(mid + 1, "STOP 0x000000ED", Rgb::WHITE, None, true);
                }
                "forkbomb" => {
                    canvas.clear(Rgb::new(22, 4, 10));
                    let mid = (canvas.rows / 2) as isize - 1;
                    canvas.draw_text_centered(mid - 1, ":(){ :|:& };:", Rgb::CRIMSON, None, true);
                    let bars = ((elapsed_ms / 80) % (canvas.cols.max(4) as u64)) as usize;
                    let bar = "█".repeat(bars.min(canvas.cols.saturating_sub(4)));
                    canvas.draw_text(2, mid + 1, &bar, Rgb::GOLD, None, false);
                    let pid_s = format!("PID {}", 1000 + (elapsed_ms * 13) % 89999);
                    canvas.draw_text_centered(mid + 2, &pid_s, Rgb::WHITE, None, false);
                }
                "guru" => {
                    let flash = (elapsed_ms / 240) % 2 == 0;
                    canvas.clear(Rgb::new(4, 2, 4));
                    let bc = if flash { Rgb::CRIMSON } else { Rgb::new(80, 10, 20) };
                    for x in 0..canvas.cols {
                        canvas.put_char(x, 0, '█', bc, None, true);
                        canvas.put_char(x, canvas.rows.saturating_sub(1), '█', bc, None, true);
                    }
                    let mid = (canvas.rows / 2) as isize;
                    canvas.draw_text_centered(mid - 1, "#00000004.0000AAE0", Rgb::CRIMSON, None, true);
                    canvas.draw_text_centered(mid + 1, "0xDEAD_BEEF", Rgb::GOLD, None, false);
                }
                "pendulum" => {
                    canvas.clear(Rgb::new(8, 4, 18));
                    draw_double_pendulum(&mut canvas, t * 1.4);
                }
                "aizawa" => {
                    canvas.clear(Rgb::new(6, 5, 16));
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
                    let base = (elapsed_ms / 95) as usize;
                    for y in 0..canvas.rows {
                        let f = files[(base + y) % files.len()];
                        canvas.draw_text(1, y as isize, &format!("rm: {}", f), Rgb::CRIMSON, None, y == canvas.rows / 2);
                    }
                }
                "exec" => {
                    let flash = (elapsed_ms / 180) % 2 == 0;
                    canvas.clear(if flash { Rgb::new(40, 2, 12) } else { Rgb::new(10, 2, 6) });
                    draw_exec_multilang_art(&mut canvas, (rows / 2) as isize - 1, (seed as usize) + (elapsed_ms / 600) as usize, elapsed_ms);
                }
                "count" => {
                    let labels = ["1", "2", "3", "4", "5", "6"];
                    let lbl = labels[(seed.saturating_sub(1) as usize) % 6];
                    canvas.clear(Rgb::new(36, 4, 14));
                    let st = BannerStyle::from_idx(seed as usize);
                    draw_styled_banner(&mut canvas, (rows / 2) as isize - 2, lbl, st, Rgb::WHITE, Rgb::CRIMSON, 1);
                }
                "heart" => {
                    canvas.clear(Rgb::new(10, 3, 14));
                    let beat = (1.0 - (t * (130.0 / 60.0)).fract() * 2.4).max(0.0);
                    draw_algebraic_heart(&mut canvas, t, beat, Rgb::CRIMSON, Rgb::CYAN);
                    let ox = (cols as isize - 13) / 2;
                    let oy = (rows as isize - 6) / 2;
                    draw_soul_heart(&mut canvas, ox, oy, false);
                }
                "cardioid" => {
                    canvas.clear(Rgb::new(5, 8, 18));
                    draw_epicycloid_cardioid(&mut canvas, t * 1.4, 2.0, Rgb::CYAN, Rgb::CRIMSON);
                }
                "hilbert" => {
                    canvas.clear(Rgb::new(5, 7, 16));
                    draw_hilbert_curve(&mut canvas, t, 3, Rgb::CYAN, Rgb::GOLD);
                }
                "nyan" => {
                    canvas.clear(Rgb::new(6, 12, 30));
                    draw_nyan_rainbow(&mut canvas, (rows as isize - 4) / 2, t * 1.3);
                }
                "trefoil" => {
                    canvas.clear(Rgb::new(6, 6, 18));
                    draw_trefoil_knot(&mut canvas, t * 1.2, 2.0, 3.0, Rgb::GOLD, Rgb::CYAN);
                }
                "pacman" => {
                    canvas.clear(Rgb::new(4, 5, 16));
                    draw_pacman_chase(&mut canvas, (rows as isize - 4) / 2, t * 1.2);
                }
                "poincare" => {
                    canvas.clear(Rgb::new(5, 8, 18));
                    draw_hyperbolic_poincare(&mut canvas, t * 1.2, Rgb::CYAN, Rgb::VIOLET);
                }
                "tetris" => {
                    canvas.clear(Rgb::new(6, 8, 18));
                    let ox = (cols as isize - 16) / 2;
                    let oy = (rows as isize - 11).max(1) / 2;
                    draw_tetris_mini(&mut canvas, ox, oy, t * 1.3);
                }
                "harmonograph" => {
                    canvas.clear(Rgb::new(6, 7, 18));
                    draw_harmonograph(&mut canvas, t * 1.2, Rgb::CYAN, Rgb::GOLD);
                }
                "halvorsen" => {
                    canvas.clear(Rgb::new(7, 4, 16));
                    draw_halvorsen_attractor(&mut canvas, t * 1.4, Rgb::MATRIX_GREEN, Rgb::VIOLET);
                }
                "rossler" => {
                    canvas.clear(Rgb::new(6, 6, 18));
                    draw_rossler_attractor(&mut canvas, t * 1.3, Rgb::GOLD, Rgb::CRIMSON);
                }
                "skull" => {
                    let flash = (elapsed_ms / 180) % 2 == 0;
                    canvas.clear(if flash { Rgb::new(28, 3, 10) } else { Rgb::new(8, 2, 6) });
                    let ox = (cols as isize - 14) / 2;
                    let oy = (rows as isize - 5) / 2;
                    draw_matrix_skull(&mut canvas, ox, oy, if flash { Rgb::WHITE } else { Rgb::CRIMSON });
                }
                "threebody" => {
                    canvas.clear(Rgb::new(5, 6, 18));
                    draw_gravity_nbody(&mut canvas, t * 1.2, Rgb::CYAN, Rgb::CRIMSON);
                }
                _ => {
                    canvas.clear(Rgb::new(4, 6, 14));
                    draw_tesseract(&mut canvas, t, r * 0.8, Rgb::CYAN, Rgb::GOLD);
                }
            }

            frame_buf.clear();
            frame_buf.push_str("\x1b[?2026h");
            canvas.render_into(&mut frame_buf, 0, 0);
            frame_buf.push_str("\x1b[?2026l");
            stdout.write_all(frame_buf.as_bytes())?;
            stdout.flush()?;

            frame = frame.wrapping_add(1);
            let _ = frame;
            std::thread::sleep(frame_dur);
        }
        Ok(())
    })();

    let _ = stdout.write_all(b"\x1b]111\x07");
    let _ = stdout.flush();
    let _ = execute!(stdout, Show, LeaveAlternateScreen);
    let _ = disable_raw_mode();
    if let Some(ref pf) = pid_file {
        let _ = fs::remove_file(pf);
    }
    res
}
