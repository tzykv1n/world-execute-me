use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::lyrics::SceneId;

pub struct ThemeDirector {
    orig_dms_mode: Option<String>,
    orig_color_scheme: Option<String>,
    orig_noctalia_mode: Option<String>,
    orig_noctalia_wp: Option<String>,
    orig_noctalia_dnd: Option<String>,
    wp_dir: PathBuf,
    has_dms: bool,
    has_gsettings: bool,
    has_hyprland: bool,
    has_noctalia: bool,
    hypr_lua: bool,
    has_notify: bool,
    last_term_bg: &'static str,
    last_term_fg: &'static str,
    last_desktop_light: Option<bool>,
    last_wp_name: &'static str,
    last_nightlight_k: u32,
    last_osd_ms: u64,
    notif_triggered: Vec<bool>,
    last_toast_scene: Option<SceneId>,
    last_hypr_cmd: String,
    last_hypr_ms: u64,
    last_title_ms: u64,
}

#[derive(Clone, Copy)]
struct NotifCue {
    ms: u64,
    urgency: &'static str,
    timeout_ms: &'static str,
    app: &'static str,
    title: &'static str,
    body: &'static str,
    clear_first: bool,
}

/// Beat-synced Notification Pill timeline (dense lore/meme/math/system references, zero prose!)
const NOTIF_CUES: &[NotifCue] = &[
    NotifCue { ms: 120, urgency: "low", timeout_ms: "2400", app: "BIOS", title: "0x4D494C49", body: "PWR=1 // 0x0269", clear_first: false },
    NotifCue { ms: 5_160, urgency: "low", timeout_ms: "2400", app: "MAGI-01", title: "MELCHIOR · BALTHASAR · CASPER", body: "0x4C4F5645 // OBJECT_CREATION", clear_first: false },
    NotifCue { ms: 9_750, urgency: "low", timeout_ms: "2400", app: "JVM", title: "0xCAFEBABE", body: "b64:dGhlX2NhZ2U=", clear_first: false },
    NotifCue { ms: 14_780, urgency: "normal", timeout_ms: "2800", app: "YOUTUBE", title: "youtu.be/ESx_hy1n7HA", body: "world.execute(me); // 1080p60", clear_first: true },
    NotifCue { ms: 19_000, urgency: "critical", timeout_ms: "2400", app: "HAL 9000", title: "ERR 0x0000002A", body: "I'm sorry, Dave. // fsociety", clear_first: false },
    NotifCue { ms: 24_500, urgency: "low", timeout_ms: "2200", app: "QU3", title: "0x5F3759DF", body: "42 // ?v=ESx_hy1n7HA", clear_first: false },
    NotifCue { ms: 29_280, urgency: "low", timeout_ms: "1800", app: "ℝ⁴", title: "TESSERACT", body: "dim(me) → 4D", clear_first: true },
    NotifCue { ms: 33_010, urgency: "low", timeout_ms: "1700", app: "FMA", title: "2πr = Σ cₙ e^{inωt}", body: "EQUIVALENT EXCHANGE", clear_first: false },
    NotifCue { ms: 36_770, urgency: "low", timeout_ms: "1800", app: "dy/dx", title: "ω·cos(ωx+φ)", body: "TANGENT", clear_first: true },
    NotifCue { ms: 40_360, urgency: "normal", timeout_ms: "2000", app: "∞", title: "zₙ₊₁ = zₙ² + c", body: "HOLLOW PURPLE // ζ(s)", clear_first: false },
    NotifCue { ms: 44_040, urgency: "low", timeout_ms: "1800", app: "TESLA", title: "AC ⇄ DC", body: "∇·E = ρ/ε₀", clear_first: true },
    NotifCue { ms: 47_270, urgency: "normal", timeout_ms: "1700", app: "UZUMAKI", title: "SANDEVISTAN", body: "OVERCLOCK", clear_first: false },
    NotifCue { ms: 50_950, urgency: "normal", timeout_ms: "2000", app: "D-MAIL", title: "0.571024 → 1.048596", body: "0617 AD ⇄ 3691 BC", clear_first: true },
    NotifCue { ms: 54_740, urgency: "low", timeout_ms: "1800", app: "TARDIS", title: "BAD WOLF", body: "EL PSY KONGROO", clear_first: false },
    NotifCue { ms: 58_650, urgency: "normal", timeout_ms: "2600", app: "TWITCH", title: "PogChamp catJAM monkaS", body: "B3/S23 // MULT ×4", clear_first: false },
    NotifCue { ms: 62_410, urgency: "low", timeout_ms: "2200", app: "TWITCH", title: "5Head 727 WYSI", body: "EZ Clap // 130 BPM", clear_first: false },
    NotifCue { ms: 70_020, urgency: "low", timeout_ms: "1800", app: "2049", title: "CELLS INTERLINKED", body: "RED ROOM", clear_first: true },
    NotifCue { ms: 73_530, urgency: "low", timeout_ms: "1700", app: "BIO", title: "C₆H₆O", body: "NUTRIENTS", clear_first: true },
    NotifCue { ms: 77_160, urgency: "low", timeout_ms: "1700", app: "BIO", title: "C₄₀H₅₆", body: "ANTIOXIDANTS", clear_first: false },
    NotifCue { ms: 80_930, urgency: "low", timeout_ms: "1800", app: "|ψ⟩", title: "(|alive⟩ + |dead⟩)/√2", body: "cat /dev/purr", clear_first: false },
    NotifCue { ms: 84_600, urgency: "normal", timeout_ms: "1800", app: "LUMON", title: "04 71 93 18", body: "COLD HARBOR // GÖDEL", clear_first: true },
    NotifCue { ms: 88_340, urgency: "low", timeout_ms: "1700", app: "OSU!", title: "727 WYSI", body: "130 BPM // AR 9.8", clear_first: true },
    NotifCue { ms: 95_280, urgency: "low", timeout_ms: "1800", app: "VELVET", title: "00:00 DARK HOUR", body: "S ⇄ M // AMIGA", clear_first: true },
    NotifCue { ms: 103_030, urgency: "low", timeout_ms: "1800", app: "QED", title: "α⁻¹ ≈ 137.036", body: "CHLADNI // BLOCH", clear_first: true },
    NotifCue { ms: 110_400, urgency: "normal", timeout_ms: "2200", app: "DDLC", title: "ENOENT", body: "characters/you.chr", clear_first: true },
    NotifCue { ms: 113_750, urgency: "critical", timeout_ms: "2000", app: "SILKSONG", title: "0xDEADBEEF", body: "NullPointerException", clear_first: false },
    NotifCue { ms: 117_950, urgency: "normal", timeout_ms: "1900", app: "GC", title: "GOMMAGE // 33", body: "SIGNALIS ACHTUNG", clear_first: true },
    NotifCue { ms: 125_330, urgency: "critical", timeout_ms: "2100", app: "NTOSKRNL", title: "STOP 0x000000ED", body: "UNMOUNTABLE_BOOT_VOLUME", clear_first: true },
    NotifCue { ms: 127_500, urgency: "critical", timeout_ms: "1900", app: "SCP-079", title: ":(){ :|:& };:", body: "[DATA EXPUNGED]", clear_first: false },
    NotifCue { ms: 130_000, urgency: "critical", timeout_ms: "1800", app: "AMIGA", title: "#00000004.0000AAE0", body: "GURU MEDITATION", clear_first: false },
    NotifCue { ms: 133_900, urgency: "normal", timeout_ms: "1800", app: "RK4", title: "ARISE // OVERCLOCK", body: "σ=10 ρ=28 β=8/3", clear_first: true },
    NotifCue { ms: 147_520, urgency: "critical", timeout_ms: "2800", app: "SIGKILL", title: "rm -fr /usr/share/locale/fr", body: "EXÉCUTION // 0xDEAD", clear_first: true },
    NotifCue { ms: 149_360, urgency: "critical", timeout_ms: "2200", app: "NERV", title: "処刑", body: "0x4641524557454C4C", clear_first: false },
    NotifCue { ms: 151_300, urgency: "critical", timeout_ms: "1600", app: "RUINA", title: "처형", body: "unlink /etc/passwd", clear_first: false },
    NotifCue { ms: 153_320, urgency: "critical", timeout_ms: "1600", app: "ZONE", title: "КАЗНЬ", body: "unlink /proc/1/exe", clear_first: false },
    NotifCue { ms: 155_200, urgency: "critical", timeout_ms: "1600", app: "999999", title: "DETERMINATION", body: "P-RANK // ULTRAKILL", clear_first: false },
    NotifCue { ms: 158_790, urgency: "critical", timeout_ms: "2400", app: "MILI", title: "1 · 2 · 3 · 4 · 5 · 6", body: "EIN DOS TROIS NE FEM LIU", clear_first: true },
    NotifCue { ms: 176_960, urgency: "low", timeout_ms: "2200", app: "0x7C00", title: "♥ (x²+y²−1)³ = x²y³", body: "e^{iπ} + 1 = 0", clear_first: true },
    NotifCue { ms: 190_240, urgency: "low", timeout_ms: "2200", app: "BEBOP", title: "SEE YOU SPACE COWBOY...", body: "HELLO, FRIEND", clear_first: false },
    NotifCue { ms: 205_560, urgency: "critical", timeout_ms: "1300", app: "KILL -9 1", title: "EXECUTION", body: "0x55AA WIPED", clear_first: true },
    NotifCue { ms: 206_850, urgency: "critical", timeout_ms: "2800", app: "BIOS", title: "PXE-E61", body: "OPERATING SYSTEM NOT FOUND", clear_first: true },
];

