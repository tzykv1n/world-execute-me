use std::f32::consts::{PI, TAU};

use crate::canvas::{Canvas, Rgb};

/// Compute the center of the open stage area (clearing the left code-editor pane when visible).
#[inline]
fn focus_center(canvas: &Canvas, pane_w: usize) -> (f32, f32) {
    let x_start = pane_w as f32;
    let cx_cells = if pane_w > 0 && canvas.cols >= 92 {
        x_start + (canvas.cols as f32 - x_start) * 0.50
    } else {
        canvas.cols as f32 * 0.50
    };
    let cy_cells = if pane_w > 0 && canvas.cols < 92 {
        (canvas.rows as f32 * 0.58).max(16.0)
    } else {
        canvas.rows as f32 * 0.44
    };
    (cx_cells * 2.0, cy_cells * 4.0)
}

#[inline]
fn stage_scale(canvas: &Canvas, pane_w: usize) -> f32 {
    let avail_w = (canvas.cols.saturating_sub(pane_w) as f32) * 2.0;
    let avail_h = canvas.rows as f32 * 4.0;
    avail_h.min(avail_w * 0.85).max(24.0)
}

fn fill_ellipse(canvas: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, col: Rgb) {
    let y0 = (cy - ry).floor() as i32;
    let y1 = (cy + ry).ceil() as i32;
    let x0 = (cx - rx).floor() as i32;
    let x1 = (cx + rx).ceil() as i32;
    for y in y0..=y1 {
        let dy = (y as f32 - cy) / ry.max(0.5);
        for x in x0..=x1 {
            let dx = (x as f32 - cx) / rx.max(0.5);
            let d2 = dx * dx + dy * dy;
            if d2 <= 1.0 {
                let shade = (1.0 - d2 * 0.45).max(0.35);
                canvas.plot_px(x, y, col.scale(shade));
            }
        }
    }
}

fn draw_ellipse_outline(canvas: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, col: Rgb) {
    let steps = ((rx + ry) * 3.5).clamp(24.0, 260.0) as usize;
    for i in 0..steps {
        let a = i as f32 / steps as f32 * TAU;
        canvas.plot_px(
            (cx + a.cos() * rx).round() as i32,
            (cy + a.sin() * ry).round() as i32,
            col,
        );
    }
}

fn draw_rect_outline(canvas: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, col: Rgb) {
    canvas.draw_line(x0, y0, x1, y0, col);
    canvas.draw_line(x1, y0, x1, y1, col);
    canvas.draw_line(x1, y1, x0, y1, col);
    canvas.draw_line(x0, y1, x0, y0, col);
}

fn draw_thick_line(canvas: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, col: Rgb) {
    canvas.draw_line(x0, y0, x1, y1, col);
    canvas.draw_line(x0, y0 + 1.0, x1, y1 + 1.0, col.scale(0.8));
    canvas.draw_line(x0 + 1.0, y0, x1 + 1.0, y1, col.scale(0.6));
}

/// 00:00.00 - 00:01.33 | "Switch on the power line"
/// Industrial toggle breaker flipping ON with high-voltage surge & crackling sparks.
pub fn draw_power_switch(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w);
    let on = (frac * 2.2).clamp(0.0, 1.0);
    let left_x = pane_w as f32 * 2.0 + 4.0;
    let right_x = canvas.px_w as f32 - 4.0;
    let gap = s * 0.14;

    // Power line rail entering left and exiting right
    let rail_col = Rgb::new(70, 95, 130).lerp(Rgb::CYAN, on);
    draw_thick_line(canvas, left_x, cy, cx - gap, cy, rail_col);
    let surge_x = (cx + gap) + (right_x - (cx + gap)) * ((frac * 1.6 - 0.35).clamp(0.0, 1.0));
    if surge_x > cx + gap {
        draw_thick_line(canvas, cx + gap, cy, surge_x, cy, Rgb::GOLD.lerp(Rgb::CYAN, 0.45));
        // Traveling lightning pulse tip
        for k in 0..8 {
            let px = surge_x - k as f32 * 3.0;
            if px > cx + gap {
                let jitter = ((t * 45.0 + k as f32 * 2.1).sin()) * 3.5;
                canvas.plot_glow(px, cy + jitter, Rgb::WHITE);
            }
        }
    }
    // Terminal contacts
    fill_ellipse(canvas, cx - gap, cy, 3.0, 3.0, Rgb::GOLD);
    fill_ellipse(canvas, cx + gap, cy, 3.0, 3.0, if on > 0.7 { Rgb::MATRIX_GREEN } else { Rgb::CRIMSON });

    // Lever arm swinging down into closed ON position
    let lever_ang = -1.05 * (1.0 - on);
    let lx = (cx - gap) + lever_ang.cos() * (gap * 2.02);
    let ly = cy + lever_ang.sin() * (gap * 2.02);
    draw_thick_line(canvas, cx - gap, cy, lx, ly, if on > 0.75 { Rgb::MATRIX_GREEN } else { Rgb::WHITE });
    fill_ellipse(canvas, lx, ly, 2.5, 2.5, Rgb::WHITE);

    // Sparks on snap
    if on > 0.45 && on < 0.98 {
        for i in 0..14 {
            let a = i as f32 * 2.39996 + t * 25.0;
            let r = 3.0 + ((t * 30.0 + i as f32).sin() * 0.5 + 0.5) * 14.0;
            canvas.draw_line(cx + gap, cy, cx + gap + a.cos() * r, cy + a.sin() * r, Rgb::GOLD);
        }
    }

    // Breaker housing outline
    draw_rect_outline(canvas, cx - gap - 10.0, cy - s * 0.24, cx + gap + 10.0, cy + s * 0.14, Rgb::CYAN.scale(0.55));
}

/// 00:01.33 - 00:03.58 | "Remember to put on protection"
/// Layered hexagonal A.T. Field / firewall shield snapping shut around core `me` + padlock.
pub fn draw_protection_shield(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w);
    let snap = (frac * 1.6).clamp(0.0, 1.0);

    // 3 concentric hexagonal shields locking around center
    for layer in 0..3 {
        let r = s * (0.14 + layer as f32 * 0.10) * (1.45 - 0.45 * snap);
        let rot = t * (0.45 - layer as f32 * 0.15) + layer as f32 * 0.2;
        let col = if layer == 0 {
            Rgb::CYAN
        } else if layer == 1 {
            Rgb::GOLD.scale(0.85)
        } else {
            Rgb::MATRIX_GREEN.scale(0.65)
        };
        let mut pts = [(0.0f32, 0.0f32); 6];
        for i in 0..6 {
            let a = rot + i as f32 * (TAU / 6.0);
            pts[i] = (cx + a.cos() * r * 1.15, cy + a.sin() * r);
        }
        for i in 0..6 {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[(i + 1) % 6];
            draw_thick_line(canvas, x0, y0, x1, y1, col);
        }
    }

    // Crisp padlock icon at core
    let lw = s * 0.08;
    let lh = s * 0.07;
    draw_rect_outline(canvas, cx - lw, cy - lh * 0.2, cx + lw, cy + lh, Rgb::WHITE);
    fill_ellipse(canvas, cx, cy + lh * 0.35, 1.8, 1.8, Rgb::GOLD);
    for i in 0..=18 {
        let a = PI + (i as f32 / 18.0) * PI;
        canvas.plot_glow(cx + a.cos() * lw * 0.65, cy - lh * 0.2 + a.sin() * lh * 0.85, Rgb::CYAN);
    }
}

