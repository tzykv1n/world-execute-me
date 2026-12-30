use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

use crate::canvas::{Canvas, Rgb};
use crate::lyrics::{active_word_at, cue_at, SceneId};

#[derive(Clone, Copy)]
pub enum LogKind {
    Command,
    Created,
    Read,
    Deleted,
    Error,
    System,
}

pub struct ShellLogEntry {
    pub kind: LogKind,
    pub text: String,
    pub timestamp_ms: u64,
}

pub struct ShellSandbox {
    pub root: PathBuf,
    pub logs: VecDeque<ShellLogEntry>,
    created_files: Vec<PathBuf>,
    last_step: usize,
}

impl ShellSandbox {
    pub fn new() -> Self {
        let pid = std::process::id();
        let root = std::env::temp_dir().join(format!("world.execute(me)-{}", pid));
        let _ = fs::create_dir_all(&root);
        let mut s = Self {
            root: root.clone(),
            logs: VecDeque::with_capacity(24),
            created_files: Vec::new(),
            last_step: 0,
        };
        s.push(LogKind::Command, 0, format!("$ mkdir -p {}", root.display()));
        s.push(LogKind::System, 0, "0xCAFEBABE".to_string());
        s
    }

    fn push(&mut self, kind: LogKind, ms: u64, text: impl Into<String>) {
        if self.logs.len() >= 10 {
            self.logs.pop_front();
        }
        self.logs.push_back(ShellLogEntry {
            kind,
            text: text.into(),
            timestamp_ms: ms,
        });
    }

    fn create_and_read(&mut self, ms: u64, name: &str, content: &str) {
        let path = self.root.join(name);
        self.push(LogKind::Command, ms, format!("$ cat > {}", name));
        match fs::write(&path, content) {
            Ok(()) => {
                if !self.created_files.contains(&path) {
                    self.created_files.push(path.clone());
                }
                self.push(
                    LogKind::Created,
                    ms,
                    format!("+ {} ({}B)", name, content.len()),
                );
            }
            Err(e) => {
                self.push(LogKind::Error, ms, format!("! {} ({})", name, e));
            }
        }
    }

    fn delete_file(&mut self, ms: u64, name: &str) {
        let path = self.root.join(name);
        self.push(LogKind::Command, ms, format!("$ rm -f {}", name));
        match fs::remove_file(&path) {
            Ok(()) => {
                self.created_files.retain(|p| p != &path);
                self.push(LogKind::Deleted, ms, format!("- {}", name));
            }
            Err(e) => {
                self.push(LogKind::Error, ms, format!("rm: {}: {}", name, e));
            }
        }
    }

    fn read_missing_for_error(&mut self, ms: u64, name: &str) {
        let path = self.root.join(name);
        self.push(LogKind::Command, ms, format!("$ cat {}", name));
        match fs::read_to_string(&path) {
            Ok(txt) => self.push(LogKind::Read, ms, txt),
            Err(e) => {
                self.push(LogKind::Error, ms, format!("ENOENT: {} ({})", name, e));
            }
        }
    }

    pub fn update_to(&mut self, ms: u64) {
        let milestones: &[(usize, u64)] = &[
            (1, 30),
            (2, 1_380),
            (3, 5_160),
            (4, 9_750),
            (5, 14_780),
            (6, 29_280),
            (7, 33_010),
            (8, 36_770),
            (9, 40_360),
            (10, 44_040),
            (11, 50_950),
            (12, 58_650),
            (13, 66_170),
            (14, 73_530),
            (15, 77_160),
            (16, 80_930),
            (17, 84_600),
            (18, 88_340),
            (19, 95_280),
            (20, 103_030),
            (21, 110_400),
            (22, 113_750),
            (23, 117_950),
            (24, 125_330),
            (25, 130_740),
            (26, 133_900),
            (27, 147_520),
            (28, 152_430),
            (29, 158_790),
            (30, 162_230),
            (31, 167_750),
            (32, 176_960),
            (33, 184_330),
            (34, 193_460),
            (35, 205_560),
            (36, 206_850),
        ];

        for &(step, t) in milestones {
            if self.last_step < step && ms >= t {
                self.last_step = step;
                self.fire_step(step, ms);
            }
        }
    }

