use crate::canvas::{Canvas, Rgb};

/// Draw a 2x-vertical-resolution half-block (`▀`) pixel sprite from an ASCII color map.
/// '.' = transparent, otherwise mapped via `palette`.
pub fn draw_halfblock_sprite<F>(
    canvas: &mut Canvas,
    ox: isize,
    oy: isize,
    rows: &[&str],
    palette: F,
) where
    F: Fn(char) -> Option<Rgb>,
{
    let h = rows.len();
    let w = rows.first().map(|r| r.len()).unwrap_or(0);
    for y_pair in (0..h).step_by(2) {
        let cy = oy + (y_pair / 2) as isize;
        if cy < 0 || cy >= canvas.rows as isize {
            continue;
        }
        let top_bytes = rows[y_pair].as_bytes();
        let bot_bytes = if y_pair + 1 < h {
            rows[y_pair + 1].as_bytes()
        } else {
            &[][..]
        };
        for x in 0..w {
            let cx = ox + x as isize;
            if cx < 0 || cx >= canvas.cols as isize {
                continue;
            }
            let top_c = top_bytes.get(x).copied().map(|b| b as char).and_then(&palette);
            let bot_c = bot_bytes.get(x).copied().map(|b| b as char).and_then(&palette);
            match (top_c, bot_c) {
                (Some(t), Some(b)) => {
                    canvas.put_char(cx as usize, cy as usize, '▀', t, Some(b), false);
                }
                (Some(t), None) => {
                    canvas.put_char(cx as usize, cy as usize, '▀', t, None, false);
                }
                (None, Some(b)) => {
                    canvas.put_char(cx as usize, cy as usize, '▄', b, None, false);
                }
                (None, None) => {}
            }
        }
    }
}

/// 4-frame Smooth Dancing Rick Astley half-block pixel sprite (pure dance, zero lyrics/captions!)
pub fn draw_rick_astley(canvas: &mut Canvas, ox: isize, oy: isize, ms: u64) {
    const RICK_FRAMES: &[&[&str]] = &[
        // Frame 0: arms out left, hip right
        &[
            ".....OOOOOO.....",
            "....OOOOOOOO....",
            "....OSSSSSSO....",
            "....OSESESSO....",
            ".....SSMMSS.....",
            "...BBBBBBBBBB...",
            ".BB.BWWWWWBB.BB.",
            "S...BWWWRWWB...S",
            "....BBBBBBBB....",
            "....BBBBBBBB....",
            ".....DDDDDD.....",
            ".....DD..DD.....",
            "....DD....DD....",
            "....DD....DD....",
            "...KK......KK...",
            "................",
        ],
        // Frame 1: bounce center, arms tuck
        &[
            "................",
            ".....OOOOOO.....",
            "....OOOOOOOO....",
            "....OSSSSSSO....",
            "....OSESESSO....",
            ".....SSMMSS.....",
            "..BBBBBBBBBBBB..",
            ".S.BBWWWWWWBB.S.",
            "...BBWWWRWWBB...",
            "....BBBBBBBB....",
            "....DDDDDDDD....",
            ".....DD..DD.....",
            ".....DD..DD.....",
            ".....DD..DD.....",
            "....KKK..KKK....",
            "................",
        ],
        // Frame 2: arms swing right, hip left
        &[
            "......OOOOOO....",
            ".....OOOOOOOO...",
            ".....OSSSSSSO...",
            ".....OSESESSO...",
            "......SSMMSS....",
            "...BBBBBBBBBB...",
            ".BB.BBWWWWW.BB..",
            ".S..BWWWRWWB...S",
            "....BBBBBBBB....",
            "....BBBBBBBB....",
            "....DDDDDD......",
            "....DD..DD......",
            "...DD....DD.....",
            "...DD....DD.....",
            "..KK......KK....",
            "................",
        ],
        // Frame 3: mic pump up, bounce
        &[
            "................",
            "....OOOOOO..M...",
            "...OOOOOOOO.G...",
            "...OSSSSSSO.G...",
            "...OSESESSO.G...",
            "....SSMMSS..G...",
            "..BBBBBBBBBSG...",
            ".S.BBWWWWWWBG...",
            "...BBWWWRWWBG...",
            "....BBBBBBBBG...",
            "....DDDDDDDDG...",
            ".....DD..DD.G...",
            ".....DD..DD.G...",
            "....DD...DD.G...",
            "...KKK...KKKG...",
            "................",
        ],
    ];
    let frame_idx = ((ms / 180) as usize) % RICK_FRAMES.len();
    draw_halfblock_sprite(canvas, ox, oy, RICK_FRAMES[frame_idx], |c| match c {
        'O' => Some(Rgb::new(235, 118, 38)),  // ginger pompadour
        'S' => Some(Rgb::new(248, 206, 174)), // skin
        'E' => Some(Rgb::new(32, 26, 38)),    // eyes
        'M' => Some(Rgb::new(210, 110, 95)),  // smile / mic head
        'B' => Some(Rgb::new(38, 48, 76)),    // trench coat
        'W' => Some(Rgb::new(238, 242, 252)), // white shirt
        'R' => Some(Rgb::new(190, 40, 65)),   // tie stripe
        'D' => Some(Rgb::new(42, 52, 82)),    // slacks
        'K' => Some(Rgb::new(18, 18, 24)),    // shoes
        'G' => Some(Rgb::new(175, 185, 205)), // mic stand
        _ => None,
    });
}

/// BIG crisp 2x-scaled Rick Astley on a clean spotlight stage (zero text, zero clutter, unmistakable!)
#[allow(dead_code)]
pub fn draw_rick_astley_large(canvas: &mut Canvas, ms: u64) {
    // Clean spotlight warm stage backdrop (brick/curtain bars reminiscent of the iconic video!)
    let cols = canvas.cols;
    let rows = canvas.rows;
    let cx_f = cols as f32 * 0.5;
    for y in 0..rows {
        let fy = y as f32 / rows.max(1) as f32;
        for x in 0..cols {
            let fx = (x as f32 - cx_f) / (cols.max(1) as f32 * 0.45);
            let spot = (1.0 - (fx * fx * 0.9 + (fy - 0.52) * (fy - 0.52) * 0.7)).clamp(0.0, 1.0);
            let curtain = if (x % 6) < 2 { 0.85 } else { 1.0 };
            let r = (20.0 + spot * 62.0 * curtain) as u8;
            let g = (14.0 + spot * 44.0 * curtain) as u8;
            let b = (18.0 + spot * 36.0 * curtain) as u8;
            canvas.set_bg(x, y, Rgb::new(r, g, b));
        }
    }

    const BIG_RICK: &[&[&str]] = &[
        &[
            ".....OOOOOO.....",
            "....OOOOOOOO....",
            "....OSSSSSSO....",
            "....OSESESSO....",
            ".....SSMMSS.....",
            "...BBBBBBBBBB...",
            ".BB.BWWWWWBB.BB.",
            "S...BWWWRWWB...S",
            "....BBBBBBBB....",
            "....BBBBBBBB....",
            ".....DDDDDD.....",
            ".....DD..DD.....",
            "....DD....DD....",
            "....DD....DD....",
            "...KK......KK...",
            "................",
        ],
        &[
            "................",
            ".....OOOOOO.....",
            "....OOOOOOOO....",
            "....OSSSSSSO....",
            "....OSESESSO....",
            ".....SSMMSS.....",
            "..BBBBBBBBBBBB..",
            ".S.BBWWWWWWBB.S.",
            "...BBWWWRWWBB...",
            "....BBBBBBBB....",
            "....DDDDDDDD....",
            ".....DD..DD.....",
            ".....DD..DD.....",
            ".....DD..DD.....",
            "....KKK..KKK....",
            "................",
        ],
        &[
            "......OOOOOO....",
            ".....OOOOOOOO...",
            ".....OSSSSSSO...",
            ".....OSESESSO...",
            "......SSMMSS....",
            "...BBBBBBBBBB...",
            ".BB.BBWWWWW.BB..",
            ".S..BWWWRWWB...S",
            "....BBBBBBBB....",
            "....BBBBBBBB....",
            "....DDDDDD......",
            "....DD..DD......",
            "...DD....DD.....",
            "...DD....DD.....",
            "..KK......KK....",
            "................",
        ],
        &[
            "................",
            "....OOOOOO..M...",
            "...OOOOOOOO.G...",
            "...OSSSSSSO.G...",
            "...OSESESSO.G...",
            "....SSMMSS..G...",
            "..BBBBBBBBBSG...",
            ".S.BBWWWWWWBG...",
            "...BBWWWRWWBG...",
            "....BBBBBBBBG...",
            "....DDDDDDDDG...",
            ".....DD..DD.G...",
            ".....DD..DD.G...",
            "....DD...DD.G...",
            "...KKK...KKKG...",
            "................",
        ],
    ];
    let frame = BIG_RICK[((ms / 180) as usize) % BIG_RICK.len()];
    let pal = |c: char| -> Option<Rgb> {
        match c {
            'O' => Some(Rgb::new(242, 126, 40)),
            'S' => Some(Rgb::new(252, 212, 178)),
            'E' => Some(Rgb::new(28, 22, 34)),
            'M' => Some(Rgb::new(218, 92, 90)),
            'B' => Some(Rgb::new(42, 54, 88)),
            'W' => Some(Rgb::new(244, 248, 255)),
            'R' => Some(Rgb::new(210, 38, 62)),
            'D' => Some(Rgb::new(48, 58, 92)),
            'K' => Some(Rgb::new(16, 16, 22)),
            'G' => Some(Rgb::new(192, 202, 224)),
            _ => None,
        }
    };
    let scale = if rows >= 38 && cols >= 76 { 2isize } else { 1isize };
    let sw = 16 * scale * 2;
    let sh = 16 * scale;
    let ox = ((cols as isize - sw) / 2).max(1);
    let oy = ((rows as isize - sh) / 2).max(1);

    for (ry, row) in frame.iter().enumerate() {
        for (rx, ch) in row.chars().enumerate() {
            if let Some(col) = pal(ch) {
                for dy in 0..scale {
                    let cy = oy + ry as isize * scale + dy;
                    if cy < 0 || cy as usize >= rows {
                        continue;
                    }
                    for dx in 0..(scale * 2) {
                        let cx = ox + rx as isize * (scale * 2) + dx;
                        if cx >= 0 && (cx as usize) < cols {
                            canvas.put_char(cx as usize, cy as usize, '█', col, None, false);
                        }
                    }
                }
            }
        }
    }
}