/// 00:03.58 - 00:05.16 | "Lay down your pieces"
/// Perspective chessboard assembling with silhouette pieces dropping onto squares.
pub fn draw_chess_pieces(canvas: &mut Canvas, pane_w: usize, _t: f32, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w);
    let top_y = cy - s * 0.08;
    let bot_y = cy + s * 0.30;
    let top_w = s * 0.38;
    let bot_w = s * 0.78;
    let rows = 5usize;
    let cols = 6usize;

    // Perspective grid
    for r in 0..=rows {
        let v = r as f32 / rows as f32;
        let p = v * v;
        let y = top_y + (bot_y - top_y) * p;
        let hw = top_w + (bot_w - top_w) * p;
        canvas.draw_line(cx - hw, y, cx + hw, y, Rgb::CYAN.scale(0.35 + 0.3 * v));
    }
    for c in 0..=cols {
        let u = (c as f32 / cols as f32) * 2.0 - 1.0;
        canvas.draw_line(cx + u * top_w, top_y, cx + u * bot_w, bot_y, Rgb::CYAN.scale(0.45));
    }

    // 6 pieces dropping onto squares sequentially
    let placements: &[(f32, f32, bool, Rgb)] = &[
        (-0.65, 0.25, true, Rgb::CYAN),
        (-0.20, 0.55, false, Rgb::WHITE),
        (0.20, 0.25, true, Rgb::CRIMSON),
        (0.62, 0.55, false, Rgb::GOLD),
        (-0.42, 0.80, false, Rgb::CYAN),
        (0.42, 0.80, true, Rgb::CRIMSON),
    ];
    for (i, &(u, v, is_tall, col)) in placements.iter().enumerate() {
        let appear = ((frac * 6.5) - i as f32 * 0.85).clamp(0.0, 1.0);
        if appear <= 0.01 {
            continue;
        }
        let p = v * v;
        let base_y = top_y + (bot_y - top_y) * p;
        let hw = top_w + (bot_w - top_w) * p;
        let px = cx + u * hw;
        let drop_off = (1.0 - appear) * (1.0 - appear) * s * 0.32;
        let py = base_y - drop_off;
        let h = if is_tall { s * 0.14 } else { s * 0.095 };
        // Base disc + stem + crown/head
        fill_ellipse(canvas, px, py, 4.2, 1.6, col);
        canvas.draw_line(px - 2.2, py, px - 1.2, py - h * 0.72, col);
        canvas.draw_line(px + 2.2, py, px + 1.2, py - h * 0.72, col);
        fill_ellipse(canvas, px, py - h * 0.82, if is_tall { 2.6 } else { 2.2 }, if is_tall { 2.6 } else { 2.2 }, col.lerp(Rgb::WHITE, 0.4));
        if is_tall {
            canvas.draw_line(px, py - h - 2.0, px, py - h + 2.0, Rgb::WHITE);
            canvas.draw_line(px - 2.0, py - h, px + 2.0, py - h, Rgb::WHITE);
        }
    }
}

/// 00:05.16 - 00:07.19 | "And let's begin object creation"
/// Materializing UML/OOP blueprint object box (`new Lovable()`) with live field instantiation.
pub fn draw_object_creation(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let cells_x = (cx / 2.0) as isize;
    let cells_y = (cy / 4.0) as isize;
    let w = 28isize.min((canvas.cols.saturating_sub(pane_w + 6)) as isize).max(20);
    let x0 = cells_x - w / 2;
    let y0 = cells_y - 4;
    let grow = (frac * 1.4).clamp(0.0, 1.0);

    // Expanding wireframe halo around object box
    let halo = 2.0 + (1.0 - grow) * 18.0;
    draw_rect_outline(
        canvas,
        x0 as f32 * 2.0 - halo,
        y0 as f32 * 4.0 - halo,
        (x0 + w) as f32 * 2.0 + halo,
        (y0 + 7) as f32 * 4.0 + halo,
        Rgb::CYAN.scale(0.55),
    );

    let bg = Rgb::new(5, 10, 22);
    let border = Rgb::CYAN.lerp(Rgb::MATRIX_GREEN, (t * 0.8).sin() * 0.5 + 0.5);
    let lines: &[(&str, f32)] = &[
        ("┌─ class Lovable ─────────┐", 0.05),
        ("│ + id     : 0xCAFEBABE   │", 0.22),
        ("│ + alive  : true         │", 0.38),
        ("│ + dim    : R4           │", 0.52),
        ("│ + world  : *mut World   │", 0.66),
        ("│ + exec() : !            │", 0.78),
        ("└─────────────────────────┘", 0.10),
    ];
    for (i, &(ln, th)) in lines.iter().enumerate() {
        if grow >= th {
            let fg = if i == 0 || i == 6 { border } else { Rgb::WHITE };
            canvas.draw_text(x0, y0 + i as isize, ln, fg, Some(bg), i == 0);
        }
    }
    // Orbiting pointer node spawning into existence
    let ang = t * 2.4;
    canvas.plot_glow(cx + ang.cos() * (w as f32 + 12.0), cy + ang.sin() * 18.0, Rgb::GOLD);
}

/// 00:07.19 - 00:09.75 | "Fill in my data parameters"
/// Crisp parameter sliders/gauges filling sequentially toward target calibration values.
pub fn draw_parameter_bars(canvas: &mut Canvas, pane_w: usize, _t: f32, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let cells_x = (cx / 2.0) as isize;
    let cells_y = (cy / 4.0) as isize;
    let bar_w = 20usize.min(canvas.cols.saturating_sub(pane_w + 18)).max(10);
    let params: &[(&str, f32, Rgb)] = &[
        ("HP  ", 1.00, Rgb::MATRIX_GREEN),
        ("IQ  ", 0.94, Rgb::CYAN),
        ("EQ  ", 0.88, Rgb::GOLD),
        ("MASS", 0.62, Rgb::VIOLET),
        ("SYNC", 1.00, Rgb::CYAN),
        ("LOVE", 0.99, Rgb::CRIMSON),
    ];
    let total_w = 5 + bar_w + 5;
    let x0 = cells_x - total_w as isize / 2;
    let y0 = cells_y - (params.len() as isize / 2);
    let bg = Rgb::new(4, 8, 18);

    for (i, &(name, target, col)) in params.iter().enumerate() {
        let local = ((frac * 1.45) - i as f32 * 0.08).clamp(0.0, 1.0);
        let val = target * local;
        let fill = (val * bar_w as f32).round() as usize;
        let bar = format!("{}{}", "█".repeat(fill), "░".repeat(bar_w.saturating_sub(fill)));
        let pct = format!(" {:3}%", (val * 100.0).round() as u32);
        let y = y0 + i as isize;
        canvas.draw_text(x0, y, name, Rgb::WHITE, Some(bg), true);
        canvas.draw_text(x0 + 4, y, &bar, col, Some(bg), false);
        canvas.draw_text(x0 + 4 + bar_w as isize, y, &pct, Rgb::GOLD, Some(bg), true);
    }
}

/// 00:10.90 - 00:14.78 | "Set up our new world / begin the simulation"
/// Rotating 3D wireframe globe assembling meridians/parallels and lighting up with sim nodes.
pub fn draw_wireframe_globe(canvas: &mut Canvas, pane_w: usize, t: f32, build_frac: f32, sim_lit: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let r = stage_scale(canvas, pane_w) * 0.36;
    let rot_y = t * 0.75;
    let tilt = 0.34f32;
    let (st, ct) = tilt.sin_cos();

    let proj = |lat: f32, lon: f32| -> (f32, f32, f32) {
        let x0 = lat.cos() * (lon + rot_y).sin();
        let y0 = lat.sin();
        let z0 = lat.cos() * (lon + rot_y).cos();
        let y1 = y0 * ct - z0 * st;
        let z1 = y0 * st + z0 * ct;
        (cx + x0 * r * 1.12, cy - y1 * r, z1)
    };

    // Latitude rings
    let max_lat_rings = ((build_frac * 7.0).ceil() as usize).clamp(1, 7);
    for li in 0..max_lat_rings {
        let lat = -1.2 + (li as f32 / 6.0) * 2.4;
        for s in 0..48 {
            let lon = s as f32 / 48.0 * TAU;
            let (px, py, pz) = proj(lat, lon);
            let col = if pz >= 0.0 {
                Rgb::CYAN.lerp(Rgb::MATRIX_GREEN, sim_lit * 0.5)
            } else {
                Rgb::new(22, 48, 72)
            };
            canvas.plot_px(px.round() as i32, py.round() as i32, col);
        }
    }

    // Longitude meridians
    let max_lon = ((build_frac * 8.0).ceil() as usize).clamp(1, 8);
    for mi in 0..max_lon {
        let lon = mi as f32 / 8.0 * TAU;
        for s in 0..40 {
            let lat = -PI * 0.5 + (s as f32 / 39.0) * PI;
            let (px, py, pz) = proj(lat, lon);
            let col = if pz >= 0.0 {
                Rgb::CYAN.lerp(Rgb::GOLD, sim_lit * 0.4)
            } else {
                Rgb::new(20, 42, 65)
            };
            canvas.plot_px(px.round() as i32, py.round() as i32, col);
        }
    }

    // Glowing simulation nodes igniting on globe surface
    if sim_lit > 0.05 {
        for i in 0..16 {
            let lat = ((i as f32 * 1.37).sin()) * 1.1;
            let lon = i as f32 * 2.39996;
            let (px, py, pz) = proj(lat, lon);
            if pz > 0.05 {
                canvas.plot_glow(px, py, Rgb::GOLD.lerp(Rgb::WHITE, (t * 4.0 + i as f32).sin() * 0.5 + 0.5));
            }
        }
    }
}

/// 00:29.28 - 00:30.89 | "If I'm a set of points"
/// Clean glowing point-cloud constellation (literally a set of points).
pub fn draw_point_cloud(canvas: &mut Canvas, pane_w: usize, t: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * 0.44;
    for i in 0..110 {
        let fi = i as f32;
        let a = fi * 2.39996 + t * 0.25;
        let rad = ((fi + 0.5) / 110.0).sqrt() * s;
        let px = cx + a.cos() * rad * 1.25 + (t * 1.3 + fi * 0.4).sin() * 2.5;
        let py = cy + a.sin() * rad * 0.88 + (t * 1.1 + fi * 0.6).cos() * 2.5;
        let col = if i % 4 == 0 {
            Rgb::WHITE
        } else if i % 2 == 0 {
            Rgb::CYAN
        } else {
            Rgb::VIOLET
        };
        canvas.plot_glow(px, py, col);
    }
}