    fn fire_step(&mut self, step: usize, ms: u64) {
        match step {
            1 => self.create_and_read(ms, "power.drv", "ON\n"),
            2 => self.create_and_read(ms, "pieces.obj", "PROTECTION=1\n"),
            3 => self.create_and_read(ms, "me.java", "new Lovable(\"me\",0,true,-1);\n"),
            4 => self.create_and_read(ms, "world.init", "0xCAFEBABE\n"),
            5 => self.push(LogKind::Command, ms, "$ world.execute(me);".to_string()),
            6 => self.create_and_read(ms, "points.vec", "R^4\n"),
            7 => self.create_and_read(ms, "circle.tau", "2πr\n"),
            8 => self.create_and_read(ms, "sine.tan", "df/dx=cos(x)\n"),
            9 => self.create_and_read(ms, "limit.inf", "∞\n"),
            10 => self.create_and_read(ms, "polarity.io", "AC<->DC\n"),
            11 => self.create_and_read(ms, "worldline", "0617 <-> -3691\n"),
            12 => self.create_and_read(ms, "stim.q", "Δ\n"),
            13 => {
                self.create_and_read(ms, "happy.sig", "1\n");
                self.delete_file(ms, "pieces.obj");
            }
            14 => self.create_and_read(ms, "eggplant.bio", "C6H6O\n"),
            15 => self.create_and_read(ms, "tomato.bio", "C40H56\n"),
            16 => self.create_and_read(ms, "tabby.chr", "|ψ⟩\n"),
            17 => self.create_and_read(ms, "godel.thm", "∀x\n"),
            18 => self.create_and_read(ms, "chart.osu", "130\n"),
            19 => self.create_and_read(ms, "role.sw", "S<->M\n"),
            20 => self.create_and_read(ms, "wave.bin", "cos(nπx)cos(mπy)\n"),
            21 => self.delete_file(ms, "world.init"),
            22 => self.read_missing_for_error(ms, "you.chr"),
            23 => {
                self.delete_file(ms, "eggplant.bio");
                self.delete_file(ms, "tomato.bio");
                self.delete_file(ms, "polarity.io");
            }
            24 => self.push(LogKind::Error, ms, "IllegalArgumentException".to_string()),
            25 => self.read_missing_for_error(ms, "god/grace"),
            26 => self.push(LogKind::Command, ms, "$ ./solo --rk4".to_string()),
            27 => {
                self.delete_file(ms, "tabby.chr");
                self.delete_file(ms, "sine.tan");
                self.push(LogKind::Error, ms, "$ rm -rf --no-preserve-root /*".to_string());
            }
            28 => self.push(LogKind::Error, ms, "unlink /lib/libc.so.6".to_string()),
            29 => self.push(LogKind::System, ms, "1 2 3 4 5 6".to_string()),
            30 => {
                self.delete_file(ms, "circle.tau");
                self.delete_file(ms, "points.vec");
                self.push(LogKind::Error, ms, "unlink /proc/1/exe".to_string());
            }
            31 => {
                self.delete_file(ms, "chart.osu");
                self.push(LogKind::Error, ms, "SIGKILL PID 1".to_string());
            }
            32 => self.create_and_read(ms, "love.eq", "(x²+y²-1)³=x²y³\n"),
            33 => self.read_missing_for_error(ms, "/dev/free"),
            34 => self.push(LogKind::Error, ms, "umount /boot".to_string()),
            35 => {
                let _ = fs::remove_dir_all(&self.root);
                self.created_files.clear();
                self.push(LogKind::Error, ms, "rm /boot/vmlinuz".to_string());
            }
            36 => self.push(LogKind::Error, ms, "PXE-E61".to_string()),
            _ => {}
        }
    }