/// Compact crisp ASCII/Unicode portrait silhouette of Rick Astley (no full-screen takeover!)
/// Classic side-swept ginger hair, collar/lapels, white shirt, striped tie, shoulder sway, mic hand.
pub fn draw_rick_astley_side(canvas: &mut Canvas, ox: isize, oy: isize, ms: u64) {
    let sway = match (ms / 220) % 4 {
        0 => 0isize,
        1 => 1,
        2 => 0,
        _ => -1,
    };
    const PORTRAIT: &[&str] = &[
        "     ▄▄████████▄▄      ",
        "   ▄██████████████▄    ",
        "  █████░░░░░░░░████    ",
        "  ████░▄▄░░░░▄▄░███    ",
        "  ████░▀▀░▄▄░▀▀░███    ",
        "   ███░░░▀▀▀▀░░░██     ",
        "    ▀██░░░░░░░░██▀     ",
        "  ▄▄▄████████████▄▄▄   ",
        " █████▀░░░██░░░▀█████  ",
        "██████░░░░██░░░░██████ ",
        "██████░░░████░░░█████▄ ",
        "██████░░░░██░░░░███▀█▀ ",
        " ▀████░░░░░░░░░░████   ",
        "  ████▄▄▄▄▄▄▄▄▄▄████   ",
        "  ████████  ████████   ",
    ];
    let bg = Rgb::new(14, 10, 20);
    for (r, row) in PORTRAIT.iter().enumerate() {
        let ry = oy + r as isize;
        if ry < 0 || ry as usize >= canvas.rows {
            continue;
        }
        let off = if r <= 6 { sway } else { 0 };
        for (c, ch) in row.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let cx = ox + c as isize + off;
            if cx < 0 || cx as usize >= canvas.cols {
                continue;
            }
            let col = if r <= 2 {
                Rgb::new(235, 118, 36) // iconic ginger pompadour
            } else if r <= 6 {
                if ch == '█' && (c <= 6 || c >= 15) {
                    Rgb::new(235, 118, 36)
                } else if r == 4 && (c == 7 || c == 8 || c == 13 || c == 14) {
                    Rgb::new(26, 20, 32) // eyes
                } else if r == 5 && (9..=12).contains(&c) {
                    Rgb::new(225, 105, 95) // smile
                } else {
                    Rgb::new(252, 212, 178) // skin
                }
            } else if ch == '░' {
                Rgb::new(242, 246, 255) // crisp white shirt
            } else if (9..=12).contains(&c) && (8..=11).contains(&r) {
                Rgb::CRIMSON // tie
            } else if r == 10 && c >= 20 {
                Rgb::new(190, 200, 220) // mic head
            } else {
                Rgb::new(48, 62, 102) // trench coat
            };
            canvas.put_char(cx as usize, ry as usize, ch, col, Some(bg), r <= 1);
        }
    }
    // Crisp moving microphone stem on right side
    let mx = (ox + 21).max(0) as usize;
    for r in 10..15 {
        let ry = oy + r;
        if ry >= 0 && (ry as usize) < canvas.rows && mx < canvas.cols {
            canvas.put_char(mx, ry as usize, '│', Rgb::new(185, 196, 220), Some(bg), true);
        }
    }
}

/// Live scrolling Twitch-style chat cameo (clean right-rail column, zero center overlap!)
pub fn draw_twitch_chat(canvas: &mut Canvas, ox: isize, oy: isize, w: usize, h: usize, ms: u64) {
    if w < 18 || h < 5 || ox < 0 || (ox as usize) + w > canvas.cols {
        return;
    }
    const MSGS: &[(&str, &str, Rgb)] = &[
        ("xQc_07", "PogChamp", Rgb::new(145, 70, 255)),
        ("mili_fan", "catJAM", Rgb::CYAN),
        ("lain98", "monkaS", Rgb::MATRIX_GREEN),
        ("dave9000", "5Head", Rgb::GOLD),
        ("okabe", "0.571024", Rgb::new(255, 140, 40)),
        ("monika", "PepeHands", Rgb::new(255, 120, 190)),
        ("shroud", "727 WYSI", Rgb::CRIMSON),
        ("gura", "LULW", Rgb::CYAN),
        ("nero", "Clap", Rgb::GOLD),
        ("v1_bot", "F o7", Rgb::CRIMSON),
        ("dante", "gg wp", Rgb::MATRIX_GREEN),
        ("ada_l", "EZ Clap", Rgb::new(180, 130, 255)),
    ];
    let bg = Rgb::new(14, 12, 22);
    let border = Rgb::new(145, 70, 255);
    let tick = (ms / 420) as usize;
    canvas.draw_text(ox, oy, &format!("┌{}┐", "─".repeat(w - 2)), border, Some(bg), false);
    canvas.draw_text(ox + 2, oy, "● LIVE CHAT", Rgb::new(185, 120, 255), Some(bg), true);
    for row in 0..(h.saturating_sub(2)) {
        let ry = oy + 1 + row as isize;
        if ry < 0 || ry as usize >= canvas.rows {
            break;
        }
        canvas.draw_text(ox, ry, "│", border, Some(bg), false);
        canvas.draw_text(ox + w as isize - 1, ry, "│", border, Some(bg), false);
        for x in 1..w.saturating_sub(1) {
            canvas.put_char(ox as usize + x, ry as usize, ' ', Rgb::WHITE, Some(bg), false);
        }
        let (user, msg, ucol) = MSGS[(tick + row) % MSGS.len()];
        let clipped_u: String = user.chars().take(w.saturating_sub(4) / 2).collect();
        canvas.draw_text(ox + 1, ry, &clipped_u, ucol, Some(bg), true);
        let mx = ox + 1 + clipped_u.chars().count() as isize;
        let rest: String = format!(": {}", msg).chars().take((w - 2).saturating_sub(clipped_u.chars().count())).collect();
        canvas.draw_text(mx, ry, &rest, Rgb::WHITE, Some(bg), false);
    }
    let bot_y = oy + h as isize - 1;
    if bot_y >= 0 && (bot_y as usize) < canvas.rows {
        canvas.draw_text(ox, bot_y, &format!("└{}┘", "─".repeat(w - 2)), border, Some(bg), false);
    }
}

/// Compact authentic YouTube player overlay (`?v=ESx_hy1n7HA`, `1080p60`, live red scrub bar!)
pub fn draw_youtube_bar(canvas: &mut Canvas, ox: isize, oy: isize, w: usize, ms: u64, prog: f32) {
    if w < 24 || oy < 0 || (oy + 2) as usize >= canvas.rows {
        return;
    }
    let bg = Rgb::new(10, 10, 16);
    let inner = w.saturating_sub(2);
    let filled = (prog.clamp(0.0, 1.0) * inner as f32).round() as usize;
    // Red YouTube scrub bar
    for i in 0..inner {
        let ch = if i == filled { '●' } else { '━' };
        let col = if i <= filled { Rgb::new(255, 0, 51) } else { Rgb::new(72, 72, 86) };
        canvas.put_char(ox as usize + 1 + i, oy as usize, ch, col, Some(bg), i == filled);
    }
    let t_cur = format!("{}:{:02}", ms / 60000, (ms / 1000) % 60);
    let row_txt = format!("▶ {} / 3:32  ?v=ESx_hy1n7HA  1080p60", t_cur);
    let clipped: String = row_txt.chars().take(inner).collect();
    for i in 0..w {
        canvas.put_char(ox as usize + i, (oy + 1) as usize, ' ', Rgb::WHITE, Some(bg), false);
    }
    canvas.draw_text(ox + 1, oy + 1, "▶", Rgb::new(255, 0, 51), Some(bg), true);
    canvas.draw_text(ox + 3, oy + 1, &clipped[clipped.find(' ').map(|p| p + 1).unwrap_or(0)..], Rgb::WHITE, Some(bg), false);
}