/// 00:30.89 - 00:33.01 | "Then I will give you my dimension"
/// Literally extrudes 0D point -> 1D segment -> 2D square -> 3D cube -> 4D tesseract!
pub fn draw_dim_morph(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * 0.24;
    let stage = (frac * 4.0).clamp(0.0, 3.99);
    let a = t * 0.9;
    let b = t * 0.6;
    let (sa, ca) = a.sin_cos();
    let (sb, cb) = b.sin_cos();

    let proj4 = |v: [f32; 4]| -> (f32, f32) {
        // Rotate XW and YZ
        let x1 = v[0] * ca - v[3] * sa;
        let w1 = v[0] * sa + v[3] * ca;
        let y1 = v[1] * cb - v[2] * sb;
        let z1 = v[1] * sb + v[2] * cb;
        let p4 = 1.0 / (2.6 - w1 * 0.65);
        let p3 = 1.0 / (2.8 - z1 * p4 * 0.7);
        (cx + x1 * p4 * p3 * s * 4.8, cy + y1 * p4 * p3 * s * 4.2)
    };

    let d1 = (stage).clamp(0.0, 1.0);
    let d2 = (stage - 1.0).clamp(0.0, 1.0);
    let d3 = (stage - 2.0).clamp(0.0, 1.0);
    let d4 = (stage - 3.0).clamp(0.0, 1.0);

    let mut verts = [[0.0f32; 4]; 16];
    for (i, v) in verts.iter_mut().enumerate() {
        v[0] = (if i & 1 != 0 { 1.0 } else { -1.0 }) * d1;
        v[1] = (if i & 2 != 0 { 1.0 } else { -1.0 }) * d2;
        v[2] = (if i & 4 != 0 { 1.0 } else { -1.0 }) * d3;
        v[3] = (if i & 8 != 0 { 1.0 } else { -1.0 }) * d4;
    }
    let pts: Vec<(f32, f32)> = verts.iter().map(|&v| proj4(v)).collect();

    for i in 0..16 {
        for bit in 0..4 {
            let j = i ^ (1 << bit);
            if j > i {
                let active = match bit {
                    0 => d1,
                    1 => d2,
                    2 => d3,
                    _ => d4,
                };
                if active > 0.02 {
                    let col = match bit {
                        0 => Rgb::CYAN,
                        1 => Rgb::WHITE,
                        2 => Rgb::VIOLET,
                        _ => Rgb::GOLD,
                    };
                    draw_thick_line(canvas, pts[i].0, pts[i].1, pts[j].0, pts[j].1, col);
                }
            }
        }
        canvas.plot_glow(pts[i].0, pts[i].1, Rgb::WHITE);
    }
}

/// 00:33.01 - 00:36.77 | "If I'm a circle / Then I will give you my circumference"
/// Razor-crisp circle with radius vector `r`, then literally UNROLLING its circumference `2πr`!
pub fn draw_circle_unroll(canvas: &mut Canvas, pane_w: usize, t: f32, unroll: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let r = stage_scale(canvas, pane_w) * 0.25;
    let base_y = cy + r * 0.85;
    let circ = TAU * r;
    let start_x = cx - circ * 0.42;

    if unroll <= 0.02 {
        // Pure circle + rotating radius vector
        draw_ellipse_outline(canvas, cx, cy, r, r, Rgb::CYAN);
        draw_ellipse_outline(canvas, cx, cy, r + 1.0, r + 1.0, Rgb::CYAN.scale(0.45));
        let ang = t * 2.1;
        let rx = cx + ang.cos() * r;
        let ry = cy + ang.sin() * r;
        draw_thick_line(canvas, cx, cy, rx, ry, Rgb::GOLD);
        fill_ellipse(canvas, cx, cy, 2.0, 2.0, Rgb::WHITE);
        fill_ellipse(canvas, rx, ry, 2.2, 2.2, Rgb::CRIMSON);
    } else {
        let u = unroll.clamp(0.0, 1.0);
        // Rolling wheel moving rightward along the baseline
        let roll_x = start_x + u * circ * 0.84;
        let roll_cy = base_y - r;
        draw_ellipse_outline(canvas, roll_x, roll_cy, r, r, Rgb::CYAN.scale(0.75));
        let ang = PI * 0.5 + u * TAU;
        draw_thick_line(canvas, roll_x, roll_cy, roll_x + ang.cos() * r, roll_cy + ang.sin() * r, Rgb::GOLD);

        // Unrolled glowing circumference segment laid flat along the floor!
        draw_thick_line(canvas, start_x, base_y, roll_x, base_y, Rgb::CRIMSON);
        // Remaining curled arc
        let steps = 80usize;
        for i in 0..steps {
            let f = i as f32 / steps as f32;
            if f >= u {
                let a = PI * 0.5 + (f - u) * TAU;
                canvas.plot_glow(roll_x + a.cos() * r, roll_cy + a.sin() * r, Rgb::CYAN);
            }
        }
        // Subtle baseline tick markers
        canvas.draw_line(start_x, base_y - 3.0, start_x, base_y + 3.0, Rgb::WHITE);
        canvas.draw_line(start_x + circ * 0.84, base_y - 3.0, start_x + circ * 0.84, base_y + 3.0, Rgb::WHITE);
    }
}

/// 00:36.77 - 00:40.36 | "If I'm a sine wave / Then you can sit on all my tangents"
/// Unit circle phasor feeding pure `sin(x)` + rocking tangent lines with a rider dot!
pub fn draw_phasor_sine_tangent(canvas: &mut Canvas, pane_w: usize, t: f32, show_tangents: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let amp = stage_scale(canvas, pane_w) * 0.24;
    let x0 = pane_w as f32 * 2.0 + 18.0;
    let x1 = canvas.px_w as f32 - 8.0;
    let ph_cx = x0 + amp * 0.85;
    let wave_x0 = ph_cx + amp * 1.4;
    let wave_w = (x1 - wave_x0).max(20.0);

    // Axis
    canvas.draw_line(wave_x0 - 4.0, cy, x1, cy, Rgb::new(45, 70, 95));

    // Unit circle phasor on left feeding the wave
    draw_ellipse_outline(canvas, ph_cx, cy, amp * 0.72, amp * 0.72, Rgb::CYAN.scale(0.65));
    let phase = t * 2.8;
    let px = ph_cx + phase.cos() * amp * 0.72;
    let py = cy - phase.sin() * amp * 0.72;
    draw_thick_line(canvas, ph_cx, cy, px, py, Rgb::GOLD);
    canvas.draw_line(px, py, wave_x0, py, Rgb::WHITE.scale(0.4));
    fill_ellipse(canvas, px, py, 2.0, 2.0, Rgb::GOLD);

    // Pure sine wave
    let k = 0.065f32;
    let mut prev = (wave_x0, py);
    let steps = 120usize;
    for i in 1..=steps {
        let wx = wave_x0 + (i as f32 / steps as f32) * wave_w;
        let arg = phase - (wx - wave_x0) * k;
        let wy = cy - arg.sin() * amp * 0.72;
        draw_thick_line(canvas, prev.0, prev.1, wx, wy, Rgb::CYAN);
        prev = (wx, wy);
    }

    if show_tangents {
        // 3 sliding tangent lines rocking smoothly on the sine curve!
        for ti in 0..3 {
            let u = ((t * 0.28 + ti as f32 * 0.33) % 1.0).clamp(0.08, 0.92);
            let wx = wave_x0 + u * wave_w;
            let arg = phase - (wx - wave_x0) * k;
            let wy = cy - arg.sin() * amp * 0.72;
            let slope = arg.cos() * amp * 0.72 * k;
            let span = 18.0;
            let col = if ti == 1 { Rgb::GOLD } else { Rgb::CRIMSON };
            draw_thick_line(canvas, wx - span, wy - slope * span, wx + span, wy + slope * span, col);
            // Rider marker "sitting" on the tangent!
            fill_ellipse(canvas, wx, wy - 2.5, 2.2, 2.2, Rgb::WHITE);
        }
    }
    let _ = cx;
}

