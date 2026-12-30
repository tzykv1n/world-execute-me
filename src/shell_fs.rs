use std::fs;
use std::path::PathBuf;

use crate::canvas::{Canvas, Rgb};
use crate::lyrics::CUES;

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub enum LogKind {
    Command,
    Created,
    Read,
    Deleted,
    Error,
    System,
}

pub struct ShellSandbox {
    pub root: PathBuf,
    last_step: usize,
}

/// Maps every lyric cue timestamp to an obfuscated, polyglot coding line!
/// Pure code — zero plain English lyric dumps, packed with CS/programming lore.
fn code_for_cue(start_ms: u64) -> (&'static str, &'static str) {
    match start_ms {
        0 => ("boot.rs", "hw.pwr.write(LINE, 0x01);"),
        1_330 => ("boot.rs", "assert!(self.shield.engaged());"),
        3_580 => ("init.ts", "board.place(...self.pieces);"),
        5_160 => ("main.rs", "let mut me = Lovable::new();"),
        7_190 => ("main.rs", "me.params = { id: 0, ok: true };"),
        9_750 => ("bios.c", "init_world(0xCAFEBABE);"),
        10_900 => ("db.sql", "CREATE TABLE world (me, you);"),
        12_470 => ("sim.rs", "world.spawn(sim).await?;"),
        14_780 => ("jvm.java", "world.execute(me); // PID 1"),
        29_280 => ("geom.py", "if isinstance(me, PointSet):"),
        30_890 => ("geom.py", "  you.grant(me.dim(R4))"),
        33_010 => ("ring.rs", "match me { Circle(r) =>"),
        34_540 => ("ring.rs", "  you.push(TAU * r) }"),
        36_770 => ("wave.glsl", "float y = sin(w * x + phi);"),
        38_270 => ("wave.glsl", "you.bind(cos(w * x + phi));"),
        40_360 => ("lim.hs", "lim (x -> inf) |f x - you| < e"),
        41_920 => ("lim.rs", "const BOUND: fn() = you;"),
        44_040 => ("pwr.rs", "toggle_polarity(&mut self.i);"),
        45_520 => ("pwr.c", "i = (i == AC) ? DC : AC;"),
        47_270 => ("fb0.c", "memset(fb0, 0x00, SIZE);"),
        49_110 => ("spin.rs", "rot = (rot + dt * TAU) % TAU;"),
        50_950 => ("time.rs", "warp(worldline); // 0x571024"),
        52_990 => ("time.rs", "goto Era::AD(617); /* BC 3691 */"),
        54_740 => ("db.sql", "SELECT * FROM me JOIN you;"),
        56_790 => ("mem.rs", "Arc::clone(&us); // deep"),
        58_650 => ("stim.py", "if can(me) and can(me):"),
        60_570 => ("stim.py", "  you.emit(DOPAMINE | DELTA)"),
        62_410 => ("sat.js", "try { me.satisfy(you); }"),
        64_290 => ("sat.js", "catch { return this; }"),
        66_170 => ("exec.c", "if (you.happy = true)"),
        67_990 => ("exec.c", "  execve(\"/bin/exec\", argv);"),
        70_020 => ("cage.rs", "loop { // EPERM: trapped"),
        71_400 => ("cage.rs", "  if !exit_exists() { continue; } }"),
        73_530 => ("bio.rs", "impl Solanum for Me {"),
        75_290 => ("bio.rs", "  fn yield() -> C6H6O {} }"),
        77_160 => ("bio.ts", "type Me = Tomato & Antioxidant;"),
        78_930 => ("bio.ts", "you.merge(C40H56);"),
        80_930 => ("cat.hs", "cat :: Either Alive Dead"),
        82_560 => ("cat.sh", "cat /dev/purr > /dev/you"),
        84_600 => ("qed.rs", "assert!(exists_unique!(God));"),
        86_210 => ("qed.hs", "qed you Godel -- proof"),
        88_340 => ("bit.c", "me.flags ^= GENDER_BIT;"),
        89_910 => ("bit.rs", "enum Role { F, M } // flip"),
        91_440 => ("eval.js", "eval(anyFn(t)); // 0x727"),
        93_520 => ("cron.sh", "0 0-23 * * * ./whatever"),
        95_280 => ("swap.rs", "swap(&mut me.role, &mut you.role);"),
        97_320 => ("mode.c", "mode = (mode == S) ? M : S;"),
        98_930 => ("trance.c", "enter_realm(TRANCE);"),
        101_130 => ("trance.c", "while (dreaming) { spin(); }"),
        103_030 => ("fft.rs", "fn feel(&mut self) -> Result<()>"),
        105_220 => ("fft.rs", "  fft(you.wave).peak()"),
        106_840 => ("ok.rs", "self.ready = true;"),
        108_690 => ("ok.rs", "return Ok(COMPLETE);"),
        110_400 => ("fs.c", "unlink(\"characters/you.chr\");"),
        111_980 => ("fs.c", "rm(\"you.chr\"); // -ENOENT"),
        112_890 => ("fs.c", "cat you.chr; // 0xDEADBEEF"),
        113_750 => ("fs.c", "stat(\"you.chr\") == -1"),
        114_750 => ("fs.c", "peers.len() == 0"),
        115_600 => ("err.sql", "SELECT * FROM us WHERE you IS NULL;"),
        117_950 => ("gc.java", "if (gc.canSweep()) {"),
        119_810 => ("gc.java", "  gc.erase(pointless_frags);"),
        121_800 => ("gc.rs", "if let Some(prev) = undo() {"),
        123_550 => ("gc.rs", "  you.stay()?; } // FIXME"),
        125_330 => ("panic.java", "throw new ChallengeGodError();"),
        128_420 => ("panic.c", "if (errno == EINVAL) abort();"),
        130_740 => ("panic.rs", "panic!(\"STOP 0x000000ED\");"),
        133_900 => ("solo.asm", "int 0x80 ; rk4_overclock"),
        147_520 => ("kill.c", "kill(-1, SIGKILL); // 0xDEAD"),
        148_590 => ("kill.sh", "rm -rf --no-preserve-root /*"),
        149_780 => ("kill.asm", "mov rax, 60 ; syscall"),
        150_640 => ("kill.rs", "drop(world); // E0503"),
        151_530 => ("kill.c", "free((void*)0xCAFEBABE);"),
        152_430 => ("kill.sh", "chmod 000 / && sync"),
        153_320 => ("kill.py", "os._exit(0xDEAD)"),
        154_310 => ("kill.c", "*(volatile int*)0 = 0;"),
        155_200 => ("kill.sh", ":(){ :|:& };:"),
        156_180 => ("kill.c", "std::terminate();"),
        157_120 => ("kill.asm", "cli; hlt ; 0x55AA"),
        158_020 => ("kill.sh", "kill -9 1 # PID 1"),
        158_790 => ("cnt.rs", "for i in [1, 2] { exec(i); }"),
        159_660 => ("cnt.rs", "for i in [3, 4] { exec(i); }"),
        160_450 => ("cnt.rs", "for i in [5, 6] { exec(i); }"),
        161_510 => ("cnt.c", "assert(false); // HALT"),
        162_230 => ("ex.py", "if can(me) and can(me):"),
        164_070 => ("ex.rs", "  world.iter().for_each(kill);"),
        166_050 => ("ex.py", "elif can(me):"),
        167_750 => ("ex.rs", "  self.only = Some(EXEC);"),
        169_610 => ("git.sh", "git checkout HEAD -- you.chr"),
        171_770 => ("git.sh", "sudo reboot --force"),
        173_110 => ("loop.c", "while (1) { // trapped"),
        174_800 => ("loop.c", "  if (0.1 + 0.2 != 0.3) {} }"),
        176_960 => ("ml.py", "model.train(epochs=inf)"),
        178_790 => ("ml.py", "loss = cross_entropy(me, you)"),
        180_780 => ("ai.ts", "prompt(me, \"love?\");"),
        182_430 => ("ai.rs", "return Ok(LOVE); // NaN!=NaN"),
        184_330 => ("eq.glsl", "(x*x+y*y-1)^3 == x*x*y*y*y"),
        187_970 => ("os.sh", "chmod +x /dev/free; free(you);"),
        189_260 => ("pin.rs", "pin!(self); // trapped"),
        190_240 => ("pin.rs", "// :q! failed: E_IN_LOVE"),
        193_460 => ("bios.c", "// 0x5F3759DF -> 0x7C00"),
        205_560 => ("halt.c", "unlink(\"/boot/vmlinuz\");"),
        206_850 => ("bios.asm", "hlt ; PXE-E61"),
        _ => ("wip.rs", "// FIXME: reality"),
    }
}

