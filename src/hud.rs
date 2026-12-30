use std::fmt::Write as _;

use crate::code_pane::{active_java_line, heap_snapshot, GOD_DRINKS_JAVA};
use crate::lyrics::{cue_at, LyricCue, BPM, CUES, TRACK_DURATION_MS};
use crate::references::REFERENCES;

pub struct Layout {
    pub total_w: usize,
    pub show_code_pane: bool,
    pub code_w: usize,
    pub canvas_x: usize,
    pub canvas_y: usize,
    pub canvas_w: usize,
    pub canvas_h: usize,
    pub bottom_y: usize,
}

impl Layout {
    pub fn compute(w: usize, h: usize, zen_mode: bool) -> Self {
        let total_w = w.max(40);
        let total_h = h.max(16);
        let show_code_pane = !zen_mode && total_w >= 110 && total_h >= 24;
        let code_w = if show_code_pane { 44 } else { 0 };
        let top_h = 1;
        let bottom_h = if zen_mode { 3 } else { 5 };
        let canvas_x = code_w;
        let canvas_y = top_h;
        let canvas_w = total_w.saturating_sub(code_w).max(20);
        let canvas_h = total_h.saturating_sub(top_h + bottom_h).max(8);
        let bottom_y = top_h + canvas_h;
        Self {
            total_w,
            show_code_pane,
            code_w,
            canvas_x,
            canvas_y,
            canvas_w,
            canvas_h,
            bottom_y,
        }
    }
}

fn pad_truncate(s: &str, width: usize) -> String {
    let mut out = String::with_capacity(width);
    let mut count = 0;
    for ch in s.chars() {
        if count + 1 > width {
            break;
        }
        out.push(ch);
        count += 1;
    }
    while count < width {
        out.push(' ');
        count += 1;
    }
    out
}

fn fmt_time(ms: u64) -> String {
    let sec = ms / 1000;
    format!("{:02}:{:02}", sec / 60, sec % 60)
}

pub fn render_top_bar(
    out: &mut String,
    layout: &Layout,
    ms: u64,
    cue: &LyricCue,
    paused: bool,
    audio_label: &str,
) {
    let beat_f = (ms as f32 / 1000.0) * (BPM / 60.0);
    let on_beat = beat_f.fract() < 0.25;
    let led = if paused {
        "\x1b[33m⏸\x1b[0m"
    } else if on_beat {
        "\x1b[1;95m●\x1b[0m"
    } else {
        "\x1b[36m○\x1b[0m"
    };
    let snap = heap_snapshot(ms, cue.scene);

    let _ = write!(out, "\x1b[1;1H\x1b[48;2;10;14;26m\x1b[2K");
    let left = format!(
        " {} \x1b[1;96mworld.execute(me);\x1b[0m\x1b[48;2;10;14;26m \x1b[90m│\x1b[0m\x1b[48;2;10;14;26m \x1b[1;33m{}\x1b[0m",
        led,
        cue.scene.name()
    );
    let right = format!(
        "\x1b[48;2;10;14;26m\x1b[90mDIV:\x1b[93m{}\x1b[90m │ \x1b[32m{}\x1b[90m │ \x1b[97m{}/{}\x1b[90m │ [r]Refs [f]Zen [q]Exit ",
        snap.divergence,
        audio_label,
        fmt_time(ms),
        fmt_time(TRACK_DURATION_MS)
    );
    out.push_str(&left);
    if layout.total_w > 95 {
        let _ = write!(out, "\x1b[1;{}H{}", layout.total_w.saturating_sub(62), right);
    }
    out.push_str("\x1b[0m");
}