/// 00:40.36 - 00:44.04 | "If I approach infinity / Then you can be my limitations"
/// Asymptotic curve `1/x` racing to infinity + glowing lemniscate `∞` + clamping `ε` limit walls!
pub fn draw_infinity_asymptote(canvas: &mut Canvas, pane_w: usize, t: f32, show_limits: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w);

    // Lemniscate of Bernoulli (`∞`)
    let rx = s * 0.38;
    let ry = s * 0.24;
    for i in 0..180 {
        let a = i as f32 / 180.0 * TAU;
        let denom = 1.0 + a.sin() * a.sin();
        let x = cx + (a.cos() / denom) * rx;
        let y = cy + (a.sin() * a.cos() / denom) * ry * 1.45;
        let glow = ((i as f32 / 180.0 - (t * 0.65).fract()).abs().min(1.0) * 6.0).max(0.25);
        let col = if glow < 0.8 { Rgb::WHITE } else { Rgb::CYAN.lerp(Rgb::VIOLET, (a * 2.0).sin() * 0.5 + 0.5) };
        canvas.plot_glow(x, y, col);
    }

    // Asymptotic curve `1/(x)`
    for sign in [-1.0f32, 1.0] {
        for i in 4..70 {
            let dx = i as f32 * 1.6 * sign;
            let dy = (420.0 / dx) * sign.signum();
            let px = cx + dx;
            let py = cy - dy;
            if py > 4.0 && py < canvas.px_h as f32 - 4.0 {
                canvas.plot_px(px.round() as i32, py.round() as i32, Rgb::GOLD.scale(0.8));
            }
        }
    }

    if show_limits {
        // Vertical asymptote + clamping horizontal `ε` limit bars!
        let clamp = (t * 1.3).sin().abs() * 14.0 + 16.0;
        let x0 = pane_w as f32 * 2.0 + 8.0;
        let x1 = canvas.px_w as f32 - 8.0;
        draw_thick_line(canvas, x0, cy - clamp, x1, cy - clamp, Rgb::CRIMSON);
        draw_thick_line(canvas, x0, cy + clamp, x1, cy + clamp, Rgb::CRIMSON);
        // Dashed vertical asymptote
        let mut y = 6.0;
        while y < canvas.px_h as f32 - 6.0 {
            canvas.draw_line(cx, y, cx, y + 4.0, Rgb::WHITE.scale(0.65));
            y += 9.0;
        }
    }
}

/// 00:44.04 - 00:47.27 | "Switch my current / To AC, to DC"
/// Live oscilloscope cleanly switching between alternating AC sine wave (`~`) and flat DC line (`⎓`).
pub fn draw_ac_dc_switch(canvas: &mut Canvas, pane_w: usize, t: f32, is_dc: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let x0 = pane_w as f32 * 2.0 + 12.0;
    let x1 = canvas.px_w as f32 - 12.0;
    let amp = stage_scale(canvas, pane_w) * 0.24;

    // Frame + center ground line
    draw_rect_outline(canvas, x0, cy - amp - 6.0, x1, cy + amp + 6.0, Rgb::CYAN.scale(0.4));
    canvas.draw_line(x0, cy, x1, cy, Rgb::new(40, 60, 85));

    if !is_dc {
        // Alternating Current (AC) vivid gold oscillating wave
        let mut prev = (x0 + 2.0, cy);
        for i in 1..=140 {
            let u = i as f32 / 140.0;
            let px = x0 + 2.0 + u * (x1 - x0 - 4.0);
            let py = cy - (u * TAU * 4.0 - t * 9.0).sin() * amp * 0.78;
            draw_thick_line(canvas, prev.0, prev.1, px, py, Rgb::GOLD);
            prev = (px, py);
        }
        canvas.draw_text((cx / 2.0) as isize - 4, (cy / 4.0 - amp / 4.0) as isize - 1, " AC  ~ ", Rgb::GOLD, Some(Rgb::new(10, 12, 22)), true);
    } else {
        // Direct Current (DC) blazing flat cyan rail + dashed bottom reference
        let dc_y = cy - amp * 0.48;
        draw_thick_line(canvas, x0 + 2.0, dc_y, x1 - 2.0, dc_y, Rgb::CYAN);
        draw_thick_line(canvas, x0 + 2.0, dc_y + 1.0, x1 - 2.0, dc_y + 1.0, Rgb::WHITE);
        let mut dx = x0 + 4.0;
        while dx < x1 - 8.0 {
            canvas.draw_line(dx, dc_y + 7.0, dx + 6.0, dc_y + 7.0, Rgb::CYAN.scale(0.65));
            dx += 11.0;
        }
        canvas.draw_text((cx / 2.0) as isize - 4, (cy / 4.0 - amp / 4.0) as isize - 1, " DC  ⎓ ", Rgb::CYAN, Some(Rgb::new(10, 12, 22)), true);
    }
}

/// 00:47.27 - 00:49.11 | "And then blind my vision"
/// Crisp glowing eye struck by clamping blackout shutter bars / flashout!
pub fn draw_blinded_eye(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let rx = stage_scale(canvas, pane_w) * 0.42;
    let ry = rx * 0.42 * (1.0 - (frac * 1.15).clamp(0.0, 0.92));

    // Upper & lower eyelids closing
    for i in 0..=80 {
        let u = (i as f32 / 80.0) * 2.0 - 1.0;
        let x = cx + u * rx;
        let curve = (1.0 - u * u).max(0.0).sqrt() * ry;
        canvas.plot_glow(x, cy - curve, Rgb::WHITE);
        canvas.plot_glow(x, cy + curve, Rgb::WHITE);
    }
    if ry > 3.5 {
        let ir = ry * 0.72;
        draw_ellipse_outline(canvas, cx, cy, ir, ir, Rgb::CYAN);
        fill_ellipse(canvas, cx, cy, ir * 0.4, ir * 0.4, Rgb::CRIMSON);
    }
    // Blinding horizontal flash beam slicing across eye!
    if frac > 0.3 {
        let beam = ((frac - 0.3) * 1.5).clamp(0.0, 1.0);
        let half = rx * 1.35 * beam;
        draw_thick_line(canvas, cx - half, cy, cx + half, cy, Rgb::WHITE);
        if beam > 0.6 {
            let jitter = (t * 40.0).sin() * 2.0;
            canvas.draw_line(cx - half, cy + jitter, cx + half, cy - jitter, Rgb::GOLD);
        }
    }
}

/// 00:49.11 - 00:50.95 | "So dizzy, so dizzy"
/// Hypnotic spinning Archimedean spiral vortex with double-vision offset echo!
pub fn draw_dizzy_spiral(canvas: &mut Canvas, pane_w: usize, t: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let max_r = stage_scale(canvas, pane_w) * 0.46;
    for echo in 0..2 {
        let off_x = if echo == 0 { (t * 7.0).cos() * 4.0 } else { -(t * 7.0).cos() * 4.0 };
        let off_y = if echo == 0 { (t * 5.0).sin() * 2.5 } else { -(t * 5.0).sin() * 2.5 };
        let base_col = if echo == 0 { Rgb::CYAN } else { Rgb::CRIMSON };
        for arm in 0..3 {
            let mut prev = (cx + off_x, cy + off_y);
            for k in 1..110 {
                let u = k as f32 / 110.0;
                let th = u * TAU * 3.0 - t * 6.5 + arm as f32 * (TAU / 3.0);
                let r = u * max_r;
                let px = cx + off_x + th.cos() * r * 1.1;
                let py = cy + off_y + th.sin() * r * 0.85;
                canvas.draw_line(prev.0, prev.1, px, py, base_col.scale(0.35 + 0.65 * u));
                prev = (px, py);
            }
        }
    }
}

/// 00:54.74 - 00:58.65 | "And we can unite / So deeply, so deeply"
/// Two orbs (`me` cyan + `you` crimson) spiraling inward to merge -> deepening double helix!
pub fn draw_union_orbits(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32, helix: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w);
    if !helix {
        let rad = s * 0.30 * (1.0 - frac * 0.78).max(0.05);
        let ang = t * (3.0 + frac * 5.0);
        let x1 = cx + ang.cos() * rad * 1.15;
        let y1 = cy + ang.sin() * rad * 0.85;
        let x2 = cx - ang.cos() * rad * 1.15;
        let y2 = cy - ang.sin() * rad * 0.85;
        draw_ellipse_outline(canvas, cx, cy, rad * 1.15, rad * 0.85, Rgb::GOLD.scale(0.35));
        fill_ellipse(canvas, x1, y1, 5.0 + frac * 2.0, 5.0 + frac * 2.0, Rgb::CYAN);
        fill_ellipse(canvas, x2, y2, 5.0 + frac * 2.0, 5.0 + frac * 2.0, Rgb::CRIMSON);
        if frac > 0.7 {
            draw_ellipse_outline(canvas, cx, cy, (frac - 0.7) * s * 0.7, (frac - 0.7) * s * 0.55, Rgb::WHITE);
        }
    } else {
        // Intertwining double helix pulsing deeply
        let x0 = pane_w as f32 * 2.0 + 12.0;
        let x1 = canvas.px_w as f32 - 12.0;
        let amp = s * 0.23;
        let w = (x1 - x0).max(20.0);
        for i in 0..110 {
            let u = i as f32 / 110.0;
            let px = x0 + u * w;
            let a = u * TAU * 2.4 - t * 4.5;
            let y1 = cy + a.sin() * amp;
            let y2 = cy - a.sin() * amp;
            canvas.plot_glow(px, y1, Rgb::CYAN);
            canvas.plot_glow(px, y2, Rgb::CRIMSON);
            if i % 8 == 0 {
                canvas.draw_line(px, y1, px, y2, Rgb::GOLD.scale(0.65));
            }
        }
        fill_ellipse(canvas, cx, cy, 4.5 + (t * 8.0).sin().abs() * 3.0, 4.5 + (t * 8.0).sin().abs() * 3.0, Rgb::WHITE);
    }
}

