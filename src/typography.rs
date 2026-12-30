use crate::canvas::{Canvas, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerStyle {
    BlockNeon,
    CyberSlant,
    HollowBevel,
    PlasmaBraille,
    HatchMatrix,
    HalfBlock3D,
    AsciiClassic,
    CircuitBoard,
    WaveSine,
    GlitchSlice,
    DotMatrix,
    DoubleStroke,
    DiagonalHatch,
    ShadeGradient,
    SparkleStars,
    BinaryFill,
    NeonOutline,
    PlasmaWave,
    CrossHatch,
    BrickWall,
    MosaicBlock,
    LaserScan,
}

impl BannerStyle {
    pub fn from_idx(i: usize) -> Self {
        match i % 22 {
            0 => BannerStyle::BlockNeon,
            1 => BannerStyle::CyberSlant,
            2 => BannerStyle::HollowBevel,
            3 => BannerStyle::PlasmaBraille,
            4 => BannerStyle::HatchMatrix,
            5 => BannerStyle::HalfBlock3D,
            6 => BannerStyle::AsciiClassic,
            7 => BannerStyle::CircuitBoard,
            8 => BannerStyle::WaveSine,
            9 => BannerStyle::GlitchSlice,
            10 => BannerStyle::DotMatrix,
            11 => BannerStyle::DoubleStroke,
            12 => BannerStyle::DiagonalHatch,
            13 => BannerStyle::ShadeGradient,
            14 => BannerStyle::SparkleStars,
            15 => BannerStyle::BinaryFill,
            16 => BannerStyle::NeonOutline,
            17 => BannerStyle::PlasmaWave,
            18 => BannerStyle::CrossHatch,
            19 => BannerStyle::BrickWall,
            20 => BannerStyle::MosaicBlock,
            _ => BannerStyle::LaserScan,
        }
    }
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
        // Accented Latin
        'É' | 'È' | 'Ê' => ["  █  ", "█████", "█    ", "████ ", "█████"],
        'Ó' | 'Ö' => [" █ █ ", " ███ ", "█   █", "█   █", " ███ "],
        'Ä' | 'Å' => [" █ █ ", " ███ ", "█████", "█   █", "█   █"],
        'Ã' => [" ██ █", " ███ ", "█   █", "█████", "█   █"],
        'Ç' => [" ████", "█    ", "█    ", " ████", "  █  "],
        'İ' => ["  █  ", "█████", "  █  ", "  █  ", "█████"],
        'Ł' => ["█    ", "██   ", "█    ", "█    ", "█████"],
        // Cyrillic
        'К' => ["█   █", "█  █ ", "███  ", "█  █ ", "█   █"],
        'А' => [" ███ ", "█   █", "█████", "█   █", "█   █"],
        'З' => ["████ ", "    █", " ███ ", "    █", "████ "],
        'Н' => ["█   █", "█   █", "█████", "█   █", "█   █"],
        'Ь' => ["█    ", "█    ", "████ ", "█   █", "████ "],
        // Greek
        'Ε' => ["█████", "█    ", "████ ", "█    ", "█████"],
        'Κ' => ["█   █", "█  █ ", "███  ", "█  █ ", "█   █"],
        'Τ' => ["█████", "  █  ", "  █  ", "  █  ", "  █  "],
        'Λ' => ["  █  ", " █ █ ", "█   █", "█   █", "█   █"],
        'Σ' => ["█████", " █   ", "  █  ", " █   ", "█████"],
        'Η' => ["█   █", "█   █", "█████", "█   █", "█   █"],
        'Ω' => [" ███ ", "█   █", "█   █", " █ █ ", "██ ██"],
        'Φ' => ["  █  ", " ███ ", "█ █ █", " ███ ", "  █  "],
        'Θ' => [" ███ ", "█   █", "█████", "█   █", " ███ "],
        'Π' => ["█████", "█   █", "█   █", "█   █", "█   █"],
        'Δ' => ["  █  ", " █ █ ", "█   █", "█████", "     "],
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
        '?' => [" ███ ", "    █", "  ██ ", "     ", "  █  "],
        '<' => ["   █ ", "  █  ", " █   ", "  █  ", "   █ "],
        '>' => [" █   ", "  █  ", "   █ ", "  █  ", " █   "],
        '[' => [" ███ ", " █   ", " █   ", " █   ", " ███ "],
        ']' => [" ███ ", "   █ ", "   █ ", "   █ ", " ███ "],
        '⇄' => ["  █  ", "█████", "     ", "█████", "  █  "],
        '²' => [" ██  ", "   █ ", "  █  ", " ███ ", "     "],
        '³' => [" ██  ", "   █ ", "  █  ", "   █ ", " ██  "],
        '=' => ["     ", "█████", "     ", "█████", "     "],
        '+' => ["     ", "  █  ", "█████", "  █  ", "     "],
        '∞' => ["     ", " ██ █", "█  █ ", "█ ██ ", "     "],
        _ => ["     ", "     ", "     ", "     ", "     "],
    }
}