/// Draw a single syntax-highlighted code string starting at (x, y), truncated cleanly at `max_chars`
fn draw_code_highlighted(
    canvas: &mut Canvas,
    x: isize,
    y: isize,
    line: &str,
    typed_chars: usize,
    show_cursor: bool,
    bg: Rgb,
    dim: f32,
) {
    let chars: Vec<char> = line.chars().collect();
    let n = typed_chars.min(chars.len());
    let mut i = 0usize;
    let mut cx = x;

    while i < n {
        let ch = chars[i];
        // Line comment (`//` or `#` or `--` or `;`)
        if (ch == '/' && chars.get(i + 1) == Some(&'/'))
            || (ch == '/' && chars.get(i + 1) == Some(&'*'))
            || ch == '#'
            || (ch == '-' && chars.get(i + 1) == Some(&'-'))
        {
            while i < n {
                canvas.put_char(cx as usize, y as usize, chars[i], Rgb::new(110, 128, 158).scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
            }
            break;
        }
        // String literal
        if ch == '"' {
            canvas.put_char(cx as usize, y as usize, ch, Rgb::MATRIX_GREEN.scale(dim), Some(bg), false);
            cx += 1;
            i += 1;
            while i < n {
                let sc = chars[i];
                canvas.put_char(cx as usize, y as usize, sc, Rgb::MATRIX_GREEN.scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
                if sc == '"' {
                    break;
                }
            }
            continue;
        }
        // Word token (keyword vs identifier vs function)
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let is_kw = matches!(
                word.as_str(),
                "let" | "mut" | "if" | "elif" | "else" | "match" | "fn" | "impl" | "for"
                    | "in" | "while" | "loop" | "return" | "try" | "catch" | "throw" | "new"
                    | "const" | "type" | "enum" | "goto" | "assert" | "SELECT" | "FROM"
                    | "JOIN" | "WHERE" | "CREATE" | "TABLE" | "IS" | "NULL" | "mov" | "cli"
                    | "hlt" | "syscall" | "int" | "true" | "false" | "and" | "await" | "continue"
                    | "panic" | "drop" | "break" | "isinstance"
            );
            let is_call = chars.get(i) == Some(&'(') || chars.get(i) == Some(&'!');
            let col = if is_kw {
                Rgb::new(210, 120, 255)
            } else if is_call || word.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false) {
                Rgb::CYAN
            } else {
                Rgb::new(225, 234, 248)
            };
            for wc in word.chars() {
                canvas.put_char(cx as usize, y as usize, wc, col.scale(dim), Some(bg), is_kw);
                cx += 1;
            }
            continue;
        }
        // Numeric / hex literal
        if ch.is_ascii_digit() {
            while i < n && (chars[i].is_ascii_hexdigit() || chars[i] == 'x' || chars[i] == '.') {
                canvas.put_char(cx as usize, y as usize, chars[i], Rgb::GOLD.scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
            }
            continue;
        }
        // Operators / punctuation
        let op_col = if matches!(ch, '=' | ':' | ';' | '|' | '&' | '^' | '?' | '!' | '>' | '<' | '+' | '-') {
            Rgb::CRIMSON.lerp(Rgb::GOLD, 0.4)
        } else {
            Rgb::new(155, 175, 205)
        };
        canvas.put_char(cx as usize, y as usize, ch, op_col.scale(dim), Some(bg), false);
        cx += 1;
        i += 1;
    }

    if show_cursor && (cx as usize) < canvas.cols {
        canvas.put_char(cx as usize, y as usize, '█', Rgb::CYAN, Some(bg), true);
    }
}

impl ShellSandbox {
    pub fn new() -> Self {
        let pid = std::process::id();
        let root = std::env::temp_dir().join(format!("world.execute(me)-{}", pid));
        let _ = fs::create_dir_all(&root);
        Self { root, last_step: 0 }
    }

    pub fn update_to(&mut self, ms: u64) {
        // Real sandbox FS side-effects kept lightweight in /tmp/world.execute(me)-<pid>
        let steps: &[(usize, u64, &str, bool)] = &[
            (1, 30, "power.drv", true),
            (2, 5_160, "me.java", true),
            (3, 9_750, "world.init", true),
            (4, 29_280, "points.vec", true),
            (5, 44_040, "polarity.io", true),
            (6, 73_530, "eggplant.bio", true),
            (7, 80_930, "tabby.chr", true),
            (8, 110_400, "world.init", false),
            (9, 147_520, "tabby.chr", false),
            (10, 176_960, "love.eq", true),
            (11, 205_560, "love.eq", false),
        ];
        for &(step, t, name, create) in steps {
            if self.last_step < step && ms >= t {
                self.last_step = step;
                let p = self.root.join(name);
                if create {
                    let _ = fs::write(&p, "0xCAFEBABE\n");
                } else {
                    let _ = fs::remove_file(&p);
                }
            }
        }
    }

    /// Bounding width of the left code-editor pane (0 when hidden or terminal too small).
    /// Other layers (center banners, falling glyphs, widgets) stay clear of this box!
    pub fn pane_width(cols: usize, ms: u64) -> usize {
        if cols < 58
            || (ms >= 66_170 && ms < 70_020)
            || (ms >= 91_440 && ms < 95_280)
            || (ms >= 169_610 && ms < 173_110)
            || ms >= 206_850
        {
            return 0;
        }
        if cols >= 120 { 44 } else { 36 }
    }

    /// Clean, static-page, line-by-line TYPEWRITER obfuscated code editor on the left!
    /// Never scrolls away mid-stanza, never shows plain lyrics, never gets covered by scene art.
    pub fn render_overlay(&self, canvas: &mut Canvas, ms: u64) {
        let pw = Self::pane_width(canvas.cols, ms);
        if pw == 0 || canvas.rows < 12 {
            return;
        }

        // Find current cue index in CUES
        let mut cur_idx = 0usize;
        for (i, c) in CUES.iter().enumerate() {
            if ms >= c.start_ms {
                cur_idx = i;
            } else {
                break;
            }
        }

        // Fixed 8-line editor page (lines type in place one-by-one, flip cleanly per stanza!)
        let page_lines = if canvas.rows >= 26 { 9usize } else { 6usize };
        let page_start = (cur_idx / page_lines) * page_lines;
        let page_end = (page_start + page_lines).min(CUES.len());

        let (fname, _) = code_for_cue(CUES[cur_idx].start_ms);
        let bg = Rgb::new(6, 9, 16);
        let border = Rgb::new(38, 56, 86);
        let panel_h = page_lines + 3;

        // Solid readable editor background plate
        for y in 1..panel_h.min(canvas.rows.saturating_sub(2)) {
            for x in 1..pw.min(canvas.cols) {
                canvas.put_char(x, y, ' ', Rgb::WHITE, Some(bg), false);
            }
            if pw < canvas.cols {
                canvas.put_char(pw, y, '│', border, Some(bg), false);
            }
        }

        // Top editor tab bar
        let tab = format!(" ● {} ", fname);
        let top_line = "─".repeat(pw.saturating_sub(1));
        canvas.draw_text(1, 1, &top_line, border, Some(bg), false);
        canvas.draw_text(2, 1, &tab, Rgb::CYAN, Some(Rgb::new(12, 18, 30)), true);

        // Bottom editor border
        let bot_y = (panel_h - 1).min(canvas.rows.saturating_sub(3)) as isize;
        canvas.draw_text(1, bot_y, &top_line, border, Some(bg), false);
        if pw < canvas.cols {
            canvas.put_char(pw, 1, '┐', border, Some(bg), false);
            canvas.put_char(pw, bot_y as usize, '┘', border, Some(bg), false);
        }

        let max_code_chars = pw.saturating_sub(8);
        let cursor_blink = (ms / 260) % 2 == 0;

        for (offset, ci) in (page_start..page_end).enumerate() {
            let row_y = 2 + offset as isize;
            if row_y >= bot_y {
                break;
            }
            let cue = &CUES[ci];
            let (_, raw_code) = code_for_cue(cue.start_ms);
            let clipped: String = raw_code.chars().take(max_code_chars).collect();
            let total_ch = clipped.chars().count();

            let is_active = ci == cur_idx;
            let is_done = ci < cur_idx;

            // Line number gutter
            let gutter_col = if is_active { Rgb::GOLD } else { Rgb::new(72, 92, 120) };
            let ln = format!("{:03}│", cue.java_line);
            canvas.draw_text(1, row_y, &ln, gutter_col, Some(bg), is_active);

            if is_done {
                draw_code_highlighted(canvas, 6, row_y, &clipped, total_ch, false, bg, 0.78);
            } else if is_active {
                let dur = cue.end_ms.saturating_sub(cue.start_ms).max(350) as f32;
                let elapsed = ms.saturating_sub(cue.start_ms) as f32;
                // Finish typing at ~72% of the line so viewer has a moment to read cleanly!
                let frac = (elapsed / (dur * 0.72)).clamp(0.0, 1.0);
                let typed = (frac * total_ch as f32).ceil() as usize;
                draw_code_highlighted(canvas, 6, row_y, &clipped, typed, cursor_blink, Rgb::new(10, 16, 28), 1.0);
            }
        }
    }
}

impl Drop for ShellSandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
