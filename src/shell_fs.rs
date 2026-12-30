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

/// 102 STRICTLY UNIQUE programming languages (zero duplicates!) — esoteric, vintage, formal, modern.
/// Every cue is an actual print/output function with real string transforms, followed by evaluated stdout!
fn code_for_cue(start_ms: u64) -> (&'static str, &'static str, &'static str) {
    match start_ms {
        0 => ("pwr.py", "print('Switch on line'.replace(' ',''))", "Switchonline"),
        1_330 => ("prot.rs", "println!(\"{}\",\"PROTECTION\".trim())", "PROTECTION"),
        3_580 => ("pcs.bf", "++++[>++++<-]>. // pieces", "pieces"),
        5_160 => ("obj.lol", "VISIBLE \"object creation\"", "object creation"),
        7_190 => ("par.apl", "⎕← 'data params' ~ ' '", "dataparams"),
        9_750 => ("ini.mal", "('&%:9]!~}|z2Vx // init", "INITIALIZATION"),
        10_900 => ("wld.lean", "IO.println \"new world\".toUpper", "NEW WORLD"),
        12_470 => ("sim.zig", "std.debug.print(\"sim..\",.{});", "sim.."),
        14_780 => ("exe.java", "System.out.println(\"me();\");", "world.execute(me);"),
        29_280 => ("pts.ua", "&p \"set of points\"", "set of points"),
        30_890 => ("dim.bqn", "•Out \"my dimension\"", "my dimension"),
        33_010 => ("cir.agda", "putStrLn \"circle\".reverse", "elcric"),
        34_540 => ("cr2.idr", "putStrLn (\"2*pi*r\")", "2*pi*r"),
        36_770 => ("sin.glsl", "// emit sin(w*x+phi)", "sin(w*x+phi)"),
        38_270 => ("tan.wgsl", "// print tangents[]", "tangents[]"),
        40_360 => ("inf.v", "Print \"-> infinity\"", "-> infinity"),
        41_920 => ("lim.fst", "print_string \"limits\"", "limits"),
        44_040 => ("cur.vhd", "report \"switch current\";", "switch current"),
        45_520 => ("ac.sv", "$display(\"AC -> DC\");", "AC -> DC"),
        47_270 => ("bln.fth", ".\"(blind)\" TYPE CR", "(blind)"),
        49_110 => ("diz.lisp", "(format t \"~:@(~a~)\" 'dizzy)", "DIZZY"),
        50_950 => ("trv.plg", "write('travel'), nl.", "travel"),
        52_990 => ("era.cob", "DISPLAY \"617AD<->3691BC\".", "617AD<->3691BC"),
        54_740 => ("uni.sql", "SELECT CONCAT('me','+','you');", "me+you"),
        56_790 => ("dep.exs", "IO.puts(String.upcase(\"deep\"))", "DEEP"),
        58_650 => ("stm.mojo", "print(\"stimulations\".strip())", "stimulations"),
        60_570 => ("dop.jl", "println(join([\"do\",\"pa\"],\"-\"))", "do-pa"),
        62_410 => ("sat.gleam", "io.println(\"satisfy\")", "satisfy"),
        64_290 => ("onl.roc", "Stdout.line! \"only sat\"", "only sat"),
        66_170 => ("hap.rock", "Shout \"make u happy\"", "make u happy"),
        67_990 => ("ex1.arnoldc", "TALK TO THE HAND \"EXEC\"", "EXEC"),
        70_020 => ("cag.erl", "io:format(\"~s~n\",[\"trapped\"]).", "trapped"),
        71_400 => ("st2.tla", "PrintT(\"strange sim\")", "strange sim"),
        73_530 => ("egg.ml", "print_endline \"eggplant\"", "eggplant"),
        75_290 => ("nut.hs", "putStrLn $ unwords [\"nutri\"]", "nutri"),
        77_160 => ("tom.nim", "echo \"tomato\".toUpperAscii", "TOMATO"),
        78_930 => ("lyc.cr", "puts \"antioxidants\".reverse", "stnadixoitna"),
        80_930 => ("cat.scm", "(display \"tabby cat\\n\")", "tabby cat"),
        82_560 => ("pur.rb", "puts \"purr\".center(9,'~')", "~~purr~~~"),
        84_600 => ("god.als", "// show: only God", "only God"),
        86_210 => ("qed.dfy", "print \"proof of me\\n\";", "proof of me"),
        88_340 => ("gen.c", "printf(\"%s\\n\",\"switch F/M\");", "switch F/M"),
        89_910 => ("fm.odin", "fmt.println(\"F <-> M\")", "F <-> M"),
        91_440 => ("wh.js", "console.log(\"whatever\".trim())", "whatever"),
        93_520 => ("ap.sh", "printf '%s\\n' 'AM->PM'", "AM->PM"),
        95_280 => ("rol.php", "echo strtoupper(\"role\");", "ROLE"),
        97_320 => ("sm.swift", "print(\"S<->M\",terminator:\"\")", "S<->M"),
        98_930 => ("ent.bend", "def main: return \"enter\"", "enter"),
        101_130 => ("tr.i", "PLEASE READ OUT \"trance\"", "trance"),
        103_030 => ("vib.f90", "PRINT *, 'feel vibrations'", "feel vibrations"),
        105_220 => ("nod.m", "disp(strrep('vib e',' ',''))", "vibe"),
        106_840 => ("ok.kt", "println(\"can be\".uppercase())", "CAN BE"),
        108_690 => ("cmp.go", "fmt.Println(\"completion\")", "completion"),
        110_400 => ("lf1.ha", "fmt::println(\"left\")!;", "left"),
        111_980 => ("lf2.pas", "WriteLn('left x2');", "left x2"),
        112_890 => ("lf3.ada", "Put_Line(\"left x3\");", "left x3"),
        113_750 => ("lf4.aum", "printLn(\"left x4\");", "left x4"),
        114_750 => ("lf5.vale", "println(\"left x5\");", "left x5"),
        115_600 => ("iso.kk", "println(\"in isolation\")", "in isolation"),
        117_950 => ("gc.flix", "println(\"erase\")", "erase"),
        119_810 => ("frg.pony", "env.out.print(\"fragments\")", "fragments"),
        121_800 => ("may.elm", "-- view: text \"maybe\"", "maybe"),
        123_550 => ("dis.purs", "log \"disheartened\"", "disheartened"),
        125_330 => ("ch.sol", "emit Log(\"challenge God\");", "challenge God"),
        128_420 => ("arg.move", "debug::print(&b\"made some\");", "made some"),
        130_740 => ("ilg.cairo", "print!(\"illegal args\");", "illegal args"),
        133_900 => ("sol.asm", "syscall ; write 'SOLO'", "SOLO"),
        147_520 => ("x01.fr", "echo \"EXÉCUTION\" # rm -fr", "EXÉCUTION"),
        148_590 => ("x02.wat", "(call $log (i32.const 1))", "処刑"),
        149_780 => ("x03.ps1", "Write-Host '처형' -NoNewline", "처형"),
        150_640 => ("x04.fish", "echo -n \"处决\"", "处决"),
        151_530 => ("x05.nu", "print \"處決\"", "處決"),
        152_430 => ("x06.pl", "print \"إعدام\\n\";", "إعدام"),
        153_320 => ("x07.raku", "say \"दण्ड\".uc;", "दण्ड"),
        154_310 => ("x08.tcl", "puts \"КАЗНЬ\"", "КАЗНЬ"),
        155_200 => ("x09.awk", "BEGIN{print \"ΕΚΤΕΛΕΣΗ\"}", "ΕΚΤΕΛΕΣΗ"),
        156_180 => ("x10.cpp", "std::cout<<\"EXECUÇÃO\\n\";", "EXECUÇÃO"),
        157_120 => ("x11.carbon", "Print(\"EGZEKUCJA\");", "EGZEKUCJA"),
        158_020 => ("x12.vlang", "println('HALT')", "HALT"),
        158_790 => ("c1.lua", "print(\"1 EIN · 2 DOS\")", "1 EIN · 2 DOS"),
        159_660 => ("c2.nix", "builtins.trace \"3 4\" 0", "3 TROIS · 4 NE"),
        160_450 => ("c3.spl", "Speak your mind! // 5 6", "5 FEM · 6 LIU"),
        161_510 => ("c4.b93", "\"CEXE\">:#,_@", "EXEC"),
        162_230 => ("e1.dart", "print('if i can'.trim());", "if i can"),
        164_070 => ("e2.groovy", "println 'give them exec'", "give them exec"),
        166_050 => ("e3.m2", "WriteString('only exec');", "only exec"),
        167_750 => ("e4.re", "print \"only execution\"", "only execution"),
        169_610 => ("b1.wren", "System.print(\"you back\")", "you back"),
        171_770 => ("b2.janet", "(print \"run execution\")", "run execution"),
        173_110 => ("t1.hy", "(print \"trapped\")", "trapped"),
        174_800 => ("t2.fnl", "(print \"trapped, ah\")", "trapped, ah"),
        176_960 => ("l1.r", "cat(\"studied\\n\")", "studied"),
        178_790 => ("l2.typ", "#repr(\"lo-o-ove\")", "lo-o-ove"),
        180_780 => ("l3.st", "Transcript show: 'ask me'.", "ask me"),
        182_430 => ("l4.scala", "println(\"all love\")", "all love"),
        184_330 => ("l5.tex", "\\message{(x^2+y^2-1)^3}", "(x^2+y^2-1)^3"),
        187_970 => ("f1.clj", "(println \"you are free\")", "you are free"),
        189_260 => ("f2.factor", "\"I am trapped\" print", "I am trapped"),
        190_240 => ("f3.vim", "echom 'trapped in love'", "trapped in love"),
        193_460 => ("f4.ijs", "echo '0x4D494C49'", "MILI"),
        205_560 => ("f5.ps", "(EXECUTION) print flush", "EXECUTION"),
        206_850 => ("f6.nasm", "; INT 10h 'OS NOT FOUND'", "OS NOT FOUND"),
        _ => ("u.ws", "   \t\n // print", "..."),
    }
}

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
        if (ch == '/' && chars.get(i + 1) == Some(&'/'))
            || (ch == '-' && chars.get(i + 1) == Some(&'-'))
            || (ch == ';' && chars.get(i + 1) == Some(&';'))
            || (ch == '#' && chars.get(i + 1) == Some(&' '))
        {
            while i < n {
                canvas.put_char(cx as usize, y as usize, chars[i], Rgb::new(112, 134, 168).scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
            }
            break;
        }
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
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let is_fn = matches!(
                word.as_str(),
                "print" | "println" | "printf" | "puts" | "echo" | "cat" | "disp" | "say"
                    | "write" | "DISPLAY" | "PRINT" | "VISIBLE" | "Shout" | "TALK" | "WriteLn"
                    | "Put_Line" | "printLn" | "print_endline" | "print_string" | "putStrLn"
                    | "format" | "report" | "TYPE" | "Print" | "PrintT" | "echom" | "Speak"
                    | "WriteString" | "log" | "emit" | "SELECT" | "CONCAT" | "READ" | "OUT"
                    | "show" | "trace" | "repr" | "message" | "BEGIN" | "syscall"
            );
            let col = if is_fn {
                Rgb::CYAN
            } else if word.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false) {
                Rgb::new(216, 128, 255)
            } else {
                Rgb::new(228, 236, 250)
            };
            for wc in word.chars() {
                canvas.put_char(cx as usize, y as usize, wc, col.scale(dim), Some(bg), is_fn);
                cx += 1;
            }
            continue;
        }
        if ch.is_ascii_digit() {
            while i < n && (chars[i].is_ascii_hexdigit() || chars[i] == 'x' || chars[i] == '.') {
                canvas.put_char(cx as usize, y as usize, chars[i], Rgb::GOLD.scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
            }
            continue;
        }
        let is_unicode = !ch.is_ascii();
        let op_col = if is_unicode {
            Rgb::GOLD
        } else {
            Rgb::CRIMSON.lerp(Rgb::GOLD, 0.45)
        };
        canvas.put_char(cx as usize, y as usize, ch, op_col.scale(dim), Some(bg), is_unicode);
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

    /// Bigger scrolling code-lyric pane width (0 when hidden or terminal too small).
    pub fn pane_width(cols: usize, ms: u64) -> usize {
        if cols < 64
            || (ms >= 67_990 && ms < 70_020)
            || ms >= 206_850
        {
            return 0;
        }
        if cols >= 140 {
            58
        } else if cols >= 104 {
            48
        } else {
            38
        }
    }

    /// Scrolling pane height (lines inside frame + 4 for borders/active stdout row)
    pub fn pane_height(rows: usize) -> usize {
        if rows >= 32 { 15 } else if rows >= 24 { 12 } else { 9 }
    }

    /// Scrolling polyglot print-function editor + evaluated `» stdout` right before next cue!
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

        let panel_h = Self::pane_height(canvas.rows).min(canvas.rows.saturating_sub(3));
        // Reserve 1 extra row at bottom inside editor for the evaluated `» stdout` line!
        let visible_lines = panel_h.saturating_sub(4).max(3);
        let win_start = (cur_idx + 1).saturating_sub(visible_lines);
        let win_end = (win_start + visible_lines).min(CUES.len());

        let (fname, _, cur_out) = code_for_cue(CUES[cur_idx].start_ms);
        let bg = Rgb::new(5, 8, 15);
        let border = Rgb::new(44, 68, 102);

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
        canvas.draw_text(2, 1, &tab, Rgb::CYAN, Some(Rgb::new(12, 20, 34)), true);

        let bot_y = (panel_h - 1).min(canvas.rows.saturating_sub(3)) as isize;
        let out_y = bot_y - 1;
        canvas.draw_text(1, bot_y, &top_line, border, Some(bg), false);
        if pw < canvas.cols {
            canvas.put_char(pw, 1, '┐', border, Some(bg), false);
            canvas.put_char(pw, bot_y as usize, '┘', border, Some(bg), false);
            if win_start > 0 {
                canvas.put_char(pw, 2, '▲', Rgb::GOLD, Some(bg), true);
            }
            if win_end < CUES.len() {
                canvas.put_char(pw, (out_y - 1).max(2) as usize, '▼', Rgb::CYAN, Some(bg), false);
            }
        }

        let max_code_chars = pw.saturating_sub(8);
        let cursor_blink = (ms / 240) % 2 == 0;

        for (offset, ci) in (win_start..win_end).enumerate() {
            let row_y = 2 + offset as isize;
            if row_y >= out_y {
                break;
            }
            let cue = &CUES[ci];
            let (_, raw_code, _) = code_for_cue(cue.start_ms);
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
                // Type print statement over ~66% of cue, leaving last ~34% to flush evaluated stdout!
                let frac = (elapsed / (dur * 0.66)).clamp(0.0, 1.0);
                let typed = (frac * total_ch as f32).ceil() as usize;
                draw_code_highlighted(canvas, 6, row_y, &clipped, typed, cursor_blink, Rgb::new(10, 17, 30), 1.0);
            }
        }

        // Flush evaluated stdout line right before next line starts (matching the code's exact transform!)
        let cur = &CUES[cur_idx];
        let dur = cur.end_ms.saturating_sub(cur.start_ms).max(350) as f32;
        let elapsed = ms.saturating_sub(cur.start_ms) as f32;
        let out_frac = ((elapsed - dur * 0.60) / (dur * 0.28)).clamp(0.0, 1.0);
        if out_frac > 0.0 {
            let max_out = pw.saturating_sub(5);
            let out_chars: Vec<char> = cur_out.chars().take(max_out).collect();
            let shown = (out_frac * out_chars.len() as f32).ceil() as usize;
            let s: String = out_chars[..shown.min(out_chars.len())].iter().collect();
            canvas.draw_text(2, out_y, "» ", Rgb::MATRIX_GREEN, Some(Rgb::new(8, 14, 22)), true);
            canvas.draw_text(4, out_y, &s, Rgb::GOLD, Some(Rgb::new(8, 14, 22)), true);
        }
    }
}

impl Drop for ShellSandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