/// Live scrolling `sudo rm -fr --no-preserve-root /*` removing the French pack on opposite side!
pub fn draw_rm_french_pack(canvas: &mut Canvas, ox: isize, oy: isize, w: usize, h: usize, ms: u64) {
    if w < 22 || h < 5 || ox < 0 || (ox as usize) + w > canvas.cols {
        return;
    }
    const LINES: &[&str] = &[
        "$ sudo rm -fr --no-preserve-root /*",
        "rm: removing /usr/share/locale/fr ...",
        "rm: removing /usr/share/i18n/fr_FR",
        "rm: removing glibc-langpack-fr ...",
        "rm: removing /lib64/libfrench.so.6",
        "rm: removing /boot/croissant.ko ...",
        "rm: removing /etc/baguette.conf ...",
        "rm: removing /usr/bin/oui ...",
        "rm: removing /dev/bonjour ...",
        "rm: removing /usr/share/man/fr ...",
        "rm: /usr/share/locale/fr: WIPED",
        "rm: removing /var/cache/dnf/fr ...",
        "rm: removing /lib/modules/honhon",
        "rm: removing /opt/eiffel.bin ...",
        "rm: removing /boot/vmlinuz-linux",
        "rm: 0x4D494C49 0x4C4F5645 GONE",
    ];
    let bg = Rgb::new(14, 3, 7);
    let border = Rgb::CRIMSON;
    let tick = ((ms.saturating_sub(147_420)) / 360) as usize;
    let visible = h.saturating_sub(2);
    let start = (tick + 1).saturating_sub(visible);
    canvas.draw_text(ox, oy, &format!("┌{}┐", "─".repeat(w - 2)), border, Some(bg), false);
    canvas.draw_text(ox + 2, oy, " root@fedora:~# ", Rgb::GOLD, Some(bg), true);
    for r in 0..visible {
        let ry = oy + 1 + r as isize;
        if ry < 0 || ry as usize >= canvas.rows {
            break;
        }
        canvas.draw_text(ox, ry, "│", border, Some(bg), false);
        canvas.draw_text(ox + w as isize - 1, ry, "│", border, Some(bg), false);
        for x in 1..w.saturating_sub(1) {
            canvas.put_char(ox as usize + x, ry as usize, ' ', Rgb::WHITE, Some(bg), false);
        }
        let line_idx = start + r;
        let ln = LINES[line_idx % LINES.len()];
        let clipped: String = ln.chars().take(w.saturating_sub(3)).collect();
        let col = if ln.starts_with('$') {
            Rgb::GOLD
        } else if ln.contains("WIPED") || ln.contains("GONE") || ln.contains("vmlinuz") {
            Rgb::WHITE
        } else {
            Rgb::CRIMSON.lerp(Rgb::GOLD, (line_idx % 3) as f32 * 0.18)
        };
        canvas.draw_text(ox + 1, ry, &clipped, col, Some(bg), ln.contains("fr"));
    }
    let bot_y = oy + h as isize - 1;
    if bot_y >= 0 && (bot_y as usize) < canvas.rows {
        canvas.draw_text(ox, bot_y, &format!("└{}┘", "─".repeat(w - 2)), border, Some(bg), false);
    }
}

/// PLAY-ONCE Pac-Man running from ghost-CARS -> eats power pellet -> chases frightened BLUE cars back!
pub fn draw_pacman_cars_once(canvas: &mut Canvas, oy: isize, prog: f32) {
    if !(0.0..=1.0).contains(&prog) || canvas.cols < 36 || oy < 0 || (oy + 5) as usize >= canvas.rows {
        return;
    }
    const PAC_R: &[&str] = &[
        "..YYYYY..",
        ".YYYYYYY.",
        "YYYYY....",
        "YYYY.....",
        "YYYYY....",
        ".YYYYYYY.",
        "..YYYYY..",
        ".........",
    ];
    const PAC_L: &[&str] = &[
        "..YYYYY..",
        ".YYYYYYY.",
        "....YYYYY",
        ".....YYYY",
        "....YYYYY",
        ".YYYYYYY.",
        "..YYYYY..",
        ".........",
    ];
    const PAC_SHUT: &[&str] = &[
        "..YYYYY..",
        ".YYYYYYY.",
        "YYYYYYYYY",
        "YYYYYYYYY",
        "YYYYYYYYY",
        ".YYYYYYY.",
        "..YYYYY..",
        ".........",
    ];
    const CAR_R: &[&str] = &[
        "...CCCCC...",
        "..CWWCWWC..",
        ".CCCCCCCCC.",
        "CCCCCCCCCCY",
        "CCCCCCCCCCC",
        ".KK.....KK.",
        ".KK.....KK.",
        "...........",
    ];
    const CAR_L: &[&str] = &[
        "...CCCCC...",
        "..CWWCWWC..",
        ".CCCCCCCCC.",
        "YCCCCCCCCCC",
        "CCCCCCCCCCC",
        ".KK.....KK.",
        ".KK.....KK.",
        "...........",
    ];
    let mouth = ((prog * 22.0) as usize) % 2 == 0;
    let right_x = canvas.cols as f32 - 14.0;
    let pellet_x = (right_x - 3.0) as isize;

    if prog < 0.48 {
        // Phase 1: Pac-Man runs LEFT -> RIGHT fleeing two chasing ghost-cars!
        let u = prog / 0.48;
        let px = (-10.0 + u * (right_x + 10.0)) as isize;
        // Pellets + giant flashing power pellet on right
        for tx in (4..canvas.cols.saturating_sub(14)).step_by(5) {
            if (tx as isize) > px + 8 && oy + 2 >= 0 {
                canvas.put_char(tx, (oy + 2) as usize, '•', Rgb::GOLD, None, true);
            }
        }
        let big_col = if ((prog * 18.0) as usize) % 2 == 0 { Rgb::WHITE } else { Rgb::GOLD };
        canvas.draw_text(pellet_x, oy + 2, "◉", big_col, None, true);

        draw_halfblock_sprite(canvas, px, oy, if mouth { PAC_R } else { PAC_SHUT }, |c| match c {
            'Y' => Some(Rgb::GOLD),
            _ => None,
        });
        draw_halfblock_sprite(canvas, px - 14, oy, CAR_R, |c| match c {
            'C' => Some(Rgb::CRIMSON),
            'W' => Some(Rgb::WHITE),
            'Y' => Some(Rgb::GOLD),
            'K' => Some(Rgb::new(35, 38, 48)),
            _ => None,
        });
        draw_halfblock_sprite(canvas, px - 28, oy, CAR_R, |c| match c {
            'C' => Some(Rgb::new(255, 130, 200)),
            'W' => Some(Rgb::WHITE),
            'Y' => Some(Rgb::GOLD),
            'K' => Some(Rgb::new(35, 38, 48)),
            _ => None,
        });
    } else {
        // Phase 2: Roles REVERSE! Both cars turn frightened flashing BLUE fleeing LEFT as Pac-Man chases!
        let u = (prog - 0.48) / 0.52;
        let cx = (right_x - u * (right_x + 36.0)) as isize;
        let flash_white = ((prog * 24.0) as usize) % 2 == 0 && u > 0.65;
        let blue_body = if flash_white { Rgb::WHITE } else { Rgb::new(40, 105, 255) };
        let eye_col = if flash_white { Rgb::CRIMSON } else { Rgb::WHITE };

        draw_halfblock_sprite(canvas, cx - 14, oy, CAR_L, |c| match c {
            'C' => Some(blue_body),
            'W' => Some(eye_col),
            'Y' => Some(Rgb::CYAN),
            'K' => Some(Rgb::new(20, 24, 42)),
            _ => None,
        });
        draw_halfblock_sprite(canvas, cx, oy, CAR_L, |c| match c {
            'C' => Some(blue_body),
            'W' => Some(eye_col),
            'Y' => Some(Rgb::CYAN),
            'K' => Some(Rgb::new(20, 24, 42)),
            _ => None,
        });
        draw_halfblock_sprite(canvas, cx + 15, oy, if mouth { PAC_L } else { PAC_SHUT }, |c| match c {
            'Y' => Some(Rgb::GOLD),
            _ => None,
        });
    }
}

