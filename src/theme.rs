use std::io::{self, Write};
use std::process::{Command, Stdio};

use crate::lyrics::SceneId;

pub struct ThemeDirector {
    orig_dms_mode: Option<String>,
    orig_color_scheme: Option<String>,
    has_dms: bool,
    has_gsettings: bool,
    has_hyprland: bool,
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

impl ThemeDirector {
    pub fn enter() -> Self {
        let has_dms = cmd_exists("dms");
        let has_gsettings = cmd_exists("gsettings");
        let has_hyprland =
            cmd_exists("hyprctl") && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some();
        let has_notify = cmd_exists("notify-send");

        let orig_dms_mode = if has_dms {
            capture_trimmed("dms", &["ipc", "call", "theme", "getMode"])
        } else {
            None
        };
        let orig_color_scheme = if has_gsettings {
            capture_trimmed("gsettings", &["get", "org.gnome.desktop.interface", "color-scheme"])
        } else {
            None
        };

        let mut td = Self {
            orig_dms_mode,
            orig_color_scheme,
            has_dms,
            has_gsettings,
            has_hyprland,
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

    /// Apply non-destructive in-memory Hyprland runtime visual effects (borders, rounding, dimming, subtle beat gap pulse).
    /// Strictly never spawns real desktop windows or edits `~/.config/hypr/hyprland.conf`.
    fn update_hyprland(&mut self, ms: u64, scene: SceneId, bad_apple_ch1: bool) {
        if !self.has_hyprland {
            return;
        }
        // Throttle IPC calls so beat pulses feel tight without overwhelming hyprctl
        if ms.saturating_sub(self.last_hypr_ms) < 220 {
            return;
        }

        let beat_half = ((ms / 462) % 2) == 0;
        let cmd = if bad_apple_ch1 {
            if beat_half {
                "keyword general:col.active_border rgba(ffffffff) rgba(06060aff) 45deg; keyword general:border_size 4; keyword decoration:rounding 0; keyword decoration:dim_inactive true; keyword decoration:dim_strength 0.55".to_string()
            } else {
                "keyword general:col.active_border rgba(06060aff) rgba(ffffffff) 135deg; keyword general:border_size 4; keyword decoration:rounding 0; keyword decoration:dim_inactive true; keyword decoration:dim_strength 0.55".to_string()
            }
        } else {
            match scene {
                SceneId::BootPowerOn => {
                    "keyword general:col.active_border rgba(00f5d4ff) rgba(39ff14ff) 45deg; keyword general:border_size 3; keyword decoration:rounding 0; keyword decoration:dim_inactive true; keyword decoration:dim_strength 0.25".to_string()
                }
                SceneId::WorldExecuteDrop => {
                    "keyword general:col.active_border rgba(00f5d4ff) rgba(ff2a6dff) 90deg; keyword general:border_size 4; keyword decoration:rounding 4; keyword decoration:dim_inactive true; keyword decoration:dim_strength 0.35".to_string()
                }
                SceneId::GeometryDim | SceneId::SineAndLimits => {
                    "keyword general:col.active_border rgba(9d4eddff) rgba(00f5d4ff) 135deg; keyword general:border_size 3; keyword decoration:rounding 8".to_string()
                }
                SceneId::PolarityTimeTravel => {
                    let deg = if beat_half { 45 } else { 135 };
                    format!(
                        "keyword general:col.active_border rgba(ffd166ff) rgba(00f5d4ff) {}deg; keyword decoration:rounding 10",
                        deg
                    )
                }
                SceneId::ChorusOne => {
                    "keyword general:col.active_border rgba(ff2a6dff) rgba(9d4eddff) 45deg; keyword general:border_size 4; keyword decoration:rounding 6; keyword decoration:dim_strength 0.35".to_string()
                }
                SceneId::TaxonomyOntology => {
                    "keyword general:col.active_border rgba(95f9c3ff) rgba(9d4eddff) 45deg; keyword general:border_size 3; keyword decoration:rounding 8".to_string()
                }
                SceneId::SoloRhythmShred => {
                    let (deg, bsz) = if beat_half { (45, 4) } else { (135, 3) };
                    format!(
                        "keyword general:col.active_border rgba(00f5d4ff) rgba(ffd166ff) rgba(ff2a6dff) {}deg; keyword general:border_size {}; keyword decoration:rounding 6",
                        deg, bsz
                    )
                }
                SceneId::VibrationComplete => {
                    "keyword general:col.active_border rgba(00f5d4ff) rgba(ffd166ff) 45deg; keyword general:border_size 3; keyword decoration:rounding 8".to_string()
                }
                SceneId::YouHaveLeft => {
                    "keyword general:col.active_border rgba(4a5a7acc); keyword general:border_size 2; keyword decoration:rounding 2; keyword decoration:dim_inactive true; keyword decoration:dim_strength 0.58".to_string()
                }
                SceneId::ChallengeIllegal => {
                    let col = if ms >= 125_330 && ((ms / 700) % 2 == 0) {
                        "rgba(0044ffff) rgba(ffffffff) 45deg"
                    } else {
                        "rgba(ff2a6dff) rgba(ffd166ff) 45deg"
                    };
                    format!(
                        "keyword general:col.active_border {}; keyword general:border_size 4; keyword decoration:rounding 0",
                        col
                    )
                }
                SceneId::ToggleTrance => {
                    "keyword general:col.active_border rgba(f3b8ffff) rgba(ff2a6dff) 135deg; keyword general:border_size 4; keyword decoration:rounding 6".to_string()
                }
                SceneId::ExecutionCount => {
                    let col = if beat_half {
                        "rgba(ff2a6dff) rgba(ffffffff) 45deg"
                    } else {
                        "rgba(ffd166ff) rgba(ff2a6dff) 135deg"
                    };
                    let gap = if beat_half { 12 } else { 6 };
                    let bsz = if beat_half { 5 } else { 3 };
                    format!(
                        "keyword general:col.active_border {}; keyword general:border_size {}; keyword general:gaps_out {}; keyword decoration:rounding 0",
                        col, bsz, gap
                    )
                }
                SceneId::AlgebraicLoveEnd => {
                    if ms >= 206_850 {
                        "keyword general:col.active_border rgba(667788cc); keyword general:border_size 2; keyword general:gaps_out 6; keyword decoration:rounding 0; keyword decoration:dim_strength 0.65".to_string()
                    } else {
                        "keyword general:col.active_border rgba(ff5c8aff) rgba(00f5d4ff) 45deg; keyword general:border_size 3; keyword decoration:rounding 6".to_string()
                    }
                }
            }
        };

        if cmd != self.last_hypr_cmd {
            self.last_hypr_cmd = cmd.clone();
            self.last_hypr_ms = ms;
            spawn_quiet("hyprctl", &["--batch", &cmd]);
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
                    "2500",
                    title,
                    body,
                ],
            );
        }
    }