/// 00:58.65 - 01:06.17 | "Give you all the stimulations / Be your only satisfaction"
/// Firing neural synapse web & glowing satisfaction gauge hitting 100%.
pub fn draw_synapse_gauge(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32, satisfaction: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let r = stage_scale(canvas, pane_w) * 0.28;
    // Firing synapse nodes around ring
    let n = 10usize;
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU + t * 0.45;
        let rr = r * (0.9 + 0.15 * (t * 4.0 + i as f32).sin());
        pts.push((cx + a.cos() * rr * 1.15, cy + a.sin() * rr));
    }
    for i in 0..n {
        let j = (i + 3) % n;
        let fire = ((t * 6.0 + i as f32 * 0.8).sin() * 0.5 + 0.5).powf(2.0);
        canvas.draw_line(pts[i].0, pts[i].1, pts[j].0, pts[j].1, Rgb::CYAN.lerp(Rgb::CRIMSON, fire).scale(0.4 + 0.6 * fire));
        fill_ellipse(canvas, pts[i].0, pts[i].1, 2.2 + fire * 1.5, 2.2 + fire * 1.5, Rgb::GOLD.lerp(Rgb::WHITE, fire));
    }
    if satisfaction {
        let arc_end = (0.35 + frac * 0.65).clamp(0.0, 1.0) * TAU;
        let steps = 90usize;
        for s in 0..steps {
            let a = -PI * 0.5 + (s as f32 / steps as f32) * arc_end;
            canvas.plot_glow(cx + a.cos() * r * 0.62, cy + a.sin() * r * 0.56, Rgb::GOLD);
        }
    }
}

/// 01:06.17 - 01:07.99 | "If I can make you happy"
/// Warm bright glowing smiling pulse silhouette right before Bad Apple!! hits on "execution"!
pub fn draw_happy_face_pulse(canvas: &mut Canvas, pane_w: usize, t: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let r = stage_scale(canvas, pane_w) * 0.28 + (t * 9.0).sin() * 1.5;
    draw_ellipse_outline(canvas, cx, cy, r * 1.08, r, Rgb::GOLD);
    draw_ellipse_outline(canvas, cx, cy, r * 1.08 + 1.5, r + 1.5, Rgb::CYAN.scale(0.55));
    // Eyes
    fill_ellipse(canvas, cx - r * 0.36, cy - r * 0.22, 3.0, 3.6, Rgb::WHITE);
    fill_ellipse(canvas, cx + r * 0.36, cy - r * 0.22, 3.0, 3.6, Rgb::WHITE);
    // Bright smile arc
    for i in 0..=40 {
        let a = 0.25 + (i as f32 / 40.0) * (PI - 0.5);
        canvas.plot_glow(cx + a.cos() * r * 0.52, cy + r * 0.08 + a.sin() * r * 0.42, Rgb::GOLD);
    }
}

/// 01:10.02 - 01:13.53 | "Though we are trapped in this strange, strange simulation"
/// Isometric wireframe cage closing around two glowing orbs (`me` + `you`).
pub fn draw_simulation_cage(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * (0.42 - frac * 0.08);
    let a = t * 0.45;
    let (sa, ca) = a.sin_cos();
    let mut pts = [(0.0f32, 0.0f32); 8];
    for i in 0..8 {
        let x0 = if i & 1 != 0 { 1.0 } else { -1.0 };
        let y0 = if i & 2 != 0 { 1.0 } else { -1.0 };
        let z0 = if i & 4 != 0 { 1.0 } else { -1.0 };
        let rx = x0 * ca - z0 * sa;
        let rz = x0 * sa + z0 * ca;
        let p = 1.0 / (3.0 - rz * 0.6);
        pts[i] = (cx + rx * s * p * 2.2, cy + y0 * s * p * 1.9);
    }
    for i in 0..8 {
        for bit in 0..3 {
            let j = i ^ (1 << bit);
            if j > i {
                draw_thick_line(canvas, pts[i].0, pts[i].1, pts[j].0, pts[j].1, Rgb::new(140, 160, 200));
            }
        }
    }
    // Two trapped glowing cores orbiting inside the cube
    fill_ellipse(canvas, cx - 8.0 + (t * 2.0).sin() * 3.0, cy + (t * 2.5).cos() * 2.0, 3.0, 3.0, Rgb::CYAN);
    fill_ellipse(canvas, cx + 8.0 - (t * 2.0).sin() * 3.0, cy - (t * 2.5).cos() * 2.0, 3.0, 3.0, Rgb::CRIMSON);
}

/// 01:13.53 - 01:17.16 | "If I'm an eggplant / Then I will give you my nutrients"
/// Recognizable shaded 2x4 Braille eggplant + green calyx + rising nutrient orbs!
pub fn draw_eggplant_braille(canvas: &mut Canvas, pane_w: usize, t: f32, show_nutrients: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * 0.30;
    let bob = (t * 2.8).sin() * 2.0;

    // Eggplant pear-shaped violet body (stacked shaded ellipses)
    for k in 0..16 {
        let u = k as f32 / 15.0; // 0=top stem base, 1=rounded bottom
        let y = cy - s * 0.72 + u * s * 1.48 + bob;
        let rx = s * (0.20 + 0.44 * u.powf(0.68) * (1.0 - 0.12 * u * u));
        let col = Rgb::new(72, 22, 128).lerp(Rgb::new(186, 85, 255), 0.3 + 0.45 * (1.0 - u));
        fill_ellipse(canvas, cx - (u - 0.5) * 4.0, y, rx, s * 0.14, col);
        // Glossy specular streak
        canvas.plot_glow(cx - rx * 0.42, y - 1.0, Rgb::new(235, 195, 255));
    }
    // Green calyx cap + curved stem
    fill_ellipse(canvas, cx + 2.0, cy - s * 0.76 + bob, s * 0.28, s * 0.12, Rgb::MATRIX_GREEN.scale(0.8));
    draw_thick_line(canvas, cx + 2.0, cy - s * 0.80 + bob, cx + 7.0, cy - s * 1.06 + bob, Rgb::new(40, 180, 60));

    if show_nutrients {
        let labels = ["K+", "Mg", "B6", "C6H6O"];
        for (i, lbl) in labels.iter().enumerate() {
            let phase = (t * 0.65 + i as f32 * 0.25) % 1.0;
            let px = cx + (i as f32 - 1.5) * (s * 0.65);
            let py = cy + s * 0.2 - phase * s * 1.4;
            canvas.plot_glow(px, py, Rgb::MATRIX_GREEN);
            canvas.draw_text((px / 2.0) as isize - 1, (py / 4.0) as isize, lbl, Rgb::GOLD, Some(Rgb::new(4, 10, 14)), true);
        }
    }
}

/// 01:17.16 - 01:20.93 | "If I'm a tomato / Then I will give you antioxidants"
/// Glossy shaded red Braille tomato + green star calyx + protective antioxidant hex shields!
pub fn draw_tomato_braille(canvas: &mut Canvas, pane_w: usize, t: f32, show_anti: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * 0.28;
    let bob = (t * 2.8).sin() * 2.0;

    fill_ellipse(canvas, cx, cy + bob, s * 0.88, s * 0.72, Rgb::new(225, 32, 48));
    // Specular shine
    fill_ellipse(canvas, cx - s * 0.34, cy - s * 0.26 + bob, s * 0.22, s * 0.14, Rgb::new(255, 165, 155));
    // Green calyx star leaves
    for leaf in 0..5 {
        let a = leaf as f32 / 5.0 * TAU + 0.2;
        draw_thick_line(
            canvas,
            cx,
            cy - s * 0.68 + bob,
            cx + a.cos() * s * 0.42,
            cy - s * 0.68 + a.sin() * s * 0.18 + bob,
            Rgb::MATRIX_GREEN,
        );
    }
    draw_thick_line(canvas, cx, cy - s * 0.68 + bob, cx + 2.0, cy - s * 0.96 + bob, Rgb::new(45, 200, 65));

    if show_anti {
        // Protective orbiting antioxidant hex ring (lycopene shield)
        for i in 0..6 {
            let a = t * 1.4 + i as f32 * (TAU / 6.0);
            let hx = cx + a.cos() * s * 1.25;
            let hy = cy + a.sin() * s * 0.95;
            fill_ellipse(canvas, hx, hy, 2.5, 2.5, Rgb::GOLD);
            let na = t * 1.4 + (i + 1) as f32 * (TAU / 6.0);
            canvas.draw_line(hx, hy, cx + na.cos() * s * 1.25, cy + na.sin() * s * 0.95, Rgb::CYAN.scale(0.65));
        }
    }
}