pub fn render_code_pane(out: &mut String, layout: &Layout, ms: u64, cue: &LyricCue) {
    if !layout.show_code_pane {
        return;
    }
    let w = layout.code_w;
    let inner_w = w.saturating_sub(2);
    let active_line = active_java_line(ms);
    let heap_rows = 8usize;
    let code_rows = layout.canvas_h.saturating_sub(heap_rows + 2);

    // Header
    let _ = write!(
        out,
        "\x1b[{};1H\x1b[48;2;14;18;32m\x1b[1;36m{}\x1b[90m│\x1b[0m",
        layout.canvas_y + 1,
        pad_truncate(" ☕ GodDrinksJava.java [0xCAFEBABE]", inner_w + 1)
    );

    // Scrolling window centered on active_line
    let half = code_rows / 2;
    let max_start = GOD_DRINKS_JAVA.len().saturating_sub(code_rows);
    let start = active_line.saturating_sub(half).min(max_start);

    for i in 0..code_rows {
        let row_y = layout.canvas_y + 2 + i;
        let line_idx = start + i;
        let _ = write!(out, "\x1b[{};1H", row_y);
        if line_idx < GOD_DRINKS_JAVA.len() {
            let line = GOD_DRINKS_JAVA[line_idx];
            let is_active = line_idx == active_line;
            let trimmed = line.trim_start();
            let (bg, fg) = if is_active {
                ("\x1b[48;2;36;22;58m", "\x1b[1;97m")
            } else if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
                ("\x1b[48;2;8;11;20m", "\x1b[38;2;92;128;112m")
            } else if trimmed.contains("IllegalArgumentException") || trimmed.contains("removeThing") {
                ("\x1b[48;2;8;11;20m", "\x1b[38;2;255;90;120m")
            } else {
                ("\x1b[48;2;8;11;20m", "\x1b[38;2;140;205;235m")
            };
            let prefix = if is_active { "▶" } else { " " };
            let txt = format!("{}{:>2} {}", prefix, line_idx + 1, line);
            let _ = write!(
                out,
                "{}{}{}\x1b[0m\x1b[48;2;8;11;20m\x1b[90m│\x1b[0m",
                bg,
                fg,
                pad_truncate(&txt, inner_w + 1)
            );
        } else {
            let _ = write!(
                out,
                "\x1b[48;2;8;11;20m{}\x1b[90m│\x1b[0m",
                " ".repeat(inner_w + 1)
            );
        }
    }

    // Heap / JVM Telemetry Box
    let snap = heap_snapshot(ms, cue.scene);
    let sep_y = layout.canvas_y + 2 + code_rows;
    let _ = write!(
        out,
        "\x1b[{};1H\x1b[48;2;14;18;32m\x1b[1;35m{}\x1b[90m┤\x1b[0m",
        sep_y,
        pad_truncate(" ⚙ JVM HEAP & TELEMETRY [PID 1998]", inner_w + 1)
    );

    let telemetry = [
        format!(" state   : {:<12} α⁻¹: 137.036", snap.state),
        format!(" current : {:<12} inv: 0x5F3759DF", snap.current),
        format!(" gender  : {:<12} role: {}", snap.gender, snap.role),
        format!(" era     : {:<12} div : {}", snap.era, snap.divergence),
        format!(" *you    : {}", snap.you_ptr),
        format!(" *me     : 0xCAFEBABE [Lovable]"),
        format!(" scene   : {:>2}/14  java:L{:02}", cue.scene.index(), cue.java_line),
        format!(" status  : 42 // DON'T PANIC"),
    ];
    for (i, line) in telemetry.iter().take(heap_rows).enumerate() {
        let ry = sep_y + 1 + i;
        if ry >= layout.bottom_y + 1 {
            break;
        }
        let col = if line.contains("DEADBEEF") || line.contains("PANIC!!") || line.contains("SIG") {
            "\x1b[38;2;255;75;110m"
        } else {
            "\x1b[38;2;165;225;200m"
        };
        let _ = write!(
            out,
            "\x1b[{};1H\x1b[48;2;8;11;20m{}\x1b[90m│\x1b[0m",
            ry,
            format!("{}{}\x1b[0m", col, pad_truncate(line, inner_w + 1))
        );
    }
}