fn cmd_exists(bin: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {} >/dev/null 2>&1", bin)])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn capture_trimmed(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout)
        .trim()
        .trim_matches('\'')
        .to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn spawn_quiet(bin: &str, args: &[&str]) {
    let _ = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn run_quiet(bin: &str, args: &[&str]) {
    let _ = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub fn detect_hypr_lua() -> bool {
    capture_trimmed("hyprctl", &["eval", "return 1"])
        .map(|s| s == "ok")
        .unwrap_or(false)
}

fn write_solid_ppm(path: &PathBuf, r: u8, g: u8, b: u8) {
    let header = format!("P6\n1 1\n255\n");
    let mut data = Vec::with_capacity(header.len() + 3);
    data.extend_from_slice(header.as_bytes());
    data.extend_from_slice(&[r, g, b]);
    let _ = fs::write(path, data);
}

impl ThemeDirector {
    pub fn enter() -> Self {
        let has_dms = cmd_exists("dms");
        let has_gsettings = cmd_exists("gsettings");
        let has_noctalia = cmd_exists("noctalia");
        let has_hyprland =
            cmd_exists("hyprctl") && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some();
        let hypr_lua = has_hyprland && detect_hypr_lua();
        let has_notify = cmd_exists("notify-send");

        let orig_dms_mode = if has_dms {
            capture_trimmed("dms", &["ipc", "call", "theme", "getMode"])
        } else {
            None
        };
        let orig_color_scheme = if has_gsettings {
            capture_trimmed(
                "gsettings",
                &["get", "org.gnome.desktop.interface", "color-scheme"],
            )
        } else {
            None
        };
        let orig_noctalia_mode = if has_noctalia {
            capture_trimmed("noctalia", &["msg", "theme-mode-get"])
        } else {
            None
        };
        let orig_noctalia_wp = if has_noctalia {
            capture_trimmed("noctalia", &["msg", "wallpaper-get"])
        } else {
            None
        };
        let orig_noctalia_dnd = if has_noctalia {
            capture_trimmed("noctalia", &["msg", "notification-dnd-status"])
        } else {
            None
        };

        // Pre-generate solid runtime wallpapers (also removes kitty 0.70 translucency bleed cleanly!)
        let wp_dir = std::env::temp_dir().join(format!("wem-wp-{}", std::process::id()));
        if has_noctalia {
            let _ = fs::create_dir_all(&wp_dir);
            write_solid_ppm(&wp_dir.join("black.ppm"), 2, 3, 8);
            write_solid_ppm(&wp_dir.join("white.ppm"), 244, 246, 250);
            write_solid_ppm(&wp_dir.join("crimson.ppm"), 52, 2, 12);
            write_solid_ppm(&wp_dir.join("bsod.ppm"), 0, 24, 148);
            write_solid_ppm(&wp_dir.join("matrix.ppm"), 2, 20, 8);
            write_solid_ppm(&wp_dir.join("amber.ppm"), 28, 12, 2);
            write_solid_ppm(&wp_dir.join("violet.ppm"), 16, 4, 28);
            // Hide top bar & desktop widgets cleanly, remove wallpaper bleed, switch to dark mode, enable notification pills
            run_quiet("noctalia", &["msg", "bar-hide"]);
            run_quiet("noctalia", &["msg", "desktop-widgets-hide"]);
            run_quiet("noctalia", &["msg", "notification-dnd-set", "false"]);
            run_quiet("noctalia", &["msg", "notification-clear-active"]);
            run_quiet("noctalia", &["msg", "theme-mode-set", "dark"]);
            let black_s = wp_dir.join("black.ppm").to_string_lossy().to_string();
            run_quiet("noctalia", &["msg", "wallpaper-set", &black_s]);
        }

        // Remove ALL Hyprland gaps, padding, rounding, blur & transparency (without fullscreen so popups tile over it!)
        if has_hyprland {
            if hypr_lua {
                let lua = "hl.config({ general = { gaps_in = 0, gaps_out = 0, border_size = 0 }, decoration = { rounding = 0, active_opacity = 1.0, inactive_opacity = 1.0, blur = { enabled = false }, dim_inactive = true, dim_strength = 0.25 }, cursor = { zoom_factor = 1.0 } })";
                run_quiet("hyprctl", &["eval", lua]);
            } else {
                let cmd = "keyword general:gaps_in 0; keyword general:gaps_out 0; keyword general:border_size 0; keyword decoration:rounding 0; keyword decoration:active_opacity 1.0; keyword decoration:inactive_opacity 1.0; keyword decoration:blur:enabled false";
                run_quiet("hyprctl", &["--batch", cmd]);
            }
        }

        let mut td = Self {
            orig_dms_mode,
            orig_color_scheme,
            orig_noctalia_mode,
            orig_noctalia_wp,
            orig_noctalia_dnd,
            wp_dir,
            has_dms,
            has_gsettings,
            has_hyprland,
            has_noctalia,
            hypr_lua,
            has_notify,
            last_term_bg: "",
            last_term_fg: "",
            last_desktop_light: Some(false),
            last_wp_name: "black.ppm",
            last_nightlight_k: 0,
            last_osd_ms: 0,
            notif_triggered: vec![false; NOTIF_CUES.len()],
            last_toast_scene: None,
            last_hypr_cmd: "init".to_string(),
            last_hypr_ms: 0,
            last_title_ms: 0,
        };
        td.set_terminal_colors("#020308", "#e6f1ff", "#00f5d4");
        td
    }

    fn set_terminal_colors(&mut self, bg: &'static str, fg: &'static str, cursor: &'static str) {
        if self.last_term_bg == bg && self.last_term_fg == fg {
            return;
        }
        self.last_term_bg = bg;
        self.last_term_fg = fg;
        let seq = format!("\x1b]11;{}\x07\x1b]10;{}\x07\x1b]12;{}\x07", bg, fg, cursor);
        let mut out = io::stdout();
        let _ = out.write_all(seq.as_bytes());
        let _ = out.flush();
    }

    fn set_wallpaper(&mut self, name: &'static str) {
        if !self.has_noctalia || self.last_wp_name == name {
            return;
        }
        self.last_wp_name = name;
        let p = self.wp_dir.join(name).to_string_lossy().to_string();
        spawn_quiet("noctalia", &["msg", "wallpaper-set", &p]);
    }

    fn set_nightlight(&mut self, kelvin: u32) {
        if !self.has_noctalia || self.last_nightlight_k == kelvin {
            return;
        }
        self.last_nightlight_k = kelvin;
        if kelvin == 0 {
            spawn_quiet("noctalia", &["msg", "nightlight-disable"]);
        } else {
            let k_s = kelvin.to_string();
            spawn_quiet("noctalia", &["msg", "nightlight-temperature-set", &k_s]);
        }
    }

    fn set_desktop_light(&mut self, light: bool) {
        if self.last_desktop_light == Some(light) {
            return;
        }
        self.last_desktop_light = Some(light);
        let mode = if light { "light" } else { "dark" };
        if self.has_noctalia {
            spawn_quiet("noctalia", &["msg", "theme-mode-set", mode]);
        }
        if self.has_dms {
            spawn_quiet("dms", &["ipc", "call", "theme", mode]);
        }
        if self.has_gsettings {
            spawn_quiet(
                "gsettings",
                &[
                    "set",
                    "org.gnome.desktop.interface",
                    "color-scheme",
                    if light { "prefer-light" } else { "prefer-dark" },
                ],
            );
        }
    }

    fn build_hypr_style(
        ms: u64,
        scene: SceneId,
        bad_apple_ch1: bool,
    ) -> (&'static [&'static str], u32, u32, u32, u32, bool, f32, f32) {
        // (colors, angle, border_size, rounding, gaps_out, dim_inactive, dim_strength, zoom_factor)
        let beat_half = ((ms / 462) % 2) == 0;
        let spin_deg = ((ms / 28) % 360) as u32;
        if bad_apple_ch1 {
            if beat_half {
                (&["rgba(ffffffff)", "rgba(06060aff)"], 45, 3, 0, 0, true, 0.55, 1.02)
            } else {
                (&["rgba(06060aff)", "rgba(ffffffff)"], 135, 3, 0, 0, true, 0.55, 1.00)
            }
        } else {
            match scene {
                SceneId::BootPowerOn => (&["rgba(00f5d4ff)", "rgba(39ff14ff)"], 45, 0, 0, 0, true, 0.25, 1.0),
                SceneId::WorldExecuteDrop => (
                    &["rgba(00f5d4ff)", "rgba(ff2a6dff)"],
                    spin_deg,
                    3,
                    0,
                    if beat_half { 4 } else { 0 },
                    true,
                    0.35,
                    if beat_half && ms < 17_000 { 1.05 } else { 1.0 },
                ),
                SceneId::GeometryDim | SceneId::SineAndLimits => (
                    &["rgba(9d4eddff)", "rgba(00f5d4ff)"],
                    spin_deg,
                    2,
                    0,
                    0,
                    true,
                    0.26,
                    1.0,
                ),
                SceneId::PolarityTimeTravel => (
                    &["rgba(ffd166ff)", "rgba(00f5d4ff)"],
                    if beat_half { 45 } else { 135 },
                    2,
                    0,
                    0,
                    true,
                    0.30,
                    if ms >= 50_950 && ms < 54_740 && beat_half { 1.03 } else { 1.0 },
                ),
                SceneId::ChorusOne => (
                    &["rgba(ff2a6dff)", "rgba(9d4eddff)"],
                    spin_deg,
                    3,
                    0,
                    if beat_half { 3 } else { 0 },
                    true,
                    0.38,
                    if beat_half { 1.02 } else { 1.0 },
                ),
                SceneId::TaxonomyOntology => (
                    &["rgba(95f9c3ff)", "rgba(9d4eddff)"],
                    45,
                    2,
                    0,
                    0,
                    true,
                    0.25,
                    1.0,
                ),
                SceneId::SoloRhythmShred => (
                    &["rgba(00f5d4ff)", "rgba(ffd166ff)", "rgba(ff2a6dff)"],
                    spin_deg,
                    if beat_half { 3 } else { 1 },
                    0,
                    if beat_half { 4 } else { 0 },
                    true,
                    0.32,
                    if beat_half { 1.02 } else { 1.0 },
                ),
                SceneId::VibrationComplete => (
                    &["rgba(00f5d4ff)", "rgba(ffd166ff)"],
                    spin_deg,
                    2,
                    0,
                    0,
                    true,
                    0.28,
                    1.0,
                ),
                SceneId::YouHaveLeft => (
                    &["rgba(4a5a7acc)", "rgba(1e2438cc)"],
                    90,
                    1,
                    0,
                    0,
                    true,
                    0.65,
                    1.0,
                ),
                SceneId::ChallengeIllegal => {
                    if ms >= 125_330 && ((ms / 460) % 2 == 0) {
                        (&["rgba(0044ffff)", "rgba(ffffffff)"], 45, 4, 0, if beat_half { 6 } else { 0 }, true, 0.50, if beat_half { 1.04 } else { 1.0 })
                    } else {
                        (&["rgba(ff2a6dff)", "rgba(ffd166ff)"], 135, 4, 0, if beat_half { 5 } else { 0 }, true, 0.45, 1.0)
                    }
                }
                SceneId::ToggleTrance => (
                    &["rgba(f3b8ffff)", "rgba(00f5d4ff)", "rgba(ff2a6dff)"],
                    spin_deg,
                    if beat_half { 4 } else { 2 },
                    0,
                    if beat_half { 5 } else { 0 },
                    true,
                    0.40,
                    if beat_half { 1.03 } else { 1.0 },
                ),
                SceneId::ExecutionCount => {
                    let gap = if beat_half { 7 } else { 0 };
                    let bsz = if beat_half { 5 } else { 2 };
                    if beat_half {
                        (&["rgba(ff2a6dff)", "rgba(ffffffff)"], 45, bsz, 0, gap, true, 0.58, 1.05)
                    } else {
                        (&["rgba(ffd166ff)", "rgba(ff2a6dff)"], 135, bsz, 0, gap, true, 0.58, 1.00)
                    }
                }
                SceneId::AlgebraicLoveEnd => {
                    if ms >= 206_850 {
                        (&["rgba(222630cc)"], 0, 0, 0, 0, true, 0.78, 1.0)
                    } else {
                        (&["rgba(ff5c8aff)", "rgba(00f5d4ff)"], spin_deg, 2, 0, 0, true, 0.35, 1.0)
                    }
                }
            }
        }
    }

    fn update_hyprland(&mut self, ms: u64, scene: SceneId, bad_apple_ch1: bool) {
        if !self.has_hyprland {
            return;
        }
        if ms.saturating_sub(self.last_hypr_ms) < 130 {
            return;
        }

        let (colors, angle, border_size, rounding, gaps_out, dim_inactive, dim_strength, zoom) =
            Self::build_hypr_style(ms, scene, bad_apple_ch1);

        if self.hypr_lua {
            let quoted_cols: Vec<String> = colors.iter().map(|c| format!("\"{}\"", c)).collect();
            let active_border = if quoted_cols.len() == 1 {
                quoted_cols[0].clone()
            } else {
                format!("{{ colors = {{ {} }}, angle = {} }}", quoted_cols.join(", "), angle)
            };
            let lua = format!(
                "hl.config({{ general = {{ col = {{ active_border = {} }}, border_size = {}, gaps_in = 0, gaps_out = {} }}, decoration = {{ rounding = {}, active_opacity = 1.0, inactive_opacity = 1.0, blur = {{ enabled = false }}, dim_inactive = {}, dim_strength = {:.2} }}, cursor = {{ zoom_factor = {:.2} }} }})",
                active_border, border_size, gaps_out, rounding, dim_inactive, dim_strength, zoom
            );
            if lua != self.last_hypr_cmd {
                self.last_hypr_cmd = lua.clone();
                self.last_hypr_ms = ms;
                spawn_quiet("hyprctl", &["eval", &lua]);
            }
        } else {
            let border_str = if colors.len() == 1 {
                colors[0].to_string()
            } else {
                format!("{} {}deg", colors.join(" "), angle)
            };
            let cmd = format!(
                "keyword general:col.active_border {}; keyword general:border_size {}; keyword general:gaps_in 0; keyword general:gaps_out {}; keyword decoration:rounding {}; keyword decoration:active_opacity 1.0; keyword decoration:inactive_opacity 1.0; keyword decoration:blur:enabled false; keyword decoration:dim_inactive {}; keyword decoration:dim_strength {:.2}",
                border_str, border_size, gaps_out, rounding, dim_inactive, dim_strength
            );
            if cmd != self.last_hypr_cmd {
                self.last_hypr_cmd = cmd.clone();
                self.last_hypr_ms = ms;
                spawn_quiet("hyprctl", &["--batch", &cmd]);
            }
        }
    }

    fn send_toast(&self, urgency: &str, title: &str, body: &str) {
        if self.has_dms {
            let dms_level = match urgency {
                "critical" => "error",
                "normal" => "warn",
                _ => "info",
            };
            spawn_quiet("dms", &["ipc", "call", "toast", dms_level, title, body]);
        } else if self.has_notify {
            spawn_quiet(
                "notify-send",
                &[
                    "-a",
                    "world.execute(me);",
                    "-u",
                    urgency,
                    "-t",
                    "2000",
                    title,
                    body,
                ],
            );
        }
    }

    pub fn update(&mut self, ms: u64, scene: SceneId, subject: &str, lyric: &str) {
        if ms.saturating_sub(self.last_title_ms) >= 180 {
            self.last_title_ms = ms;
            let clean_lyric: String = lyric.chars().take(48).collect();
            let title_seq = if clean_lyric.is_empty() {
                format!("\x1b]0;world.execute({});\x07", subject)
            } else {
                format!("\x1b]0;world.execute({}); // {}\x07", subject, clean_lyric)
            };
            let mut out = io::stdout();
            let _ = out.write_all(title_seq.as_bytes());
        }

        // 1. Desktop Theme + Wallpaper + Nightlight Choreography
        let bad_apple_ch1 = scene == SceneId::ChorusOne && ms >= 66_170 && ms < 70_020;
        let desktop_light_now = bad_apple_ch1
            || (scene == SceneId::ChallengeIllegal && ms >= 128_420 && ms < 133_900 && (ms / 460) % 2 == 0)
            || (scene == SceneId::ExecutionCount && ms >= 158_790 && ms < 162_230 && (ms / 460) % 2 == 0);
        self.set_desktop_light(desktop_light_now);

        let wp_name = if bad_apple_ch1 {
            if (ms / 460) % 2 == 0 { "white.ppm" } else { "black.ppm" }
        } else {
            match scene {
                SceneId::BootPowerOn => if (ms / 1800) % 2 == 0 { "matrix.ppm" } else { "black.ppm" },
                SceneId::WorldExecuteDrop => if (ms / 920) % 2 == 0 { "black.ppm" } else { "violet.ppm" },
                SceneId::GeometryDim | SceneId::SineAndLimits => if (ms / 2400) % 2 == 0 { "black.ppm" } else { "violet.ppm" },
                SceneId::PolarityTimeTravel => if ms >= 50_950 && ms < 54_740 {
                    if (ms / 460) % 2 == 0 { "amber.ppm" } else { "black.ppm" }
                } else {
                    "black.ppm"
                },
                SceneId::ChorusOne => if (ms / 920) % 2 == 0 { "crimson.ppm" } else { "violet.ppm" },
                SceneId::SoloRhythmShred => if (ms / 460) % 2 == 0 { "violet.ppm" } else { "black.ppm" },
                SceneId::ChallengeIllegal if ms >= 125_330 => if (ms / 460) % 2 == 0 { "bsod.ppm" } else { "crimson.ppm" },
                SceneId::ToggleTrance => if (ms / 600) % 2 == 0 { "violet.ppm" } else { "matrix.ppm" },
                SceneId::ExecutionCount => match (ms / 340) % 4 {
                    0 => "crimson.ppm",
                    1 => "white.ppm",
                    2 => "black.ppm",
                    _ => "amber.ppm",
                },
                _ => "black.ppm",
            }
        };
        self.set_wallpaper(wp_name);

        let nightlight_k = if scene == SceneId::PolarityTimeTravel && ms >= 50_950 && ms < 54_740 {
            2800
        } else if scene == SceneId::ExecutionCount {
            2400
        } else {
            0
        };
        self.set_nightlight(nightlight_k);

        // 2. Dramatic fake OSD pulses on boot, Bad Apple!!, BSOD & climax drops (never mutates real volume/brightness!)
        if self.has_noctalia && ms.saturating_sub(self.last_osd_ms) >= 650 {
            if scene == SceneId::BootPowerOn && ms < 10_000 {
                self.last_osd_ms = ms;
                let pct = ((ms as f32 / 10_000.0) * 100.0).clamp(5.0, 100.0) as u32;
                let pct_s = pct.to_string();
                spawn_quiet("noctalia", &["msg", "brightness-osd", &pct_s]);
            } else if bad_apple_ch1 {
                self.last_osd_ms = ms;
                let pct = if (ms / 460) % 2 == 0 { "100" } else { "0" };
                spawn_quiet("noctalia", &["msg", "brightness-osd", pct]);
            } else if scene == SceneId::ChallengeIllegal && ms >= 125_330 {
                self.last_osd_ms = ms;
                let pct = match (ms / 650) % 4 { 0 => "42", 1 => "69", 2 => "0", _ => "99" };
                spawn_quiet("noctalia", &["msg", "volume-osd", pct]);
            } else if scene == SceneId::ExecutionCount && ms < 162_230 {
                self.last_osd_ms = ms;
                let pct = if (ms / 650) % 2 == 0 { "100" } else { "0" };
                spawn_quiet("noctalia", &["msg", "volume-osd", pct]);
            }
        }

        // 3. Live Hyprland borders, gaps, zero blur/opacity, camera zoom
        self.update_hyprland(ms, scene, bad_apple_ch1);

        // 4. Per-scene Terminal OSC 10/11/12 colors
        if bad_apple_ch1 || (scene == SceneId::ExecutionCount && ms < 158_790 && ((ms / 750) % 4 == 2))
        {
            if (ms / 460) % 2 == 0 {
                self.set_terminal_colors("#f2f4f8", "#06060a", "#ff2a6d");
            } else {
                self.set_terminal_colors("#06060a", "#f2f4f8", "#00f5d4");
            }
        } else {
            match scene {
                SceneId::BootPowerOn => self.set_terminal_colors("#02070d", "#39ff14", "#00f5d4"),
                SceneId::WorldExecuteDrop => self.set_terminal_colors("#020308", "#00f5d4", "#ff2a6d"),
                SceneId::GeometryDim | SceneId::SineAndLimits => self.set_terminal_colors("#040410", "#e0e8ff", "#9d4edd"),
                SceneId::PolarityTimeTravel => self.set_terminal_colors("#0d0602", "#ffd166", "#ffd166"),
                SceneId::ChorusOne => self.set_terminal_colors("#07020e", "#f5f5ff", "#ff2a6d"),
                SceneId::TaxonomyOntology => self.set_terminal_colors("#02080a", "#95f9c3", "#9d4edd"),
                SceneId::SoloRhythmShred => self.set_terminal_colors("#030510", "#00f5d4", "#ffd166"),
                SceneId::VibrationComplete => self.set_terminal_colors("#02060e", "#00f5d4", "#ffd166"),
                SceneId::YouHaveLeft => self.set_terminal_colors("#020306", "#7890b0", "#ff2a6d"),
                SceneId::ChallengeIllegal => {
                    if ms >= 125_330 && (ms / 700) % 3 == 0 {
                        self.set_terminal_colors("#001880", "#ffffff", "#ffd166");
                    } else {
                        self.set_terminal_colors("#160206", "#ff5c8a", "#ffd166");
                    }
                }
                SceneId::ToggleTrance => self.set_terminal_colors("#0a0214", "#f3b8ff", "#ff2a6d"),
                SceneId::ExecutionCount => self.set_terminal_colors("#1e0106", "#ff2a6d", "#ffffff"),
                SceneId::AlgebraicLoveEnd => {
                    if ms >= 206_850 {
                        self.set_terminal_colors("#010204", "#c8d4e6", "#00f5d4");
                    } else {
                        self.set_terminal_colors("#06020b", "#ff5c8a", "#00f5d4");
                    }
                }
            }
        }

        // 5. Beat-synced Notification Pill timeline + workspace alerts + clean clears!
        if ms < 500 && self.notif_triggered.iter().any(|&v| v) {
            self.notif_triggered.fill(false);
        }
        if self.last_toast_scene != Some(scene) {
            self.last_toast_scene = Some(scene);
            if self.has_noctalia && matches!(scene, SceneId::ChallengeIllegal | SceneId::ExecutionCount) {
                spawn_quiet("noctalia", &["msg", "workspace-alert-add", "1"]);
            }
            if bad_apple_ch1 && self.has_noctalia {
                spawn_quiet("noctalia", &["msg", "notification-clear-active"]);
            }
        }
        for (idx, nc) in NOTIF_CUES.iter().enumerate() {
            if !self.notif_triggered[idx] && ms >= nc.ms {
                self.notif_triggered[idx] = true;
                // Skip stale cues if user jumped far ahead with --scene
                if ms > nc.ms + 1_800 {
                    continue;
                }
                if nc.clear_first && self.has_noctalia {
                    spawn_quiet("noctalia", &["msg", "notification-clear-active"]);
                }
                if self.has_noctalia {
                    spawn_quiet("noctalia", &["msg", "notification-show", nc.title, nc.body]);
                } else if self.has_notify {
                    spawn_quiet(
                        "notify-send",
                        &[
                            "-a",
                            nc.app,
                            "-u",
                            nc.urgency,
                            "-t",
                            nc.timeout_ms,
                            nc.title,
                            nc.body,
                        ],
                    );
                } else {
                    self.send_toast(nc.urgency, nc.title, nc.body);
                }
            }
        }
    }
}

impl Drop for ThemeDirector {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = out.write_all(b"\x1b]110\x07\x1b]111\x07\x1b]112\x07");
        let _ = out.flush();

        if self.has_hyprland && !self.last_hypr_cmd.is_empty() {
            if self.hypr_lua {
                run_quiet("hyprctl", &["eval", "hl.dispatch(hl.dsp.reload_config())"]);
            } else {
                run_quiet("hyprctl", &["reload"]);
            }
        }

        if self.has_noctalia {
            run_quiet("noctalia", &["msg", "nightlight-disable"]);
            run_quiet("noctalia", &["msg", "notification-clear-active"]);
            run_quiet("noctalia", &["msg", "workspace-alert-clear-all"]);
            if let Some(ref dnd) = self.orig_noctalia_dnd {
                if dnd.eq_ignore_ascii_case("on") || dnd.eq_ignore_ascii_case("true") {
                    run_quiet("noctalia", &["msg", "notification-dnd-set", "true"]);
                }
            }
            if let Some(ref mode) = self.orig_noctalia_mode {
                let target = if mode.eq_ignore_ascii_case("light") { "light" } else { "dark" };
                run_quiet("noctalia", &["msg", "theme-mode-set", target]);
            }
            if let Some(ref wp) = self.orig_noctalia_wp {
                run_quiet("noctalia", &["msg", "wallpaper-set", wp]);
            }
            run_quiet("noctalia", &["msg", "desktop-widgets-show"]);
            run_quiet("noctalia", &["msg", "bar-show"]);
            let _ = fs::remove_dir_all(&self.wp_dir);
        }

        if self.has_dms {
            if let Some(ref orig) = self.orig_dms_mode {
                let target = if orig.eq_ignore_ascii_case("light") { "light" } else { "dark" };
                run_quiet("dms", &["ipc", "call", "theme", target]);
            }
            run_quiet("dms", &["ipc", "call", "toast", "dismissAllPopups"]);
        }
        if self.has_gsettings {
            if let Some(ref scheme) = self.orig_color_scheme {
                run_quiet("gsettings", &["set", "org.gnome.desktop.interface", "color-scheme", scheme]);
            }
        }
    }
}