/// 01:20.93 - 01:24.60 | "If I'm a tabby cat / Then I will purr for your enjoyment"
/// Crisp tabby cat head/ears/stripes/whiskers/tail + live radiating `purr` vibration waves!
pub fn draw_tabby_cat_braille(canvas: &mut Canvas, pane_w: usize, t: f32, purring: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * 0.26;
    let blink = (t * 0.9).fract() > 0.88;

    // Ears
    let ear_col = Rgb::GOLD.lerp(Rgb::CRIMSON, 0.25);
    draw_thick_line(canvas, cx - s * 0.65, cy - s * 0.35, cx - s * 0.72, cy - s * 0.95, ear_col);
    draw_thick_line(canvas, cx - s * 0.72, cy - s * 0.95, cx - s * 0.22, cy - s * 0.56, ear_col);
    draw_thick_line(canvas, cx + s * 0.65, cy - s * 0.35, cx + s * 0.72, cy - s * 0.95, ear_col);
    draw_thick_line(canvas, cx + s * 0.72, cy - s * 0.95, cx + s * 0.22, cy - s * 0.56, ear_col);

    // Striped tabby face
    fill_ellipse(canvas, cx, cy, s * 0.76, s * 0.62, Rgb::new(195, 130, 62));
    // Forehead tabby "M" stripes
    for st in [-1.0f32, 0.0, 1.0] {
        canvas.draw_line(cx + st * s * 0.22, cy - s * 0.52, cx + st * s * 0.16, cy - s * 0.24, Rgb::new(82, 46, 20));
    }
    // Eyes
    if blink {
        canvas.draw_line(cx - s * 0.38, cy - s * 0.08, cx - s * 0.18, cy - s * 0.08, Rgb::BLACK);
        canvas.draw_line(cx + s * 0.18, cy - s * 0.08, cx + s * 0.38, cy - s * 0.08, Rgb::BLACK);
    } else {
        fill_ellipse(canvas, cx - s * 0.28, cy - s * 0.08, 3.0, 3.4, Rgb::MATRIX_GREEN);
        fill_ellipse(canvas, cx + s * 0.28, cy - s * 0.08, 3.0, 3.4, Rgb::MATRIX_GREEN);
        canvas.plot_px((cx - s * 0.28) as i32, (cy - s * 0.08) as i32, Rgb::BLACK);
        canvas.plot_px((cx + s * 0.28) as i32, (cy - s * 0.08) as i32, Rgb::BLACK);
    }
    // Nose + whiskers
    fill_ellipse(canvas, cx, cy + s * 0.12, 2.2, 1.5, Rgb::CRIMSON);
    for side in [-1.0f32, 1.0] {
        for dy in [-3.0f32, 0.0, 3.0] {
            canvas.draw_line(cx + side * s * 0.42, cy + s * 0.12 + dy * 0.4, cx + side * s * 1.05, cy + s * 0.12 + dy, Rgb::WHITE);
        }
    }
    // Twitching tail behind
    for k in 0..24 {
        let u = k as f32 / 23.0;
        let tx = cx + s * 0.72 + u * s * 0.65;
        let ty = cy + s * 0.35 - u * s * 0.5 + (t * 6.0 + u * 4.0).sin() * 4.0 * u;
        canvas.plot_glow(tx, ty, ear_col);
    }

    if purring {
        // Live radiating purr vibration arcs!
        for ring in 0..3 {
            let phase = (t * 1.8 + ring as f32 * 0.33).fract();
            let rx = s * (0.95 + phase * 0.85);
            let ry = s * (0.78 + phase * 0.65);
            draw_ellipse_outline(canvas, cx, cy, rx, ry, Rgb::CYAN.scale(1.0 - phase));
        }
    }
}

/// 01:24.60 - 01:28.34 | "If I'm the only God / Then you're the proof of my existence"
/// Sacred radiant geometric eye + spinning halo rings + crisp QED proof box!
pub fn draw_god_proof(canvas: &mut Canvas, pane_w: usize, t: f32, show_qed: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let r = stage_scale(canvas, pane_w) * 0.34;
    // Sacred triangle + radiant eye
    let mut tri = [(0.0f32, 0.0f32); 3];
    for i in 0..3 {
        let a = -PI * 0.5 + i as f32 * (TAU / 3.0);
        tri[i] = (cx + a.cos() * r * 1.08, cy + a.sin() * r * 0.96);
    }
    for i in 0..3 {
        draw_thick_line(canvas, tri[i].0, tri[i].1, tri[(i + 1) % 3].0, tri[(i + 1) % 3].1, Rgb::GOLD);
    }
    // Halo rays
    for i in 0..16 {
        let a = t * 0.35 + i as f32 / 16.0 * TAU;
        let len = r * (1.12 + 0.16 * (t * 3.0 + i as f32).sin());
        canvas.draw_line(cx + a.cos() * r * 0.72, cy + a.sin() * r * 0.62, cx + a.cos() * len, cy + a.sin() * len * 0.86, Rgb::GOLD.scale(0.55));
    }
    // Glowing eye inside triangle
    draw_ellipse_outline(canvas, cx, cy + r * 0.08, r * 0.42, r * 0.22, Rgb::WHITE);
    fill_ellipse(canvas, cx, cy + r * 0.08, r * 0.14, r * 0.14, Rgb::CYAN);
    if show_qed {
        canvas.draw_text(
            (cx / 2.0) as isize - 11,
            (cy / 4.0 + r / 4.0) as isize + 1,
            "⊢ ∃!x God(x)  Q.E.D. ∎",
            Rgb::WHITE,
            Some(Rgb::new(10, 12, 24)),
            true,
        );
    }
}

/// 01:28.34 - 01:31.44 | "Switch my gender / To F, to M"
/// Giant crisp Venus (`♀`, crimson) morphing/switching with Mars (`♂`, cyan) on exact beat!
pub fn draw_gender_glyph(canvas: &mut Canvas, pane_w: usize, _t: f32, is_male: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let r = stage_scale(canvas, pane_w) * 0.22;
    let col = if is_male { Rgb::CYAN } else { Rgb::CRIMSON };
    draw_ellipse_outline(canvas, cx, cy - if is_male { 0.0 } else { r * 0.25 }, r, r, col);
    draw_ellipse_outline(canvas, cx, cy - if is_male { 0.0 } else { r * 0.25 }, r + 1.5, r + 1.5, Rgb::WHITE.scale(0.7));
    if !is_male {
        // Venus `♀` cross below
        let by = cy + r * 0.75;
        draw_thick_line(canvas, cx, by, cx, by + r * 1.15, col);
        draw_thick_line(canvas, cx - r * 0.55, by + r * 0.62, cx + r * 0.55, by + r * 0.62, col);
    } else {
        // Mars `♂` arrow up-right
        let x0 = cx + r * 0.70;
        let y0 = cy - r * 0.70;
        let x1 = cx + r * 1.55;
        let y1 = cy - r * 1.45;
        draw_thick_line(canvas, x0, y0, x1, y1, col);
        draw_thick_line(canvas, x1, y1, x1 - r * 0.58, y1, col);
        draw_thick_line(canvas, x1, y1, x1, y1 + r * 0.58, col);
    }
}

/// 01:33.52 - 01:35.28 | "From AM to PM"
/// Crisp horizon arc with blazing rising sun (`AM`) switching to crescent moon & stars (`PM`)!
pub fn draw_am_pm_arc(canvas: &mut Canvas, pane_w: usize, t: f32, is_pm: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let r = stage_scale(canvas, pane_w) * 0.42;
    let hor_y = cy + r * 0.22;
    let x0 = cx - r * 1.25;
    let x1 = cx + r * 1.25;
    draw_thick_line(canvas, x0, hor_y, x1, hor_y, Rgb::WHITE.scale(0.7));

    // Sky arc
    for i in 0..=60 {
        let a = PI + (i as f32 / 60.0) * PI;
        canvas.plot_px((cx + a.cos() * r).round() as i32, (hor_y + a.sin() * r * 0.8).round() as i32, Rgb::new(70, 95, 135));
    }

    if !is_pm {
        let sx = cx - r * 0.42;
        let sy = hor_y - r * 0.52;
        fill_ellipse(canvas, sx, sy, 9.0, 9.0, Rgb::GOLD);
        for i in 0..12 {
            let a = t * 1.5 + i as f32 / 12.0 * TAU;
            canvas.draw_line(sx + a.cos() * 12.0, sy + a.sin() * 12.0, sx + a.cos() * 19.0, sy + a.sin() * 19.0, Rgb::GOLD);
        }
    } else {
        let mx = cx + r * 0.42;
        let my = hor_y - r * 0.52;
        fill_ellipse(canvas, mx, my, 9.0, 9.0, Rgb::CYAN);
        fill_ellipse(canvas, mx + 4.5, my - 2.0, 8.2, 8.2, Rgb::new(4, 6, 16));
        for i in 0..14 {
            let sx = x0 + ((i * 73) % 100) as f32 / 100.0 * (x1 - x0);
            let sy = hor_y - r * 0.15 - ((i * 37) % 70) as f32 / 100.0 * r * 0.85;
            canvas.plot_glow(sx, sy, Rgb::WHITE);
        }
    }
}

