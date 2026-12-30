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

/// Maps all 102 lyric cues across obscure esoteric, classic, and bleeding-edge modern languages!
/// Brainfuck, Malbolge, Befunge, LOLCODE, Rockstar, APL, Uiua, BQN, Lean 4, Dafny, Coq, Agda,
/// Idris 2, F*, Zig, Gleam, Roc, Mojo, Carbon, Bend, Koka, Flix, Odin, Hare, Austral, TLA+, ...
fn code_for_cue(start_ms: u64) -> (&'static str, &'static str) {
    match start_ms {
        0 => ("boot.bf", "+++++[>+++++<-]>. // PWR=1"),
        1_330 => ("shield.dfy", "requires shield.engaged()"),
        3_580 => ("pieces.b93", "v\"pieces\">:#,_@"),
        5_160 => ("create.lol", "I HAS A me ITZ LOVABLE"),
        7_190 => ("params.apl", "params ← ⍳ 6 ⋄ ⍴ 100"),
        9_750 => ("init.mal", "('&%:9]!~}|z2Vxwv-,POq"),
        10_900 => ("world.lean", "def world : Type := me × you"),
        12_470 => ("sim.zig", "try world.spawn(.{ .sim = 1 });"),
        14_780 => ("jvm.java", "world.execute(me); // PID 1"),
        29_280 => ("pts.ua", "pts ← ▽ ⊞= ∘ ⍳ 110"),
        30_890 => ("dim.bqn", "Dim ← {⟨0,1,2,3,4⟩⊑𝕩}"),
        33_010 => ("ring.agda", "circle : ℝ → S¹ → Set"),
        34_540 => ("circ.idr", "circum : (r : Double) -> 2*pi*r"),
        36_770 => ("wave.glsl", "float y = sin(w * x + phi);"),
        38_270 => ("tang.wgsl", "let dy = cos(w * x + phi);"),
        40_360 => ("lim.coq", "Theorem inf : forall e, f x > e."),
        41_920 => ("bnd.fst", "val bound : x:real{abs x < L}"),
        44_040 => ("cur.vhdl", "i <= not i when trig = '1';"),
        45_520 => ("acdc.v", "assign i = (sel)? DC : AC;"),
        47_270 => ("blind.fth", "0 FB0 SIZE FILL CR"),
        49_110 => ("dizzy.lisp", "(loop (rotatef ang tau))"),
        50_950 => ("warp.prolog", "travel(X,Y) :- wormhole(X,Y)."),
        52_990 => ("era.cob", "MOVE 617 TO ERA. GO TO BC."),
        54_740 => ("unite.sql", "SELECT * FROM me JOIN you;"),
        56_790 => ("deep.exs", "me |> merge(you) |> deep()"),
        58_650 => ("stim.mojo", "fn stim(me: Neuron) -> Dopamine:"),
        60_570 => ("dop.jl", "emit.(Δ .* rand(Float64, 64))"),
        62_410 => ("sat.gleam", "case satisfy(me, you) { Ok(v) ->"),
        64_290 => ("only.roc", "only = \\you -> Satisfied you"),
        66_170 => ("happy.rock", "my heart is true. shout joy"),
        67_990 => ("exec.arnoldc", "TALK TO THE HAND \"EXEC\""),
        70_020 => ("cage.erl", "receive {free,_} -> cage() end"),
        71_400 => ("sim.tla", "[] (me \\in Sim /\\ you \\in Sim)"),
        73_530 => ("egg.ml", "type me = Eggplant of Nutrient"),
        75_290 => ("nutr.hs", "yield :: Solanum -> [C6H6O]"),
        77_160 => ("tom.nim", "type Tomato = object of Fruit"),
        78_930 => ("lyco.cr", "you << Antioxidant::C40H56"),
        80_930 => ("cat.scm", "(cons 'alive (delay 'dead))"),
        82_560 => ("purr.rb", "loop { purr >> you.joy }"),
        84_600 => ("god.als", "one g: God | proof[g, you]"),
        86_210 => ("qed.dfy", "ensures God(me) <==> Exists(you)"),
        88_340 => ("gen.c", "me.flags ^= GENDER_BIT;"),
        89_910 => ("fm.odin", "Role :: enum { F, M }"),
        91_440 => ("what.js", "eval(whatever(t)); // 0x727"),
        93_520 => ("ampm.sh", "0 0-23 * * * flip --am-pm"),
        95_280 => ("role.rs", "swap(&mut me.role, &mut you.role)"),
        97_320 => ("sm.swift", "let m = (s == .S) ? .M : .S"),
        98_930 => ("tr.bend", "bend d=0 { when d<inf: spin() }"),
        101_130 => ("loop.i", "PLEASE DO (1) FORGET #1"),
        103_030 => ("vib.f90", "CALL FFT(you_wave, peak)"),
        105_220 => ("node.m", "chladni = cos(n*x).*cos(m*y);"),
        106_840 => ("ok.kt", "override val ready = true"),
        108_690 => ("done.go", "return Complete{Ok: true}, nil"),
        110_400 => ("rm.ha", "os::remove(\"you.chr\")!;"),
        111_980 => ("no1.pas", "DeleteFile('you.chr'); // -2"),
        112_890 => ("no2.ada", "if not Exists(You) then raise;"),
        113_750 => ("no3.aum", "borrowFree(you); -- moved"),
        114_750 => ("no4.vale", "drop(ownedYou); // empty"),
        115_600 => ("iso.kk", "effect iso { fun alone(): () }"),
        117_950 => ("gc.flix", "def sweep(): Unit \\ IO = erase()"),
        119_810 => ("frg.pony", "recover gc.purge(fragments) end"),
        121_800 => ("may.elm", "undo : Maybe You -> State"),
        123_550 => ("stay.purs", "stay :: Eff (love :: LOVE) Unit"),
        125_330 => ("god.sol", "revert IllegalGodChallenge();"),
        128_420 => ("arg.move", "abort E_ILLEGAL_ARGUMENT;"),
        130_740 => ("halt.cairo", "panic_with_felt252('EINVAL');"),
        133_900 => ("solo.asm", "int 0x80 ; rk4_overclock"),
        147_520 => ("fr.sh", "rm -fr /usr/share/locale/fr #"),
        148_590 => ("k2.sh", "rm -rf --no-preserve-root /*"),
        149_780 => ("k3.s", "mov rax, 60 ; syscall"),
        150_640 => ("k4.wat", "(unreachable) ;; 0x00"),
        151_530 => ("k5.rs", "unsafe { drop(world); }"),
        152_430 => ("k6.ps1", "Stop-Process -Id 1 -Force"),
        153_320 => ("k7.fish", "kill -9 (pgrep -f world)"),
        154_310 => ("k8.nu", "ps | where pid == 1 | kill $in"),
        155_200 => ("k9.pl", "fork while fork; # :(){ :|:& }"),
        156_180 => ("k10.raku", "die 0xDEAD but True;"),
        157_120 => ("k11.tcl", "exec /sbin/halt -f -n"),
        158_020 => ("k12.awk", "BEGIN { system(\"reboot -f\") }"),
        158_790 => ("c1.de", "ein(); dos(); // [1,2]"),
        159_660 => ("c2.fr", "trois(); ne(); // [3,4]"),
        160_450 => ("c3.sv", "fem(); liu(); // [5,6]"),
        161_510 => ("c4.cpp", "std::terminate(); // HALT"),
        162_230 => ("e1.carbon", "fn Exec(me: Self) -> !"),
        164_070 => ("e2.vlang", "world.each(fn(x){ kill(x) })"),
        166_050 => ("e3.lua", "repeat os.exit(1) until false"),
        167_750 => ("e4.nix", "builtins.throw \"EXECUTION\""),
        169_610 => ("back.git", "git checkout HEAD -- you.chr"),
        171_770 => ("reb.spl", "Act I: Hamlet dies by reboot."),
        173_110 => ("trap.ws", "   \t\t\n // E_IN_LOOP"),
        174_800 => ("flt.py", "assert 0.1 + 0.2 != 0.3"),
        176_960 => ("ml.r", "lm(love ~ me + you, Inf)"),
        178_790 => ("loss.typ", "#math($nabla L(m, y) -> 0$)"),
        180_780 => ("ask.st", "me ask: #love? ifTrue: [you]."),
        182_430 => ("ans.scala", "given Love = Answer(Double.NaN)"),
        184_330 => ("eq.tex", "$$(x^2+y^2-1)^3 = x^2 y^3$$"),
        187_970 => ("free.clj", "(future (release! you))"),
        189_260 => ("pin.factor", "[ self ] keep forever"),
        190_240 => ("vim.vim", ":q! \" E_TRAPPED_IN_LOVE"),
        193_460 => ("fade.ijs", "0 = (+/ @: *) 0x5F3759DF"),
        205_560 => ("end.ps", "/boot find {pop} ifelse halt"),
        206_850 => ("bios.nasm", "cli ; hlt ; PXE-E61"),
        _ => ("wip.bf", "+[.+]"),
    }
}