pub fn render_bottom_bar(
    out: &mut String,
    layout: &Layout,
    ms: u64,
    cue: &LyricCue,
    zen_mode: bool,
) {
    let w = layout.total_w;
    let y0 = layout.bottom_y + 1;

    // Row 1: Smooth Progress Bar
    let bar_w = w.saturating_sub(2);
    let frac = (ms as f32 / TRACK_DURATION_MS as f32).clamp(0.0, 1.0);
    let filled = (bar_w as f32 * frac) as usize;
    let _ = write!(out, "\x1b[{};1H\x1b[48;2;10;12;22m ", y0);
    for x in 0..bar_w {
        if x < filled {
            out.push_str("\x1b[38;2;0;245;212m━");
        } else if x == filled {
            out.push_str("\x1b[1;95m◈");
        } else {
            out.push_str("\x1b[38;2;45;52;75m─");
        }
    }
    out.push_str(" \x1b[0m");

    // Row 2: Active Lyric with progressive word-by-word glow!
    let dur = cue.end_ms.saturating_sub(cue.start_ms).max(1);
    let prog = ((ms.saturating_sub(cue.start_ms)) as f32 / dur as f32).clamp(0.0, 1.0);
    let words: Vec<&str> = cue.text.split_whitespace().collect();
    let lit_words = ((words.len() as f32 * (prog * 1.15 + 0.1)).ceil() as usize).min(words.len());

    let mut lyric_ansi = String::new();
    for (idx, word) in words.iter().enumerate() {
        if idx > 0 {
            lyric_ansi.push(' ');
        }
        if idx < lit_words {
            lyric_ansi.push_str("\x1b[1;97m");
            lyric_ansi.push_str(word);
        } else {
            lyric_ansi.push_str("\x1b[38;2;120;135;165m");
            lyric_ansi.push_str(word);
        }
    }
    let pad_left = w.saturating_sub(cue.text.chars().count()) / 2;
    let _ = write!(
        out,
        "\x1b[{};1H\x1b[48;2;8;10;18m\x1b[2K{}{}\x1b[0m",
        y0 + 1,
        " ".repeat(pad_left),
        lyric_ansi
    );

    // Row 3: Next Lyric preview
    let next_text = CUES
        .iter()
        .find(|c| c.start_ms > cue.start_ms)
        .map(|c| c.text)
        .unwrap_or("// EOF: me.");
    let next_pad = w.saturating_sub(next_text.chars().count() + 6) / 2;
    let _ = write!(
        out,
        "\x1b[{};1H\x1b[48;2;8;10;18m\x1b[2K{}\x1b[38;2;85;95;120mnext: {}\x1b[0m",
        y0 + 2,
        " ".repeat(next_pad),
        next_text
    );

    if zen_mode {
        return;
    }

    // Row 4: Live Spectrum + Active Reference Ticker
    let t = ms as f32 / 1000.0;
    let bars_chars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let mut spec = String::with_capacity(48);
    let beat_f = t * (BPM / 60.0);
    let beat_pulse = (1.0 - beat_f.fract() * 2.0).max(0.0);
    for b in 0..20 {
        let wave = ((t * 5.2 + b as f32 * 0.65).sin() * 0.5 + 0.5)
            * (0.35 + cue.energy * 0.65)
            + if b < 5 { beat_pulse * 0.45 } else { 0.0 };
        let idx = ((wave * 7.5) as usize).min(7);
        spec.push(bars_chars[idx]);
    }

    let mut ref_names = Vec::new();
    for &id in cue.refs {
        if let Some(r) = REFERENCES.iter().find(|r| r.id == id) {
            ref_names.push(format!("[{}] {}", r.category.tag(), r.title));
        }
    }
    let ticker = ref_names.join("  •  ");
    let _ = write!(
        out,
        "\x1b[{};1H\x1b[48;2;12;15;26m\x1b[2K \x1b[38;2;0;245;212m{}\x1b[0m\x1b[48;2;12;15;26m  \x1b[38;2;255;209;102mREFS:\x1b[38;2;200;210;235m {}\x1b[0m",
        y0 + 3,
        spec,
        pad_truncate(&ticker, w.saturating_sub(30))
    );

    // Row 5: Controls legend
    let help = " [Space] Play/Pause   [←/→] Seek ±5s   [1-9 / [/]] Jump Scene   [m] Mute Audio   [r] Reference Inspector   [f] Zen Mode   [q] Terminate";
    let _ = write!(
        out,
        "\x1b[{};1H\x1b[48;2;6;8;14m\x1b[2K\x1b[38;2;105;118;145m{}\x1b[0m",
        y0 + 4,
        pad_truncate(help, w)
    );
}

pub fn render_ref_overlay(out: &mut String, layout: &Layout, ms: u64) {
    let cue = cue_at(ms);
    let box_w = layout.canvas_w.saturating_sub(8).min(86);
    if box_w < 30 {
        return;
    }
    let start_x = layout.canvas_x + (layout.canvas_w - box_w) / 2 + 1;
    let start_y = layout.canvas_y + 3;

    let _ = write!(
        out,
        "\x1b[{};{}H\x1b[48;2;16;14;32m\x1b[1;95m┌{}┐\x1b[0m",
        start_y,
        start_x,
        "─".repeat(box_w.saturating_sub(2))
    );
    let _ = write!(
        out,
        "\x1b[{};{}H\x1b[48;2;16;14;32m\x1b[1;95m│\x1b[1;97m{}\x1b[1;95m│\x1b[0m",
        start_y + 1,
        start_x,
        pad_truncate(" ACTIVE REFERENCE INSPECTOR (press [r] to close)", box_w.saturating_sub(2))
    );

    let mut row = start_y + 2;
    for &id in cue.refs {
        if let Some(r) = REFERENCES.iter().find(|r| r.id == id) {
            if row + 2 >= layout.bottom_y {
                break;
            }
            let head = format!(" [{}] {} — {}", r.category.tag(), r.title, r.origin);
            let desc = format!("   {}", r.detail);
            let _ = write!(
                out,
                "\x1b[{};{}H\x1b[48;2;16;14;32m\x1b[1;95m│\x1b[1;36m{}\x1b[1;95m│\x1b[0m",
                row,
                start_x,
                pad_truncate(&head, box_w.saturating_sub(2))
            );
            let _ = write!(
                out,
                "\x1b[{};{}H\x1b[48;2;16;14;32m\x1b[1;95m│\x1b[38;2;210;215;230m{}\x1b[1;95m│\x1b[0m",
                row + 1,
                start_x,
                pad_truncate(&desc, box_w.saturating_sub(2))
            );
            row += 2;
        }
    }
    let _ = write!(
        out,
        "\x1b[{};{}H\x1b[48;2;16;14;32m\x1b[1;95m└{}┘\x1b[0m",
        row,
        start_x,
        "─".repeat(box_w.saturating_sub(2))
    );
}