/// 01:35.28 - 01:38.93 | "Oh, my switch role / To S, to M"
/// Two interlocking role emblem rings flipping smoothly with bold `⇄` arrows!
pub fn draw_role_swap(canvas: &mut Canvas, pane_w: usize, t: f32, is_m: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let dx = stage_scale(canvas, pane_w) * 0.24 * (if is_m { -1.0 } else { 1.0 });
    let r = stage_scale(canvas, pane_w) * 0.16;
    draw_ellipse_outline(canvas, cx - dx, cy, r, r, Rgb::CRIMSON);
    draw_ellipse_outline(canvas, cx + dx, cy, r, r, Rgb::CYAN);
    // Double swap arrows sweeping between rings
    let pulse = (t * 6.0).sin() * 3.0;
    draw_thick_line(canvas, cx - r * 0.7, cy - r * 1.15, cx + r * 0.7 + pulse, cy - r * 1.15, Rgb::GOLD);
    draw_thick_line(canvas, cx + r * 0.7, cy + r * 1.15, cx - r * 0.7 - pulse, cy + r * 1.15, Rgb::GOLD);
    canvas.draw_text(((cx - dx) / 2.0) as isize, (cy / 4.0) as isize, "S", Rgb::CRIMSON, None, true);
    canvas.draw_text(((cx + dx) / 2.0) as isize, (cy / 4.0) as isize, "M", Rgb::CYAN, None, true);
}

/// 01:38.93 - 01:43.03 | "So we can enter / The trance, the trance"
/// Hypnotic rotating polygon tunnel pulling the viewer inward!
pub fn draw_trance_mandala(canvas: &mut Canvas, pane_w: usize, t: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let max_r = stage_scale(canvas, pane_w) * 0.50;
    for ring in 0..10 {
        let phase = (t * 1.4 + ring as f32 * 0.1).fract();
        let r = phase * phase * max_r;
        let rot = t * 0.9 + ring as f32 * 0.45;
        let col = Rgb::VIOLET.lerp(Rgb::CYAN, phase);
        let sides = 6usize;
        for i in 0..sides {
            let a0 = rot + i as f32 / sides as f32 * TAU;
            let a1 = rot + (i + 1) as f32 / sides as f32 * TAU;
            canvas.draw_line(
                cx + a0.cos() * r * 1.15,
                cy + a0.sin() * r * 0.9,
                cx + a1.cos() * r * 1.15,
                cy + a1.sin() * r * 0.9,
                col,
            );
        }
    }
}

/// 01:46.84 - 01:50.40 | "Then I can finally be completion"
/// Two broken semicircle halves rotating smoothly together until locking into ONE glowing circle!
pub fn draw_completion_arcs(canvas: &mut Canvas, pane_w: usize, _t: f32, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let r = stage_scale(canvas, pane_w) * 0.28;
    let sep = (1.0 - frac.clamp(0.0, 1.0)) * r * 0.85;
    let steps = 70usize;
    for s in 0..=steps {
        let a = -PI * 0.5 + (s as f32 / steps as f32) * PI;
        canvas.plot_glow(cx + sep + a.cos() * r, cy + a.sin() * r, Rgb::CYAN);
        let a2 = PI * 0.5 + (s as f32 / steps as f32) * PI;
        canvas.plot_glow(cx - sep + a2.cos() * r, cy + a2.sin() * r, Rgb::GOLD);
    }
    if frac > 0.88 {
        draw_ellipse_outline(canvas, cx, cy, r + 3.0, r + 3.0, Rgb::WHITE);
    }
}

/// 01:50.40 - 01:57.95 | "Though you have left (x5) / You have left me in isolation"
/// Vanishing silhouette of `you` dissolving into pixel ash + concentric shrinking isolation rings around `me`.
pub fn draw_isolation_fade(canvas: &mut Canvas, pane_w: usize, t: f32, left_count: usize, frac: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w);

    // Concentric shrinking isolation rings around lonely dot `me`
    let rings = left_count.clamp(1, 6);
    for i in 0..rings {
        let r = s * (0.12 + i as f32 * 0.065) * (1.0 - frac * 0.35);
        draw_ellipse_outline(canvas, cx - s * 0.14, cy, r, r * 0.82, Rgb::new(75, 110, 165).scale(1.0 - i as f32 * 0.13));
    }
    // Lonely small cyan core (`me`)
    fill_ellipse(canvas, cx - s * 0.14, cy, 2.8, 2.8, Rgb::CYAN);

    // Dissolving ghost silhouette of `you` drifting away to the right into dust!
    let gx = cx + s * 0.24 + frac * s * 0.16;
    let gy = cy;
    let density = (1.0 - frac * 0.82).clamp(0.08, 1.0);
    for i in 0..90 {
        let fi = i as f32;
        if ((i * 37) % 100) as f32 / 100.0 > density {
            // Particle drifting away
            let dx = frac * (18.0 + (fi * 1.7).sin().abs() * 26.0);
            let dy = (fi * 2.3).sin() * 14.0 - frac * 12.0;
            canvas.plot_px((gx + dx + t * 2.0) as i32, (gy + dy) as i32, Rgb::new(110, 130, 175).scale(0.55));
        } else {
            let a = fi * 2.39996;
            let rad = (fi / 90.0).sqrt() * s * 0.14;
            canvas.plot_px((gx + a.cos() * rad) as i32, (gy + a.sin() * rad * 1.35) as i32, Rgb::CRIMSON.scale(density));
        }
    }
}

/// 01:57.95 - 02:01.80 | "If I can erase all the pointless fragments"
/// Drifting shard fragments literally being vaporized by a sweeping vertical erase laser beam!
pub fn draw_erase_fragments(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32) {
    let x0 = pane_w as f32 * 2.0 + 8.0;
    let x1 = canvas.px_w as f32 - 8.0;
    let beam_x = x0 + frac.clamp(0.0, 1.0) * (x1 - x0);

    // Sweeping erase laser beam
    draw_thick_line(canvas, beam_x, 8.0, beam_x, canvas.px_h as f32 - 12.0, Rgb::CYAN);
    canvas.draw_line(beam_x + 1.5, 8.0, beam_x + 1.5, canvas.px_h as f32 - 12.0, Rgb::WHITE);

    for i in 0..24 {
        let fi = i as f32;
        let fx = x0 + ((i * 59) % 100) as f32 / 100.0 * (x1 - x0);
        let fy = 20.0 + ((i * 41) % 70) as f32 / 100.0 * (canvas.px_h as f32 - 36.0) + (t * 2.0 + fi).sin() * 2.0;
        if fx > beam_x {
            // Un-erased shard triangle
            let sz = 5.0 + (i % 4) as f32 * 2.0;
            canvas.draw_line(fx, fy - sz, fx + sz, fy + sz, Rgb::VIOLET);
            canvas.draw_line(fx + sz, fy + sz, fx - sz, fy + sz * 0.5, Rgb::GOLD);
            canvas.draw_line(fx - sz, fy + sz * 0.5, fx, fy - sz, Rgb::VIOLET);
        } else if (beam_x - fx) < 14.0 {
            // Vaporization spark trail right behind beam
            canvas.plot_glow(fx, fy, Rgb::WHITE);
        }
    }
}