/// 9x7 crisp large multi-script pixel matrices (CJK, Hangul, Arabic, Devanagari, Hebrew, Thai!)
fn glyph_9x7_script(ch: char) -> Option<[&'static str; 7]> {
    match ch {
        '処' => Some([
            "  █      ",
            " ███ ████",
            "█  █ █  █",
            " ██  █  █",
            "█ ██ █  █",
            "█  ██████",
            "       ██",
        ]),
        '刑' => Some([
            "█████ █ █",
            "  █   █ █",
            "█████ █ █",
            "  █ █ █ █",
            "  █ █ █ █",
            " █  █   █",
            "█   █  ██",
        ]),
        '처' => Some([
            "  █    █ ",
            "█████  █ ",
            "  █  ███ ",
            " █ █   █ ",
            "█   █  █ ",
            "       █ ",
            "       █ ",
        ]),
        '형' => Some([
            "  █    █ ",
            "█████ ██ ",
            " ███   █ ",
            "█   █ ██ ",
            " ███   █ ",
            " ███   █ ",
            "█   █    ",
        ]),
        '处' => Some([
            "  █  █   ",
            " █████   ",
            "█  █ ██  ",
            " ██  █ ██",
            "█ ██ █   ",
            "█  ███   ",
            "     ████",
        ]),
        '决' => Some([
            "█    █   ",
            " █ ██████",
            "     █  █",
            "██ ██████",
            " █   █   ",
            " █  █ █  ",
            "█  █   ██",
        ]),
        '處' => Some([
            "    █    ",
            " ███████ ",
            "█  █  █  ",
            "█ ███ ███",
            "█ █ █   █",
            "█ ███████",
            "█       █",
        ]),
        '決' => Some([
            "█   █    ",
            " █ ██████",
            "    █   █",
            "██ ██████",
            " █  █ █  ",
            " █ █   █ ",
            "█ █     █",
        ]),
        // Arabic: إعدام stylised pixel glyphs
        'إ' => Some([
            "    █    ",
            "    █    ",
            "    █    ",
            "    █    ",
            "    █    ",
            "   █     ",
            "   ███   ",
        ]),
        'ع' => Some([
            "   ███   ",
            "  █      ",
            "   ███   ",
            "  █      ",
            " █       ",
            "  █████  ",
            "         ",
        ]),
        'د' => Some([
            "     █   ",
            "      █  ",
            "       █ ",
            "       █ ",
            "  ██████ ",
            "         ",
            "         ",
        ]),
        'ا' => Some([
            "    █    ",
            "    █    ",
            "    █    ",
            "    █    ",
            "    █    ",
            "    █    ",
            "    █    ",
        ]),
        'م' => Some([
            "         ",
            "   ███   ",
            "  █   █  ",
            "  █████  ",
            "  █      ",
            "  █      ",
            "  █      ",
        ]),
        // Devanagari (Hindi): द ण ड
        'द' => Some([
            "█████████",
            "    █    ",
            "  ████   ",
            " █    █  ",
            "  ████   ",
            "     █   ",
            "      ██ ",
        ]),
        'ण' => Some([
            "█████████",
            " █  █  █ ",
            " █  █  █ ",
            "  ██   █ ",
            "       █ ",
            "       █ ",
            "       █ ",
        ]),
        'ड' => Some([
            "█████████",
            "    █    ",
            "  ████   ",
            "  █      ",
            "   ████  ",
            "      █  ",
            "  ████   ",
        ]),
        // Hebrew: ק ט ל
        'ק' => Some([
            " ███████ ",
            " █     █ ",
            "       █ ",
            " █    █  ",
            " █       ",
            " █       ",
            " █       ",
        ]),
        'ט' => Some([
            " █  ████ ",
            " █     █ ",
            " █     █ ",
            " █     █ ",
            " █     █ ",
            "  █████  ",
            "         ",
        ]),
        'ל' => Some([
            "  █      ",
            "  █      ",
            "  ██████ ",
            "       █ ",
            "      █  ",
            "     █   ",
            "    █    ",
        ]),
        // Thai: ป ร ะ ห า ร (compact iconic subset)
        'ป' => Some([
            "       █ ",
            " ██   ██ ",
            "  █    █ ",
            "  █    █ ",
            "  █    █ ",
            "  ██████ ",
            "         ",
        ]),
        'ร' => Some([
            "   █████ ",
            "  █      ",
            "   ████  ",
            "       █ ",
            "  █    █ ",
            "   ████  ",
            "         ",
        ]),
        'ห' => Some([
            "  ██  ██ ",
            "   █  █  ",
            "   █ ██  ",
            "   ██ █  ",
            "   █  █  ",
            "   █  █  ",
            "         ",
        ]),
        'า' => Some([
            "   ████  ",
            "      █  ",
            "      █  ",
            "      █  ",
            "      █  ",
            "      █  ",
            "         ",
        ]),
        '愛' => Some([
            "  ██████ ",
            " █ █ █ █ ",
            "█████████",
            "█ █████ █",
            "  █ █ █  ",
            " ███████ ",
            "██     ██",
        ]),
        '死' => Some([
            "█████████",
            "  █  █   ",
            " ███ █ ██",
            "█  █ ██  ",
            " ██  █   ",
            "   █ █  █",
            "  █   ███",
        ]),
        _ => None,
    }
}

