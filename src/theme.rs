use std::io::{self, Write};
use std::process::{Command, Stdio};

use crate::lyrics::SceneId;

pub struct ThemeDirector {
    orig_dms_mode: Option<String>,
    orig_color_scheme: Option<String>,
    has_dms: bool,
    has_gsettings: bool,
    has_niri: bool,
    last_term_bg: &'static str,
    last_term_fg: &'static str,
    last_desktop_light: Option<bool>,
    last_toast_scene: Option<SceneId>,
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
    let s = String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string();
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
        let has_niri = cmd_exists("niri") && std::env::var_os("NIRI_SOCKET").is_some();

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
            has_niri,
            last_term_bg: "",
            last_term_fg: "",
            last_desktop_light: None,
            last_toast_scene: None,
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
            spawn_quiet("dms", &["ipc", "call", "theme", if light { "light" } else { "dark" }]);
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
        if self.has_niri {
            spawn_quiet("niri", &["msg", "action", "do-screen-transition"]);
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

        // 1. Deliberate Desktop Theme Choreography (Bad Apple!!, Illegal Arguments, Ein..Liu)
        let bad_apple_ch1 = scene == SceneId::ChorusOne && ms >= 66_400 && ms < 70_400;
        let desktop_light_now = bad_apple_ch1
            || (scene == SceneId::ChallengeIllegal && ms >= 158_500 && ms < 162_540)
            || (scene == SceneId::ExecutionCount && ms >= 173_610 && ms < 177_310);
        self.set_desktop_light(desktop_light_now);

        // 2. Fast, silky per-scene Terminal OSC 10/11/12 colors
        if bad_apple_ch1 || (scene == SceneId::ExecutionCount && ms < 173_610 && ((ms / 750) % 4 == 2)) {
            let flip_light = (ms / 460) % 2 == 0;
            if flip_light {
                self.set_terminal_colors("#f2f4f8", "#06060a", "#ff2a6d");
            } else {
                self.set_terminal_colors("#06060a", "#f2f4f8", "#00f5d4");
            }
        } else {
            match scene {
                SceneId::BootPowerOn => self.set_terminal_colors("#040910", "#39ff14", "#00f5d4"),
                SceneId::WorldExecuteDrop => self.set_terminal_colors("#04060e", "#00f5d4", "#ff2a6d"),
                SceneId::GeometryDim | SceneId::SineAndLimits => {
                    self.set_terminal_colors("#060714", "#e0e8ff", "#9d4edd");
                }
                SceneId::PolarityTimeTravel => self.set_terminal_colors("#100904", "#ffd166", "#ffd166"),
                SceneId::ChorusOne => self.set_terminal_colors("#0a0512", "#f5f5ff", "#ff2a6d"),
                SceneId::SoloRhythmShred => self.set_terminal_colors("#060814", "#00f5d4", "#ffd166"),
                SceneId::TaxonomyOntology => self.set_terminal_colors("#050c0e", "#95f9c3", "#9d4edd"),
                SceneId::ToggleTrance => self.set_terminal_colors("#0d0418", "#f3b8ff", "#ff2a6d"),
                SceneId::VibrationComplete => self.set_terminal_colors("#040a14", "#00f5d4", "#ffd166"),
                SceneId::YouHaveLeft => self.set_terminal_colors("#030408", "#7890b0", "#ff2a6d"),
                SceneId::ChallengeIllegal => {
                    if ms >= 155_150 && (ms / 700) % 3 == 0 {
                        self.set_terminal_colors("#001880", "#ffffff", "#ffd166");
                    } else {
                        self.set_terminal_colors("#180308", "#ff5c8a", "#ffd166");
                    }
                }
                SceneId::ExecutionCount => self.set_terminal_colors("#220208", "#ff2a6d", "#ffffff"),
                SceneId::AlgebraicLoveEnd => {
                    if ms >= 206_850 {
                        self.set_terminal_colors("#020408", "#c8d4e6", "#00f5d4");
                    } else {
                        self.set_terminal_colors("#08030e", "#ff5c8a", "#00f5d4");
                    }
                }
            }
        }

        // 2. Subtle DMS desktop notifications on key story beats
        if self.has_dms && self.last_toast_scene != Some(scene) {
            self.last_toast_scene = Some(scene);
            match scene {
                SceneId::WorldExecuteDrop => {
                    let msg = format!("Layer 07: Wired — world.execute({}); [0xCAFEBABE]", subject);
                    spawn_quiet("dms", &["ipc", "call", "toast", "info", "world.execute(me);", &msg]);
                }
                SceneId::YouHaveLeft => {
                    spawn_quiet(
                        "dms",
                        &[
                            "ipc",
                            "call",
                            "toast",
                            "warn",
                            "ENOENT: you.chr not found",
                            "Though you have left... [0xDEADBEEF]",
                        ],
                    );
                }
                SceneId::ChallengeIllegal => {
                    spawn_quiet(
                        "dms",
                        &[
                            "ipc",
                            "call",
                            "toast",
                            "error",
                            "IllegalArgumentException",
                            "Challenging your God [STOP: 0x000000ED]",
                        ],
                    );
                }
                SceneId::ExecutionCount => {
                    spawn_quiet(
                        "dms",
                        &[
                            "ipc",
                            "call",
                            "toast",
                            "error",
                            "rm -rf --no-preserve-root /*",
                            "Killing PID 1 — Operating System wipe in progress",
                        ],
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

        // Restore original desktop theme & dismiss any temporary toasts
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