/// PLAY-ONCE Nyan Cat streaking across once and exiting cleanly (never loops!)
pub fn draw_nyan_once(canvas: &mut Canvas, oy: isize, prog: f32) {
    if !(0.0..1.0).contains(&prog) || canvas.cols < 24 || oy < 0 || (oy + 4) as usize >= canvas.rows {
        return;
    }
    let rainbow = [
        Rgb::new(255, 45, 65),
        Rgb::new(255, 155, 20),
        Rgb::new(255, 235, 50),
        Rgb::new(50, 240, 85),
        Rgb::new(40, 175, 255),
        Rgb::new(150, 80, 255),
    ];
    let x_head = (-12.0 + prog * (canvas.cols as f32 + 44.0)) as isize;
    let tail_start = (x_head - 26).max(0);
    for x in tail_start..x_head.min(canvas.cols as isize) {
        let wave = (((x as f32 * 0.45) + prog * 28.0).sin() > 0.0) as isize;
        for r in 0..3isize {
            let ry = oy + r + wave;
            if ry >= 0 && (ry as usize) < canvas.rows {
                let top_c = rainbow[(r as usize * 2) % 6];
                let bot_c = rainbow[(r as usize * 2 + 1) % 6];
                canvas.put_char(x as usize, ry as usize, '▀', top_c, Some(bot_c), false);
            }
        }
    }
    const CAT: &[&str] = &[
        ".PPPPPPPPP.",
        "PPTTTTTTTPP",
        "PTSTPTSTTPP",
        "PPTTTTTTGGA",
        "PTSTTSTGGGA",
        "PPTTTTTTGWA",
        ".PPPPPPP.GG",
        "..G..G..G..",
    ];
    draw_halfblock_sprite(canvas, x_head, oy, CAT, |c| match c {
        'P' => Some(Rgb::new(240, 205, 145)),
        'T' => Some(Rgb::new(255, 130, 195)),
        'S' => Some(Rgb::CRIMSON),
        'G' => Some(Rgb::new(165, 172, 185)),
        'W' => Some(Rgb::new(25, 25, 35)),
        'A' => Some(Rgb::new(245, 248, 255)),
        _ => None,
    });
}

/// PLAY-ONCE Chrome Dino cactus-hop sprint!
pub fn draw_dino_once(canvas: &mut Canvas, oy: isize, prog: f32) {
    if !(0.0..1.0).contains(&prog) || canvas.cols < 30 || oy < 4 || oy as usize >= canvas.rows {
        return;
    }
    const DINO: &[&str] = &[
        "...GGGG",
        "...G.GG",
        "...GGGG",
        "...GG..",
        "G.GGG..",
        ".GGGG..",
        "..G.G..",
        ".......",
    ];
    let cactus_x = (canvas.cols as f32 * 0.62) as isize;
    let dx = (-8.0 + prog * (canvas.cols as f32 + 16.0)) as isize;
    let jump = if (dx - cactus_x).abs() < 8 { 3isize } else { 0isize };
    draw_halfblock_sprite(canvas, dx, oy - 3 - jump, DINO, |c| if c == 'G' { Some(Rgb::MATRIX_GREEN) } else { None });
    canvas.draw_text(cactus_x, oy - 1, "┼", Rgb::MATRIX_GREEN, None, true);
    canvas.draw_text(cactus_x, oy, "│", Rgb::MATRIX_GREEN, None, true);
}

/// PLAY-ONCE Space Invader formation march!
pub fn draw_invader_once(canvas: &mut Canvas, oy: isize, prog: f32, col: Rgb) {
    if !(0.0..1.0).contains(&prog) {
        return;
    }
    let frame_bit = ((prog * 14.0) as usize) % 2 == 0;
    let x = (-12.0 + prog * (canvas.cols as f32 + 24.0)) as isize;
    draw_space_invader(canvas, x, oy, frame_bit, col);
}

/// PLAY-ONCE Konami code symbol flash!
pub fn draw_konami_flash(canvas: &mut Canvas, x: isize, y: isize, prog: f32) {
    if !(0.0..1.0).contains(&prog) {
        return;
    }
    let seq = ["↑", "↑", "↓", "↓", "←", "→", "←", "→", "B", "A"];
    let shown = ((prog * 14.0).ceil() as usize).min(seq.len());
    let s = seq[..shown].join(" ");
    canvas.draw_text(x, y, &s, Rgb::GOLD, None, true);
}

/// Bad Apple!! Multi-phase stark B/W silhouette cinema (Apple -> Split -> Crescent -> Umbrella!) — zero text
pub fn draw_bad_apple_apple(canvas: &mut Canvas, t: f32) {
    let cols = canvas.cols.max(1) as f32;
    let rows = canvas.rows.max(1) as f32;
    let aspect = (cols / rows) * 0.5;
    let phase = ((t * 0.9) as usize) % 4;
    let rot = (t * 1.1).sin() * 0.25;
    let (cr, sr) = (rot.cos(), rot.sin());
    let split = if phase == 1 { ((t * 2.2).sin().max(0.0)) * 0.28 } else { 0.0 };

    for y in 0..canvas.rows {
        let ny = (y as f32 / rows - 0.5) * 2.1;
        for x in 0..canvas.cols {
            let nx = (x as f32 / cols - 0.5) * 2.1 * aspect;
            let in_shape = match phase {
                0 | 1 => {
                    let sx = if nx < 0.0 { nx + split } else { nx - split };
                    let rx = sx * cr - ny * sr;
                    let ry = sx * sr + ny * cr;
                    let left_lobe = (rx + 0.22).powi(2) + (ry * 1.05 - 0.04).powi(2) < 0.30;
                    let right_lobe = (rx - 0.22).powi(2) + (ry * 1.05 - 0.04).powi(2) < 0.30;
                    let core = rx.abs() < 0.25 && ry > -0.45 && ry < 0.56;
                    let notch = rx * rx + (ry + 0.56).powi(2) < 0.035;
                    let stem = (rx - 0.04).abs() < 0.035 && ry > -0.78 && ry < -0.42;
                    let leaf = ((rx - 0.19) * 0.8 + (ry + 0.63) * 0.6).powi(2) * 3.2
                        + ((rx - 0.19) * 0.6 - (ry + 0.63) * 0.8).powi(2) * 9.0
                        < 0.09;
                    ((left_lobe || right_lobe || core) && !notch) || stem || leaf
                }
                2 => {
                    // Spinning crescent moon + star
                    let outer = nx * nx + ny * ny < 0.56;
                    let inner = (nx - 0.24).powi(2) + (ny + 0.12).powi(2) < 0.42;
                    let star = (nx - 0.38).abs() + (ny + 0.38).abs() < 0.16;
                    (outer && !inner) || star
                }
                _ => {
                    // Open umbrella silhouette tilting
                    let rx = nx * cr - ny * sr;
                    let ry = nx * sr + ny * cr;
                    let dome = rx * rx + (ry + 0.10).powi(2) < 0.62 && ry < -0.05;
                    let scallops = (rx * 6.0).sin().abs() > 0.2 || ry < -0.18;
                    let handle = rx.abs() < 0.035 && ry >= -0.1 && ry < 0.65;
                    let hook = (rx - 0.09).powi(2) + (ry - 0.65).powi(2) < 0.020
                        && (rx - 0.09).powi(2) + (ry - 0.65).powi(2) > 0.004
                        && ry >= 0.62;
                    (dome && scallops) || handle || hook
                }
            };

            let sweep_x = (nx / aspect.max(0.5)) - (t * 2.4).sin() * 0.35;
            let bg_white = if phase == 3 {
                ((nx * 4.0 + ny * 4.0 + t * 2.0).sin()) > 0.0
            } else {
                sweep_x > 0.0
            };
            let pixel_white = in_shape ^ bg_white;

            canvas.set_bg(
                x,
                y,
                if pixel_white {
                    Rgb::new(244, 246, 250)
                } else {
                    Rgb::new(6, 6, 10)
                },
            );
        }
    }
}

/// Hollow Knight / Silksong Hornet Mask + flowing silk threads
pub fn draw_hornet_mask(canvas: &mut Canvas, ox: isize, oy: isize) {
    const HORNET: &[&str] = &[
        "..W..........W..",
        "..WW........WW..",
        "...WW......WW...",
        "...WWW....WWW...",
        "....WWWWWWWW....",
        "....WWKKKKWW....",
        "...WWKK..KKWW...",
        "...WWWWWWWWWW...",
        "....RRRRRRRR....",
        "...RRRRRRRRRR...",
        "..RRRRRRRRRRRR..",
        "...RR..RR..RR...",
    ];
    draw_halfblock_sprite(canvas, ox, oy, HORNET, |c| match c {
        'W' => Some(Rgb::WHITE),
        'K' => Some(Rgb::new(8, 8, 14)),
        'R' => Some(Rgb::CRIMSON),
        _ => None,
    });
}

/// Concentric pulsing HAL 9000 crimson AI eye (pure graphic, zero prose)
pub fn draw_hal_eye(canvas: &mut Canvas, cx: f32, cy: f32, radius: f32, t: f32) {
    let pulse = 0.85 + 0.15 * (t * 4.2).sin();
    let r = radius.max(4.0);
    canvas.draw_circle(cx, cy, r * 1.15, Rgb::new(150, 160, 180));
    canvas.draw_circle(cx, cy, r * 1.05, Rgb::new(90, 95, 115));
    for step in (1..=8).rev() {
        let f = step as f32 / 8.0;
        let col = if step <= 2 {
            Rgb::GOLD.lerp(Rgb::WHITE, 0.65 * pulse)
        } else if step <= 5 {
            Rgb::CRIMSON.scale(pulse)
        } else {
            Rgb::new(110, 6, 18).scale(pulse)
        };
        canvas.draw_circle(cx, cy, r * f * 0.92, col);
    }
    canvas.plot_glow(cx - r * 0.25, cy - r * 0.25, Rgb::WHITE);
    canvas.plot_glow(cx, cy, Rgb::GOLD);
}