    /// Ultra-clean minimal top runner (suppressed during pure visual moments like Rickroll / Bad Apple!! / HALT)
    pub fn render_overlay(&self, canvas: &mut Canvas, ms: u64) {
        if canvas.rows < 10 || canvas.cols < 42 {
            return;
        }
        // Keep pure visual cameos spotless (zero distracting lyrics/text!)
        let bad_apple_ch1 = ms >= 66_170 && ms < 70_020;
        let rick_1 = ms >= 91_440 && ms < 95_280;
        let rick_2 = ms >= 169_610 && ms < 173_110;
        let halted = ms >= 206_850;
        if bad_apple_ch1 || rick_1 || rick_2 || halted {
            return;
        }

        let cue = cue_at(ms);
        let max_w = canvas.cols.saturating_sub(4);
        // Row 1: terse line counter only (no bloated scene description tags!)
        let code_hdr = format!(":{:03}", cue.java_line);
        canvas.draw_text(2, 1, &code_hdr, Rgb::CYAN.scale(0.8), Some(Rgb::new(4, 7, 15)), true);

        // Row 2: crisp word-by-word highlight runner
        let lyric_y = 2isize;
        if let Some((_, active_idx, slot)) = active_word_at(ms) {
            canvas.draw_text(2, lyric_y, "› ", Rgb::GOLD, Some(Rgb::new(4, 7, 15)), true);
            let mut x = 4isize;
            for (wi, w) in cue.words.iter().enumerate() {
                let wlen = w.text.chars().count() as isize;
                if x + wlen >= canvas.cols as isize - 2 {
                    break;
                }
                let is_curr = wi == active_idx && ms < slot.end_ms;
                let (fg, bg_opt, bold) = if is_curr {
                    (
                        Rgb::new(5, 8, 16),
                        Some(if w.emph { Rgb::GOLD } else { Rgb::CYAN }),
                        true,
                    )
                } else if wi < active_idx {
                    (Rgb::MATRIX_GREEN.scale(0.85), Some(Rgb::new(4, 7, 15)), false)
                } else {
                    (Rgb::new(82, 98, 128), Some(Rgb::new(4, 7, 15)), false)
                };
                canvas.draw_text(x, lyric_y, w.text, fg, bg_opt, bold);
                x += wlen + 1;
            }
        } else if cue.scene == SceneId::WorldExecuteDrop {
            canvas.draw_text(2, lyric_y, "world.execute(me);", Rgb::GOLD, Some(Rgb::new(4, 7, 15)), true);
        }

        // Rows 3..=6: subtle compact rolling FS log
        let max_lines = if canvas.rows >= 32 { 4 } else { 2 };
        let start_y = 3isize;
        let skip = self.logs.len().saturating_sub(max_lines);
        for (i, entry) in self.logs.iter().skip(skip).enumerate() {
            let age_ms = ms.saturating_sub(entry.timestamp_ms);
            let fade = if age_ms > 6000 { 0.32 } else if age_ms > 2800 { 0.62 } else { 0.92 };
            let base_col = match entry.kind {
                LogKind::Command => Rgb::WHITE,
                LogKind::Created => Rgb::MATRIX_GREEN,
                LogKind::Read => Rgb::CYAN,
                LogKind::Deleted => Rgb::GOLD,
                LogKind::Error => Rgb::CRIMSON,
                LogKind::System => Rgb::VIOLET,
            };
            let txt: String = entry.text.chars().take(max_w).collect();
            canvas.draw_text(
                2,
                start_y + i as isize,
                &txt,
                base_col.scale(fade),
                Some(Rgb::new(5, 7, 13)),
                matches!(entry.kind, LogKind::Error) && age_ms < 2200,
            );
        }
    }
}

impl Drop for ShellSandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
