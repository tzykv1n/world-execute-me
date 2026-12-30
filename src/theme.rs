use std::io::{self, Write};
use std::process::{Command, Stdio};

use crate::lyrics::SceneId;

pub struct ThemeDirector {
    orig_dms_mode: Option<String>,
    orig_color_scheme: Option<String>,
    has_dms: bool,
    has_gsettings: bool,
    has_hyprland: bool,
    hypr_lua: bool,
    has_notify: bool,
    last_term_bg: &'static str,
    last_term_fg: &'static str,
    last_desktop_light: Option<bool>,
    last_toast_scene: Option<SceneId>,
    last_hypr_cmd: String,
    last_hypr_ms: u64,
    last_title_ms: u64,
}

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

pub fn detect_hypr_lua() -> bool {
    capture_trimmed("hyprctl", &["eval", "return 1"])
        .map(|s| s == "ok")
        .unwrap_or(false)
}

impl ThemeDirector {
    pub fn enter() -> Self {
        let has_dms = cmd_exists("dms");
        let has_gsettings = cmd_exists("gsettings");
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

        let mut td = Self {
            orig_dms_mode,
            orig_color_scheme,
            has_dms,
            has_gsettings,
            has_hyprland,
            hypr_lua,
            has_notify,
            last_term_bg: "",
            last_term_fg: "",
            last_desktop_light: None,
            last_toast_scene: None,
            last_hypr_cmd: String::new(),
            last_hypr_ms: 0,
            last_title_ms: 0,
        };
        td.set_terminal_colors("#04060e", "#e6f1ff", "#00f5d4");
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

    fn set_desktop_light(&mut self, light: bool) {
        if self.last_desktop_light == Some(light) {
            return;
        }
        self.last_desktop_light = Some(light);
        if self.has_dms {
            spawn_quiet(
                "dms",
                &["ipc", "call", "theme", if light { "light" } else { "dark" }],
            );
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
    ) -> (&'static [&'static str], u32, u32, u32, u32, bool, f32) {
        // Returns: (colors, angle_deg, border_size, rounding, gaps_out, dim_inactive, dim_strength)
        let beat_half = ((ms / 462) % 2) == 0;
        let spin_deg = ((ms / 35) % 360) as u32;
        if bad_apple_ch1 {
            if beat_half {
                (
                    &["rgba(ffffffff)", "rgba(06060aff)"],
                    45,
                    4,
                    0,
                    6,
                    true,
                    0.58,
                )
            } else {
                (
                    &["rgba(06060aff)", "rgba(ffffffff)"],
                    135,
                    4,
                    0,
                    6,
                    true,
                    0.58,
                )
            }
        } else {
            match scene {
                SceneId::BootPowerOn => (
                    &["rgba(00f5d4ff)", "rgba(39ff14ff)"],
                    45,
                    3,
                    0,
                    6,
                    true,
                    0.28,
                ),
                SceneId::WorldExecuteDrop => (
                    &["rgba(00f5d4ff)", "rgba(ff2a6dff)"],
                    spin_deg,
                    4,
                    4,
                    if beat_half { 10 } else { 6 },
                    true,
                    0.38,
                ),
                SceneId::GeometryDim | SceneId::SineAndLimits => (
                    &["rgba(9d4eddff)", "rgba(00f5d4ff)"],
                    spin_deg,
                    3,
                    8,
                    6,
                    true,
                    0.26,
                ),
                SceneId::PolarityTimeTravel => (
                    &["rgba(ffd166ff)", "rgba(00f5d4ff)"],
                    if beat_half { 45 } else { 135 },
                    3,
                    10,
                    6,
                    true,
                    0.30,
                ),
                SceneId::ChorusOne => (
                    &["rgba(ff2a6dff)", "rgba(9d4eddff)"],
                    spin_deg,
                    4,
                    6,
                    if beat_half { 9 } else { 6 },
                    true,
                    0.38,
                ),
                SceneId::TaxonomyOntology => (
                    &["rgba(95f9c3ff)", "rgba(9d4eddff)"],
                    45,
                    3,
                    8,
                    6,
                    true,
                    0.25,
                ),
                SceneId::SoloRhythmShred => (
                    &["rgba(00f5d4ff)", "rgba(ffd166ff)", "rgba(ff2a6dff)"],
                    spin_deg,
                    if beat_half { 4 } else { 3 },
                    6,
                    if beat_half { 10 } else { 6 },
                    true,
                    0.32,
                ),
                SceneId::VibrationComplete => (
                    &["rgba(00f5d4ff)", "rgba(ffd166ff)"],
                    spin_deg,
                    3,
                    8,
                    6,
                    true,
                    0.28,
                ),
                SceneId::YouHaveLeft => (
                    &["rgba(4a5a7acc)", "rgba(1e2438cc)"],
                    90,
                    2,
                    2,
                    6,
                    true,
                    0.62,
                ),
                SceneId::ChallengeIllegal => {
                    if ms >= 125_330 && ((ms / 460) % 2 == 0) {
                        (
                            &["rgba(0044ffff)", "rgba(ffffffff)"],
                            45,
                            4,
                            0,
                            if beat_half { 12 } else { 5 },
                            true,
                            0.50,
                        )
                    } else {
                        (
                            &["rgba(ff2a6dff)", "rgba(ffd166ff)"],
                            135,
                            5,
                            0,
                            if beat_half { 11 } else { 6 },
                            true,
                            0.45,
                        )
                    }
                }
                SceneId::ToggleTrance => (
                    &["rgba(f3b8ffff)", "rgba(00f5d4ff)", "rgba(ff2a6dff)"],
                    spin_deg,
                    if beat_half { 5 } else { 3 },
                    8,
                    if beat_half { 11 } else { 6 },
                    true,
                    0.40,
                ),
                SceneId::ExecutionCount => {
                    let gap = if beat_half { 14 } else { 4 };
                    let bsz = if beat_half { 5 } else { 3 };
                    if beat_half {
                        (
                            &["rgba(ff2a6dff)", "rgba(ffffffff)"],
                            45,
                            bsz,
                            0,
                            gap,
                            true,
                            0.55,
                        )
                    } else {
                        (
                            &["rgba(ffd166ff)", "rgba(ff2a6dff)"],
                            135,
                            bsz,
                            0,
                            gap,
                            true,
                            0.55,
                        )
                    }
                }
                SceneId::AlgebraicLoveEnd => {
                    if ms >= 206_850 {
                        (
                            &["rgba(333c4acc)"],
                            0,
                            1,
                            0,
                            6,
                            true,
                            0.72,
                        )
                    } else {
                        (
                            &["rgba(ff5c8aff)", "rgba(00f5d4ff)"],
                            spin_deg,
                            3,
                            6,
                            6,
                            true,
                            0.35,
                        )
                    }
                }
            }
        }
    }

    /// Apply live in-memory Hyprland runtime effects.
    /// Supports both Hyprland 0.57+ Lua API (`hyprctl eval 'hl.config(...)'`) and classic `hyprctl --batch`.
    fn update_hyprland(&mut self, ms: u64, scene: SceneId, bad_apple_ch1: bool) {
        if !self.has_hyprland {
            return;
        }
        if ms.saturating_sub(self.last_hypr_ms) < 220 {
            return;
        }

        let (colors, angle, border_size, rounding, gaps_out, dim_inactive, dim_strength) =
            Self::build_hypr_style(ms, scene, bad_apple_ch1);

        if self.hypr_lua {
            let quoted_cols: Vec<String> = colors.iter().map(|c| format!("\"{}\"", c)).collect();
            let active_border = if quoted_cols.len() == 1 {
                quoted_cols[0].clone()
            } else {
                format!(
                    "{{ colors = {{ {} }}, angle = {} }}",
                    quoted_cols.join(", "),
                    angle
                )
            };
            let lua = format!(
                "hl.config({{ general = {{ col = {{ active_border = {} }}, border_size = {}, gaps_out = {} }}, decoration = {{ rounding = {}, dim_inactive = {}, dim_strength = {:.2} }} }})",
                active_border, border_size, gaps_out, rounding, dim_inactive, dim_strength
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
                "keyword general:col.active_border {}; keyword general:border_size {}; keyword general:gaps_out {}; keyword decoration:rounding {}; keyword decoration:dim_inactive {}; keyword decoration:dim_strength {:.2}",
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
                    "2200",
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

        // 1. Desktop Theme Choreography (Bad Apple!!, Illegal Arguments, Ein..Liu)
        let bad_apple_ch1 = scene == SceneId::ChorusOne && ms >= 66_170 && ms < 70_020;
        let desktop_light_now = bad_apple_ch1
            || (scene == SceneId::ChallengeIllegal && ms >= 128_420 && ms < 133_900)
            || (scene == SceneId::ExecutionCount && ms >= 158_790 && ms < 162_230);
        self.set_desktop_light(desktop_light_now);

        // 2. Live Hyprland runtime border / rounding / gaps / dimming pulses
        self.update_hyprland(ms, scene, bad_apple_ch1);

        // 3. Per-scene Terminal OSC 10/11/12 colors
        if bad_apple_ch1 || (scene == SceneId::ExecutionCount && ms < 158_790 && ((ms / 750) % 4 == 2))
        {
            let flip_light = (ms / 460) % 2 == 0;
            if flip_light {
                self.set_terminal_colors("#f2f4f8", "#06060a", "#ff2a6d");
            } else {
                self.set_terminal_colors("#06060a", "#f2f4f8", "#00f5d4");
            }
        } else {
            match scene {
                SceneId::BootPowerOn => self.set_terminal_colors("#040910", "#39ff14", "#00f5d4"),
                SceneId::WorldExecuteDrop => {
                    self.set_terminal_colors("#04060e", "#00f5d4", "#ff2a6d")
                }
                SceneId::GeometryDim | SceneId::SineAndLimits => {
                    self.set_terminal_colors("#060714", "#e0e8ff", "#9d4edd");
                }
                SceneId::PolarityTimeTravel => {
                    self.set_terminal_colors("#100904", "#ffd166", "#ffd166")
                }
                SceneId::ChorusOne => self.set_terminal_colors("#0a0512", "#f5f5ff", "#ff2a6d"),
                SceneId::TaxonomyOntology => {
                    self.set_terminal_colors("#050c0e", "#95f9c3", "#9d4edd")
                }
                SceneId::SoloRhythmShred => {
                    self.set_terminal_colors("#060814", "#00f5d4", "#ffd166")
                }
                SceneId::VibrationComplete => {
                    self.set_terminal_colors("#040a14", "#00f5d4", "#ffd166")
                }
                SceneId::YouHaveLeft => self.set_terminal_colors("#030408", "#7890b0", "#ff2a6d"),
                SceneId::ChallengeIllegal => {
                    if ms >= 125_330 && (ms / 700) % 3 == 0 {
                        self.set_terminal_colors("#001880", "#ffffff", "#ffd166");
                    } else {
                        self.set_terminal_colors("#180308", "#ff5c8a", "#ffd166");
                    }
                }
                SceneId::ToggleTrance => self.set_terminal_colors("#0d0418", "#f3b8ff", "#ff2a6d"),
                SceneId::ExecutionCount => {
                    self.set_terminal_colors("#220208", "#ff2a6d", "#ffffff")
                }
                SceneId::AlgebraicLoveEnd => {
                    if ms >= 206_850 {
                        self.set_terminal_colors("#020408", "#c8d4e6", "#00f5d4");
                    } else {
                        self.set_terminal_colors("#08030e", "#ff5c8a", "#00f5d4");
                    }
                }
            }
        }

        // 4. Minimal cryptic notifications on key story beats
        if self.last_toast_scene != Some(scene) {
            self.last_toast_scene = Some(scene);
            match scene {
                SceneId::WorldExecuteDrop => {
                    let msg = format!("world.execute({});", subject);
                    self.send_toast("low", "0xCAFEBABE", &msg);
                }
                SceneId::YouHaveLeft => {
                    self.send_toast("normal", "ENOENT", "characters/you.chr");
                }
                SceneId::ChallengeIllegal => {
                    self.send_toast("critical", "0x000000ED", "IllegalArgumentException");
                }
                SceneId::ExecutionCount => {
                    self.send_toast("critical", "SIGKILL", "rm -rf --no-preserve-root /*");
                }
                _ => {}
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
                let _ = Command::new("hyprctl")
                    .args(["eval", "hl.dispatch(hl.dsp.reload_config())"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            } else {
                let _ = Command::new("hyprctl")
                    .args(["reload"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }

        if self.has_dms {
            if let Some(ref orig) = self.orig_dms_mode {
                let target = if orig.eq_ignore_ascii_case("light") {
                    "light"
                } else {
                    "dark"
                };
                let _ = Command::new("dms")
                    .args(["ipc", "call", "theme", target])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            let _ = Command::new("dms")
                .args(["ipc", "call", "toast", "dismissAllPopups"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        if self.has_gsettings {
            if let Some(ref scheme) = self.orig_color_scheme {
                let _ = Command::new("gsettings")
                    .args([
                        "set",
                        "org.gnome.desktop.interface",
                        "color-scheme",
                        scheme,
                    ])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
    }
}
