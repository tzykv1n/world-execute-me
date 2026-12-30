use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

use crate::canvas::{Canvas, Rgb};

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
        s.push(LogKind::System, 0, "[FS] sandbox mounted at /dev/wired [0xCAFEBABE]".to_string());
        s
    }

    fn push(&mut self, kind: LogKind, ms: u64, text: impl Into<String>) {
        if self.logs.len() >= 18 {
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
                    format!("[CREATED] {} ({} bytes)", name, content.len()),
                );
                match fs::read_to_string(&path) {
                    Ok(read_back) => {
                        for line in read_back.lines().take(2) {
                            self.push(LogKind::Read, ms, format!("  | {}", line));
                        }
                    }
                    Err(e) => {
                        self.push(LogKind::Error, ms, format!("err[read]: {} ({})", name, e));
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
                self.push(LogKind::Error, ms, format!("rm: cannot remove '{}': {}", name, e));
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
        // Trigger real filesystem events strictly once as timeline crosses each milestone
        let milestones: &[(usize, u64)] = &[
            (1, 100),
            (2, 1_740),
            (3, 3_870),
            (4, 5_490),
            (5, 7_440),
            (6, 11_095),
            (7, 13_890),
            (8, 16_000),
            (9, 29_709),
            (10, 33_412),
            (11, 37_067),
            (12, 40_706),
            (13, 44_452),
            (14, 47_672),
            (15, 51_363),
            (16, 55_083),
            (17, 59_223),
            (18, 62_589),
            (19, 66_601),
            (20, 70_963),
            (21, 76_200),
            (22, 105_000),
            (23, 108_600),
            (24, 112_300),
            (25, 116_000),
            (26, 120_000),
            (27, 123_700),
            (28, 135_000),
            (29, 139_500),
            (30, 145_500),
            (31, 147_500),
            (32, 149_500),
            (33, 151_500),
            (34, 159_500),
            (35, 165_500),
            (36, 170_500),
            (37, 184_500),
            (38, 195_000),
            (39, 201_500),
            (40, 206_500),
            (41, 210_500),
        ];

        for &(step, t_ms) in milestones {
            if ms >= t_ms && self.last_step < step {
                self.last_step = step;
                self.run_step(step, t_ms);
            }
        }
    }

    fn run_step(&mut self, step: usize, ms: u64) {
        match step {
            1 => self.create_and_read(
                ms,
                "power_line.sys",
                "Switch on the power line [Layer 07: Wired | PID 1998]",
            ),
            2 => self.create_and_read(
                ms,
                "protection.lock",
                "Remember to put on PROTECTION [MAGI-01 OK]",
            ),
            3 => self.create_and_read(
                ms,
                "Thing_you.java",
                "Thing you = new Lovable(\"You\", 0, false, -1, false);",
            ),
            4 => self.create_and_read(
                ms,
                "Thing_me.java",
                "Thing me = new Lovable(\"Me\", 0, true, -1, false); // OBJECT CREATION",
            ),
            5 => self.create_and_read(
                ms,
                "params.init",
                "Fill in my data parameters -> INITIALIZATION [DIV=1.048596]",
            ),
            6 => self.create_and_read(
                ms,
                "world.sim",
                "World world = new World(5); // Set up our new world",
            ),
            7 => self.push(
                LogKind::System,
                ms,
                "$ ./world.sim --begin -> SIMULATION STARTED [The Matrix]",
            ),
            8 => self.push(
                LogKind::Command,
                ms,
                "$ world.execute(me);   // 0xCAFEBABE -> Section 9",
            ),
            9 => self.create_and_read(
                ms,
                "point_set.dim",
                "If I'm a set of points -> DIMENSION (R^4 Tesseract)",
            ),
            10 => self.create_and_read(
                ms,
                "circle.tau",
                "If I'm a circle -> CIRCUMFERENCE = 2*pi*r [Fourier]",
            ),
            11 => self.create_and_read(
                ms,
                "sine_wave.dx",
                "If I'm a sine wave -> TANGENTS dy/dx = cos(x)",
            ),
            12 => self.create_and_read(
                ms,
                "infinity.lim",
                "If I approach infinity -> LIMITATIONS [Mandelbrot / Limitless]",
            ),
            13 => {
                self.create_and_read(ms, "current.ac", "AC ~ 60Hz");
                let src = self.root.join("current.ac");
                let dst = self.root.join("current.dc");
                let _ = fs::rename(&src, &dst);
                self.created_files.retain(|p| p != &src);
                self.created_files.push(dst);
                self.push(LogKind::Command, ms, "$ mv current.ac current.dc  # AC -> DC");
            }
            14 => self.push(
                LogKind::Error,
                ms,
                "warn[OPTIC]: me.canSee(false); // blind my vision — so dizzy!",
            ),
            15 => self.create_and_read(
                ms,
                "worldline_AD617_BC3691.dat",
                "world.timeTravelForTwo(\"AD\",617)->(\"BC\",3691) [Steins;Gate]",
            ),
            16 => self.create_and_read(
                ms,
                "united.lcl",
                "world.unite(me, you); // unite so deeply [Instrumentality]",
            ),
            17 => self.create_and_read(
                ms,
                "stimulations.pipe",
                "give you all the STIMULATIONS [Touhou Danmaku + Conway]",
            ),
            18 => self.create_and_read(
                ms,
                "satisfaction.shm",
                "your only SATISFACTION [Aperture Science]",
            ),
            19 => self.create_and_read(
                ms,
                "execution.bin",
                "I will run the EXECUTION [AT-Field Shatter]",
            ),
            20 => self.push(
                LogKind::Error,
                ms,
                "lock[EPERM]: world.lockThing(me); // trapped in SIMULATION",
            ),
            21 => self.create_and_read(
                ms,
                "chart_130bpm.osu",
                "[OVERDRIVE] Lorenz Attractor + 4K Mania 130 BPM",
            ),
            22 => self.create_and_read(
                ms,
                "eggplant.nutrients",
                "If I'm an eggplant -> NUTRIENTS [C6H6]",
            ),
            23 => self.create_and_read(
                ms,
                "tomato.lycopene",
                "If I'm a tomato -> ANTIOXIDANTS [C40H56]",
            ),
            24 => self.create_and_read(
                ms,
                "schrodinger_tabby.cat",
                "If I'm a tabby cat -> |alive>+|dead> purr for ENJOYMENT",
            ),
            25 => self.create_and_read(
                ms,
                "god_proof.qed",
                "If I'm the only God -> you're the PROOF OF EXISTENCE [Godel]",
            ),
            26 => {
                self.create_and_read(ms, "gender_F.chr", "XX");
                let _ = fs::rename(self.root.join("gender_F.chr"), self.root.join("gender_M.chr"));
                self.push(LogKind::Command, ms, "$ mv gender_F.chr gender_M.chr  # F->M | AM->PM [00:00:00]");
            }
            27 => self.create_and_read(
                ms,
                "role_SM.cfg",
                "me.toggleRoleBDSM(); S -> M -> enter THE TRANCE",
            ),
            28 => self.create_and_read(
                ms,
                "vibrations.wav",
                "feel your VIBRATIONS [Chladni Standing Waves]",
            ),
            29 => self.create_and_read(
                ms,
                "completion.phi",
                "finally be COMPLETION [phi = 1.6180339887]",
            ),
            30 => {
                // Actually delete Thing_you.java and try reading it!
                self.delete_file(ms, "Thing_you.java");
                self.read_missing_for_error(ms, "Thing_you.java", "Though you have left...");
            }
            31 => self.read_missing_for_error(ms, "you.chr", "You have left... [DDLC]"),
            32 => self.read_missing_for_error(ms, "Thing_you.java", "You have left... me in ISOLATION."),
            33 => {
                // Actually unlink created fragments!
                self.push(LogKind::Command, ms, "$ rm -f *.dim *.tau *.dx *.lim *.nutrients *.lycopene");
                let victims = [
                    "point_set.dim",
                    "circle.tau",
                    "sine_wave.dx",
                    "infinity.lim",
                    "eggplant.nutrients",
                    "tomato.lycopene",
                ];
                for v in victims {
                    let p = self.root.join(v);
                    if fs::remove_file(&p).is_ok() {
                        self.created_files.retain(|x| x != &p);
                        self.push(LogKind::Deleted, ms, format!("[ERASED] {} (pointless fragment)", v));
                    }
                }
            }
            34 => self.push(
                LogKind::Error,
                ms,
                "ACHTUNG[SIGNALIS]: won't leave me so disheartened...",
            ),
            35 => {
                self.push(LogKind::Command, ms, "$ ./world.sim --challenge-god --illegal-args");
                self.push(
                    LogKind::Error,
                    ms,
                    "Exception in thread \"main\" java.lang.IllegalArgumentException: Challenging your God",
                );
                self.push(
                    LogKind::Error,
                    ms,
                    "  at GodDrinksJava.main(GodDrinksJava.java:153) [:(){ :|:& };:]",
                );
            }
            36 => {
                self.push(LogKind::Command, ms, "root@world:/# rm -rf --no-preserve-root /*  # SIMULATED SELF-EXECUTION");
                self.push(LogKind::Error, ms, "rm: executed '/boot/vmlinuz-linux' [KERNEL UNLINKED]");
                self.push(LogKind::Error, ms, "rm: executed '/lib/libc.so.6' -> SIGSEGV [0x00000000]");
                self.push(LogKind::Error, ms, "rm: executed '/etc/passwd' (me, you, god) [WIPED]");
                self.push(LogKind::Error, ms, "rm: executed '/dev/wired' [LAIN DISCONNECTED]");
                self.push(LogKind::Error, ms, "rm: executed '/usr/bin/world.execute(me)' [SELF-KILLED]");
                self.push(LogKind::Error, ms, "rm: executed '/proc/1/exe' [PID 1998 TERMINATED]");
                self.push(LogKind::Error, ms, "Kernel panic - not syncing: Attempted to kill init! exitcode=0x00000009");
            }
            37 => {
                self.push(
                    LogKind::Error,
                    ms,
                    "rm: executed '/sys/class/heart/love' [DEATH NOTE: DELETE! DELETE!]",
                );
                self.push(
                    LogKind::System,
                    ms,
                    "[LOOP 1..6] EIN (DE) · DOS (ES) · TROIS (FR) · NE (KO) · FEM (SV) · LIU (ZH) -> EXECUTION!",
                );
            }
            38 => self.create_and_read(
                ms,
                "love_study.log",
                "I've studied how to properly LO-O-OVE [Chobits / Cardioid]",
            ),
            39 => self.create_and_read(
                ms,
                "love_expression.tex",
                "(x^2 + y^2 - 1)^3 - x^2*y^3 = 0  |  e^{i*pi} + 1 = 0",
            ),
            40 => self.push(
                LogKind::Error,
                ms,
                "EPERM: Though you are free, I am trapped — trapped in LO-O-OVE",
            ),
            41 => {
                // Clean up sandbox files before exit
                let _ = fs::remove_dir_all(&self.root);
                self.push(LogKind::Deleted, ms, "$ rm -rf /tmp/world.execute(me)  # // ... me.");
            }
            _ => {}
        }
    }

    /// Overlay the live free-shell file/error log stream seamlessly across the fluid canvas (no boxes!)
    pub fn render_overlay(&self, canvas: &mut Canvas, ms: u64) {
        if canvas.rows < 10 || canvas.cols < 40 {
            return;
        }
        let max_lines = (canvas.rows / 3).clamp(4, 11);
        let start_y = 1isize;
        let total = self.logs.len();
        let skip = total.saturating_sub(max_lines);

        for (i, entry) in self.logs.iter().skip(skip).enumerate() {
            let age_ms = ms.saturating_sub(entry.timestamp_ms);
            let fade = if age_ms > 9000 { 0.45 } else if age_ms > 5000 { 0.72 } else { 1.0 };
            let base_col = match entry.kind {
                LogKind::Command => Rgb::WHITE,
                LogKind::Created => Rgb::MATRIX_GREEN,
                LogKind::Read => Rgb::CYAN,
                LogKind::Deleted => Rgb::GOLD,
                LogKind::Error => Rgb::CRIMSON,
                LogKind::System => Rgb::VIOLET,
            };
            let col = base_col.scale(fade);
            let bold = matches!(entry.kind, LogKind::Command | LogKind::Error) && age_ms < 4000;
            // Subtle dark backing only behind text characters so it stays 100% readable over bright fractals/fluid
            canvas.draw_text(
                2,
                start_y + i as isize,
                &entry.text,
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