/// 02:01.80 - 02:05.33 | "Then maybe you won't leave me so disheartened"
/// Glowing Braille heart with a jagged crack splitting down the middle.
pub fn draw_cracked_heart(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32, flatline: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * 0.017;
    let beat = 1.0 + 0.06 * (t * 7.0).sin().max(0.0);
    let split = if flatline { frac * 10.0 } else { (1.0 - frac * 0.5) * 4.5 };

    for i in 0..180 {
        let th = i as f32 / 180.0 * TAU;
        let hx = 16.0 * th.sin().powi(3) * s * beat;
        let hy = -(13.0 * th.cos() - 5.0 * (2.0 * th).cos() - 2.0 * (3.0 * th).cos() - (4.0 * th).cos()) * s * beat;
        let off = if hx < 0.0 { -split } else { split };
        let col = if flatline { Rgb::CRIMSON.scale((1.0 - frac * 0.7).max(0.25)) } else { Rgb::CRIMSON };
        canvas.plot_glow(cx + hx + off, cy + hy, col);
    }
    // Jagged fracture line
    let crack_pts = [(0.0, -s * 6.0), (-3.0, -s * 1.0), (4.0, s * 4.0), (-2.0, s * 10.0), (0.0, s * 16.0)];
    for w in crack_pts.windows(2) {
        draw_thick_line(canvas, cx + w[0].0, cy + w[0].1, cx + w[1].0, cy + w[1].1, Rgb::WHITE);
    }
    if flatline {
        // Calm flatlining ECG trace below
        let ey = cy + s * 22.0;
        let x0 = pane_w as f32 * 2.0 + 12.0;
        let x1 = canvas.px_w as f32 - 12.0;
        canvas.draw_line(x0, ey, x1, ey, Rgb::CYAN.scale(0.65));
    }
}

/// 02:05.33 - 02:13.90 | "Challenging your God / You have made some illegal arguments"
/// Towering deity crown cracked down the center + dramatic warning triangles!
pub fn draw_boss_deity_vs_illegal(canvas: &mut Canvas, pane_w: usize, t: f32, illegal: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * 0.34;
    let col = if illegal { Rgb::CRIMSON } else { Rgb::GOLD };
    // Towering crown halo
    let pts = [
        (cx - s, cy + s * 0.25),
        (cx - s * 1.1, cy - s * 0.45),
        (cx - s * 0.45, cy - s * 0.1),
        (cx, cy - s * 0.85),
        (cx + s * 0.45, cy - s * 0.1),
        (cx + s * 1.1, cy - s * 0.45),
        (cx + s, cy + s * 0.25),
    ];
    for w in pts.windows(2) {
        draw_thick_line(canvas, w[0].0, w[0].1, w[1].0, w[1].1, col);
    }
    draw_thick_line(canvas, cx - s, cy + s * 0.25, cx + s, cy + s * 0.25, col);

    if illegal {
        // Flashing diagonal fault slash & warning triangles
        let flash = (t * 14.0).sin() > 0.0;
        draw_thick_line(canvas, cx - s * 0.5, cy - s * 0.9, cx + s * 0.5, cy + s * 0.6, if flash { Rgb::WHITE } else { Rgb::CRIMSON });
        for side in [-1.0f32, 1.0] {
            let tx = cx + side * s * 1.2;
            let ty = cy + s * 0.05;
            draw_thick_line(canvas, tx, ty - 14.0, tx - 14.0, ty + 10.0, Rgb::GOLD);
            draw_thick_line(canvas, tx - 14.0, ty + 10.0, tx + 14.0, ty + 10.0, Rgb::GOLD);
            draw_thick_line(canvas, tx + 14.0, ty + 10.0, tx, ty - 14.0, Rgb::GOLD);
            canvas.draw_text((tx / 2.0) as isize, (ty / 4.0) as isize, "!", Rgb::WHITE, None, true);
        }
    }
}

/// 02:49.61 - 02:53.11 | "If I can have you back / I will run the execution"
/// Emotional translucent silhouette of `you` reaching out, then shattering into crimson sparks!
pub fn draw_ghost_reach(canvas: &mut Canvas, pane_w: usize, t: f32, shatter: f32) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * 0.30;
    let drift = shatter * 18.0;
    // Two hands/dots reaching across the gap
    let lx = cx - s * 0.65 + (1.0 - shatter) * s * 0.35;
    let rx = cx + s * 0.65 - (1.0 - shatter) * s * 0.35 + drift;
    draw_thick_line(canvas, pane_w as f32 * 2.0 + 10.0, cy, lx, cy, Rgb::CYAN);
    fill_ellipse(canvas, lx, cy, 4.0, 4.0, Rgb::CYAN);
    if shatter < 0.72 {
        draw_thick_line(canvas, canvas.px_w as f32 - 10.0, cy, rx, cy, Rgb::CRIMSON.scale(1.0 - shatter));
        fill_ellipse(canvas, rx, cy, 4.0, 4.0, Rgb::WHITE.lerp(Rgb::CRIMSON, shatter));
    } else {
        // Shattering sparks
        for i in 0..24 {
            let a = i as f32 * 2.39996 + t * 5.0;
            let r = (shatter - 0.7) * 90.0;
            canvas.plot_glow(rx + a.cos() * r, cy + a.sin() * r, if i % 2 == 0 { Rgb::CRIMSON } else { Rgb::WHITE });
        }
    }
}

/// 02:53.11 - 02:56.96 | "Though we are trapped / We are trapped, ah"
/// Heavy vertical iron prison bars slamming shut over a trapped oscillating waveform!
pub fn draw_prison_bars_slam(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32) {
    let x0 = pane_w as f32 * 2.0 + 8.0;
    let x1 = canvas.px_w as f32 - 8.0;
    let cy = canvas.px_h as f32 * 0.5;
    // Trapped oscillating signal behind bars
    for i in 0..120 {
        let u = i as f32 / 120.0;
        let px = x0 + u * (x1 - x0);
        let py = cy + (u * 26.0 - t * 14.0).sin() * 14.0;
        canvas.plot_glow(px, py, Rgb::CRIMSON);
    }
    // Iron bars slamming down from top
    let drop_y = (frac * 1.8).clamp(0.2, 1.0) * canvas.px_h as f32;
    let bars = 8usize;
    for b in 0..bars {
        let bx = x0 + (b as f32 + 0.5) / bars as f32 * (x1 - x0);
        draw_thick_line(canvas, bx, 0.0, bx, drop_y, Rgb::new(155, 175, 205));
    }
}

/// 02:56.96 - 03:04.33 | "I've studied how to properly love / Question me"
/// Orbiting `?` symbols converging into a glowing heart blueprint!
pub fn draw_study_and_questions(canvas: &mut Canvas, pane_w: usize, t: f32, question_mode: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let r = stage_scale(canvas, pane_w) * 0.30;
    // Open blueprint study rings
    draw_ellipse_outline(canvas, cx, cy, r * 1.15, r * 0.72, Rgb::CYAN.scale(0.5));
    draw_ellipse_outline(canvas, cx, cy, r * 0.72, r * 1.05, Rgb::CRIMSON.scale(0.45));
    let n = 6usize;
    for i in 0..n {
        let a = t * 1.1 + i as f32 / n as f32 * TAU;
        let px = cx + a.cos() * r * 0.95;
        let py = cy + a.sin() * r * 0.75;
        let sym = if question_mode { "?" } else { "♥" };
        let col = if question_mode { Rgb::GOLD } else { Rgb::CRIMSON };
        canvas.draw_text((px / 2.0) as isize, (py / 4.0) as isize, sym, col, None, true);
    }
}

/// 03:07.97 - 03:13.46 | "Though you are free / I am trapped / Trapped in love"
/// Cyan bird/orb rising FREE through an open gate, while crimson `me` stays locked inside a heart cage!
pub fn draw_free_vs_trapped(canvas: &mut Canvas, pane_w: usize, t: f32, frac: f32, caged: bool) {
    let (cx, cy) = focus_center(canvas, pane_w);
    let s = stage_scale(canvas, pane_w) * 0.014;

    // `you` soaring freely upward-right as a tiny V-wing bird
    let ux = cx + frac * 34.0 + 18.0;
    let uy = cy - frac * 34.0 - 8.0;
    let flap = (t * 10.0).sin() * 4.5;
    draw_thick_line(canvas, ux - 9.0, uy + flap, ux, uy, Rgb::CYAN);
    draw_thick_line(canvas, ux, uy, ux + 9.0, uy + flap, Rgb::CYAN);
    fill_ellipse(canvas, ux, uy, 2.5, 2.5, Rgb::WHITE);

    // Heart-shaped cage around crimson `me`
    let hcx = cx - 10.0;
    let hcy = cy + 6.0;
    for i in 0..140 {
        let th = i as f32 / 140.0 * TAU;
        let hx = 16.0 * th.sin().powi(3) * s;
        let hy = -(13.0 * th.cos() - 5.0 * (2.0 * th).cos() - 2.0 * (3.0 * th).cos() - (4.0 * th).cos()) * s;
        canvas.plot_glow(hcx + hx, hcy + hy, Rgb::CRIMSON);
    }
    if caged {
        // Vertical bars cutting right across the heart cage!
        for bx in [-10.0f32, -3.5, 3.5, 10.0] {
            canvas.draw_line(hcx + bx * s * 1.15, hcy - 14.0 * s, hcx + bx * s * 1.15, hcy + 15.0 * s, Rgb::new(150, 170, 200));
        }
    }
    fill_ellipse(canvas, hcx, hcy, 3.2, 3.2, Rgb::CRIMSON.lerp(Rgb::WHITE, 0.35));
}