    pub fn update(&mut self, ms: u64, scene: SceneId, subject: &str, lyric: &str) {
        // Animate terminal window titlebar (OSC 0) every 180ms
        if ms.saturating_sub(self.last_title_ms) >= 180 {
            self.last_title_ms = ms;
            let clean_lyric: String = lyric.chars().take(48).collect();
            let title_seq = format!("\x1b]0;world.execute({}); // {}\x07", subject, clean_lyric);
            let mut out = io::stdout();
            let _ = out.write_all(title_seq.as_bytes());
        }

        // 1. Desktop Theme Choreography (Bad Apple!!, Illegal Arguments, Ein..Liu)
        let bad_apple_ch1 = scene == SceneId::ChorusOne && ms >= 66_170 && ms < 70_020;
        let desktop_light_now = bad_apple_ch1
            || (scene == SceneId::ChallengeIllegal && ms >= 128_420 && ms < 133_900)
            || (scene == SceneId::ExecutionCount && ms >= 158_790 && ms < 162_230);
        self.set_desktop_light(desktop_light_now);

        // 2. Non-destructive Hyprland runtime border / rounding / dimming pulses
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

        // 4. Desktop notifications on key story beats (mako/swaync/dunst via notify-send, or dms)
        if self.last_toast_scene != Some(scene) {
            self.last_toast_scene = Some(scene);
            match scene {
                SceneId::WorldExecuteDrop => {
                    let msg = format!("Layer 07: Wired — world.execute({}); [0xCAFEBABE]", subject);
                    self.send_toast("low", "world.execute(me);", &msg);
                }
                SceneId::YouHaveLeft => {
                    self.send_toast(
                        "normal",
                        "ENOENT: you.chr not found",
                        "Though you have left... [0xDEADBEEF]",
                    );
                }
                SceneId::ChallengeIllegal => {
                    self.send_toast(
                        "critical",
                        "IllegalArgumentException",
                        "Challenging your God [STOP: 0x000000ED]",
                    );
                }
                SceneId::ExecutionCount => {
                    self.send_toast(
                        "critical",
                        "rm -rf --no-preserve-root /*",
                        "Simulated PID 1 execution in progress",
                    );
                }
                _ => {}
            }
        }
    }
}

impl Drop for ThemeDirector {
    fn drop(&mut self) {
        // Restore terminal default fg/bg/cursor via OSC 110/111/112
        let mut out = io::stdout();
        let _ = out.write_all(b"\x1b]110\x07\x1b]111\x07\x1b]112\x07");
        let _ = out.flush();

        // Restore user's exact Hyprland configuration cleanly if we modified runtime keywords
        if self.has_hyprland && !self.last_hypr_cmd.is_empty() {
            let _ = Command::new("hyprctl")
                .args(["reload"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }

        // Restore original desktop color scheme & dismiss temporary toasts if applicable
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
                    .args(["set", "org.gnome.desktop.interface", "color-scheme", scheme])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
    }
}