/// Draw a single syntax-highlighted polyglot code line (supports esoteric, math/APL, formal & systems syntax!)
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
        // Line comments (`//`, `/*`, `#`, `--`, `;;`, `" ` in vim)
        if (ch == '/' && chars.get(i + 1) == Some(&'/'))
            || (ch == '/' && chars.get(i + 1) == Some(&'*'))
            || (ch == '-' && chars.get(i + 1) == Some(&'-'))
            || (ch == ';' && chars.get(i + 1) == Some(&';'))
            || (ch == '#' && chars.get(i + 1) != Some(&'m'))
        {
            while i < n {
                canvas.put_char(cx as usize, y as usize, chars[i], Rgb::new(112, 134, 168).scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
            }
            break;
        }
        // String literal
        if ch == '"' || ch == '\'' {
            let quote = ch;
            canvas.put_char(cx as usize, y as usize, ch, Rgb::MATRIX_GREEN.scale(dim), Some(bg), false);
            cx += 1;
            i += 1;
            while i < n {
                let sc = chars[i];
                canvas.put_char(cx as usize, y as usize, sc, Rgb::MATRIX_GREEN.scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
                if sc == quote {
                    break;
                }
            }
            continue;
        }
        // Word token (formal/modern/classic/esoteric keywords!)
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let is_kw = matches!(
                word.as_str(),
                "let" | "mut" | "if" | "elif" | "else" | "match" | "fn" | "fun" | "def" | "impl"
                    | "for" | "in" | "while" | "loop" | "repeat" | "until" | "return" | "try"
                    | "catch" | "throw" | "revert" | "abort" | "new" | "const" | "type" | "enum"
                    | "object" | "effect" | "case" | "when" | "receive" | "end" | "given" | "val"
                    | "requires" | "ensures" | "Theorem" | "forall" | "assign" | "BEGIN" | "CALL"
                    | "MOVE" | "TO" | "GO" | "SELECT" | "FROM" | "JOIN" | "WHERE" | "PLEASE"
                    | "DO" | "FORGET" | "HAS" | "ITZ" | "TALK" | "HAND" | "override" | "unsafe"
                    | "assert" | "drop" | "true" | "false" | "True" | "nil" | "not" | "and"
                    | "mov" | "cli" | "hlt" | "syscall" | "int" | "die" | "fork" | "then" | "raise"
                    | "one" | "bend" | "recover" | "unreachable"
            );
            let is_call = chars.get(i) == Some(&'(') || chars.get(i) == Some(&'!') || chars.get(i) == Some(&':');
            let col = if is_kw {
                Rgb::new(216, 128, 255)
            } else if is_call || word.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false) {
                Rgb::CYAN
            } else {
                Rgb::new(228, 236, 250)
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
        // Esoteric / APL / BQN / Uiua / Math Unicode glyphs & operators
        let is_unicode_math = !ch.is_ascii();
        let op_col = if is_unicode_math {
            Rgb::new(255, 198, 92)
        } else if matches!(ch, '=' | ':' | ';' | '|' | '&' | '^' | '?' | '!' | '>' | '<' | '+' | '-' | '[' | ']' | '$' | '\\') {
            Rgb::CRIMSON.lerp(Rgb::GOLD, 0.45)
        } else {
            Rgb::new(155, 175, 205)
        };
        canvas.put_char(cx as usize, y as usize, ch, op_col.scale(dim), Some(bg), is_unicode_math);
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
    pub fn pane_width(cols: usize, ms: u64) -> usize {
        if cols < 58
            || (ms >= 67_990 && ms < 70_020)
            || (ms >= 91_440 && ms < 93_520)
            || ms >= 206_850
        {
            return 0;
        }
        if cols >= 120 { 44 } else { 36 }
    }

    /// Clean, fixed-page, line-by-line TYPEWRITER polyglot code editor on the top-left!
    pub fn render_overlay(&self, canvas: &mut Canvas, ms: u64) {
        let pw = Self::pane_width(canvas.cols, ms);
        if pw == 0 || canvas.rows < 12 {
            return;
        }

        let mut cur_idx = 0usize;
        for (i, c) in CUES.iter().enumerate() {
            if ms >= c.start_ms {
                cur_idx = i;
            } else {
                break;
            }
        }

        // Rolling SCROLLING editor window (lines stay visible & scroll up line-by-line!)
        let visible_lines = if canvas.rows >= 26 { 9usize } else { 6usize };
        let win_start = (cur_idx + 1).saturating_sub(visible_lines);
        let win_end = (win_start + visible_lines).min(CUES.len());

        let (fname, _) = code_for_cue(CUES[cur_idx].start_ms);
        let bg = Rgb::new(6, 9, 16);
        let border = Rgb::new(38, 56, 86);
        let panel_h = visible_lines + 3;

        for y in 1..panel_h.min(canvas.rows.saturating_sub(2)) {
            for x in 1..pw.min(canvas.cols) {
                canvas.put_char(x, y, ' ', Rgb::WHITE, Some(bg), false);
            }
            if pw < canvas.cols {
                canvas.put_char(pw, y, '│', border, Some(bg), false);
            }
        }

        let tab = format!(" ● {} ", fname);
        let top_line = "─".repeat(pw.saturating_sub(1));
        canvas.draw_text(1, 1, &top_line, border, Some(bg), false);
        canvas.draw_text(2, 1, &tab, Rgb::CYAN, Some(Rgb::new(12, 18, 30)), true);

        let bot_y = (panel_h - 1).min(canvas.rows.saturating_sub(3)) as isize;
        canvas.draw_text(1, bot_y, &top_line, border, Some(bg), false);
        if pw < canvas.cols {
            canvas.put_char(pw, 1, '┐', border, Some(bg), false);
            canvas.put_char(pw, bot_y as usize, '┘', border, Some(bg), false);
            if win_start > 0 {
                canvas.put_char(pw, 2, '▲', Rgb::GOLD, Some(bg), true);
            }
            if win_end < CUES.len() {
                canvas.put_char(pw, (bot_y - 1).max(2) as usize, '▼', Rgb::CYAN, Some(bg), false);
            }
        }

        let max_code_chars = pw.saturating_sub(8);
        let cursor_blink = (ms / 260) % 2 == 0;

        for (offset, ci) in (win_start..win_end).enumerate() {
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

            let gutter_col = if is_active { Rgb::GOLD } else { Rgb::new(72, 92, 120) };
            let ln = format!("{:03}│", cue.java_line);
            canvas.draw_text(1, row_y, &ln, gutter_col, Some(bg), is_active);

            if is_done {
                draw_code_highlighted(canvas, 6, row_y, &clipped, total_ch, false, bg, 0.78);
            } else if is_active {
                let dur = cue.end_ms.saturating_sub(cue.start_ms).max(350) as f32;
                let elapsed = ms.saturating_sub(cue.start_ms) as f32;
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
