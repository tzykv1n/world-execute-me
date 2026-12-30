use crate::canvas::{Canvas, Rgb};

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
        '!' => ["  █  ", "  █  ", "  █  ", "     ", "  █  "],
        '⇄' => ["  █  ", "█████", "     ", "█████", "  █  "],
        '²' => [" ██  ", "   █ ", "  █  ", " ███ ", "     "],
        '³' => [" ██  ", "   █ ", "  █  ", "   █ ", " ██  "],
        '=' => ["     ", "█████", "     ", "█████", "     "],
        '+' => ["     ", "  █  ", "█████", "  █  ", "     "],
        _ => ["     ", "     ", "     ", "     ", "     "],
    }
}

/// Draw centered 5-row ASCII block banner with drop shadow and optional RGB glitch split
pub fn draw_block_banner(
    canvas: &mut Canvas,
    cy: isize,
    text: &str,
    fg: Rgb,
    shadow: Rgb,
    glitch_shift: isize,
) {
    let chars: Vec<char> = text.chars().collect();
    // Each glyph is 5 wide + 1 space = 6 cols. If too wide for canvas, fall back to crisp spaced text.
    let total_w = chars.len() as isize * 6 - 1;
    if total_w + 4 > canvas.cols as isize {
        let spaced: String = text
            .chars()
            .map(|c| format!("{} ", c))
            .collect::<String>();
        canvas.draw_text_centered(cy + 2, &spaced, fg, Some(Rgb::new(10, 12, 22)), true);
        return;
    }

    let start_x = (canvas.cols as isize - total_w) / 2;
    for (ci, ch) in chars.iter().enumerate() {
        let g = glyph_5x5(*ch);
        let gx = start_x + ci as isize * 6;
        for (ry, row) in g.iter().enumerate() {
            let y = cy + ry as isize;
            if y < 0 || y >= canvas.rows as isize {
                continue;
            }
            for (rx, px) in row.chars().enumerate() {
                if px == '█' {
                    let x = gx + rx as isize;
                    if glitch_shift != 0 {
                        canvas.draw_text(x + glitch_shift, y, "░", Rgb::CRIMSON, None, false);
                        canvas.draw_text(x - glitch_shift, y, "░", Rgb::CYAN, None, false);
                    }
                    if x + 1 >= 0 && (x + 1) < canvas.cols as isize && y + 1 < canvas.rows as isize {
                        canvas.put_char((x + 1) as usize, (y + 1) as usize, '▒', shadow, None, false);
                    }
                    if x >= 0 && x < canvas.cols as isize {
                        canvas.put_char(x as usize, y as usize, '█', fg, None, true);
                    }
                }
            }
        }
    }
}