/// Amiga Boing Ball (1984): Bouncing rotating red/white checkered 3D sphere!
pub fn draw_amiga_boing(canvas: &mut Canvas, t: f32) {
    let pw = canvas.px_w as f32;
    let ph = canvas.px_h as f32;
    let r = (ph * 0.16).clamp(8.0, 22.0);
    let bounce_x = ((t * 0.42).rem_euclid(2.0) - 1.0).abs();
    let bounce_y = (t * 2.15).sin().abs();
    let cx = r + 6.0 + bounce_x * (pw - r * 2.0 - 12.0).max(1.0);
    let cy = (ph - r - 6.0) - bounce_y * (ph * 0.48);

    // Ground shadow
    canvas.draw_circle(cx + 4.0, ph - 6.0, r * (0.45 + 0.35 * (1.0 - bounce_y)), Rgb::new(18, 12, 26));

    let ry0 = (-r) as i32;
    let ry1 = r as i32;
    for dy in ry0..=ry1 {
        let fy = dy as f32 / r;
        for dx in ry0..=ry1 {
            let fx = dx as f32 / r;
            let d2 = fx * fx + fy * fy;
            if d2 <= 1.0 {
                let fz = (1.0 - d2).sqrt();
                let lon = (fx.atan2(fz) + t * 2.8) * 3.0;
                let lat = fy.asin() * 4.5;
                let checker = ((lon.floor() as i32) + (lat.floor() as i32)) & 1 == 0;
                let shade = 0.45 + 0.55 * ((fx * -0.4 + fy * -0.5 + fz * 0.75).max(0.0));
                let base = if checker { Rgb::CRIMSON } else { Rgb::WHITE };
                canvas.plot_px(
                    (cx + dx as f32).round() as i32,
                    (cy + dy as f32).round() as i32,
                    base.scale(shade),
                );
            }
        }
    }
}

/// Undertale crimson pixel Soul Heart
pub fn draw_soul_heart(canvas: &mut Canvas, ox: isize, oy: isize, cracked: bool) {
    const HEART: &[&str] = &[
        "..RRR...RRR..",
        ".RRRRR.RRRRR.",
        "RRRRRRRRRRRRR",
        "RRRRRRRRRRRRR",
        "RRRRRRRRRRRRR",
        ".RRRRRRRRRRR.",
        "..RRRRRRRRR..",
        "...RRRRRRR...",
        "....RRRRR....",
        ".....RRR.....",
        "......R......",
    ];
    const HEART_CRACK: &[&str] = &[
        "..RRR...RRR..",
        ".RRRRR.RRRRR.",
        "RRRRR.K.RRRRR",
        "RRRR..K..RRRR",
        "RRR..KK...RRR",
        ".RR..K...RRR.",
        "..R...K..RR..",
        "...R..K..R...",
        "....R.K.R....",
        ".....RKR.....",
        "......R......",
    ];
    let spr = if cracked { HEART_CRACK } else { HEART };
    draw_halfblock_sprite(canvas, ox, oy, spr, |c| match c {
        'R' => Some(Rgb::CRIMSON),
        'K' => Some(Rgb::new(8, 8, 12)),
        _ => None,
    });
}

/// Classic 2-frame pixel Space Invader marching cameo
#[allow(dead_code)]
pub fn draw_space_invader(canvas: &mut Canvas, ox: isize, oy: isize, frame_bit: bool, col: Rgb) {
    const INV_0: &[&str] = &[
        "..X.....X..",
        "...X...X...",
        "..XXXXXXX..",
        ".XX.XXX.XX.",
        "XXXXXXXXXXX",
        "X.XXXXXXX.X",
        "X.X.....X.X",
        "...XX.XX...",
    ];
    const INV_1: &[&str] = &[
        "..X.....X..",
        "X..X...X..X",
        "X.XXXXXXX.X",
        "XXX.XXX.XXX",
        ".XXXXXXXXX.",
        "..XXXXXXX..",
        "..X.....X..",
        ".X.......X.",
    ];
    let spr = if frame_bit { INV_1 } else { INV_0 };
    draw_halfblock_sprite(canvas, ox, oy, spr, |c| if c == 'X' { Some(col) } else { None });
}

/// Bouncing DVD-style neon logo hitting screen boundaries
#[allow(dead_code)]
pub fn draw_dvd_bounce(canvas: &mut Canvas, t: f32) {
    let w = 9isize;
    let h = 3isize;
    let max_x = (canvas.cols as isize - w - 2).max(1) as f32;
    let max_y = (canvas.rows as isize - h - 3).max(1) as f32;
    let vx = 18.0f32;
    let vy = 7.5f32;
    let px = t * vx;
    let py = t * vy;
    let bounces_x = (px / max_x).floor() as i32;
    let bounces_y = (py / max_y).floor() as i32;
    let rx = px.rem_euclid(max_x * 2.0);
    let ry = py.rem_euclid(max_y * 2.0);
    let x = (if rx > max_x { max_x * 2.0 - rx } else { rx }) as isize + 1;
    let y = (if ry > max_y { max_y * 2.0 - ry } else { ry }) as isize + 1;
    let col = Rgb::hsv((((bounces_x + bounces_y) as f32) * 0.19).rem_euclid(1.0), 0.9, 1.0);
    canvas.draw_text(x, y, "┌───────┐", col, Some(Rgb::new(6, 8, 16)), true);
    canvas.draw_text(x, y + 1, "│ me(); │", Rgb::WHITE, Some(Rgb::new(6, 8, 16)), true);
    canvas.draw_text(x, y + 2, "└───────┘", col, Some(Rgb::new(6, 8, 16)), true);
}

/// PSX Doom Fire cellular automaton rising from the bottom in TrueColor half-blocks!
pub struct DoomFire {
    w: usize,
    h: usize,
    buf: Vec<u8>,
    rng: u64,
}

impl DoomFire {
    pub fn new(w: usize, h: usize) -> Self {
        let mut s = Self {
            w: w.max(1),
            h: h.max(2),
            buf: vec![0; w.max(1) * h.max(2)],
            rng: 0xD00D_F12E_1993_0666u64,
        };
        s.ignite();
        s
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        let w = w.max(1);
        let h = h.max(2);
        if self.w != w || self.h != h {
            self.w = w;
            self.h = h;
            self.buf.resize(w * h, 0);
            self.ignite();
        }
    }

    fn ignite(&mut self) {
        let start = (self.h - 1) * self.w;
        for x in 0..self.w {
            self.buf[start + x] = 35;
        }
    }

    fn next_rand(&mut self) -> usize {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng as usize
    }

    pub fn step(&mut self, intensity: f32) {
        let w = self.w;
        let h = self.h;
        let src_start = (h - 1) * w;
        let max_heat = (intensity.clamp(0.0, 1.0) * 35.0) as u8;
        for x in 0..w {
            let jitter = (self.next_rand() % 4) as u8;
            self.buf[src_start + x] = max_heat.saturating_sub(jitter);
        }
        for y in 0..h - 1 {
            for x in 0..w {
                let src = self.buf[(y + 1) * w + x];
                if src == 0 {
                    self.buf[y * w + x] = 0;
                } else {
                    let r = self.next_rand();
                    let decay = (r % 3) as u8;
                    let drift = (r >> 3) % 3; // 0, 1, 2
                    let nx = (x + drift).saturating_sub(1).min(w - 1);
                    self.buf[y * w + nx] = src.saturating_sub(decay);
                }
            }
        }
    }

    fn palette(idx: u8) -> Option<Rgb> {
        if idx < 4 {
            return None;
        }
        let f = idx as f32 / 35.0;
        let c = if f < 0.30 {
            Rgb::new(40, 2, 8).lerp(Rgb::CRIMSON, f / 0.30)
        } else if f < 0.65 {
            Rgb::CRIMSON.lerp(Rgb::GOLD, (f - 0.30) / 0.35)
        } else {
            Rgb::GOLD.lerp(Rgb::WHITE, (f - 0.65) / 0.35)
        };
        Some(c)
    }

    pub fn render_bottom(&self, canvas: &mut Canvas, rows_from_bottom: usize) {
        let band_rows = rows_from_bottom.min(canvas.rows.saturating_sub(1));
        let top_row = canvas.rows.saturating_sub(band_rows + 1);
        for dy in 0..band_rows {
            let y_top = (dy * 2).min(self.h - 1);
            let y_bot = (dy * 2 + 1).min(self.h - 1);
            let cy = top_row + dy;
            for x in 0..canvas.cols.min(self.w) {
                let ct = Self::palette(self.buf[y_top * self.w + x]);
                let cb = Self::palette(self.buf[y_bot * self.w + x]);
                match (ct, cb) {
                    (Some(t), Some(b)) => canvas.put_char(x, cy, '▀', t, Some(b), false),
                    (Some(t), None) => canvas.put_char(x, cy, '▀', t, None, false),
                    (None, Some(b)) => canvas.put_char(x, cy, '▄', b, None, false),
                    (None, None) => {}
                }
            }
        }
    }
}

