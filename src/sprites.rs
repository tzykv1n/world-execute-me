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

/// 2-frame Animated Rick Astley half-block pixel sprite for the corner Easter egg!
pub fn draw_rick_astley(canvas: &mut Canvas, ox: isize, oy: isize, ms: u64) {
    const RICK_F0: &[&str] = &[
        ".....OOOOO......",
        "....OOOOOOO.....",
        "....OSSSSSO.....",
        "....OSESESO.....",
        ".....SSSSS......",
        "....BBBBBBB.....",
        "..BBWWWWWWWBB...",
        ".BB.BWWWWWBB.B..",
        ".S..BBBBBBBB..S.",
        "....BBBBBBBB....",
        "....BBBBBBBB....",
        ".....DD..DD.....",
        ".....DD..DD.....",
        "....DD....DD....",
        "....KK....KK....",
        "................",
    ];
    const RICK_F1: &[&str] = &[
        "......OOOOO.....",
        ".....OOOOOOO....",
        ".....OSSSSSO....",
        ".....OSESESO....",
        "......SSSSS.....",
        "...BBBBBBBBBB...",
        "..B.WWWWWWWW.B..",
        ".S..BWWWWWWB..S.",
        "....BBBBBBBB....",
        "....BBBBBBBB....",
        "....BBBBBBBB....",
        ".....DD..DD.....",
        "....DD....DD....",
        "....DD....DD....",
        "...KK......KK...",
        "................",
    ];
    let frame_idx = (ms / 240) % 2;
    let sprite = if frame_idx == 0 { RICK_F0 } else { RICK_F1 };
    draw_halfblock_sprite(canvas, ox, oy, sprite, |c| match c {
        'O' => Some(Rgb::new(230, 115, 40)),  // ginger pompadour
        'S' => Some(Rgb::new(245, 200, 170)), // skin
        'E' => Some(Rgb::new(35, 30, 40)),    // eyes
        'B' => Some(Rgb::new(35, 45, 70)),    // trench/jacket
        'W' => Some(Rgb::new(235, 240, 250)), // white shirt
        'D' => Some(Rgb::new(45, 55, 85)),    // slacks
        'K' => Some(Rgb::new(20, 20, 25)),    // shoes
        _ => None,
    });
    canvas.draw_text(
        ox - 3,
        oy + 8,
        "NEVER GONNA GIVE YOU UP",
        Rgb::GOLD,
        Some(Rgb::new(6, 8, 16)),
        true,
    );
}

/// Bad Apple!! Actual Apple Silhouette + Stem + Leaf + Split Animation (no overused Yin-Yang!)
pub fn draw_bad_apple_apple(canvas: &mut Canvas, t: f32) {
    let cols = canvas.cols.max(1) as f32;
    let rows = canvas.rows.max(1) as f32;
    let aspect = (cols / rows) * 0.5;
    let split = ((t * 1.4).sin().max(0.0)) * 0.22;
    let rot = (t * 0.9).sin() * 0.25;
    let (cr, sr) = (rot.cos(), rot.sin());

    for y in 0..canvas.rows {
        let ny = (y as f32 / rows - 0.5) * 2.1;
        for x in 0..canvas.cols {
            let nx = (x as f32 / cols - 0.5) * 2.1 * aspect;
            // Shift left/right halves apart as apple splits
            let sx = if nx < 0.0 { nx + split } else { nx - split };
            let rx = sx * cr - ny * sr;
            let ry = sx * sr + ny * cr;

            // Apple silhouette SDF: two plump lobes + bottom taper + top stem + leaf
            let left_lobe = (rx + 0.22).powi(2) + (ry * 1.05 - 0.04).powi(2) < 0.30;
            let right_lobe = (rx - 0.22).powi(2) + (ry * 1.05 - 0.04).powi(2) < 0.30;
            let core = rx.abs() < 0.25 && ry > -0.45 && ry < 0.56;
            let notch = rx * rx + (ry + 0.56).powi(2) < 0.035;
            let stem = (rx - 0.04).abs() < 0.035 && ry > -0.78 && ry < -0.42;
            let leaf = ((rx - 0.19) * 0.8 + (ry + 0.63) * 0.6).powi(2) * 3.2
                + ((rx - 0.19) * 0.6 - (ry + 0.63) * 0.8).powi(2) * 9.0
                < 0.09;

            let in_apple = ((left_lobe || right_lobe || core) && !notch) || stem || leaf;
            let bg_white = (x + y * 0) as f32 / cols > 0.5 + (t * 2.0).sin() * 0.15;
            let pixel_white = in_apple ^ bg_white;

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
    canvas.draw_text_centered(
        (canvas.rows / 2) as isize + 5,
        "Bad Apple!! // 流れる時の中で",
        Rgb::CRIMSON,
        Some(Rgb::new(6, 6, 10)),
        true,
    );
}

/// Hollow Knight / Silksong Hornet Mask half-block sprite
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

/// Non-terminal-like floating draggable OS window with Z-drop shadow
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
    // Drop shadow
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
    // Window frame & body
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
