use crate::canvas::{Canvas, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerStyle {
    BlockNeon,
    CyberSlant,
    HollowBevel,
    PlasmaBraille,
    HatchMatrix,
}

fn glyph_5x5(ch: char) -> [&'static str; 5] {
    match ch.to_ascii_uppercase() {
        'A' => [" ███ ", "█   █", "█████", "█   █", "█   █"],
        'B' => ["████ ", "█   █", "████ ", "█   █", "████ "],
        'C' => [" ████", "█    ", "█    ", "█    ", " ████"],
        'D' => ["████ ", "█   █", "█   █", "█   █", "████ "],
        'E' => ["█████", "█    ", "████ ", "█    ", "█████"],
        'F' => ["█████", "█    ", "████ ", "█    ", "█    "],
        'G' => [" ████", "█    ", "█  ██", "█   █", " ████"],
        'H' => ["█   █", "█   █", "█████", "█   █", "█   █"],
        'I' => ["█████", "  █  ", "  █  ", "  █  ", "█████"],
        'J' => ["  ███", "    █", "    █", "█   █", " ███ "],
        'K' => ["█   █", "█  █ ", "███  ", "█  █ ", "█   █"],
        'L' => ["█    ", "█    ", "█    ", "█    ", "█████"],
        'M' => ["█   █", "██ ██", "█ █ █", "█   █", "█   █"],
        'N' => ["█   █", "██  █", "█ █ █", "█  ██", "█   █"],
        'O' => [" ███ ", "█   █", "█   █", "█   █", " ███ "],
        'P' => ["████ ", "█   █", "████ ", "█    ", "█    "],
        'Q' => [" ███ ", "█   █", "█ █ █", "█  █ ", " ██ █"],
        'R' => ["████ ", "█   █", "████ ", "█  █ ", "█   █"],
        'S' => [" ████", "█    ", " ███ ", "    █", "████ "],
        'T' => ["█████", "  █  ", "  █  ", "  █  ", "  █  "],
        'U' => ["█   █", "█   █", "█   █", "█   █", " ███ "],
        'V' => ["█   █", "█   █", "█   █", " █ █ ", "  █  "],
        'W' => ["█   █", "█   █", "█ █ █", "██ ██", "█   █"],
        'X' => ["█   █", " █ █ ", "  █  ", " █ █ ", "█   █"],
        'Y' => ["█   █", " █ █ ", "  █  ", "  █  ", "  █  "],
        'Z' => ["█████", "   █ ", "  █  ", " █   ", "█████"],
        // Accented Latin for French/Spanish/Swedish EXECUTION banners
        'É' | 'È' | 'Ê' => ["  █  ", "█████", "█    ", "████ ", "█████"],
        'Ó' | 'Ö' => [" █ █ ", " ███ ", "█   █", "█   █", " ███ "],
        'Ä' | 'Å' => [" █ █ ", " ███ ", "█████", "█   █", "█   █"],
        // Cyrillic for КАЗНЬ
        'К' => ["█   █", "█  █ ", "███  ", "█  █ ", "█   █"],
        'А' => [" ███ ", "█   █", "█████", "█   █", "█   █"],
        'З' => ["████ ", "    █", " ███ ", "    █", "████ "],
        'Н' => ["█   █", "█   █", "█████", "█   █", "█   █"],
        'Ь' => ["█    ", "█    ", "████ ", "█   █", "████ "],
        '0' => [" ███ ", "█  ██", "█ █ █", "██  █", " ███ "],
        '1' => ["  █  ", " ██  ", "  █  ", "  █  ", "█████"],
        '2' => ["████ ", "    █", " ███ ", "█    ", "█████"],
        '3' => ["████ ", "    █", " ███ ", "    █", "████ "],
        '4' => ["█   █", "█   █", "█████", "    █", "    █"],
        '5' => ["█████", "█    ", "████ ", "    █", "████ "],
        '6' => [" ███ ", "█    ", "████ ", "█   █", " ███ "],
        '7' => ["█████", "   █ ", "  █  ", " █   ", " █   "],
        '8' => [" ███ ", "█   █", " ███ ", "█   █", " ███ "],
        '9' => [" ███ ", "█   █", " ████", "    █", " ███ "],
        '.' => ["     ", "     ", "     ", "     ", "  █  "],
        ';' => ["     ", "  █  ", "     ", "  █  ", " █   "],
        ':' => ["     ", "  █  ", "     ", "  █  ", "     "],
        '(' => ["   ██", "  █  ", "  █  ", "  █  ", "   ██"],
        ')' => ["██   ", "  █  ", "  █  ", "  █  ", "██   "],
        '-' => ["     ", "     ", "█████", "     ", "     "],
        '/' => ["    █", "   █ ", "  █  ", " █   ", "█    "],
        '*' => ["█ █ █", " ███ ", "█████", " ███ ", "█ █ █"],
        '!' => ["  █  ", "  █  ", "  █  ", "     ", "  █  "],
        '⇄' => ["  █  ", "█████", "     ", "█████", "  █  "],
        '²' => [" ██  ", "   █ ", "  █  ", " ███ ", "     "],
        '³' => [" ██  ", "   █ ", "  █  ", "   █ ", " ██  "],
        '=' => ["     ", "█████", "     ", "█████", "     "],
        '+' => ["     ", "  █  ", "█████", "  █  ", "     "],
        _ => ["     ", "     ", "     ", "     ", "     "],
    }
}

/// 9x7 crisp large CJK & Hangul pixel matrices (no small plain characters!)
fn glyph_9x7_cjk(ch: char) -> Option<[&'static str; 7]> {
    match ch {
        // 処 (Japanese / Traditional component)
        '処' => Some([
            "  █      ",
            " ███ ████",
            "█  █ █  █",
            " ██  █  █",
            "█ ██ █  █",
            "█  ██████",
            "       ██",
        ]),
        // 刑 (Japanese / Chinese execution)
        '刑' => Some([
            "█████ █ █",
            "  █   █ █",
            "█████ █ █",
            "  █ █ █ █",
            "  █ █ █ █",
            " █  █   █",
            "█   █  ██",
        ]),
        // 처 (Korean Hangul)
        '처' => Some([
            "  █    █ ",
            "█████  █ ",
            "  █  ███ ",
            " █ █   █ ",
            "█   █  █ ",
            "       █ ",
            "       █ ",
        ]),
        // 형 (Korean Hangul)
        '형' => Some([
            "  █    █ ",
            "█████ ██ ",
            " ███   █ ",
            "█   █ ██ ",
            " ███   █ ",
            " ███   █ ",
            "█   █    ",
        ]),
        // 处 (Simplified Chinese)
        '处' => Some([
            "  █  █   ",
            " █████   ",
            "█  █ ██  ",
            " ██  █ ██",
            "█ ██ █   ",
            "█  ███   ",
            "     ████",
        ]),
        // 决 (Simplified Chinese)
        '决' => Some([
            "█    █   ",
            " █ ██████",
            "     █  █",
            "██ ██████",
            " █   █   ",
            " █  █ █  ",
            "█  █   ██",
        ]),
        _ => None,
    }
}

/// Render large multi-row ASCII or non-terminal Braille plasma art banner
pub fn draw_styled_banner(
    canvas: &mut Canvas,
    cy: isize,
    text: &str,
    style: BannerStyle,
    fg: Rgb,
    shadow: Rgb,
    glitch_shift: isize,
) {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return;
    }

    // Check if any character has a custom 9x7 CJK/Hangul bitmap
    let has_cjk = chars.iter().any(|c| glyph_9x7_cjk(*c).is_some());
    if has_cjk {
        let cell_w = 10isize;
        let total_w = chars.len() as isize * cell_w - 1;
        let scale_2x = total_w * 2 + 4 <= canvas.cols as isize && canvas.rows >= 22;
        if scale_2x {
            // Double-width chunky ASCII art (18 cols x 7 rows per Hanzi/Hangul!)
            let dw = chars.len() as isize * 20 - 2;
            let start_x = (canvas.cols as isize - dw) / 2;
            for (ci, ch) in chars.iter().enumerate() {
                if let Some(bmp) = glyph_9x7_cjk(*ch) {
                    let gx = start_x + ci as isize * 20;
                    for (ry, row) in bmp.iter().enumerate() {
                        let y = cy + ry as isize;
                        if y < 0 || y >= canvas.rows as isize {
                            continue;
                        }
                        let row_col = fg.lerp(shadow, ry as f32 / 6.0);
                        for (rx, px) in row.chars().enumerate() {
                            if px == '█' {
                                let x = gx + rx as isize * 2;
                                if x >= 0 && x + 1 < canvas.cols as isize {
                                    canvas.put_char(x as usize, y as usize, '█', row_col, Some(Rgb::new(8, 2, 10)), true);
                                    canvas.put_char((x + 1) as usize, y as usize, '█', row_col, Some(Rgb::new(8, 2, 10)), true);
                                    if y + 1 < canvas.rows as isize {
                                        canvas.put_char((x + 1) as usize, (y + 1) as usize, '░', shadow, None, false);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            return;
        }

        // Standard 9x7 CJK bitmap
        let start_x = (canvas.cols as isize - total_w) / 2;
        for (ci, ch) in chars.iter().enumerate() {
            if let Some(bmp) = glyph_9x7_cjk(*ch) {
                let gx = start_x + ci as isize * cell_w;
                for (ry, row) in bmp.iter().enumerate() {
                    let y = cy + ry as isize;
                    if y < 0 || y >= canvas.rows as isize {
                        continue;
                    }
                    let row_col = fg.lerp(shadow, ry as f32 / 6.0);
                    for (rx, px) in row.chars().enumerate() {
                        if px == '█' {
                            let x = gx + rx as isize;
                            if x >= 0 && x < canvas.cols as isize {
                                canvas.put_char(x as usize, y as usize, '█', row_col, None, true);
                            }
                        }
                    }
                }
            }
        }
        return;
    }

    // PlasmaBraille style: renders smooth 2x4 sub-pixel vector blocks directly onto pixel layer!
    if style == BannerStyle::PlasmaBraille {
        let cell_px_w: f32 = if chars.len() * 14 <= canvas.px_w { 12.0 } else { 8.0 };
        let step_px = cell_px_w + 2.0;
        let pix_unit_w = cell_px_w / 5.0;
        let pix_unit_h = (pix_unit_w * 1.45).clamp(2.2, 4.0);
        let total_px_w = chars.len() as f32 * step_px - 2.0;
        if total_px_w + 4.0 <= canvas.px_w as f32 {
            let start_px = (canvas.px_w as f32 - total_px_w) * 0.5;
            let start_py = (cy as f32 * 4.0).clamp(4.0, canvas.px_h as f32 - 22.0);
            for (ci, ch) in chars.iter().enumerate() {
                let g = glyph_5x5(*ch);
                let gx = start_px + ci as f32 * step_px;
                for (ry, row) in g.iter().enumerate() {
                    let rc = fg.lerp(shadow, ry as f32 / 4.0);
                    for (rx, px) in row.chars().enumerate() {
                        if px == '█' {
                            let px0 = gx + rx as f32 * pix_unit_w;
                            let py0 = start_py + ry as f32 * pix_unit_h;
                            canvas.fill_rect(
                                px0 + 1.0,
                                py0 + 1.0,
                                pix_unit_w.max(2.0),
                                pix_unit_h.max(2.0),
                                shadow.scale(0.45),
                            );
                            canvas.fill_rect(
                                px0,
                                py0,
                                pix_unit_w.max(2.0),
                                pix_unit_h.max(2.0),
                                rc,
                            );
                        }
                    }
                }
            }
            return;
        }
    }

    // ASCII cell layout (shrinks spacing cleanly for long words on narrow terminals)
    let (stride, double_wide) = if chars.len() as isize * 6 <= canvas.cols as isize - 4 {
        (6isize, false)
    } else if chars.len() as isize * 5 <= canvas.cols as isize - 2 {
        (5isize, false)
    } else {
        // Fallback: ultra-compact half-block sub-pixel fit so long words like HINRICHTUNG still render as real pixel art!
        let pw = chars.len() as f32 * 6.0;
        if pw <= canvas.px_w as f32 - 4.0 {
            let start_px = (canvas.px_w as f32 - pw) * 0.5;
            let start_py = (cy as f32 * 4.0).clamp(4.0, canvas.px_h as f32 - 20.0);
            for (ci, ch) in chars.iter().enumerate() {
                let g = glyph_5x5(*ch);
                for (ry, row) in g.iter().enumerate() {
                    for (rx, px) in row.chars().enumerate() {
                        if px == '█' {
                            canvas.fill_rect(
                                start_px + ci as f32 * 6.0 + rx as f32,
                                start_py + ry as f32 * 2.4,
                                1.2,
                                2.4,
                                fg.lerp(shadow, ry as f32 / 4.0),
                            );
                        }
                    }
                }
            }
        } else {
            let spaced: String = text.chars().map(|c| format!("{} ", c)).collect();
            canvas.draw_text_centered(cy + 2, &spaced, fg, Some(Rgb::new(10, 12, 22)), true);
        }
        return;
    };
    let _ = double_wide;

    let total_w = chars.len() as isize * stride - 1;
    let start_x = (canvas.cols as isize - total_w) / 2;

    for (ci, ch) in chars.iter().enumerate() {
        let g = glyph_5x5(*ch);
        let gx = start_x + ci as isize * stride;
        for (ry, row) in g.iter().enumerate() {
            let y = cy + ry as isize;
            if y < 0 || y >= canvas.rows as isize {
                continue;
            }
            let slant = if style == BannerStyle::CyberSlant {
                (4 - ry as isize) / 2
            } else {
                0
            };
            let row_fg = fg.lerp(shadow, (ry as f32 / 4.0) * 0.65);

            for (rx, px) in row.chars().enumerate() {
                if px == '█' {
                    let x = gx + rx as isize + slant;
                    if glitch_shift != 0 {
                        canvas.draw_text(x + glitch_shift, y, "░", Rgb::CRIMSON, None, false);
                        canvas.draw_text(x - glitch_shift, y, "░", Rgb::CYAN, None, false);
                    }
                    let ch_art = match style {
                        BannerStyle::BlockNeon => '█',
                        BannerStyle::CyberSlant => match ry {
                            0 | 4 => '▓',
                            1 | 3 => '█',
                            _ => '▀',
                        },
                        BannerStyle::HollowBevel => {
                            if ry == 0 {
                                '▀'
                            } else if ry == 4 {
                                '▄'
                            } else if (rx + ry) % 2 == 0 {
                                '║'
                            } else {
                                '▓'
                            }
                        }
                        BannerStyle::HatchMatrix => match (ci + rx + ry) % 4 {
                            0 => '█',
                            1 => '▓',
                            2 => '┼',
                            _ => '░',
                        },
                        BannerStyle::PlasmaBraille => '█',
                    };
                    if x + 1 >= 0 && (x + 1) < canvas.cols as isize && y + 1 < canvas.rows as isize {
                        canvas.put_char((x + 1) as usize, (y + 1) as usize, '▒', shadow.scale(0.6), None, false);
                    }
                    if x >= 0 && x < canvas.cols as isize {
                        canvas.put_char(x as usize, y as usize, ch_art, row_fg, Some(Rgb::new(6, 4, 12)), true);
                    }
                }
            }
        }
    }
}

/// Render full large multi-row multilingual EXECUTION ASCII/pixel art (ZERO pronunciation strings)
pub fn draw_exec_multilang_art(canvas: &mut Canvas, cy: isize, variant_idx: usize, ms: u64) {
    let variants: &[(&str, BannerStyle, &str)] = &[
        ("EXECUTION", BannerStyle::BlockNeon, "ENGLISH // GOD DRINKS JAVA"),
        ("処刑", BannerStyle::BlockNeon, "JAPANESE // NERV MATISSE"),
        ("처형", BannerStyle::BlockNeon, "KOREAN // LIBRARY OF RUINA"),
        ("处决", BannerStyle::BlockNeon, "CHINESE // SECTION 9"),
        ("КАЗНЬ", BannerStyle::CyberSlant, "RUSSIAN // S.T.A.L.K.E.R."),
        ("EXÉCUTION", BannerStyle::HollowBevel, "FRENCH // CODE LYOKO"),
        ("HINRICHTUNG", BannerStyle::HatchMatrix, "GERMAN // SIGNALIS"),
        ("EJECUCIÓN", BannerStyle::PlasmaBraille, "SPANISH // CYBERPUNK"),
        ("ESECUZIONE", BannerStyle::CyberSlant, "ITALIAN // JOJO"),
        ("AVRÄTTNING", BannerStyle::PlasmaBraille, "SWEDISH // MILI"),
        ("KILL -9 1", BannerStyle::BlockNeon, "POSIX // PID 1"),
        ("RM -RF /*", BannerStyle::HatchMatrix, "LINUX // /BOOT WIPED"),
    ];

    let (word, style, caption) = variants[variant_idx % variants.len()];
    let fg = Rgb::hsv(((variant_idx as f32 * 0.14) + (ms as f32 / 3200.0)) % 1.0, 0.72, 1.0);
    let sh = Rgb::CRIMSON;
    let shift = if (ms / 460) % 2 == 0 { 1 } else { 0 };
    draw_styled_banner(canvas, cy - 1, word, style, fg, sh, shift);
    canvas.draw_text_centered(
        cy + 7,
        caption,
        Rgb::GOLD,
        Some(Rgb::new(16, 2, 8)),
        true,
    );
}