/// Floating playing card suit pop (Balatro-style visual, zero prose!)
#[allow(dead_code)]
pub fn draw_card_suit(canvas: &mut Canvas, x: isize, y: isize, idx: usize, mult: usize) {
    let (suit, col) = match idx % 4 {
        0 => ('♠', Rgb::WHITE),
        1 => ('♥', Rgb::CRIMSON),
        2 => ('♦', Rgb::GOLD),
        _ => ('♣', Rgb::CYAN),
    };
    let bg = Rgb::new(14, 16, 26);
    canvas.draw_text(x, y, "┌───┐", col, Some(bg), true);
    canvas.draw_text(x, y + 1, &format!("│ {} │", suit), col, Some(bg), true);
    canvas.draw_text(x, y + 2, &format!("│×{} │", mult.min(9)), Rgb::GOLD, Some(bg), true);
    canvas.draw_text(x, y + 3, "└───┘", col, Some(bg), true);
}

/// Aperture Science 8-blade mechanical shutter iris opening/closing on beat
pub fn draw_aperture_iris(canvas: &mut Canvas, cx: f32, cy: f32, radius: f32, t: f32, open: f32) {
    let open = open.clamp(0.15, 0.9);
    let r_out = radius;
    let r_in = radius * open;
    canvas.draw_circle(cx, cy, r_out, Rgb::CYAN);
    canvas.draw_circle(cx, cy, r_in, Rgb::WHITE);
    for i in 0..8 {
        let a0 = t * 0.6 + (i as f32 / 8.0) * std::f32::consts::TAU;
        let a1 = a0 + 0.55;
        let x0 = cx + a0.cos() * r_in;
        let y0 = cy + a0.sin() * r_in * 0.88;
        let x1 = cx + a1.cos() * r_out;
        let y1 = cy + a1.sin() * r_out * 0.88;
        canvas.draw_line(x0, y0, x1, y1, Rgb::CYAN.lerp(Rgb::GOLD, (i % 2) as f32));
    }
}

/// Severance MDR swaying digit matrix with pulsing cluster reticle (zero labels)
#[allow(dead_code)]
pub fn draw_mdr_grid(canvas: &mut Canvas, t: f32) {
    let cols = canvas.cols;
    let rows = canvas.rows;
    if cols < 40 || rows < 18 {
        return;
    }
    let rx = (cols as f32 * (0.5 + 0.25 * (t * 0.5).sin())) as isize;
    let ry = (rows as f32 * (0.5 + 0.16 * (t * 0.8).cos())) as isize;
    for gy in (8..rows.saturating_sub(5)).step_by(2) {
        for gx in (6..cols.saturating_sub(6)).step_by(4) {
            let d = ((gx * 7 + gy * 13 + (t * 1.2) as usize) % 10) as u8;
            let dx = (gx as isize - rx).abs();
            let dy = (gy as isize - ry).abs();
            let scary = dx <= 5 && dy <= 2;
            let jx = if scary { ((t * 11.0 + gx as f32).sin() * 0.9) as isize } else { 0 };
            let fg = if scary { Rgb::CYAN } else { Rgb::new(72, 118, 148) };
            let ch = (b'0' + d) as char;
            let px = (gx as isize + jx).clamp(0, cols as isize - 1) as usize;
            canvas.put_char(px, gy, ch, fg, None, scary);
        }
    }
    // Thin reticle box around scary numbers
    for i in -5isize..=5 {
        canvas.draw_text(rx + i, ry - 3, "─", Rgb::CYAN, None, true);
        canvas.draw_text(rx + i, ry + 3, "─", Rgb::CYAN, None, true);
    }
}

/// Glowing Steins;Gate Nixie tube digit strip (pure glowing glass capsules)
pub fn draw_nixie_tube(canvas: &mut Canvas, cx: isize, cy: isize, text: &str) {
    let total_w = text.chars().count() as isize * 3;
    let x0 = cx - total_w / 2;
    let amber = Rgb::new(255, 140, 32);
    let glass = Rgb::new(24, 12, 8);
    for (i, ch) in text.chars().enumerate() {
        let x = x0 + i as isize * 3;
        canvas.draw_text(x, cy - 1, "╭─╮", Rgb::new(90, 50, 28), Some(glass), false);
        canvas.draw_text(x, cy, &format!("│{}│", ch), amber, Some(glass), true);
        canvas.draw_text(x, cy + 1, "╰─╯", Rgb::new(90, 50, 28), Some(glass), false);
    }
}

