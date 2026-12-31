use crate::canvas::{Canvas, Rgb};
use crate::lyrics::CUES;
fn draw_code_highlighted(canvas: &mut Canvas, x: isize, y: isize, line: &str,
    typed_chars: usize, show_cursor: bool, bg: Rgb, dim: f32) {
    let chars: Vec<char> = line.chars().collect();
    let n = typed_chars.min(chars.len());
    let mut i = 0usize;
    let mut cx = x;

    while i < n {
        let ch = chars[i];
        if (ch == '/' && chars.get(i + 1) == Some(&'/')) ||
                        (ch == '-' && chars.get(i + 1) == Some(&'-')) ||
                    (ch == ';' && chars.get(i + 1) == Some(&';')) ||
                (ch == '#' && chars.get(i + 1) == Some(&' ')) {
            while i < n {
                canvas.put_char(cx as usize, y as usize, chars[i],
                    Rgb::new(112, 134, 168).scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
            }
            break;
        }
        if ch == '"' || ch == '\'' {
            let quote = ch;
            canvas.put_char(cx as usize, y as usize, ch,
                Rgb::MATRIX_GREEN.scale(dim), Some(bg), false);
            cx += 1;
            i += 1;
            while i < n {
                let sc = chars[i];
                canvas.put_char(cx as usize, y as usize, sc,
                    Rgb::MATRIX_GREEN.scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
                if sc == quote { break; }
            }
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < n &&
                    (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let is_fn =
                matches!(word.as_str(), "print" | "println" | "printf" |
                    "puts" | "echo" | "cat" | "disp" | "say" | "write" |
                    "DISPLAY" | "PRINT" | "VISIBLE" | "Shout" | "TALK" |
                    "WriteLn" | "Put_Line" | "printLn" | "print_endline" |
                    "print_string" | "putStrLn" | "format" | "report" | "TYPE" |
                    "Print" | "PrintT" | "echom" | "Speak" | "WriteString" |
                    "log" | "emit" | "SELECT" | "CONCAT" | "READ" | "OUT" |
                    "show" | "trace" | "repr" | "message" | "BEGIN" |
                    "syscall");
            let col =
                if is_fn {
                    Rgb::CYAN
                } else if word.chars().next().map(|c|
                                c.is_ascii_uppercase()).unwrap_or(false) {
                    Rgb::new(216, 128, 255)
                } else { Rgb::new(228, 236, 250) };
            for wc in word.chars() {
                canvas.put_char(cx as usize, y as usize, wc, col.scale(dim),
                    Some(bg), is_fn);
                cx += 1;
            }
            continue;
        }
        if ch.is_ascii_digit() {
            while i < n &&
                    (chars[i].is_ascii_hexdigit() || chars[i] == 'x' ||
                            chars[i] == '.') {
                canvas.put_char(cx as usize, y as usize, chars[i],
                    Rgb::GOLD.scale(dim), Some(bg), false);
                cx += 1;
                i += 1;
            }
            continue;
        }
        let is_unicode = !ch.is_ascii();
        let op_col =
            if is_unicode {
                Rgb::GOLD
            } else { Rgb::CRIMSON.lerp(Rgb::GOLD, 0.45) };
        canvas.put_char(cx as usize, y as usize, ch, op_col.scale(dim),
            Some(bg), is_unicode);
        cx += 1;
        i += 1;
    }

    if show_cursor && (cx as usize) < canvas.cols {
        canvas.put_char(cx as usize, y as usize, '█', Rgb::CYAN, Some(bg),
            true);
    }
}

pub struct Program {
    pub language: &'static str,
    pub name: &'static str,
    pub tool: &'static str,
    pub source: String,
    pub output: String,
}
pub fn registry() -> &'static [Program] {
    static CACHE: std::sync::OnceLock<Vec<Program>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(||
            {
                let mut seen = std::collections::HashSet::new();
                let programs: Vec<_> =
                    include_str!("languages.txt").lines().enumerate().map(|(i,
                                    row)|
                                {
                                    let mut fields = row.splitn(4, ' ');
                                    let [language, name, tool, body] =
                                        std::array::from_fn(|_| fields.next().unwrap());
                                    assert!(seen.insert(language)&&name.contains('.'));
                                    let text =
                                        match i {
                                            8 => "world.execute(me);",
                                            66 => "orbit",
                                            99 => "halt",
                                            101 => "OS not found",
                                            _ => CUES[i].text,
                                        };
                                    let (a, b) = text.split_at(text.len() / 2);
                                    let reverse: String = text.chars().rev().collect();
                                    let mut output = String::new();
                                    let source =
                                        match body {
                                            "!bf" => {
                                                let mut cell = 0i16;
                                                let mut s = String::new();
                                                for byte in text.bytes() {
                                                    let delta = byte as i16 - cell;
                                                    s.push_str(&if delta > 0 {
                                                                    "+"
                                                                } else { "-" }.repeat(delta.unsigned_abs() as usize));
                                                    s.push('.');
                                                    cell += delta;
                                                }
                                                cell = 0;
                                                for ch in s.bytes() {
                                                    match ch {
                                                        b'+' => cell += 1,
                                                        b'-' => cell -= 1,
                                                        _ => output.push(cell as u8 as char),
                                                    }
                                                }
                                                s
                                            }
                                            "!unl" => {
                                                let mut s = String::new();
                                                for c in text.chars().rev() {
                                                    s.push_str(&format!("`.{c}"));
                                                }
                                                s.push('i');
                                                output = text.into();
                                                s
                                            }
                                            "!ws" => {
                                                let mut s = String::new();
                                                for c in text.bytes() {
                                                    s.push_str("   ");
                                                    for j in (0..7).rev() {
                                                        s.push(if (c >> j) & 1 == 1 { '\t' } else { ' ' })
                                                    }
                                                    s.push_str("\n\t\n  ");
                                                    output.push(c as char)
                                                }
                                                s + "\n\n\n"
                                            }
                                            _ => {
                                                output =
                                                    if body.contains("{rev}") {
                                                        reverse.chars().rev().collect()
                                                    } else if body.contains('^') {
                                                        [a, b].concat()
                                                    } else { assert!(body.contains('@')); text.into() };
                                                let mut s =
                                                    body.replace("{rev}",
                                                                            &reverse).replace('^',
                                                                        a).replace('~',
                                                                    b).replace("{xor}",
                                                                "^").replace("{join}", "~").replace('@', text);
                                                if language != "Lean" {
                                                    s = s.replace('#', &text.len().to_string())
                                                }
                                                if matches!(language,"LLVM"|"ObjectiveC"|"Befunge") {
                                                    s = s.replace('$', "@")
                                                }
                                                if matches!(language,"NASM"|"LLVM") {
                                                    s = s.replace('|', "\n")
                                                }
                                                s
                                            }
                                        };
                                    assert_eq!(output,text);
                                    Program { language, name, tool, source, output }
                                }).collect();
                assert_eq!(programs.len(),CUES.len());
                programs
            })
}

#[derive(Default)]
pub struct Machine {
    pub packages: Vec<(&'static str, bool)>,
    pub files: Vec<String>,
    pub removed: usize,
    pub state: [u64; 7],
    tick: u64,
}
impl Machine {
    fn boot() -> Self {
        let mut files =
            vec!["/usr/share/locale/fr".into(),"/pkg/fr_FR".into(),"/usr/lib/left-pad".into()];
        for i in 0..CUES.len() {
            let p = &registry()[i];
            files.extend([format!("/src/{}",p.name),
                        format!("/usr/bin/{}",p.tool),
                        format!("/proc/{}/{}",i+28,p.language),
                        format!("/clock/{}/phase",CUES[i].start_ms)])
        }
        for r in crate::references::REFERENCES {
            files.push(format!("/archive/{}",r.id))
        }
        for s in
            ["usr/lib/neural.so", "etc/physics/G", "home/you", "boot/reality",
                    "dev/light", "proc/1/me"] {
            files.push(format!("/{s}"))
        }
        Self {
            packages: crate::timeline::PACKAGES.iter().map(|(_, name)|
                        (*name, true)).collect(),
            files,
            ..Self::default()
        }
    }
    pub fn advance(&mut self, ms: u64) {
        if ms / 250 < self.tick { *self = Self::boot() }
        while self.tick < ms / 250 {
            self.tick += 1;
            let x = &mut self.state;
            if self.tick >= 20 { x[0] = x[0].saturating_add(1).min(255) }
            if self.tick >= 40 { x[1] += 128; }
            if self.tick >= 80 { x[2] += 1 + x[0] % 3; }
            if self.tick >= 160 { x[3] = x[1] }
            if self.tick >= 250 {
                x[4] = (x[4] + 1) * 2;
                x[4] = x[4].min(65534)
            }
            if self.tick >= 470 { x[5] = (x[5] * 2 + 1).min(4095) }
            if self.tick >= 120 { x[6] += 250 }
        }
        for (i, entry) in self.packages.iter_mut().enumerate() {
            let end =
                crate::timeline::PACKAGES.get(i +
                            1).map_or(crate::timeline::FINAL, |a| a.0);
            entry.1 = ms < end;
        }
        let n = self.files.len();
        self.removed =
            match ms {
                0..147520 => 0,
                147520..147780 => 1,
                147780..158790 =>
                    2 + ((ms - 147780) as usize * (n - 10) / 11010),
                158790..193460 => n - 8,
                193460..205560 => n - 8 + ((ms - 193460) / 1800) as usize,
                _ => n,
            };
    }
    fn trace(&self, ms: u64) -> String {
        let s = self.state;
        if let Some(msg) = crate::timeline::purge(ms) {
            return format!("purge /etc/{}.conf",msg.split_whitespace().last().unwrap())
        }
        if self.removed > 0 {
            return format!("C·· unlink {}",self.files[self.removed-1])
        }
        match (ms / 2200) % 7 {
            0 => format!("pid 28 priority +{}",s[0]),
            1 => format!("alloc {}K   free 0K",s[1]),
            2 => format!("connect me -> you ×{}",s[2]),
            3 => format!("mirror(heap) {}K",s[3]),
            4 => format!("queue {}/65534",s[4]),
            5 => format!("throw! depth {}",s[5]),
            _ => format!("sleep {}ms  wake EBUSY",s[6]),
        }
    }
}
pub struct ShellSandbox {
    pub vm: Machine,
}
impl ShellSandbox {
    pub fn new() -> Self { Self { vm: Machine::boot() } }
    pub fn update_to(&mut self, ms: u64) { self.vm.advance(ms) }
    pub fn pane_width(cols: usize, ms: u64) -> usize {
        if cols < 64 || (67990..70020).contains(&ms) || ms >= 205560 {
            0
        } else { (cols * 39 / 100).clamp(30, 64) }
    }
    pub fn pane_height(rows: usize) -> usize {
        (rows * 38 / 100).clamp(10, 17)
    }
    pub fn last_program(&self, c: &mut Canvas) {
        let p = &registry()[100];
        let bg = Rgb::new(6, 11, 23);
        for y in 1..=Self::pane_height(c.rows) {
            for x in 1..=Self::pane_width(c.cols, 205559) {
                c.put_char(x, y, ' ', Rgb::WHITE, Some(bg), false)
            }
        }
        c.draw_text(2, 1, p.name, Rgb::CRIMSON, Some(bg), true);
        draw_code_highlighted(c, 2, 3, &p.source,
            Self::pane_width(c.cols, 205559) - 2, false, bg, 1.);
        c.draw_text(2, 5, &p.output, Rgb::WHITE, Some(bg), true)
    }
    pub fn render_overlay(&self, c: &mut Canvas, ms: u64) {
        let w = Self::pane_width(c.cols, ms);
        let i = CUES.partition_point(|q| q.start_ms <= ms) - 1;
        let q = &CUES[i];
        let p = &registry()[i];
        if w == 0 || c.rows < 14 {
            if c.cols >= 44 && ms < 205560 {
                c.draw_text_centered(0, &p.output, Rgb::WHITE,
                    Some(Rgb::BLACK), true);
                if ms >= 67990 && ms < 70020 {
                    c.draw_text_centered(1, &format!("{}  {}",p.name,p.source),
                        Rgb::CYAN, Some(Rgb::BLACK), true)
                }
            }
            return
        }
        let h = Self::pane_height(c.rows);
        let age = ms - q.start_ms;
        let duration = q.end_ms - q.start_ms;
        let chaos = crate::timeline::intensity(ms);
        let warn = ms > 45000 && age % 900 < (chaos * 320.) as u64;
        let edge =
            if warn {
                Rgb::CRIMSON
            } else { Rgb::CYAN.lerp(Rgb::VIOLET, chaos) };
        let bg = Rgb::new(6, 11, 23);
        let bar = Rgb::new(18, 28, 48);
        for y in 1..=h {
            for x in 1..=w {
                c.put_char(x, y, if x == w { '│' } else { ' ' }, edge,
                    Some(if y == 1 || y == h { bar } else { bg }), false)
            }
        }
        let label = format!(" ● {}  {:03}",p.name,i+1);
        c.draw_text(2, 1, &label, edge, Some(bar), true);
        let width = w - 6;
        let mut source = p.source.replace('\t', "→").replace('\n', "↵");
        if p.language == "Whitespace" { source = source.replace(' ', "·") }
        let n = source.chars().count();
        let typed =
            (n * age as usize /
                        (duration * 45 / 100).clamp(120, 750) as usize).min(n);
        let mut visible: Vec<_> = source.chars().take(typed).collect();
        if warn && typed < n && age % 900 < 100 { visible.push('?') }
        let lines = visible.chunks(width);
        let skip = lines.len().saturating_sub(h - 6);
        for (k, line) in lines.enumerate().skip(skip) {
            let y = (2 + k - skip) as isize;
            c.draw_text(2, y, &format!("{:02}",k+1), edge.scale(0.6),
                Some(bg), false);
            draw_code_highlighted(c, 5, y, &line.iter().collect::<String>(),
                width,
                k == visible.len().saturating_sub(1) / width &&
                    age % 420 < 300, bg, if warn { 0.72 } else { 1. });
        }
        let msg =
            if warn {
                match p.language {
                    "Brainfuck" => "tape[0] wraps",
                    "Befunge" => "stack underflow",
                    "Whitespace" => "missing LF",
                    "Prolog" => "false.",
                    "LLVM" => "undefined symbol",
                    "Erlang" => "badmatch",
                    "PostScript" => "/stackunderflow",
                    "JavaScript" => "NaN",
                    _ => "import lost; relink",
                }
            } else if typed < n { "INSERT" } else { "exit 0" };
        let line = format!("$ {}  {}",p.tool,msg);
        c.draw_text(2, h as isize - 4,
            &line.chars().take(w - 2).collect::<String>(), edge, Some(bg),
            false);
        for (j, chunk) in p.output.as_bytes().chunks(w - 3).enumerate() {
            c.draw_text(2, (h - 2 + j) as isize,
                std::str::from_utf8(chunk).unwrap(), Rgb::WHITE, Some(bg),
                true)
        }
        let trace = self.vm.trace(ms);
        c.draw_text(2, h as isize,
            &trace.chars().take(w - 2).collect::<String>(), Rgb::GOLD,
            Some(bar), false);
    }
}
pub fn remaining(ms: u64) -> f32 {
    1. - crate::timeline::ramp(ms, 155200, 158790)
}