/// Render large multi-row ASCII / Unicode / Braille plasma banner in 16 distinct styles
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

    // Custom 9x7 multi-script bitmap path
    if chars.iter().any(|c| glyph_9x7_script(*c).is_some()) {
        let valid: Vec<char> = chars.iter().copied().filter(|c| glyph_9x7_script(*c).is_some()).collect();
        if !valid.is_empty() {
            let cell_w = 10isize;
            let total_w = valid.len() as isize * cell_w - 1;
            let scale_2x = total_w * 2 + 4 <= canvas.cols as isize && canvas.rows >= 22 && valid.len() <= 4;
            if scale_2x {
                let dw = valid.len() as isize * 20 - 2;
                let start_x = (canvas.cols as isize - dw) / 2;
                for (ci, ch) in valid.iter().enumerate() {
                    if let Some(bmp) = glyph_9x7_script(*ch) {
                        let gx = start_x + ci as isize * 20;
                        for (ry, row) in bmp.iter().enumerate() {
                            let y = cy + ry as isize;
                            if y < 0 || y >= canvas.rows as isize {
                                continue;
                            }
                            let row_col = fg.lerp(shadow, ry as f32 / 6.0);
                            let glyph_ch = match style {
                                BannerStyle::AsciiClassic => '#',
                                BannerStyle::HatchMatrix => if ry % 2 == 0 { '█' } else { '▓' },
                                BannerStyle::CircuitBoard => '╋',
                                BannerStyle::DotMatrix => '●',
                                BannerStyle::SparkleStars => if (ci + ry) % 2 == 0 { '✦' } else { '█' },
                                BannerStyle::BinaryFill => if (ci + ry) % 2 == 0 { '1' } else { '0' },
                                _ => '█',
                            };
                            for (rx, px) in row.chars().enumerate() {
                                if px == '█' {
                                    let x = gx + rx as isize * 2;
                                    if x >= 0 && x + 1 < canvas.cols as isize {
                                        canvas.put_char(x as usize, y as usize, glyph_ch, row_col, Some(Rgb::new(8, 2, 10)), true);
                                        canvas.put_char((x + 1) as usize, y as usize, glyph_ch, row_col, Some(Rgb::new(8, 2, 10)), true);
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
            let start_x = (canvas.cols as isize - total_w) / 2;
            for (ci, ch) in valid.iter().enumerate() {
                if let Some(bmp) = glyph_9x7_script(*ch) {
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
    }

    // PlasmaBraille style
    if style == BannerStyle::PlasmaBraille {
        let cell_px_w: f32 = if chars.len() * 14 <= canvas.px_w { 12.0 } else { 8.0 };
        let step_px = cell_px_w + 2.0;
        let pix_unit_w = cell_px_w / 5.0;
        let pix_unit_h = (pix_unit_w * 1.45).clamp(2.2, 4.0);
        let total_px_w = chars.len() as f32 * step_px - 2.0;
        if total_px_w + 4.0 <= canvas.px_w as f32 {
            let start_px = (canvas.px_w as f32 - total_px_w) * 0.5;
            let start_py = (cy as f32 * 4.0).clamp(4.0, (canvas.px_h as f32 - 22.0).max(4.0));
            for (ci, ch) in chars.iter().enumerate() {
                let g = glyph_5x5(*ch);
                let gx = start_px + ci as f32 * step_px;
                for (ry, row) in g.iter().enumerate() {
                    let rc = fg.lerp(shadow, ry as f32 / 4.0);
                    for (rx, px) in row.chars().enumerate() {
                        if px == '█' {
                            let px0 = gx + rx as f32 * pix_unit_w;
                            let py0 = start_py + ry as f32 * pix_unit_h;
                            canvas.fill_rect(px0 + 1.2, py0 + 1.2, pix_unit_w.max(2.0), pix_unit_h.max(2.0), shadow.scale(0.45));
                            canvas.fill_rect(px0, py0, pix_unit_w.max(2.0), pix_unit_h.max(2.0), rc);
                        }
                    }
                }
            }
            return;
        }
    }

    // HalfBlock3D style
    if style == BannerStyle::HalfBlock3D {
        let stride = if chars.len() as isize * 6 <= canvas.cols as isize - 4 { 6isize } else { 5isize };
        let total_w = chars.len() as isize * stride - 1;
        if total_w + 4 <= canvas.cols as isize {
            let start_x = (canvas.cols as isize - total_w) / 2;
            let base_y = cy + 1;
            for (ci, ch) in chars.iter().enumerate() {
                let g = glyph_5x5(*ch);
                let gx = start_x + ci as isize * stride;
                for ry_pair in (0..6usize).step_by(2) {
                    let y = base_y + (ry_pair / 2) as isize;
                    if y < 0 || y >= canvas.rows as isize {
                        continue;
                    }
                    for rx in 0..5usize {
                        let top_on = ry_pair < 5 && g[ry_pair].chars().nth(rx) == Some('█');
                        let bot_on = ry_pair + 1 < 5 && g[ry_pair + 1].chars().nth(rx) == Some('█');
                        let x = gx + rx as isize;
                        if x < 0 || x >= canvas.cols as isize {
                            continue;
                        }
                        let c_top = fg.lerp(Rgb::WHITE, 0.35);
                        let c_bot = fg.lerp(shadow, 0.55);
                        match (top_on, bot_on) {
                            (true, true) => canvas.put_char(x as usize, y as usize, '▀', c_top, Some(c_bot), true),
                            (true, false) => canvas.put_char(x as usize, y as usize, '▀', c_top, None, true),
                            (false, true) => canvas.put_char(x as usize, y as usize, '▄', c_bot, None, true),
                            (false, false) => {}
                        }
                        if (top_on || bot_on) && x + 1 < canvas.cols as isize && y + 1 < canvas.rows as isize {
                            canvas.put_char((x + 1) as usize, (y + 1) as usize, '░', Rgb::new(10, 8, 16), None, false);
                        }
                    }
                }
            }
            return;
        }
    }

    let stride = if chars.len() as isize * 6 <= canvas.cols as isize - 4 {
        6isize
    } else if chars.len() as isize * 5 <= canvas.cols as isize - 2 {
        5isize
    } else {
        let pw = chars.len() as f32 * 6.0;
        if pw <= canvas.px_w as f32 - 4.0 {
            let start_px = (canvas.px_w as f32 - pw) * 0.5;
            let start_py = (cy as f32 * 4.0).clamp(4.0, (canvas.px_h as f32 - 20.0).max(4.0));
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

    let total_w = chars.len() as isize * stride - 1;
    let start_x = (canvas.cols as isize - total_w) / 2;
    let ascii_ramp = ['#', '@', '%', '*', '+', '=', ':', 'X'];
    let shade_ramp = ['█', '▓', '▒', '░', '▒'];

    for (ci, ch) in chars.iter().enumerate() {
        let g = glyph_5x5(*ch);
        let gx = start_x + ci as isize * stride;
        let wave_off = if style == BannerStyle::WaveSine {
            (((ci as f32 * 0.85) + (glitch_shift as f32 * 0.9)).sin() * 1.4).round() as isize
        } else {
            0
        };
        for (ry, row) in g.iter().enumerate() {
            let slice_off = if style == BannerStyle::GlitchSlice {
                match ry {
                    1 => glitch_shift * 2,
                    3 => -glitch_shift * 2,
                    _ => 0,
                }
            } else {
                0
            };
            let y = cy + ry as isize + wave_off;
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
                    let x = gx + rx as isize + slant + slice_off;
                    if glitch_shift != 0 || style == BannerStyle::GlitchSlice {
                        let sh = glitch_shift.max(1);
                        canvas.draw_text(x + sh, y, "░", Rgb::CRIMSON, None, false);
                        canvas.draw_text(x - sh, y, "░", Rgb::CYAN, None, false);
                    }
                    let ch_art = match style {
                        BannerStyle::BlockNeon | BannerStyle::WaveSine => '█',
                        BannerStyle::CyberSlant => match ry {
                            0 | 4 => '▓',
                            1 | 3 => '█',
                            _ => '▀',
                        },
                        BannerStyle::HollowBevel => {
                            if ry == 0 { '▀' } else if ry == 4 { '▄' } else if (rx + ry) % 2 == 0 { '║' } else { '▓' }
                        }
                        BannerStyle::HatchMatrix => match (ci + rx + ry) % 4 {
                            0 => '█',
                            1 => '▓',
                            2 => '┼',
                            _ => '░',
                        },
                        BannerStyle::AsciiClassic => ascii_ramp[(ci * 3 + rx + ry) % ascii_ramp.len()],
                        BannerStyle::CircuitBoard => match (rx + ry) % 5 {
                            0 => '╋',
                            1 => '━',
                            2 => '┃',
                            3 => '●',
                            _ => '╬',
                        },
                        BannerStyle::GlitchSlice => if ry % 2 == 0 { '█' } else { '▒' },
                        BannerStyle::DotMatrix => if (rx + ry) % 2 == 0 { '●' } else { '•' },
                        BannerStyle::DoubleStroke => match (rx + ry) % 3 {
                            0 => '╔',
                            1 => '╬',
                            _ => '╝',
                        },
                        BannerStyle::DiagonalHatch => if (rx + ry + ci) % 2 == 0 { '╱' } else { '╲' },
                        BannerStyle::ShadeGradient => shade_ramp[ry % shade_ramp.len()],
                        BannerStyle::SparkleStars => match (ci + rx * 2 + ry) % 4 {
                            0 => '✦',
                            1 => '✧',
                            2 => '★',
                            _ => '█',
                        },
                        BannerStyle::BinaryFill => if ((ci * 7 + rx * 3 + ry) ^ (glitch_shift as usize)) & 1 == 0 { '1' } else { '0' },
                        BannerStyle::NeonOutline => if rx == 0 || rx == 4 || ry == 0 || ry == 4 { '█' } else { '░' },
                        BannerStyle::PlasmaWave => match (ci + rx + ry + glitch_shift as usize) % 4 { 0 => '▓', 1 => '█', 2 => '▒', _ => '≈' },
                        BannerStyle::CrossHatch => if (rx + ry) % 2 == 0 { '╳' } else { '┼' },
                        BannerStyle::BrickWall => if ry % 2 == 0 { '▄' } else { '▀' },
                        BannerStyle::MosaicBlock => match (ci * 3 + rx + ry * 2) % 4 { 0 => '▛', 1 => '▜', 2 => '▙', _ => '▟' },
                        BannerStyle::LaserScan => if ry == ((glitch_shift.unsigned_abs() as usize) % 5) { '═' } else { '█' },
                        BannerStyle::PlasmaBraille | BannerStyle::HalfBlock3D => '█',
                    };
                    if x + 1 >= 0 && (x + 1) < canvas.cols as isize && y + 1 < canvas.rows as isize {
                        canvas.put_char((x + 1) as usize, (y + 1) as usize, '░', Rgb::new(8, 6, 14), None, false);
                    }
                    if x >= 0 && x < canvas.cols as isize {
                        canvas.put_char(x as usize, y as usize, ch_art, row_fg, None, true);
                    }
                }
            }
        }
    }
}

/// Transparent-background positioned banner (no black plate!). Moves freely around open stage!
pub fn draw_styled_banner_at(
    canvas: &mut Canvas,
    center_x: isize,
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
    let stride = if chars.len() as isize * 6 <= canvas.cols as isize - 4 { 6isize } else { 5isize };
    let total_w = chars.len() as isize * stride - 1;
    let start_x = (center_x - total_w / 2).clamp(1, (canvas.cols as isize - total_w - 1).max(1));
    let shade_ramp = ['█', '▓', '▒', '░', '▒'];

    for (ci, ch) in chars.iter().enumerate() {
        let g = glyph_5x5(*ch);
        let gx = start_x + ci as isize * stride;
        let wave_off = if style == BannerStyle::WaveSine {
            (((ci as f32 * 0.85) + (glitch_shift as f32 * 0.9)).sin() * 1.3).round() as isize
        } else {
            0
        };
        for (ry, row) in g.iter().enumerate() {
            let y = cy + ry as isize + wave_off;
            if y < 0 || y >= canvas.rows as isize {
                continue;
            }
            let slant = if style == BannerStyle::CyberSlant { (4 - ry as isize) / 2 } else { 0 };
            let slice_off = if style == BannerStyle::GlitchSlice {
                match ry { 1 => glitch_shift * 2, 3 => -glitch_shift * 2, _ => 0 }
            } else {
                0
            };
            let row_fg = fg.lerp(shadow, (ry as f32 / 4.0) * 0.52);
            for (rx, px) in row.chars().enumerate() {
                if px == '█' {
                    let x = gx + rx as isize + slant + slice_off;
                    let ch_art = match style {
                        BannerStyle::SparkleStars => if (rx + ry + ci) % 3 == 0 { '✦' } else { '█' },
                        BannerStyle::ShadeGradient => shade_ramp[ry % shade_ramp.len()],
                        BannerStyle::BinaryFill => if (rx + ry + ci + glitch_shift as usize) & 1 == 0 { '1' } else { '0' },
                        BannerStyle::DiagonalHatch => if (rx + ry + ci) % 2 == 0 { '╱' } else { '╲' },
                        BannerStyle::DotMatrix => if (rx + ry) % 2 == 0 { '●' } else { '◆' },
                        BannerStyle::HatchMatrix => if ry % 2 == 0 { '▓' } else { '▒' },
                        BannerStyle::CircuitBoard => if rx == 2 { '╬' } else { '═' },
                        BannerStyle::NeonOutline => if rx == 0 || rx == 4 || ry == 0 || ry == 4 { '█' } else { '░' },
                        BannerStyle::PlasmaWave => match (ci + rx + ry) % 3 { 0 => '▓', 1 => '█', _ => '≈' },
                        BannerStyle::CrossHatch => if (rx + ry) % 2 == 0 { '╳' } else { '┼' },
                        BannerStyle::BrickWall => if ry % 2 == 0 { '▄' } else { '▀' },
                        BannerStyle::MosaicBlock => match (ci + rx + ry) % 4 { 0 => '▛', 1 => '▜', 2 => '▙', _ => '▟' },
                        BannerStyle::LaserScan => if ry == 2 { '═' } else { '█' },
                        _ => '█',
                    };
                    if x + 1 >= 0 && x + 1 < canvas.cols as isize && y + 1 < canvas.rows as isize {
                        canvas.put_char((x + 1) as usize, (y + 1) as usize, '░', Rgb::new(8, 6, 14), None, false);
                    }
                    if x >= 0 && x < canvas.cols as isize {
                        canvas.put_char(x as usize, y as usize, ch_art, row_fg, None, true);
                    }
                }
            }
        }
    }
}

/// 28+ languages/scripts for EXECUTION — ZERO language captions/labels!
pub fn draw_exec_multilang_art(canvas: &mut Canvas, cy: isize, variant_idx: usize, ms: u64) {
    draw_exec_multilang_art_at(canvas, None, cy, variant_idx, ms);
}

/// Positioned multilingual EXECUTION banner moving dynamically around open stage (no black bar!)
pub fn draw_exec_multilang_art_at(
    canvas: &mut Canvas,
    center_x: Option<isize>,
    cy: isize,
    variant_idx: usize,
    ms: u64,
) {
    let variants: &[(&str, BannerStyle)] = &[
        ("EXÉCUTION", BannerStyle::LaserScan),
        ("EXECUTION", BannerStyle::BlockNeon),
        ("処刑", BannerStyle::HalfBlock3D),
        ("처형", BannerStyle::HatchMatrix),
        ("处决", BannerStyle::CircuitBoard),
        ("處決", BannerStyle::DotMatrix),
        ("إعدام", BannerStyle::BlockNeon),
        ("SIGKILL", BannerStyle::NeonOutline),
        ("קטל", BannerStyle::ShadeGradient),
        ("EXIT(1)", BannerStyle::PlasmaWave),
        ("КАЗНЬ", BannerStyle::CyberSlant),
        ("ΕΚΤΕΛΕΣΗ", BannerStyle::HollowBevel),
        ("HINRICHTUNG", BannerStyle::CrossHatch),
        ("EJECUCIÓN", BannerStyle::PlasmaBraille),
        ("ESECUZIONE", BannerStyle::MosaicBlock),
        ("EXECUÇÃO", BannerStyle::DoubleStroke),
        ("AVRÄTTNING", BannerStyle::BrickWall),
        ("EGZEKUCJA", BannerStyle::DiagonalHatch),
        ("İDAM", BannerStyle::HalfBlock3D),
        ("TELOITUS", BannerStyle::DotMatrix),
        ("EXECUTIE", BannerStyle::SparkleStars),
        ("POPRAVA", BannerStyle::CircuitBoard),
        ("SUPPLICIUM", BannerStyle::ShadeGradient),
        ("EKZEKUTO", BannerStyle::BinaryFill),
        ("AFTAKA", BannerStyle::CyberSlant),
        ("KILL -9 1", BannerStyle::NeonOutline),
        ("RM -FR /*", BannerStyle::GlitchSlice),
        ("0xDEADBEEF", BannerStyle::PlasmaWave),
        ("VERDICT", BannerStyle::CrossHatch),
        ("HALT", BannerStyle::LaserScan),
    ];

    let (word, style) = variants[variant_idx % variants.len()];
    let fg = Rgb::hsv(((variant_idx as f32 * 0.11) + (ms as f32 / 2600.0)) % 1.0, 0.74, 1.0);
    let sh = Rgb::CRIMSON;
    let shift = if (ms / 420) % 2 == 0 { 1 } else { 0 };
    if let Some(cx) = center_x {
        if word.is_ascii() {
            draw_styled_banner_at(canvas, cx, cy - 1, word, style, fg, sh, shift);
            return;
        }
    }
    draw_styled_banner(canvas, cy - 1, word, style, fg, sh, shift);
}