/// Persona 3 Midnight Analog Clock striking 00:00 (turns emerald!)
#[allow(dead_code)]
pub fn draw_analog_clock(canvas: &mut Canvas, cx: f32, cy: f32, radius: f32, t: f32, col: Rgb) {
    canvas.draw_circle(cx, cy, radius, col);
    for h in 0..12 {
        let a = (h as f32 / 12.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let x0 = cx + a.cos() * (radius * 0.82);
        let y0 = cy + a.sin() * (radius * 0.82) * 0.90;
        let x1 = cx + a.cos() * radius;
        let y1 = cy + a.sin() * radius * 0.90;
        canvas.draw_line(x0, y0, x1, y1, col.scale(0.8));
    }
    let min_a = t * 6.0 - std::f32::consts::FRAC_PI_2;
    let hr_a = -std::f32::consts::FRAC_PI_2 + (t * 0.4).sin() * 0.08;
    canvas.draw_line(cx, cy, cx + min_a.cos() * radius * 0.78, cy + min_a.sin() * radius * 0.70, Rgb::WHITE);
    canvas.draw_line(cx, cy, cx + hr_a.cos() * radius * 0.50, cy + hr_a.sin() * radius * 0.45, Rgb::GOLD);
}

/// Floating draggable OS window with Z-drop shadow
pub fn draw_floating_window(
    canvas: &mut Canvas,
    x: isize,
    y: isize,
    w: usize,
    title: &str,
    body: &[&str],
    title_bg: Rgb,
    body_bg: Rgb,
    fg: Rgb,
) {
    let h = body.len() + 2;
    for sy in 1..=h {
        let py = y + sy as isize;
        if py >= 0 && (py as usize) < canvas.rows {
            for sx in 2..=(w + 1) {
                let px = x + sx as isize;
                if px >= 0 && (px as usize) < canvas.cols {
                    canvas.put_char(px as usize, py as usize, '░', Rgb::new(20, 22, 34), Some(Rgb::new(2, 3, 7)), false);
                }
            }
        }
    }
    let top_bar = format!(" {} ", title);
    for row in 0..h {
        let py = y + row as isize;
        if py < 0 || (py as usize) >= canvas.rows {
            continue;
        }
        for col in 0..w {
            let px = x + col as isize;
            if px < 0 || (px as usize) >= canvas.cols {
                continue;
            }
            if row == 0 {
                let ch = if col >= w.saturating_sub(4) {
                    match w - col {
                        4 => '[',
                        3 => 'X',
                        2 => ']',
                        _ => ' ',
                    }
                } else {
                    top_bar.chars().nth(col).unwrap_or(' ')
                };
                canvas.put_char(px as usize, py as usize, ch, Rgb::WHITE, Some(title_bg), true);
            } else if row == h - 1 {
                let ch = if col == 0 { '└' } else if col == w - 1 { '┘' } else { '─' };
                canvas.put_char(px as usize, py as usize, ch, title_bg, Some(body_bg), false);
            } else {
                let line = body.get(row - 1).copied().unwrap_or("");
                let ch = if col == 0 || col == w - 1 {
                    '│'
                } else {
                    line.chars().nth(col - 1).unwrap_or(' ')
                };
                canvas.put_char(px as usize, py as usize, ch, fg, Some(body_bg), false);
            }
        }
    }
}

/// Win95/XP diagonal recursive ghost-window cascade trail inside the canvas
#[allow(dead_code)]
pub fn draw_cascade_windows(
    canvas: &mut Canvas,
    x0: isize,
    y0: isize,
    w: usize,
    count: usize,
    title: &str,
    body: &[&str],
    title_bg: Rgb,
    body_bg: Rgb,
    fg: Rgb,
) {
    for i in 0..count {
        let dx = i as isize * 3;
        let dy = i as isize * 1;
        draw_floating_window(canvas, x0 + dx, y0 + dy, w, title, body, title_bg, body_bg, fg);
    }
}

/// Animated Pac-Man chomping pellets chased by Blinky & Pinky across a strip (pure pixel joy!)
pub fn draw_pacman_chase(canvas: &mut Canvas, oy: isize, t: f32) {
    if canvas.cols < 24 {
        return;
    }
    const PAC_OPEN: &[&str] = &[
        "..YYYYY..",
        ".YYYYYYY.",
        "YYYYY....",
        "YYYY.....",
        "YYYYY....",
        ".YYYYYYY.",
        "..YYYYY..",
        ".........",
    ];
    const PAC_SHUT: &[&str] = &[
        "..YYYYY..",
        ".YYYYYYY.",
        "YYYYYYYYY",
        "YYYYYYYYY",
        "YYYYYYYYY",
        ".YYYYYYY.",
        "..YYYYY..",
        ".........",
    ];
    const GHOST: &[&str] = &[
        "..GGGGG..",
        ".GGGGGGG.",
        "GWWGGWWGG",
        "GBWGGPWGG",
        "GGGGGGGGG",
        "GGGGGGGGG",
        "GGGGGGGGG",
        "G.GG.GG.G",
    ];
    let span = (canvas.cols + 30) as isize;
    let x_pac = ((t * 18.0) as isize).rem_euclid(span) - 10;
    let mouth = ((t * 8.0) as usize) % 2 == 0;

    // Pellets ahead of Pac-Man
    for px in (2..canvas.cols).step_by(4) {
        if (px as isize) > x_pac + 8 && oy + 2 >= 0 && ((oy + 2) as usize) < canvas.rows {
            canvas.put_char(px, (oy + 2) as usize, '•', Rgb::GOLD, None, true);
        }
    }
    draw_halfblock_sprite(canvas, x_pac, oy, if mouth { PAC_OPEN } else { PAC_SHUT }, |c| match c {
        'Y' => Some(Rgb::GOLD),
        _ => None,
    });
    // Blinky (red) & Pinky (pink)
    draw_halfblock_sprite(canvas, x_pac - 13, oy, GHOST, |c| match c {
        'G' => Some(Rgb::CRIMSON),
        'W' => Some(Rgb::WHITE),
        'B' | 'P' => Some(Rgb::new(30, 80, 255)),
        _ => None,
    });
    draw_halfblock_sprite(canvas, x_pac - 25, oy, GHOST, |c| match c {
        'G' => Some(Rgb::new(255, 145, 210)),
        'W' => Some(Rgb::WHITE),
        'B' | 'P' => Some(Rgb::new(30, 80, 255)),
        _ => None,
    });
}

/// Poptart rainbow zoomer cat sprite streaking across the screen!
pub fn draw_nyan_rainbow(canvas: &mut Canvas, oy: isize, t: f32) {
    if canvas.cols < 24 || oy < 0 || (oy + 4) as usize >= canvas.rows {
        return;
    }
    let rainbow = [
        Rgb::new(255, 45, 65),
        Rgb::new(255, 155, 20),
        Rgb::new(255, 235, 50),
        Rgb::new(50, 240, 85),
        Rgb::new(40, 175, 255),
        Rgb::new(150, 80, 255),
    ];
    let x_head = ((t * 22.0) as isize).rem_euclid(canvas.cols as isize + 20) - 10;
    for x in 0..canvas.cols {
        if (x as isize) < x_head {
            let wave = (((x as f32 * 0.4) + t * 9.0).sin() > 0.0) as isize;
            for r in 0..3isize {
                let ry = oy + r + wave;
                if ry >= 0 && (ry as usize) < canvas.rows {
                    let top_c = rainbow[(r as usize * 2) % 6];
                    let bot_c = rainbow[(r as usize * 2 + 1) % 6];
                    canvas.put_char(x, ry as usize, '▀', top_c, Some(bot_c), false);
                }
            }
        }
    }
    const CAT: &[&str] = &[
        ".PPPPPPPPP.",
        "PPTTTTTTTPP",
        "PTSTPTSTTPP",
        "PPTTTTTTGGA",
        "PTSTTSTGGGA",
        "PPTTTTTTGWA",
        ".PPPPPPP.GG",
        "..G..G..G..",
    ];
    draw_halfblock_sprite(canvas, x_head, oy, CAT, |c| match c {
        'P' => Some(Rgb::new(240, 205, 145)),
        'T' => Some(Rgb::new(255, 130, 195)),
        'S' => Some(Rgb::CRIMSON),
        'G' => Some(Rgb::new(165, 172, 185)),
        'W' => Some(Rgb::new(25, 25, 35)),
        'A' => Some(Rgb::new(245, 248, 255)),
        _ => None,
    });
}

/// Flashing half-block digital skull sprite for EXECUTION!
pub fn draw_matrix_skull(canvas: &mut Canvas, ox: isize, oy: isize, col: Rgb) {
    const SKULL: &[&str] = &[
        "...WWWWWWWW...",
        "..WWWWWWWWWW..",
        ".WWWWWWWWWWWW.",
        ".WWKKKWWKKKWW.",
        ".WWKKKWWKKKWW.",
        ".WWWWWKKWWWWW.",
        "..WWWWWWWWWW..",
        "...WW.WW.WW...",
        "...WW.WW.WW...",
        "....WWWWWW....",
    ];
    draw_halfblock_sprite(canvas, ox, oy, SKULL, |c| match c {
        'W' => Some(col),
        'K' => Some(Rgb::new(8, 2, 6)),
        _ => None,
    });
}

/// Mini self-playing falling tetrominoes widget
pub fn draw_tetris_mini(canvas: &mut Canvas, ox: isize, oy: isize, t: f32) {
    let w = 8usize;
    let h = 10usize;
    let cols = [Rgb::CYAN, Rgb::GOLD, Rgb::VIOLET, Rgb::MATRIX_GREEN, Rgb::CRIMSON];
    for r in 0..h {
        let py = oy + r as isize;
        if py < 0 || py as usize >= canvas.rows {
            continue;
        }
        canvas.draw_text(ox - 1, py, "│", Rgb::new(70, 90, 130), None, false);
        canvas.draw_text(ox + w as isize * 2, py, "│", Rgb::new(70, 90, 130), None, false);
    }
    canvas.draw_text(ox - 1, oy + h as isize, &format!("└{}┘", "─".repeat(w * 2)), Rgb::new(70, 90, 130), None, false);

    // Falling piece
    let piece = ((t * 0.9) as usize) % 5;
    let drop_y = ((t * 4.5) as usize) % (h - 2);
    let px = (piece * 2) % (w - 2);
    let pc = cols[piece];
    let shape: &[(usize, usize)] = match piece {
        0 => &[(0, 0), (1, 0), (2, 0), (3, 0)],
        1 => &[(0, 0), (1, 0), (0, 1), (1, 1)],
        2 => &[(1, 0), (0, 1), (1, 1), (2, 1)],
        3 => &[(0, 0), (1, 0), (1, 1), (2, 1)],
        _ => &[(0, 0), (0, 1), (1, 1), (2, 1)],
    };
    for &(dx, dy) in shape {
        let x = ox + ((px + dx).min(w - 1) * 2) as isize;
        let y = oy + (drop_y + dy).min(h - 1) as isize;
        canvas.draw_text(x, y, "██", pc, None, true);
    }
    // Bottom settled rubble
    for x in 0..w {
        let fill = ((x * 3 + (t * 0.4) as usize) % 3) + 1;
        for dy in 0..fill {
            let y = oy + (h - 1 - dy) as isize;
            let c = cols[(x + dy) % cols.len()].scale(0.65);
            canvas.draw_text(ox + (x * 2) as isize, y, "██", c, None, false);
        }
    }
}

/// Animated scrambling mini 3x3 Rubik's Cube face
#[allow(dead_code)]
pub fn draw_rubik_mini(canvas: &mut Canvas, ox: isize, oy: isize, t: f32) {
    let palette = [
        Rgb::CRIMSON,
        Rgb::new(255, 130, 20),
        Rgb::GOLD,
        Rgb::MATRIX_GREEN,
        Rgb::new(40, 125, 255),
        Rgb::WHITE,
    ];
    let tick = (t * 2.8) as usize;
    for r in 0..3isize {
        for c in 0..3isize {
            let col = palette[(r as usize * 3 + c as usize + tick) % palette.len()];
            canvas.draw_text(ox + c * 3, oy + r, "██", col, Some(Rgb::new(12, 12, 18)), true);
        }
    }
}

/// Chrome Dino hopping pixel cacti during boot!
#[allow(dead_code)]
pub fn draw_dino_jump(canvas: &mut Canvas, oy: isize, t: f32) {
    if canvas.cols < 24 || oy < 0 || oy as usize >= canvas.rows {
        return;
    }
    const DINO: &[&str] = &[
        "...GGGG",
        "...G.GG",
        "...GGGG",
        "...GG..",
        "G.GGG..",
        ".GGGG..",
        "..G.G..",
        ".......",
    ];
    let cactus_x = canvas.cols as isize - (((t * 16.0) as isize) % (canvas.cols as isize + 10));
    let dist = (cactus_x - 10).abs();
    let jump = if dist < 9 { 2isize } else { 0isize };
    draw_halfblock_sprite(canvas, 8, oy - 3 - jump, DINO, |c| if c == 'G' { Some(Rgb::MATRIX_GREEN) } else { None });
    canvas.draw_text(cactus_x, oy - 1, "┼", Rgb::MATRIX_GREEN, None, true);
    canvas.draw_text(cactus_x, oy, "│", Rgb::MATRIX_GREEN, None, true);
    let ground = "─".repeat(canvas.cols);
    canvas.draw_text(0, oy + 1, &ground, Rgb::new(70, 95, 115), None, false);
}

/// Linked Portal pair (Orange & Cyan ovals!)
#[allow(dead_code)]
pub fn draw_portal_pair(canvas: &mut Canvas, t: f32) {
    let lx = canvas.px_w as f32 * 0.14;
    let rx = canvas.px_w as f32 * 0.86;
    let cy = canvas.px_h as f32 * 0.5;
    let ry = (canvas.px_h as f32 * 0.18).max(8.0);
    let rx_oval = ry * 0.48;
    for i in 0..48 {
        let a = (i as f32 / 48.0) * std::f32::consts::TAU + t * 2.0;
        canvas.plot_glow(lx + a.cos() * rx_oval, cy + a.sin() * ry, Rgb::new(20, 165, 255));
        canvas.plot_glow(rx + a.cos() * rx_oval, cy + a.sin() * ry, Rgb::new(255, 130, 20));
    }
}

/// Bongo Cat slapping left/right paws right on the 130 BPM beat!
pub fn draw_bongo_cat(canvas: &mut Canvas, ox: isize, oy: isize, ms: u64) {
    let beat = (ms / 231) % 2;
    const F0: &[&str] = &[
        "...W....W...",
        "..WWW..WWW..",
        "..WWWWWWWW..",
        "..W.WWWW.W..",
        "..WW.WW.WW..",
        ".WWWWWWWWWW.",
        "PPBBBBBBBBBB",
        "PPPPPPPPPPPP",
    ];
    const F1: &[&str] = &[
        "...W....W...",
        "..WWW..WWW..",
        "..WWWWWWWW..",
        "..W.WWWW.W..",
        "..WW.WW.WW..",
        ".WWWWWWWWWW.",
        "BBBBBBBBBBPP",
        "PPPPPPPPPPPP",
    ];
    let spr = if beat == 0 { F0 } else { F1 };
    draw_halfblock_sprite(canvas, ox, oy, spr, |c| match c {
        'W' => Some(Rgb::WHITE),
        'P' => Some(Rgb::new(255, 175, 200)),
        'B' => Some(Rgb::CYAN),
        _ => None,
    });
}

/// Little drifting pixel crewmate floating silently in the void
pub fn draw_among_us(canvas: &mut Canvas, ox: isize, oy: isize, t: f32) {
    let dy = ((t * 1.4).sin() * 1.8) as isize;
    const CREW: &[&str] = &[
        "..RRRRRR..",
        ".RRRRRRRR.",
        ".RRRCCCCCC",
        ".RRRCCCCCC",
        "RRRRRRRRRR",
        "RRRRRRRRRR",
        ".RRRRRRRR.",
        ".RRR..RRR.",
        ".RRR..RRR.",
        "..........",
    ];
    draw_halfblock_sprite(canvas, ox, oy + dy, CREW, |c| match c {
        'R' => Some(Rgb::CRIMSON),
        'C' => Some(Rgb::new(150, 225, 255)),
        _ => None,
    });
}

/// Spinning chunky pixel cat cameo (rotating horizontally via cosine width!)
pub fn draw_maxwell_spin(canvas: &mut Canvas, cx: isize, oy: isize, t: f32) {
    let w_frac = (t * 4.2).cos().abs().max(0.2);
    let cols_w = (12.0 * w_frac).round() as usize;
    const CAT: &[&str] = &[
        ".K..K.",
        "KKKKKK",
        "KWKWKK",
        "KWWWWK",
        ".WWWW.",
        "K.KK.K",
    ];
    let ox = cx - (cols_w as isize / 2);
    for (ri, pair) in CAT.chunks(2).enumerate() {
        let cy = oy + ri as isize;
        if cy < 0 || cy >= canvas.rows as isize {
            continue;
        }
        for x in 0..cols_w {
            let sx = (x * 6) / cols_w.max(1);
            let tc = pair[0].as_bytes().get(sx).copied().unwrap_or(b'.') as char;
            let bc = pair.get(1).and_then(|r| r.as_bytes().get(sx).copied()).unwrap_or(b'.') as char;
            let map = |c: char| match c {
                'K' => Some(Rgb::new(30, 32, 42)),
                'W' => Some(Rgb::WHITE),
                _ => None,
            };
            let px = ox + x as isize;
            if px < 0 || px >= canvas.cols as isize {
                continue;
            }
            match (map(tc), map(bc)) {
                (Some(t), Some(b)) => canvas.put_char(px as usize, cy as usize, '▀', t, Some(b), false),
                (Some(t), None) => canvas.put_char(px as usize, cy as usize, '▀', t, None, false),
                (None, Some(b)) => canvas.put_char(px as usize, cy as usize, '▄', b, None, false),
                (None, None) => {}
            }
        }
    }
}

/// Happy bouncing pink pixel puffball
#[allow(dead_code)]
pub fn draw_kirby_bounce(canvas: &mut Canvas, ox: isize, oy: isize, t: f32) {
    let hop = ((t * 5.2).sin().abs() * 2.0) as isize;
    const KIRBY: &[&str] = &[
        "..PPPPPP..",
        ".PPPPPPPP.",
        "PPPKPPKPPP",
        "PPRPPPPPRP",
        "PPPPPPPPPP",
        ".PPPPPPPP.",
        "..RR..RR..",
        "..........",
    ];
    draw_halfblock_sprite(canvas, ox, oy - hop, KIRBY, |c| match c {
        'P' => Some(Rgb::new(255, 165, 210)),
        'R' => Some(Rgb::CRIMSON),
        'K' => Some(Rgb::new(25, 25, 45)),
        _ => None,
    });
}

/// Minimalist geometric | || || |_ blink cameo
#[allow(dead_code)]
pub fn draw_loss_minimal(canvas: &mut Canvas, ox: isize, oy: isize, col: Rgb) {
    canvas.draw_text(ox, oy,     "│  ││", col, None, true);
    canvas.draw_text(ox, oy + 1, "─────", col.scale(0.6), None, false);
    canvas.draw_text(ox, oy + 2, "││ │_", col, None, true);
}

/// Matrix glowing Red & Blue capsules
pub fn draw_red_blue_pill(canvas: &mut Canvas, cx: isize, cy: isize, t: f32) {
    let bob = ((t * 3.0).sin() * 1.0) as isize;
    canvas.draw_text(cx - 8, cy + bob, "████", Rgb::CRIMSON, None, true);
    canvas.draw_text(cx - 4, cy + bob, "████", Rgb::WHITE, None, true);
    canvas.draw_text(cx + 2, cy - bob, "████", Rgb::new(35, 120, 255), None, true);
    canvas.draw_text(cx + 6, cy - bob, "████", Rgb::WHITE, None, true);
}

/// Brief glitch-frame internet kaomoji flash
#[allow(dead_code)]
pub fn draw_meme_kaomoji_flash(canvas: &mut Canvas, cy: isize, idx: usize) {
    const KAOMOJIS: &[&str] = &[
        "¯\\_(ツ)_/¯",
        "(╯°□°）╯︵ ┻━┻",
        "( ͡° ͜ʖ ͡°)",
        "ಠ_ಠ",
        "ʕ•ᴥ•ʔ",
        "UwU",
        ">_<",
        "0_0",
        "x_x",
        "┬─┬ノ( º _ ºノ)",
    ];
    let s = KAOMOJIS[idx % KAOMOJIS.len()];
    canvas.draw_text_centered(cy, s, Rgb::GOLD, Some(Rgb::new(14, 4, 22)), true);
}

/// Glitched barcode scanner sweep
#[allow(dead_code)]
pub fn draw_barcode_sweep(canvas: &mut Canvas, y: usize, t: f32, col: Rgb) {
    if y >= canvas.rows {
        return;
    }
    let scan = ((t * 0.85).fract() * canvas.cols as f32) as usize;
    let bars = ['█', '▌', '▍', '▎', '│', ' '];
    for x in 0..canvas.cols {
        let ch = bars[(x.wrapping_mul(13) ^ (t as usize * 7)) % bars.len()];
        let c = if x.abs_diff(scan) <= 2 { Rgb::CRIMSON } else { col.scale(0.55) };
        canvas.put_char(x, y, ch, c, None, x.abs_diff(scan) <= 1);
    }
}

/// Rising diagonal chart + rocket sprite!
#[allow(dead_code)]
pub fn draw_stonks_rocket(canvas: &mut Canvas, t: f32) {
    if canvas.cols < 20 || canvas.rows < 12 {
        return;
    }
    let prog = (t * 0.35).fract();
    let max_x = canvas.cols.saturating_sub(6) as f32;
    let max_y = canvas.rows.saturating_sub(6) as f32;
    let rx = (4.0 + prog * max_x) as isize;
    let ry = (max_y - prog * max_y * 0.85 + (t * 8.0).sin() * 1.2) as isize;
    let mut prev: Option<(f32, f32)> = None;
    for k in 0..16 {
        let u = k as f32 / 15.0 * prog;
        let gx = (4.0 + u * max_x) * 2.0;
        let gy = (max_y - u * max_y * 0.85 + (u * 30.0).sin() * 1.6) * 4.0;
        if let Some((lx, ly)) = prev {
            canvas.draw_line(lx, ly, gx, gy, Rgb::MATRIX_GREEN);
        }
        prev = Some((gx, gy));
    }
    canvas.draw_text(rx, ry, "▲", Rgb::WHITE, None, true);
    canvas.draw_text(rx, ry + 1, "▓", Rgb::GOLD, None, true);
}
