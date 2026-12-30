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
            logs: VecDeque::with_capacity(32),
            created_files: Vec::new(),
            last_step: 0,
        };
        s.push(LogKind::Command, 0, format!("$ mkdir -p {}", root.display()));
        s.push(LogKind::System, 0, "[FS] mounted /dev/wired [0xCAFEBABE]".to_string());
        s
    }

    fn push(&mut self, kind: LogKind, ms: u64, text: impl Into<String>) {
        if self.logs.len() >= 14 {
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
        self.push(LogKind::Command, ms, format!("$ cat > {} && cat {}", name, name));
        match fs::write(&path, content) {
            Ok(()) => {
                if !self.created_files.contains(&path) {
                    self.created_files.push(path.clone());
                }
                self.push(
                    LogKind::Created,
                    ms,
                    format!("[CREATED] {} ({} B)", name, content.len()),
                );
                if let Ok(read_back) = fs::read_to_string(&path) {
                    for line in read_back.lines().take(1) {
                        self.push(LogKind::Read, ms, format!("  | {}", line));
                    }
                }
            }
            Err(e) => {
                self.push(LogKind::Error, ms, format!("err[write]: {} ({})", name, e));
            }
        }
    }

    fn delete_file(&mut self, ms: u64, name: &str) {
        let path = self.root.join(name);
        self.push(LogKind::Command, ms, format!("$ rm -f {}", name));
        match fs::remove_file(&path) {
            Ok(()) => {
                self.created_files.retain(|p| p != &path);
                self.push(LogKind::Deleted, ms, format!("[UNLINKED] {} (0xDEADBEEF)", name));
            }
            Err(e) => {
                self.push(LogKind::Error, ms, format!("rm: '{}': {}", name, e));
            }
        }
    }

    fn read_missing_for_error(&mut self, ms: u64, name: &str, lyric_err: &str) {
        let path = self.root.join(name);
        self.push(LogKind::Command, ms, format!("$ cat {}", name));
        match fs::read_to_string(&path) {
            Ok(txt) => self.push(LogKind::Read, ms, txt),
            Err(e) => {
                self.push(
                    LogKind::Error,
                    ms,
                    format!("cat: {}: {} -> {}", name, e, lyric_err),
                );
            }
        }
    }

    pub fn update_to(&mut self, ms: u64) {
        // Real FS events tightly synced to ESx_hy1n7HA / world.execute(me); timestamps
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
            1 => self.create_and_read(ms, "power_line.drv", "Switch on the power line // PROTECTION=ON\n"),
            2 => self.create_and_read(ms, "pieces.obj", "Remember to put on protection\n"),
            3 => self.create_and_read(ms, "me.thing", "Thing me = new Lovable(\"me\", 0, true, -1);\n"),
            4 => self.create_and_read(ms, "world.init", "world.setUp(); // INITIALIZATION 0xCAFEBABE\n"),
            5 => self.push(LogKind::Command, ms, "$ world.execute(me); --spawn-simulation".to_string()),
            6 => self.create_and_read(ms, "points.vec", "PointSet dim = me.getDimensions();\n"),
            7 => self.create_and_read(ms, "circle.tau", "C = 2*pi*r // CIRCUMFERENCE\n"),
            8 => self.create_and_read(ms, "sine.tan", "df/dx = cos(x) // SIT ON ALL MY TANGENTS\n"),
            9 => self.create_and_read(ms, "limit.inf", "lim_{x->inf} me = you // LIMITATIONS\n"),
            10 => self.create_and_read(ms, "polarity.io", "AC <-> DC // SO DIZZY\n"),
            11 => self.create_and_read(ms, "worldline.divergence", "617 AD <-> 3691 BC // EL PSY KONGROO\n"),
            12 => self.create_and_read(ms, "stimulation.q", "you.addStimulation(); // DANMAKU + BALATRO\n"),
            13 => {
                self.create_and_read(ms, "happy.sig", "I will run the EXECUTION;\n");
                self.delete_file(ms, "pieces.obj");
            }
            14 => self.create_and_read(ms, "eggplant.bio", "Tomato/Eggplant -> you.addAttribute(nutrients);\n"),
            15 => self.create_and_read(ms, "lycopene.dat", "C40H56 -> ANTIOXIDANTS\n"),
            16 => self.create_and_read(ms, "tabby.chr", "|psi> = (|alive> + |dead>)/sqrt(2) // PURR\n"),
            17 => self.create_and_read(ms, "godel.thm", "Proof of my EXISTENCE [SEVERANCE MDR]\n"),
            18 => self.create_and_read(ms, "osu.map", "beatmap=world.execute(me) [130BPM AR=9.8]\n"),
            19 => self.create_and_read(ms, "trance.mode", "me.toggleRoleBDSM(); -> ENTER THE TRANCE\n"),
            20 => self.create_and_read(ms, "chladni.node", "cos(n*pi*x)*cos(m*pi*y) -> VIBRATIONS\n"),
            21 => self.delete_file(ms, "world.init"),
            22 => self.read_missing_for_error(ms, "characters/you.chr", "ENOENT: ISOLATION"),
            23 => {
                self.delete_file(ms, "eggplant.bio");
                self.delete_file(ms, "lycopene.dat");
                self.delete_file(ms, "polarity.io");
                self.push(LogKind::System, ms, "[GC] Erased pointless fragments (Gommage 33)".to_string());
            }
            24 => self.push(LogKind::Error, ms, "throw new ChallengingYourGodError();".to_string()),
            25 => self.read_missing_for_error(ms, "god/grace.lock", "IllegalArgumentException"),
            26 => self.push(LogKind::Command, ms, "$ ./overclock --guitar-solo --pendulum-rk4".to_string()),
            27 => {
                self.delete_file(ms, "tabby.chr");
                self.delete_file(ms, "sine.tan");
                self.push(LogKind::Error, ms, "$ rm -rf --no-preserve-root /*  # EXECUTION".to_string());
            }
            28 => self.push(LogKind::Error, ms, "rm: unlinked '/lib/libc.so.6' & '/etc/passwd'".to_string()),
            29 => self.push(LogKind::System, ms, "COUNT=[1:EIN 2:DOS 3:TROIS 4:NE 5:FEM 6:LIU]".to_string()),
            30 => {
                self.delete_file(ms, "circle.tau");
                self.delete_file(ms, "points.vec");
                self.push(LogKind::Error, ms, "rm: unlinked '/proc/1/exe' (PID 1 TRAP)".to_string());
            }
            31 => {
                self.delete_file(ms, "osu.map");
                self.push(LogKind::Error, ms, "Kernel panic - not syncing: Attempted to kill init!".to_string());
            }
            32 => self.create_and_read(ms, "love.expr", "(x^2 + y^2 - 1)^3 = x^2 * y^3 // LO-O-OVE\n"),
            33 => self.read_missing_for_error(ms, "/dev/freedom", "EPERM: Trapped in love"),
            34 => self.push(LogKind::Error, ms, "umount: /boot/efi: target wiped cleanly".to_string()),
            35 => {
                let _ = fs::remove_dir_all(&self.root);
                self.created_files.clear();
                self.push(LogKind::Error, ms, "rm: unlinked '/boot/vmlinuz-linux' [EXECUTION]".to_string());
            }
            36 => self.push(LogKind::Error, ms, "BIOS: PXE-E61 — Operating System Not Found.".to_string()),
            _ => {}
        }
    }

    /// Top code-runner + live per-word lyric highlighter (replaces static bottom lyrics)
    pub fn render_overlay(&self, canvas: &mut Canvas, ms: u64) {
        if canvas.rows < 10 || canvas.cols < 42 {
            return;
        }
        // Row 1: live Java + Scene code cursor
        let cue = cue_at(ms);
        let max_w = canvas.cols.saturating_sub(4);
        let code_hdr = format!("// GodDrinksJava.java:{:03}  [{}]", cue.java_line, cue.scene.name());
        let hdr_trim: String = code_hdr.chars().take(max_w).collect();
        canvas.draw_text(2, 1, &hdr_trim, Rgb::CYAN, Some(Rgb::new(4, 7, 15)), true);

        // Row 2: FAST-UPDATING word-by-word lyric runner at exact song timestamps!
        let lyric_y = 2isize;
        if let Some((_, active_idx, slot)) = active_word_at(ms) {
            let prompt = ">> ";
            canvas.draw_text(2, lyric_y, prompt, Rgb::GOLD, Some(Rgb::new(4, 7, 15)), true);
            let mut x = 5isize;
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
                    (Rgb::MATRIX_GREEN, Some(Rgb::new(4, 7, 15)), false)
                } else {
                    (Rgb::new(90, 108, 138), Some(Rgb::new(4, 7, 15)), false)
                };
                canvas.draw_text(x, lyric_y, w.text, fg, bg_opt, bold);
                x += wlen + 1;
            }
        } else {
            let idle_line = match cue.scene {
                SceneId::WorldExecuteDrop => "world.execute(me);  // [RUNNING SIMULATION @ 130.0 BPM]",
                SceneId::ToggleTrance => "overclock.sh --solo  // [RK4 PENDULUM + LORENZ SHRED]",
                SceneId::AlgebraicLoveEnd if ms >= 206_850 => "halt: /boot/vmlinuz-linux missing -> OS NOT FOUND",
                _ => "kernel.sync();       // [ALLOCATING NEXT BLOCK...]",
            };
            let trim: String = idle_line.chars().take(max_w).collect();
            canvas.draw_text(2, lyric_y, &trim, Rgb::GOLD, Some(Rgb::new(4, 7, 15)), true);
        }

        // Rows 3..=7: Compact rolling real FS shell log (kept cleanly above center banners!)
        let max_lines = if canvas.rows >= 30 { 5 } else { 3 };
        let start_y = 3isize;
        let total = self.logs.len();
        let skip = total.saturating_sub(max_lines);

        for (i, entry) in self.logs.iter().skip(skip).enumerate() {
            let age_ms = ms.saturating_sub(entry.timestamp_ms);
            let fade = if age_ms > 7000 { 0.42 } else if age_ms > 3500 { 0.70 } else { 1.0 };
            let base_col = match entry.kind {
                LogKind::Command => Rgb::WHITE,
                LogKind::Created => Rgb::MATRIX_GREEN,
                LogKind::Read => Rgb::CYAN,
                LogKind::Deleted => Rgb::GOLD,
                LogKind::Error => Rgb::CRIMSON,
                LogKind::System => Rgb::VIOLET,
            };
            let col = base_col.scale(fade);
            let bold = matches!(entry.kind, LogKind::Command | LogKind::Error) && age_ms < 2500;
            let txt: String = entry.text.chars().take(max_w).collect();
            canvas.draw_text(
                2,
                start_y + i as isize,
                &txt,
                col,
                Some(Rgb::new(5, 7, 13)),
                bold,
            );
        }
    }
}

impl Drop for ShellSandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
