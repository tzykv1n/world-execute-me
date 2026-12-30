use crate::canvas::{Canvas, Rgb};
use crate::lyrics::words_in_window;

pub const GOL_W: usize = 64;
pub const GOL_H: usize = 36;

pub struct GameOfLife {
    pub grid: Vec<u8>,
    next: Vec<u8>,
}

impl GameOfLife {
    pub fn new() -> Self {
        let mut gol = Self {
            grid: vec![0; GOL_W * GOL_H],
            next: vec![0; GOL_W * GOL_H],
        };
        gol.seed_pattern(0);
        gol
    }

    pub fn seed_pattern(&mut self, offset: usize) {
        self.grid.fill(0);
        // R-pentomino + multiple gliders (John Conway, 1970)
        let cx = GOL_W / 2;
        let cy = GOL_H / 2;
        let pts = [(0, -1), (1, -1), (-1, 0), (0, 0), (0, 1)];
        for (dx, dy) in pts {
            let x = (cx as isize + dx).rem_euclid(GOL_W as isize) as usize;
            let y = (cy as isize + dy).rem_euclid(GOL_H as isize) as usize;
            self.grid[y * GOL_W + x] = 1;
        }
        // Gliders
        let glider = [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
        for k in 0..4 {
            let ox = (8 + k * 14 + offset) % GOL_W;
            let oy = (4 + k * 7) % GOL_H;
            for (dx, dy) in glider {
                let x = (ox + dx) % GOL_W;
                let y = (oy + dy) % GOL_H;
                self.grid[y * GOL_W + x] = 1;
            }
        }
    }

    pub fn step(&mut self) {
        for y in 0..GOL_H {
            for x in 0..GOL_W {
                let mut n = 0u8;
                for dy in [-1isize, 0, 1] {
                    for dx in [-1isize, 0, 1] {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = (x as isize + dx).rem_euclid(GOL_W as isize) as usize;
                        let ny = (y as isize + dy).rem_euclid(GOL_H as isize) as usize;
                        n += self.grid[ny * GOL_W + nx];
                    }
                }
                let i = y * GOL_W + x;
                self.next[i] = match (self.grid[i], n) {
                    (1, 2) | (1, 3) => 1,
                    (0, 3) => 1,
                    _ => 0,
                };
            }
        }
        std::mem::swap(&mut self.grid, &mut self.next);
    }

    pub fn render(&self, canvas: &mut Canvas, color: Rgb) {
        let sx = canvas.px_w as f32 / GOL_W as f32;
        let sy = canvas.px_h as f32 / GOL_H as f32;
        for y in 0..GOL_H {
            for x in 0..GOL_W {
                if self.grid[y * GOL_W + x] == 1 {
                    let px = (x as f32 + 0.5) * sx;
                    let py = (y as f32 + 0.5) * sy;
                    canvas.plot_glow(px, py, color);
                }
            }
        }
    }
}

pub struct MatrixRain {
    drops: Vec<f32>,
    speeds: Vec<f32>,
    rng: u64,
}

const KATAKANA_HEX: &[char] = &[
    'ｱ', 'ｲ', 'ｳ', 'ｴ', 'ｵ', 'ｶ', 'ｷ', 'ｸ', 'ｹ', 'ｺ', 'ｻ', 'ｼ', 'ｽ', 'ｾ', 'ｿ',
    'ﾀ', 'ﾁ', 'ﾂ', 'ﾃ', 'ﾄ', 'ﾅ', 'ﾆ', 'ﾇ', 'ﾈ', 'ﾉ', 'ﾊ', 'ﾋ', 'ﾌ', 'ﾍ', 'ﾎ',
    'ﾏ', 'ﾐ', 'ﾑ', 'ﾒ', 'ﾓ', 'ﾔ', 'ﾕ', 'ﾖ', 'ﾗ', 'ﾘ', 'ﾙ', 'ﾚ', 'ﾛ', 'ﾜ', 'ﾝ',
    '0', '1', '{', '}', ';', 'λ', 'Σ', 'π', '∞',
];

impl MatrixRain {
    pub fn new(cols: usize) -> Self {
        let mut s = Self {
            drops: Vec::new(),
            speeds: Vec::new(),
            rng: 0x1998_1999_2016u64,
        };
        s.resize(cols);
        s
    }

    fn next_rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        ((self.rng >> 40) as f32) / ((1u32 << 24) as f32)
    }

    pub fn resize(&mut self, cols: usize) {
        while self.drops.len() < cols {
            let r1 = self.next_rand();
            let r2 = self.next_rand();
            self.drops.push(r1 * 40.0);
            self.speeds.push(10.0 + r2 * 26.0);
        }
    }

    pub fn step(&mut self, dt: f32, rows: usize) {
        let limit = (rows + 14) as f32;
        for i in 0..self.drops.len() {
            self.drops[i] += self.speeds[i] * dt;
            if self.drops[i] > limit {
                self.drops[i] = -self.next_rand() * 12.0;
            }
        }
    }

    pub fn render(&self, canvas: &mut Canvas, head_col: Rgb, tail_col: Rgb, density_step: usize, frame: u64) {
        let cols = canvas.cols.min(self.drops.len());
        let trail = 10isize;
        for x in (0..cols).step_by(density_step.max(1)) {
            let head = self.drops[x] as isize;
            for k in 0..trail {
                let y = head - k;
                if y >= 0 && (y as usize) < canvas.rows {
                    let t = k as f32 / trail as f32;
                    let col = head_col.lerp(tail_col, t).scale(1.0 - t * 0.72);
                    let idx = ((x as u64 * 31 + y as u64 * 17 + frame / 3) as usize) % KATAKANA_HEX.len();
                    canvas.put_char(x, y as usize, KATAKANA_HEX[idx], col, None, k == 0);
                }
            }
        }
    }
}

/// 4D Hypercube (Tesseract) projection — Flatland / Interstellar
pub fn draw_tesseract(canvas: &mut Canvas, t: f32, scale: f32, col_outer: Rgb, col_inner: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let a = t * 0.85;
    let b = t * 0.55;
    let c = t * 0.37;

    let mut proj = [(0.0f32, 0.0f32, 0.0f32); 16];
    for (idx, p) in proj.iter_mut().enumerate() {
        let mut x = if idx & 1 != 0 { 1.0 } else { -1.0 };
        let mut y = if idx & 2 != 0 { 1.0 } else { -1.0 };
        let mut z = if idx & 4 != 0 { 1.0 } else { -1.0 };
        let mut w = if idx & 8 != 0 { 1.0 } else { -1.0 };

        // Rotate in XW plane
        let nx = x * a.cos() - w * a.sin();
        let nw = x * a.sin() + w * a.cos();
        x = nx;
        w = nw;

        // Rotate in YZ plane
        let ny = y * b.cos() - z * b.sin();
        let nz = y * b.sin() + z * b.cos();
        y = ny;
        z = nz;

        // Rotate in XZ plane
        let nx2 = x * c.cos() - z * c.sin();
        let nz2 = x * c.sin() + z * c.cos();
        x = nx2;
        z = nz2;

        // 4D -> 3D perspective
        let d4 = 2.6 / (3.4 - w);
        let x3 = x * d4;
        let y3 = y * d4;
        let z3 = z * d4;

        // 3D -> 2D perspective (compensate terminal aspect ratio ~ 1:1 in Braille px!)
        let d3 = 2.4 / (3.8 - z3);
        *p = (cx + x3 * d3 * scale, cy + y3 * d3 * scale * 0.9, w);
    }

    for i in 0..16 {
        for bit in 0..4 {
            let j = i ^ (1 << bit);
            if i < j {
                let avg_w = ((proj[i].2 + proj[j].2) * 0.25 + 0.5).clamp(0.0, 1.0);
                let col = col_inner.lerp(col_outer, avg_w);
                canvas.draw_line(proj[i].0, proj[i].1, proj[j].0, proj[j].1, col);
            }
        }
    }
    for p in proj {
        canvas.plot_glow(p.0, p.1, Rgb::WHITE);
    }
}

/// Fourier Epicycles + Fullmetal Alchemist hexagram transmutation circle
#[allow(dead_code)]
pub fn draw_fourier_circle(canvas: &mut Canvas, t: f32, col_ring: Rgb, col_arm: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let r_base = (canvas.px_h as f32 * 0.34).min(canvas.px_w as f32 * 0.26);

    // Outer alchemical rings
    canvas.draw_circle(cx, cy, r_base * 1.15, col_ring.scale(0.55));
    canvas.draw_circle(cx, cy, r_base * 1.05, col_ring);

    // Inscribed hexagram (FMA transmutation ring)
    for tri in 0..2 {
        let phase = t * 0.4 + if tri == 1 { std::f32::consts::PI / 3.0 } else { 0.0 };
        for i in 0..3 {
            let a0 = phase + i as f32 * std::f32::consts::TAU / 3.0;
            let a1 = phase + (i + 1) as f32 * std::f32::consts::TAU / 3.0;
            canvas.draw_line(
                cx + a0.cos() * r_base * 1.04,
                cy + a0.sin() * r_base * 1.04,
                cx + a1.cos() * r_base * 1.04,
                cy + a1.sin() * r_base * 1.04,
                col_ring.scale(0.65),
            );
        }
    }

    // Fourier Epicycles (1, 3, 5, 7 odd harmonics -> square/flower trace)
    let mut x = cx;
    let mut y = cy;
    let harmonics = [(1.0f32, 0.52f32), (3.0, 0.22), (-5.0, 0.14), (7.0, 0.08)];
    for &(freq, amp) in &harmonics {
        let r = r_base * amp;
        canvas.draw_circle(x, y, r, col_arm.scale(0.45));
        let ang = t * 1.8 * freq;
        let nx = x + ang.cos() * r;
        let ny = y + ang.sin() * r;
        canvas.draw_line(x, y, nx, ny, Rgb::GOLD);
        x = nx;
        y = ny;
    }
    canvas.plot_glow(x, y, Rgb::WHITE);

    // Epicycle traced Lissajous-like history trail
    for k in 0..160 {
        let kt = t - k as f32 * 0.018;
        let mut tx = cx;
        let mut ty = cy;
        for &(freq, amp) in &harmonics {
            let r = r_base * amp;
            let ang = kt * 1.8 * freq;
            tx += ang.cos() * r;
            ty += ang.sin() * r;
        }
        let fade = 1.0 - (k as f32 / 160.0);
        canvas.plot_px(tx.round() as i32, ty.round() as i32, Rgb::CRIMSON.scale(fade));
    }
}

/// Coupled Sine Wave + Moving Tangent Slope df/dx
#[allow(dead_code)]
pub fn draw_sine_tangent(canvas: &mut Canvas, t: f32, col_wave: Rgb, col_tan: Rgb) {
    let pw = canvas.px_w as f32;
    let ph = canvas.px_h as f32;
    let cy = ph * 0.5;
    let amp = ph * 0.26;
    let freq = 0.045;
    let phase = t * 2.6;

    let mut prev_y = cy;
    for x in 0..canvas.px_w {
        let xf = x as f32;
        let y1 = cy + (xf * freq + phase).sin() * amp + (xf * freq * 2.0 - phase * 1.3).sin() * amp * 0.25;
        let y2 = cy - (xf * freq - phase * 0.8).sin() * amp * 0.55;
        if x > 0 {
            canvas.draw_line((x - 1) as f32, prev_y, xf, y1, col_wave);
        }
        canvas.plot_px(x as i32, y2.round() as i32, Rgb::VIOLET.scale(0.6));
        prev_y = y1;
    }

    // Sliding tangent point
    let tx = pw * (0.2 + 0.6 * (0.5 + 0.5 * (t * 0.9).sin()));
    let arg1 = tx * freq + phase;
    let arg2 = tx * freq * 2.0 - phase * 1.3;
    let ty = cy + arg1.sin() * amp + arg2.sin() * amp * 0.25;
    let slope = arg1.cos() * amp * freq + arg2.cos() * amp * 0.25 * freq * 2.0;

    let span = pw * 0.18;
    canvas.draw_line(
        tx - span,
        ty - slope * span,
        tx + span,
        ty + slope * span,
        col_tan,
    );
    canvas.draw_circle(tx, ty, 4.5, Rgb::WHITE);
    canvas.plot_glow(tx, ty, col_tan);
}

/// Real-time Mandelbrot / Julia Set zoom on canvas background
pub fn draw_fractal_bg(canvas: &mut Canvas, t: f32, julia: bool) {
    let cols = canvas.cols.max(1) as f32;
    let rows = canvas.rows.max(1) as f32;
    let zoom = if julia {
        1.45 + 0.3 * (t * 0.8).sin()
    } else {
        1.5 + (t * 0.55).exp().min(45.0)
    };
    let cx = if julia { 0.0 } else { -0.743643887 };
    let cy = if julia { 0.0 } else { 0.131825904 };
    let jc_re = 0.7885 * (t * 0.7).cos();
    let jc_im = 0.7885 * (t * 0.7).sin();

    for y in 0..canvas.rows {
        let ny = (y as f32 / rows - 0.5) * 2.4 / zoom + cy;
        for x in 0..canvas.cols {
            let nx = (x as f32 / cols - 0.5) * 3.8 / zoom + cx;
            let (mut zr, mut zi, cr, ci) = if julia {
                (nx, ny, jc_re, jc_im)
            } else {
                (0.0, 0.0, nx, ny)
            };
            let mut iter = 0;
            let max_iter = 24;
            while zr * zr + zi * zi <= 4.0 && iter < max_iter {
                let nr = zr * zr - zi * zi + cr;
                zi = 2.0 * zr * zi + ci;
                zr = nr;
                iter += 1;
            }
            if iter < max_iter {
                let hue = ((iter as f32 / max_iter as f32) + t * 0.15) % 1.0;
                let col = Rgb::hsv(hue, 0.85, 0.38);
                canvas.add_bg(x, y, col);
            }
        }
    }
}

/// Lorenz Strange Attractor (Chaos Theory)
pub fn draw_lorenz(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.52;
    let scale = (canvas.px_h as f32 / 55.0).min(canvas.px_w as f32 / 85.0);

    let mut x = 0.1f32;
    let mut y = 0.0f32;
    let mut z = 0.0f32;
    let dt = 0.008;
    let rot = t * 0.55;
    let cr = rot.cos();
    let sr = rot.sin();

    let mut prev: Option<(f32, f32)> = None;
    let steps = 900;
    for i in 0..steps {
        let dx = 10.0 * (y - x);
        let dy = x * (28.0 - z) - y;
        let dz = x * y - (8.0 / 3.0) * z;
        x += dx * dt;
        y += dy * dt;
        z += dz * dt;

        if i > 40 {
            let rx = x * cr - y * sr;
            let sx = cx + rx * scale * 1.4;
            let sy = cy - (z - 25.0) * scale;
            if let Some((px, py)) = prev {
                let frac = i as f32 / steps as f32;
                let col = col_a.lerp(col_b, frac);
                canvas.draw_line(px, py, sx, sy, col);
            }
            prev = Some((sx, sy));
        }
    }
}

/// Chladni Acoustic Standing Wave Interference
pub fn draw_chladni(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let n = 3.0 + (t * 0.6).sin() * 2.0;
    let m = 5.0 + (t * 0.45).cos() * 2.0;
    let pi = std::f32::consts::PI;

    for y in 0..canvas.rows {
        let ny = y as f32 / canvas.rows.max(1) as f32;
        for x in 0..canvas.cols {
            let nx = x as f32 / canvas.cols.max(1) as f32;
            let val = (n * pi * nx).cos() * (m * pi * ny).cos()
                - (m * pi * nx).cos() * (n * pi * ny).cos();
            let nodal = (1.0 - (val.abs() * 4.5).min(1.0)).powf(2.0);
            let col = col_a.lerp(col_b, (nx + ny) * 0.5).scale(nodal * 0.85);
            canvas.add_bg(x, y, col);
        }
    }
}

/// Touhou Danmaku radial spiral bullet curtain
pub fn draw_danmaku(canvas: &mut Canvas, t: f32, arms: usize, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let max_r = (canvas.px_w as f32 * 0.48).max(canvas.px_h as f32 * 0.48);

    for ring in 0..9 {
        let r = ((t * 46.0 + ring as f32 * 18.0) % max_r).max(4.0);
        let spin = t * 1.4 + ring as f32 * 0.35;
        for a in 0..arms {
            let ang = spin + (a as f32 / arms as f32) * std::f32::consts::TAU;
            let bx = cx + ang.cos() * r;
            let by = cy + ang.sin() * r * 0.85;
            let col = if (ring + a) % 2 == 0 { col_a } else { col_b };
            canvas.plot_glow(bx, by, col);
        }
    }
}

/// Evangelion Hexagonal AT-Field Lattice
#[allow(dead_code)]
pub fn draw_at_field(canvas: &mut Canvas, t: f32, pulse: f32, col: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let base = (canvas.px_h as f32 * 0.14).max(8.0);
    for ring in 1..=5 {
        let r = base * ring as f32 * (1.0 + pulse * 0.08);
        let rot = t * 0.15 * if ring % 2 == 0 { 1.0 } else { -1.0 };
        let c = col.scale((1.1 - ring as f32 * 0.16).max(0.2));
        for i in 0..8 {
            let a0 = rot + i as f32 * std::f32::consts::TAU / 8.0;
            let a1 = rot + (i + 1) as f32 * std::f32::consts::TAU / 8.0;
            canvas.draw_line(
                cx + a0.cos() * r,
                cy + a0.sin() * r * 0.88,
                cx + a1.cos() * r,
                cy + a1.sin() * r * 0.88,
                c,
            );
        }
    }
}

/// Algebraic Heart Cardioid: x = 16 sin^3(u), y = 13 cos(u) - 5 cos(2u) - 2 cos(3u) - cos(4u)
pub fn draw_algebraic_heart(canvas: &mut Canvas, t: f32, beat: f32, col_outer: Rgb, col_inner: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.48;
    let scale = (canvas.px_h as f32 * 0.022) * (1.0 + beat * 0.14);

    for layer in 0..3 {
        let s = scale * (1.0 - layer as f32 * 0.22);
        let col = if layer == 0 { col_outer } else { col_inner };
        let mut prev: Option<(f32, f32)> = None;
        for i in 0..=180 {
            let u = (i as f32 / 180.0) * std::f32::consts::TAU + t * 0.2;
            let su = u.sin();
            let hx = 16.0 * su * su * su;
            let hy = -(13.0 * u.cos() - 5.0 * (2.0 * u).cos() - 2.0 * (3.0 * u).cos() - (4.0 * u).cos());
            let px = cx + hx * s * 1.15;
            let py = cy + hy * s;
            if let Some((lx, ly)) = prev {
                canvas.draw_line(lx, ly, px, py, col);
            }
            prev = Some((px, py));
        }
    }
}

/// Draw a sleek perspective TRON grid horizon
pub fn draw_tron_grid(canvas: &mut Canvas, t: f32, col: Rgb) {
    let pw = canvas.px_w as f32;
    let ph = canvas.px_h as f32;
    let horizon = ph * 0.44;
    let vx = pw * 0.5;

    // Horizon line
    canvas.draw_line(0.0, horizon, pw - 1.0, horizon, col);

    // Perspective vertical rays
    for i in -8..=8 {
        let bx = vx + i as f32 * (pw * 0.11);
        canvas.draw_line(vx, horizon, bx, ph - 1.0, col.scale(0.65));
    }

    // Scrolling horizontal depth lines
    let scroll = (t * 0.9) % 1.0;
    for k in 0..10 {
        let frac = ((k as f32 + scroll) / 10.0).powf(2.1);
        let y = horizon + frac * (ph - horizon);
        canvas.draw_line(0.0, y, pw - 1.0, y, col.scale(0.35 + frac * 0.65));
    }
}

/// 3D Z-buffered ASCII/Braille shaded Donut / Torus with rainbow plasma lighting
pub fn draw_3d_torus(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.30).min(canvas.px_w as f32 * 0.24);
    let a = t * 1.1;
    let b = t * 0.7;
    let (ca, sa) = (a.cos(), a.sin());
    let (cb, sb) = (b.cos(), b.sin());

    let mut th = 0.0f32;
    while th < std::f32::consts::TAU {
        let (ct, st) = (th.cos(), th.sin());
        let mut ph = 0.0f32;
        while ph < std::f32::consts::TAU {
            let (cp, sp) = (ph.cos(), ph.sin());
            let h = ct + 2.0;
            let d = 1.0 / (sp * h * sa + st * ca + 4.8);
            let t_val = sp * h * ca - st * sa;
            let px = cx + scale * 1.65 * d * (cp * h * cb - t_val * sb);
            let py = cy + scale * 1.45 * d * (cp * h * sb + t_val * cb);
            let lum = (st * sa - sp * ct * ca) * cb
                - sp * ct * sa
                - st * ca
                - cp * ct * sb;
            if lum > -0.2 {
                let shade = ((lum + 0.2) / 1.4).clamp(0.15, 1.0);
                let col = col_a.lerp(col_b, (ph / std::f32::consts::TAU + t * 0.2).fract()).scale(shade);
                canvas.plot_px(px.round() as i32, py.round() as i32, col);
            }
            ph += 0.14;
        }
        th += 0.20;
    }
}

/// Serial Experiments Lain: Overhead power-lines, telephone poles & humming electric arcs
#[allow(dead_code)]
pub fn draw_lain_powerlines(canvas: &mut Canvas, t: f32) {
    let pw = canvas.px_w as f32;
    let ph = canvas.px_h as f32;
    for pole in [0.16f32, 0.84f32] {
        let px = pw * pole;
        canvas.draw_line(px, ph * 0.18, px, ph * 0.95, Rgb::new(110, 125, 160));
        canvas.draw_line(px - pw * 0.06, ph * 0.25, px + pw * 0.06, ph * 0.25, Rgb::CYAN);
        canvas.draw_line(px - pw * 0.05, ph * 0.34, px + pw * 0.05, ph * 0.34, Rgb::CRIMSON);
    }
    // Catenary sagging power wires humming in the Wired
    for w in 0..3 {
        let y_end = ph * (0.25 + w as f32 * 0.05);
        let sag = ph * (0.09 + w as f32 * 0.03) + (t * 18.0 + w as f32).sin() * 1.5;
        let x0 = pw * 0.16;
        let x1 = pw * 0.84;
        let mut prev: Option<(f32, f32)> = None;
        for step in 0..=48 {
            let u = step as f32 / 48.0;
            let x = x0 + (x1 - x0) * u;
            let y = y_end + sag * (1.0 - (2.0 * u - 1.0).powi(2));
            if let Some((lx, ly)) = prev {
                let col = if w == 1 { Rgb::CRIMSON } else { Rgb::CYAN };
                canvas.draw_line(lx, ly, x, y, col.scale(0.8));
            }
            prev = Some((x, y));
        }
    }
}

/// Jujutsu Kaisen: Gojo's Hollow Purple (Azure Blue + Reversal Red -> Purple Singularity)
#[allow(dead_code)]
pub fn draw_hollow_purple(canvas: &mut Canvas, t: f32) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let merge = ((t - 40.7) / 3.2).clamp(0.0, 1.0);
    let sep = (1.0 - merge) * canvas.px_w as f32 * 0.24;
    let r = (canvas.px_h as f32 * 0.14) * (1.0 + merge * 0.7);
    if merge < 0.85 {
        canvas.draw_circle(cx - sep, cy, r, Rgb::new(40, 160, 255));
        canvas.draw_circle(cx + sep, cy, r, Rgb::CRIMSON);
    } else {
        for ring in 1..=4 {
            canvas.draw_circle(cx, cy, r * (0.4 + ring as f32 * 0.22), Rgb::VIOLET);
        }
        canvas.draw_circle(cx, cy, r * 0.35, Rgb::WHITE);
    }
}

/// Real osu! Standard Autoplay Gameplay: Hit Circles, Approach Circles, Bezier Sliders, Cursor Trail, 300 Bursts & Score (727 WYSI!)
fn osu_digit_3x5(d: char) -> [&'static str; 5] {
    match d {
        '0' => ["###", "# #", "# #", "# #", "###"],
        '1' => [" # ", "## ", " # ", " # ", "###"],
        '2' => ["###", "  #", "###", "#  ", "###"],
        '3' => ["###", "  #", "###", "  #", "###"],
        '4' => ["# #", "# #", "###", "  #", "  #"],
        '5' => ["###", "#  ", "###", "  #", "###"],
        '6' => ["###", "#  ", "###", "# #", "###"],
        '7' => ["###", "  #", "  #", " # ", " # "],
        '8' => ["###", "# #", "###", "# #", "###"],
        '9' => ["###", "# #", "###", "  #", "###"],
        'x' | 'X' => ["# #", "# #", " # ", "# #", "# #"],
        _ => ["   ", "   ", "   ", "   ", "   "],
    }
}

/// Draw crisp BIG osu! sub-pixel number centered at (cx, cy)
fn draw_osu_big_number(canvas: &mut Canvas, cx: f32, cy: f32, text: &str, px_scale: f32, col: Rgb) {
    let chars: Vec<char> = text.chars().collect();
    let gw = 3.0 * px_scale;
    let gap = px_scale * 0.9;
    let total_w = chars.len() as f32 * (gw + gap) - gap;
    let total_h = 5.0 * px_scale;
    let start_x = cx - total_w * 0.5;
    let start_y = cy - total_h * 0.5;
    for (ci, ch) in chars.iter().enumerate() {
        let bmp = osu_digit_3x5(*ch);
        let gx = start_x + ci as f32 * (gw + gap);
        for (ry, row) in bmp.iter().enumerate() {
            for (rx, c) in row.chars().enumerate() {
                if c == '#' {
                    let px = gx + rx as f32 * px_scale;
                    let py = start_y + ry as f32 * px_scale;
                    canvas.fill_rect(px + 1.0, py + 1.0, px_scale, px_scale, Rgb::BLACK);
                    canvas.fill_rect(px, py, px_scale, px_scale, col);
                }
            }
        }
    }
}

/// Smoothly animated osu!std gameplay (upper/side field) + BIG osu! numbers + falling flashing piano-tile lyrics (middle -> bottom)
pub fn draw_osu_gameplay(canvas: &mut Canvas, ms: u64, t: f32, bpm: f32) {
    let pw = canvas.px_w as f32;
    let ph = canvas.px_h as f32;
    let beat_f = t * (bpm / 60.0);
    let cur_beat = beat_f.floor() as i64;
    let beat_frac = beat_f.fract();

    // Keep circles strictly clear of the top-left code-lyric pane AND open center stage!
    let pos_for = |idx: i64| -> (f32, f32) {
        let f = idx as f32;
        let side = if idx % 2 == 0 { 0.40 } else { 0.84 };
        let nx = (side + 0.08 * (f * 1.13).sin()).clamp(0.32, 0.90);
        let ny = (0.34 + 0.20 * (f * 1.67).cos()).clamp(0.18, 0.66);
        (nx * pw, ny * ph)
    };

    let circle_r = (ph * 0.135).clamp(9.0, 20.0);
    let cols = [Rgb::CYAN, Rgb::CRIMSON, Rgb::GOLD, Rgb::VIOLET];

    // Subtle osu! playfield frame border (right side of code pane)
    let pf_x0 = pw * 0.28;
    let pf_y0 = ph * 0.08;
    let pf_x1 = pw - 4.0;
    let pf_y1 = ph * 0.86;
    canvas.draw_line(pf_x0, pf_y0, pf_x1, pf_y0, Rgb::new(40, 56, 88));
    canvas.draw_line(pf_x0, pf_y1, pf_x1, pf_y1, Rgb::new(40, 56, 88));
    canvas.draw_line(pf_x0, pf_y0, pf_x0, pf_y1, Rgb::new(34, 48, 76));
    canvas.draw_line(pf_x1, pf_y0, pf_x1, pf_y1, Rgb::new(34, 48, 76));

    // Spinning climax osu! Spinner wheel on every 8th measure!
    if cur_beat.rem_euclid(8) == 7 {
        let scx = (pf_x0 + pf_x1) * 0.5;
        let scy = (pf_y0 + pf_y1) * 0.44;
        let sr = (ph * 0.26).clamp(14.0, 34.0);
        canvas.draw_circle(scx, scy, sr, Rgb::CYAN);
        canvas.draw_circle(scx, scy, sr * 0.65, Rgb::GOLD.scale(0.8));
        for sp in 0..6 {
            let a = t * 14.0 + sp as f32 * (std::f32::consts::TAU / 6.0);
            canvas.draw_line(scx, scy, scx + a.cos() * sr, scy + a.sin() * sr, Rgb::WHITE);
        }
        draw_osu_big_number(canvas, scx, scy + sr * 0.7, "SPIN", 1.3, Rgb::GOLD);
    }

    // Smooth glowing slider curve with ticks & reverse arrow on alternating measures
    if cur_beat % 4 == 2 {
        let (x0, y0) = pos_for(cur_beat);
        let (x2, y2) = pos_for(cur_beat + 1);
        let mx = (x0 + x2) * 0.5;
        let my = (y0 + y2) * 0.5 - ph * 0.14;
        let mut prev: Option<(f32, f32)> = None;
        for s in 0..=32 {
            let u = s as f32 / 32.0;
            let iu = 1.0 - u;
            let bx = iu * iu * x0 + 2.0 * iu * u * mx + u * u * x2;
            let by = iu * iu * y0 + 2.0 * iu * u * my + u * u * y2;
            if let Some((lx, ly)) = prev {
                canvas.draw_line(lx, ly - 2.0, bx, by - 2.0, Rgb::new(95, 165, 255));
                canvas.draw_line(lx, ly, bx, by, Rgb::WHITE);
                canvas.draw_line(lx, ly + 2.0, bx, by + 2.0, Rgb::new(95, 165, 255));
            }
            if s == 10 || s == 20 {
                canvas.plot_glow(bx, by, Rgb::GOLD);
            }
            prev = Some((bx, by));
        }
        // Reverse arrow at slider tail
        canvas.draw_text((x2 / 2.0) as isize, (y2 / 4.0) as isize, "◀", Rgb::WHITE, None, true);

        let u = beat_frac;
        let iu = 1.0 - u;
        let ball_x = iu * iu * x0 + 2.0 * iu * u * mx + u * u * x2;
        let ball_y = iu * iu * y0 + 2.0 * iu * u * my + u * u * y2;
        // Outer follow circle
        canvas.draw_circle(ball_x, ball_y, circle_r * 1.28, Rgb::GOLD.scale(0.8));
        canvas.draw_circle(ball_x, ball_y, circle_r * 0.90, Rgb::WHITE);
        canvas.draw_circle(ball_x, ball_y, circle_r * 0.70, Rgb::CYAN);
    }

    // Upcoming 4 hit circles with large crisp skin rings + BIG sub-pixel osu! numbers
    for offset in (0..4i64).rev() {
        let idx = cur_beat + offset;
        let (hx, hy) = pos_for(idx);
        let time_until = (idx as f32) - beat_f;
        let col = cols[(idx.rem_euclid(4)) as usize];

        if offset > 0 {
            let (nx, ny) = pos_for(idx - 1);
            // Dotted follow-point line
            for step in 1..6 {
                let u = step as f32 / 6.0;
                canvas.plot_glow(nx + (hx - nx) * u, ny + (hy - ny) * u, col.scale(0.55));
            }
        }

        // Skin-grade crisp concentric rings
        canvas.draw_circle(hx, hy, circle_r, Rgb::WHITE);
        canvas.draw_circle(hx, hy, circle_r * 0.88, Rgb::WHITE);
        canvas.draw_circle(hx, hy, circle_r * 0.74, col);
        canvas.draw_circle(hx, hy, circle_r * 0.52, col.scale(0.32));

        // Smooth shrinking AR approach circle
        if time_until >= -0.05 {
            let approach_r = circle_r * (1.0 + time_until.max(0.0) * 0.78);
            canvas.draw_circle(hx, hy, approach_r, col.lerp(Rgb::WHITE, 0.72));
        }

        // BIG osu! hit number rendered right inside the circle!
        let num_str = format!("{}", (idx.rem_euclid(9)) + 1);
        let num_scale = (circle_r * 0.25).clamp(1.7, 3.1);
        draw_osu_big_number(canvas, hx, hy, &num_str, num_scale, Rgb::WHITE);
    }

    // Hit shockwave + judgment pop ("300" / "GEKI" / "100") on struck circle
    let (hit_x, hit_y) = pos_for(cur_beat);
    if beat_frac < 0.48 {
        let burst_r = circle_r * (1.08 + beat_frac * 2.8);
        let fade = 1.0 - (beat_frac / 0.48);
        let (lbl, jcol) = match cur_beat.rem_euclid(6) {
            0 => ("GEKI", Rgb::GOLD),
            4 => ("100", Rgb::MATRIX_GREEN),
            _ => ("300", Rgb::CYAN),
        };
        canvas.draw_circle(hit_x, hit_y, burst_r, jcol.scale(fade));
        canvas.draw_circle(hit_x, hit_y, burst_r * 0.84, Rgb::WHITE.scale(fade * 0.7));
        draw_osu_big_number(canvas, hit_x, hit_y - burst_r * 0.45, lbl, 1.45, jcol.lerp(Rgb::WHITE, fade));
    }

    // Smooth Autoplay Cursor + glowing rainbow trail
    let cursor_pos = |bf: f32| -> (f32, f32) {
        let b0 = bf.floor() as i64;
        let f = bf.fract();
        let ease = f * f * (3.0 - 2.0 * f);
        let (x0, y0) = pos_for(b0);
        let (x1, y1) = pos_for(b0 + 1);
        let arc = (f * std::f32::consts::PI).sin() * ph * 0.05;
        (x0 + (x1 - x0) * ease, y0 + (y1 - y0) * ease - arc)
    };
    let mut prev_c: Option<(f32, f32)> = None;
    for k in 0..18 {
        let p = cursor_pos(beat_f - k as f32 * 0.036);
        let fade = 1.0 - k as f32 / 18.0;
        let c = Rgb::hsv(((t * 0.55) + k as f32 * 0.05) % 1.0, 0.92, fade);
        if let Some((lx, ly)) = prev_c {
            canvas.draw_line(lx, ly, p.0, p.1, c);
        }
        prev_c = Some(p);
    }
    let (cx, cy) = cursor_pos(beat_f);
    canvas.draw_circle(cx, cy, 4.0, Rgb::WHITE);
    canvas.plot_glow(cx, cy, Rgb::GOLD);

    // Clean combo counter (727x+) & live accuracy / rank badge
    let combo = (cur_beat.max(0) as u64) + 700;
    let combo_str = format!("{}x", combo);
    draw_osu_big_number(canvas, pw * 0.12, ph * 0.84, &combo_str, 1.8, Rgb::WHITE);
    let acc = 99.12 + ((t * 0.7).sin() * 0.45);
    let hud_x = (canvas.cols.saturating_sub(14)) as isize;
    let hud_y = 2isize;
    canvas.draw_text(hud_x, hud_y, &format!("{:5.2}%", acc), Rgb::WHITE, None, true);
    canvas.draw_text(hud_x + 7, hud_y, if acc >= 99.4 { "SS" } else { " S" }, Rgb::GOLD, None, true);

    // -------------------------------------------------------------------------
    // 4K OSU!MANIA FALLING PIANO-TILE HIGHWAY (cleanly framed, hold tails, hit beams, beat grid!)
    // -------------------------------------------------------------------------
    if canvas.rows >= 14 && canvas.cols >= 52 {
        let num_lanes = 4usize;
        let lane_w = 12usize.min((canvas.cols.saturating_sub(14)) / num_lanes);
        let total_lane_w = lane_w * num_lanes + (num_lanes - 1);
        let board_x0 = ((canvas.cols as f32 * 0.56) as usize)
            .saturating_sub(total_lane_w / 2)
            .clamp(2, canvas.cols.saturating_sub(total_lane_w + 1));
        let mid_y = (canvas.rows / 2).saturating_sub(1);
        let receptor_y = canvas.rows.saturating_sub(2);
        let travel_rows = receptor_y.saturating_sub(mid_y).max(4) as f32;
        let highway_bg = Rgb::new(4, 6, 13);

        // Dark translucent highway backdrop + crisp outer border
        for y in mid_y..=receptor_y {
            for x in board_x0..board_x0 + total_lane_w {
                canvas.put_char(x, y, ' ', Rgb::WHITE, Some(highway_bg), false);
            }
            if board_x0 > 0 {
                canvas.put_char(board_x0 - 1, y, '┃', Rgb::CYAN.scale(0.65), Some(highway_bg), true);
            }
            if board_x0 + total_lane_w < canvas.cols {
                canvas.put_char(board_x0 + total_lane_w, y, '┃', Rgb::CYAN.scale(0.65), Some(highway_bg), true);
            }
        }

        // 130 BPM scrolling horizontal measure lines
        let beat_ms = 60_000.0 / bpm.max(60.0);
        let lead_ms = 1_350.0f32;
        let phase = (ms as f32 % beat_ms) / beat_ms;
        for b in 0..4 {
            let line_frac = (phase * 0.25 + b as f32 * 0.25).clamp(0.0, 1.0);
            let gy = (mid_y as f32 + line_frac * travel_rows) as usize;
            if gy >= mid_y && gy < receptor_y {
                for x in board_x0..board_x0 + total_lane_w {
                    canvas.put_char(x, gy, '┄', Rgb::new(34, 48, 76), Some(highway_bg), false);
                }
            }
        }

        // Crisp vertical lane dividers
        for l in 1..num_lanes {
            let gx = board_x0 + l * (lane_w + 1) - 1;
            for y in mid_y..receptor_y {
                canvas.put_char(gx, y, '│', Rgb::new(42, 60, 96), Some(highway_bg), false);
            }
        }

        let slots = words_in_window(ms.saturating_sub(240), ms + lead_ms as u64);
        let mut lane_flash = [false; 4];

        for (_cue, slot) in slots {
            let lane = ((slot.start_ms / 190) as usize) % num_lanes;
            let lx = board_x0 + lane * (lane_w + 1);
            let dt_to_hit = slot.start_ms as f32 - ms as f32;
            let frac = (1.0 - (dt_to_hit / lead_ms)).clamp(0.0, 1.04);
            let tile_y = (mid_y as f32 + frac * travel_rows).round() as isize;
            let hitting = dt_to_hit <= 85.0 && dt_to_hit >= -190.0;
            if hitting {
                lane_flash[lane] = true;
            }

            let lane_col = match lane {
                0 => Rgb::CYAN,
                1 => Rgb::new(190, 120, 255),
                2 => Rgb::GOLD,
                _ => Rgb::CRIMSON,
            };

            // Glowing vertical impact beam shooting up the lane when hit!
            if hitting {
                for by in mid_y..receptor_y {
                    let fade = (by - mid_y) as f32 / travel_rows.max(1.0);
                    let beam_col = lane_col.scale(0.18 + 0.35 * fade);
                    for bx in 0..lane_w {
                        canvas.put_char(lx + bx, by, '▒', beam_col, Some(highway_bg), false);
                    }
                }
            }

            // Long-note hold tail for emphasized words (`slot.emph`)!
            if slot.emph {
                let tail_rows = ((slot.end_ms.saturating_sub(slot.start_ms)) as f32 / 140.0).clamp(1.0, 4.0) as isize;
                for tr in 1..=tail_rows {
                    let ty = tile_y - tr;
                    if ty >= mid_y as isize && ty < receptor_y as isize {
                        let pad = lane_w.saturating_sub(4) / 2;
                        let tail = format!("{}████{}", " ".repeat(pad), " ".repeat(lane_w.saturating_sub(4 + pad)));
                        canvas.draw_text(lx as isize, ty, &tail, lane_col.scale(0.65), Some(highway_bg), false);
                    }
                }
            }

            let tile_bg = if hitting {
                if (ms / 55) % 2 == 0 { Rgb::WHITE } else { lane_col }
            } else {
                lane_col.scale(0.45)
            };
            let tile_fg = if hitting { Rgb::new(4, 6, 12) } else { Rgb::WHITE };

            let mut label: String = slot.text.chars().take(lane_w).collect();
            while label.chars().count() < lane_w {
                if (lane_w - label.chars().count()) % 2 == 0 {
                    label.insert(0, ' ');
                } else {
                    label.push(' ');
                }
            }
            if tile_y >= mid_y as isize && tile_y <= receptor_y as isize {
                canvas.draw_text(lx as isize, tile_y, &label, tile_fg, Some(tile_bg), true);
            }
        }

        // Judgment banner floating cleanly above highway when a key triggers!
        if lane_flash.iter().any(|&f| f) {
            let (j_txt, j_col) = match (ms / 240) % 3 {
                0 => ("MARVELOUS", Rgb::GOLD),
                1 => ("PERFECT", Rgb::CYAN),
                _ => ("GREAT", Rgb::MATRIX_GREEN),
            };
            let jx = board_x0 + total_lane_w / 2;
            canvas.draw_text(jx as isize - j_txt.len() as isize / 2, mid_y.saturating_sub(1) as isize, j_txt, j_col, None, true);
        }

        // Flashing piano key receptors
        for lane in 0..num_lanes {
            let lx = board_x0 + lane * (lane_w + 1);
            let flash = lane_flash[lane];
            let lcol = match lane {
                0 => Rgb::CYAN,
                1 => Rgb::VIOLET,
                2 => Rgb::GOLD,
                _ => Rgb::CRIMSON,
            };
            let rec_fg = if flash { Rgb::new(4, 6, 14) } else { lcol };
            let rec_bg = if flash { Rgb::WHITE } else { Rgb::new(10, 14, 26) };
            let key_label = match lane {
                0 => "[ D ]",
                1 => "[ F ]",
                2 => "[ J ]",
                _ => "[ K ]",
            };
            let box_s = if flash {
                "▀".repeat(lane_w)
            } else if lane_w >= 5 {
                let pad = (lane_w - 5) / 2;
                format!("{}{}{}", "═".repeat(pad), key_label, "═".repeat(lane_w - 5 - pad))
            } else {
                "═".repeat(lane_w)
            };
            canvas.draw_text(lx as isize, receptor_y as isize, &box_s, rec_fg, Some(rec_bg), flash);
        }
    }
}

/// 16-Harmonic Fourier Series Epicycle Butterfly/Star Curve
#[allow(dead_code)]
pub fn draw_fourier_butterfly(canvas: &mut Canvas, t: f32) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.28).min(canvas.px_w as f32 * 0.22);

    // Epicycle harmonics (k, amp_x, phase)
    let harms: &[(f32, f32)] = &[
        (1.0, 0.55),
        (-2.0, 0.28),
        (3.0, 0.22),
        (-4.0, 0.14),
        (5.0, 0.12),
        (-7.0, 0.08),
        (9.0, 0.06),
        (-11.0, 0.04),
    ];

    let mut x = cx;
    let mut y = cy;
    for &(freq, amp) in harms {
        let r = scale * amp;
        canvas.draw_circle(x, y, r, Rgb::CYAN.scale(0.35));
        let ang = t * 1.4 * freq;
        let nx = x + ang.cos() * r;
        let ny = y + ang.sin() * r;
        canvas.draw_line(x, y, nx, ny, Rgb::GOLD.scale(0.85));
        x = nx;
        y = ny;
    }
    canvas.plot_glow(x, y, Rgb::WHITE);

    let mut prev: Option<(f32, f32)> = None;
    for step in 0..240 {
        let kt = t - step as f32 * 0.015;
        let mut px = cx;
        let mut py = cy;
        for &(freq, amp) in harms {
            let r = scale * amp;
            let ang = kt * 1.4 * freq;
            px += ang.cos() * r;
            py += ang.sin() * r;
        }
        let col = Rgb::hsv(((step as f32 / 240.0) + t * 0.2) % 1.0, 0.9, 1.0 - step as f32 / 260.0);
        if let Some((lx, ly)) = prev {
            canvas.draw_line(lx, ly, px, py, col);
        }
        prev = Some((px, py));
    }
}

/// Real Double Pendulum RK4 Chaos Simulation
pub fn draw_double_pendulum(canvas: &mut Canvas, t: f32) {
    let cx = canvas.px_w as f32 * 0.25;
    let cy = canvas.px_h as f32 * 0.36;
    let l1 = (canvas.px_h as f32 * 0.24).max(10.0);
    let l2 = l1 * 0.85;

    // Integrate short trajectory deterministically from t-window
    let mut th1 = 2.1 + (t * 0.05).sin() * 0.2;
    let mut th2 = -1.2;
    let mut w1 = 0.0f32;
    let mut w2 = 0.0f32;
    let g = 9.81f32;
    let dt = 0.035f32;
    let steps = ((t * 14.0) as usize % 180) + 40;

    let mut prev_tip: Option<(f32, f32)> = None;
    let (mut x1, mut y1, mut x2, mut y2) = (cx, cy, cx, cy);
    for s in 0..steps {
        let d = th1 - th2;
        let den = 2.0 - (2.0 * d).cos();
        let a1 = (-g * 3.0 * th1.sin() - g * (th1 - 2.0 * th2).sin()
            - 2.0 * d.sin() * (w2 * w2 + w1 * w1 * d.cos()))
            / den;
        let a2 = (2.0 * d.sin() * (w1 * w1 * 2.0 + g * 2.0 * th1.cos() + w2 * w2 * d.cos())) / den;
        w1 = (w1 + a1 * dt).clamp(-12.0, 12.0);
        w2 = (w2 + a2 * dt).clamp(-12.0, 12.0);
        th1 += w1 * dt;
        th2 += w2 * dt;

        x1 = cx + th1.sin() * l1;
        y1 = cy + th1.cos() * l1;
        x2 = x1 + th2.sin() * l2;
        y2 = y1 + th2.cos() * l2;
        if s + 55 >= steps {
            if let Some((lx, ly)) = prev_tip {
                let fade = (s + 55 - steps) as f32 / 55.0;
                canvas.draw_line(lx, ly, x2, y2, Rgb::CRIMSON.lerp(Rgb::GOLD, fade).scale(fade));
            }
        }
        prev_tip = Some((x2, y2));
    }
    canvas.draw_line(cx, cy, x1, y1, Rgb::WHITE);
    canvas.draw_line(x1, y1, x2, y2, Rgb::CYAN);
    canvas.plot_glow(x1, y1, Rgb::WHITE);
    canvas.plot_glow(x2, y2, Rgb::GOLD);
}

/// Quantum Bloch Sphere |ψ⟩ = cos(θ/2)|0⟩ + e^{iφ}sin(θ/2)|1⟩
#[allow(dead_code)]
pub fn draw_bloch_sphere(canvas: &mut Canvas, t: f32) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let r = (canvas.px_h as f32 * 0.34).min(canvas.px_w as f32 * 0.26);

    canvas.draw_circle(cx, cy, r, Rgb::CYAN.scale(0.65));
    // Equator ellipse
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=72 {
        let a = (i as f32 / 72.0) * std::f32::consts::TAU;
        let px = cx + a.cos() * r;
        let py = cy + a.sin() * r * 0.32;
        if let Some((lx, ly)) = prev {
            canvas.draw_line(lx, ly, px, py, Rgb::VIOLET.scale(0.7));
        }
        prev = Some((px, py));
    }
    // Precessing state vector |ψ⟩
    let theta = 0.9 + 0.7 * (t * 0.8).sin();
    let phi = t * 2.2;
    let vx = cx + theta.sin() * phi.cos() * r;
    let vy = cy - theta.cos() * r + theta.sin() * phi.sin() * r * 0.32;
    canvas.draw_line(cx, cy, vx, vy, Rgb::GOLD);
    canvas.plot_glow(vx, vy, Rgb::WHITE);
}

/// Smooth GPU-style Plasma Metaball Shader on background cells
#[allow(dead_code)]
pub fn draw_plasma_metaballs(canvas: &mut Canvas, t: f32) {
    let cols = canvas.cols.max(1) as f32;
    let rows = canvas.rows.max(1) as f32;
    let b1x = 0.5 + 0.3 * (t * 1.1).cos();
    let b1y = 0.5 + 0.28 * (t * 1.5).sin();
    let b2x = 0.5 - 0.32 * (t * 0.9).sin();
    let b2y = 0.5 + 0.25 * (t * 1.3).cos();

    for y in 0..canvas.rows {
        let ny = y as f32 / rows;
        for x in 0..canvas.cols {
            let nx = x as f32 / cols;
            let d1 = ((nx - b1x).powi(2) * 2.2 + (ny - b1y).powi(2)).max(0.004);
            let d2 = ((nx - b2x).powi(2) * 2.2 + (ny - b2y).powi(2)).max(0.004);
            let field = (0.015 / d1 + 0.015 / d2).min(1.6);
            if field > 0.22 {
                let hue = ((field * 0.35) + t * 0.12) % 1.0;
                canvas.add_bg(x, y, Rgb::hsv(hue, 0.85, (field * 0.32).min(0.45)));
            }
        }
    }
}

/// Maurer Rose: r = sin(n * k * d), straight chords linking polar vertices
#[allow(dead_code)]
pub fn draw_maurer_rose(canvas: &mut Canvas, t: f32, n: f32, d_deg: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.38).min(canvas.px_w as f32 * 0.30);
    let d_rad = (d_deg + (t * 2.5).sin() * 4.0).to_radians();
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=180 {
        let k = i as f32 * d_rad;
        let r = (n * k).sin() * scale;
        let x = cx + r * k.cos() * 1.08;
        let y = cy + r * k.sin() * 0.92;
        if let Some((lx, ly)) = prev {
            let col = col_a.lerp(col_b, (i as f32 / 180.0 + t * 0.15).fract());
            canvas.draw_line(lx, ly, x, y, col.scale(0.8));
        }
        prev = Some((x, y));
    }
    // Outer envelope rose
    let mut prev2: Option<(f32, f32)> = None;
    for i in 0..=240 {
        let th = (i as f32 / 240.0) * std::f32::consts::TAU;
        let r = (n * th).sin() * scale;
        let x = cx + r * th.cos() * 1.08;
        let y = cy + r * th.sin() * 0.92;
        if let Some((lx, ly)) = prev2 {
            canvas.draw_line(lx, ly, x, y, Rgb::WHITE);
        }
        prev2 = Some((x, y));
    }
}

/// 3D Harmonic Lissajous Knot projected into Braille subpixels
pub fn draw_lissajous_knot(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let rx = canvas.px_w as f32 * 0.30;
    let ry = canvas.px_h as f32 * 0.32;
    let (cr, sr) = ((t * 0.55).cos(), (t * 0.55).sin());
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=260 {
        let u = (i as f32 / 260.0) * std::f32::consts::TAU;
        let x = (3.0 * u + t * 0.8).sin();
        let y = (4.0 * u).sin();
        let z = (5.0 * u - t * 0.5).cos();
        let px_3 = x * cr - z * sr;
        let pz_3 = x * sr + z * cr;
        let p = 2.0 / (3.2 - pz_3);
        let sx = cx + px_3 * p * rx;
        let sy = cy + y * p * ry;
        if let Some((lx, ly)) = prev {
            let c = col_a.lerp(col_b, (i as f32 / 260.0 + t * 0.25).fract());
            canvas.draw_line(lx, ly, sx, sy, c);
        }
        prev = Some((sx, sy));
    }
}

/// Aizawa 3D Toroidal Strange Attractor
pub fn draw_aizawa_attractor(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.53;
    let scale = (canvas.px_h as f32 * 0.24).min(canvas.px_w as f32 * 0.20);
    let (a, b, c, d, e, f) = (0.95f32, 0.7f32, 0.6f32, 3.5f32, 0.25f32, 0.1f32);
    let (mut x, mut y, mut z) = (0.1f32, 0.0f32, 0.0f32);
    let dt = 0.015f32;
    let (cr, sr) = ((t * 0.45).cos(), (t * 0.45).sin());
    let mut prev: Option<(f32, f32)> = None;
    let steps = 850usize;
    for i in 0..steps {
        let dx = (z - b) * x - d * y;
        let dy = d * x + (z - b) * y;
        let dz = c + a * z - (z * z * z) / 3.0 - (x * x + y * y) * (1.0 + e * z) + f * z * x * x * x;
        x += dx * dt;
        y += dy * dt;
        z += dz * dt;
        if x.abs() > 8.0 || y.abs() > 8.0 || z.abs() > 8.0 {
            x = 0.1;
            y = 0.0;
            z = 0.0;
            prev = None;
            continue;
        }
        if i > 30 {
            let rx = x * cr - y * sr;
            let sx = cx + rx * scale * 1.15;
            let sy = cy - (z - 0.65) * scale;
            if let Some((lx, ly)) = prev {
                let col = col_a.lerp(col_b, i as f32 / steps as f32);
                canvas.draw_line(lx, ly, sx, sy, col);
            }
            prev = Some((sx, sy));
        }
    }
}

/// Barnsley Fern IFS Chaos Game fractal
pub fn draw_barnsley_fern(canvas: &mut Canvas, t: f32, col: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let base_y = canvas.px_h as f32 * 0.90;
    let scale = (canvas.px_h as f32 * 0.082).max(3.0);
    let sway = (t * 1.2).sin() * 0.04;
    let (mut x, mut y) = (0.0f32, 0.0f32);
    let mut rng = 0xFE12_B4A9_0017u64;
    for _ in 0..1600 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let r = (rng % 100) as u32;
        let (nx, ny) = if r == 0 {
            (0.0, 0.16 * y)
        } else if r < 86 {
            (0.85 * x + (0.04 + sway) * y, -0.04 * x + 0.85 * y + 1.6)
        } else if r < 93 {
            (0.20 * x - 0.26 * y, 0.23 * x + 0.22 * y + 1.6)
        } else {
            (-0.15 * x + 0.28 * y, 0.26 * x + 0.24 * y + 0.44)
        };
        x = nx;
        y = ny;
        let px = cx + x * scale * 1.5;
        let py = base_y - y * scale;
        let shade = (0.4 + y * 0.06).clamp(0.35, 1.0);
        canvas.plot_px(px.round() as i32, py.round() as i32, col.scale(shade));
    }
}

/// Heighway Dragon Fractal Curve folding live
#[allow(dead_code)]
pub fn draw_dragon_curve(canvas: &mut Canvas, t: f32, order: u32, col_a: Rgb, col_b: Rgb) {
    let segs = 1usize << order.min(10);
    let mut dir = 0i32; // 0=+x, 1=+y, 2=-x, 3=-y
    let mut pts = Vec::with_capacity(segs + 1);
    let (mut x, mut y) = (0.0f32, 0.0f32);
    pts.push((x, y));
    for i in 1..=segs {
        let low = i & i.wrapping_neg();
        let turn = if (i / (low * 2)) % 2 == 0 { 1 } else { -1 };
        dir = (dir + turn).rem_euclid(4);
        match dir {
            0 => x += 1.0,
            1 => y += 1.0,
            2 => x -= 1.0,
            _ => y -= 1.0,
        }
        pts.push((x, y));
    }
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for &(px, py) in &pts {
        min_x = min_x.min(px);
        max_x = max_x.max(px);
        min_y = min_y.min(py);
        max_y = max_y.max(py);
    }
    let w = (max_x - min_x).max(1.0);
    let h = (max_y - min_y).max(1.0);
    let scale = ((canvas.px_w as f32 * 0.65) / w).min((canvas.px_h as f32 * 0.62) / h);
    let mid_x = (min_x + max_x) * 0.5;
    let mid_y = (min_y + max_y) * 0.5;
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let (cr, sr) = ((t * 0.35).cos(), (t * 0.35).sin());
    let draw_count = (((t * 1.4).sin() * 0.5 + 0.55).clamp(0.15, 1.0) * pts.len() as f32) as usize;
    let mut prev: Option<(f32, f32)> = None;
    for (i, &(px, py)) in pts.iter().take(draw_count.max(2)).enumerate() {
        let rx = (px - mid_x) * scale;
        let ry = (py - mid_y) * scale;
        let sx = cx + (rx * cr - ry * sr);
        let sy = cy + (rx * sr + ry * cr) * 0.88;
        if let Some((lx, ly)) = prev {
            let c = col_a.lerp(col_b, i as f32 / pts.len() as f32);
            canvas.draw_line(lx, ly, sx, sy, c);
        }
        prev = Some((sx, sy));
    }
}

/// Golden-Angle Phyllotaxis Spiral (theta = n * 137.508 deg)
pub fn draw_phyllotaxis(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let max_r = (canvas.px_h as f32 * 0.42).min(canvas.px_w as f32 * 0.36);
    let golden = 2.3999632f32; // pi * (3 - sqrt(5))
    let count = 360usize;
    let c_step = max_r / (count as f32).sqrt();
    let spin = t * 0.65;
    for n in 1..count {
        let ang = n as f32 * golden + spin;
        let r = c_step * (n as f32).sqrt() * (1.0 + 0.06 * (t * 3.0 + n as f32 * 0.05).sin());
        let px = cx + ang.cos() * r * 1.1;
        let py = cy + ang.sin() * r * 0.90;
        let frac = n as f32 / count as f32;
        let col = col_a.lerp(col_b, (frac + t * 0.12).fract());
        if n % 3 == 0 {
            canvas.plot_glow(px, py, col);
        } else {
            canvas.plot_px(px.round() as i32, py.round() as i32, col);
        }
    }
}

/// Rotating 3D Wireframe Mobius Strip / Twisted Manifold
#[allow(dead_code)]
pub fn draw_klein_mobius(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.25).min(canvas.px_w as f32 * 0.21);
    let (ca, sa) = ((t * 0.7).cos(), (t * 0.7).sin());
    let (cb, sb) = ((t * 0.45).cos(), (t * 0.45).sin());
    let u_steps = 44usize;
    let v_steps = 5usize;
    for vi in 0..v_steps {
        let v = (vi as f32 / (v_steps - 1) as f32) * 1.0 - 0.5;
        let mut prev: Option<(f32, f32)> = None;
        for ui in 0..=u_steps {
            let u = (ui as f32 / u_steps as f32) * std::f32::consts::TAU;
            let r = 1.5 + v * (u * 0.5).cos();
            let x = r * u.cos();
            let y = r * u.sin();
            let z = v * (u * 0.5).sin();
            // Rotate X and Y
            let ry = y * ca - z * sa;
            let rz = y * sa + z * ca;
            let rx = x * cb + rz * sb;
            let rz2 = -x * sb + rz * cb;
            let p = 2.6 / (4.4 - rz2);
            let sx = cx + rx * p * scale * 1.2;
            let sy = cy + ry * p * scale;
            if let Some((lx, ly)) = prev {
                let col = col_a.lerp(col_b, vi as f32 / v_steps as f32);
                canvas.draw_line(lx, ly, sx, sy, col);
            }
            prev = Some((sx, sy));
        }
    }
}

/// Fresnel / Euler Clothoid Spiral (integral of cos(s^2), sin(s^2))
#[allow(dead_code)]
pub fn draw_euler_spiral(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.42).min(canvas.px_w as f32 * 0.34);
    let ds = 0.032f32;
    let rot = t * 0.5;
    let (cr, sr) = (rot.cos(), rot.sin());
    for sign in [-1.0f32, 1.0f32] {
        let mut sx = 0.0f32;
        let mut sy = 0.0f32;
        let mut prev: Option<(f32, f32)> = None;
        for i in 0..210 {
            let s = i as f32 * ds;
            sx += (s * s).cos() * ds * sign;
            sy += (s * s).sin() * ds * sign;
            let rx = (sx * cr - sy * sr) * scale;
            let ry = (sx * sr + sy * cr) * scale * 0.9;
            let px = cx + rx;
            let py = cy + ry;
            if let Some((lx, ly)) = prev {
                let c = col_a.lerp(col_b, (i as f32 / 210.0 + t * 0.2).fract());
                canvas.draw_line(lx, ly, px, py, c);
            }
            prev = Some((px, py));
        }
    }
}

/// Radial Hyperspace Starfield Warp streaking outward
#[allow(dead_code)]
pub fn draw_hyperspace_stars(canvas: &mut Canvas, t: f32, speed: f32, col: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let max_r = (cx * cx + cy * cy).sqrt();
    let count = 54usize;
    for i in 0..count {
        let fi = i as f32;
        let ang = fi * 2.39996 + (t * 0.08);
        let phase = (t * speed + fi * 0.137).fract();
        let r0 = phase.powf(2.1) * max_r;
        let r1 = (phase + 0.08).min(1.0).powf(2.1) * max_r;
        let c = col.scale(0.35 + phase * 0.65);
        canvas.draw_line(
            cx + ang.cos() * r0,
            cy + ang.sin() * r0 * 0.9,
            cx + ang.cos() * r1,
            cy + ang.sin() * r1 * 0.9,
            c,
        );
    }
}

/// Twin Peaks Red Room Perspective B/W Chevron Floor (pure visual, zero text!)
pub fn draw_red_room_floor(canvas: &mut Canvas, t: f32) {
    let start_row = (canvas.rows * 62) / 100;
    let rows = canvas.rows;
    let cols = canvas.cols;
    let horizon_rows = (rows.saturating_sub(start_row)).max(1) as f32;
    for y in start_row..rows {
        let depth = (y - start_row + 1) as f32 / horizon_rows;
        let z = 1.0 / depth.max(0.08);
        for x in 0..cols {
            let nx = (x as f32 / cols.max(1) as f32 - 0.5) * 2.0;
            let u = nx * z * 1.4;
            let zig = (u.abs() * 1.6).rem_euclid(2.0);
            let band = ((z * 0.9 - t * 2.8) + (if zig < 1.0 { zig } else { 2.0 - zig }) * 1.2)
                .floor() as i32;
            let white = band & 1 == 0;
            let shade = (depth * 1.15).clamp(0.18, 0.85);
            let c = if white {
                Rgb::new(230, 224, 215).scale(shade)
            } else {
                Rgb::new(16, 10, 14)
            };
            canvas.set_bg(x, y, c);
        }
    }
}

/// Live Animated Voronoi Cellular Mosaic on background
#[allow(dead_code)]
pub fn draw_voronoi_bg(canvas: &mut Canvas, t: f32) {
    let mut seeds = [(0.0f32, 0.0f32); 7];
    for (i, s) in seeds.iter_mut().enumerate() {
        let f = i as f32;
        s.0 = 0.5 + 0.42 * (t * (0.45 + f * 0.11) + f * 1.7).cos();
        s.1 = 0.5 + 0.38 * (t * (0.55 + f * 0.09) + f * 2.3).sin();
    }
    let cols = canvas.cols.max(1) as f32;
    let rows = canvas.rows.max(1) as f32;
    for y in 0..canvas.rows {
        let ny = y as f32 / rows;
        for x in 0..canvas.cols {
            let nx = x as f32 / cols;
            let mut d1 = 999.0f32;
            let mut d2 = 999.0f32;
            let mut best = 0usize;
            for (i, &(sx, sy)) in seeds.iter().enumerate() {
                let d = (nx - sx).powi(2) * 2.1 + (ny - sy).powi(2);
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                    best = i;
                } else if d < d2 {
                    d2 = d;
                }
            }
            let edge = ((d2.sqrt() - d1.sqrt()) < 0.025) as i32 as f32;
            let hue = ((best as f32 / 7.0) + t * 0.06).fract();
            let col = Rgb::hsv(hue, 0.78, 0.14 + edge * 0.42);
            canvas.add_bg(x, y, col);
        }
    }
}

/// Burning Ship Chaos Fractal background (ChallengeIllegal / Hell mode!)
#[allow(dead_code)]
pub fn draw_burning_ship_bg(canvas: &mut Canvas, t: f32) {
    let cols = canvas.cols.max(1) as f32;
    let rows = canvas.rows.max(1) as f32;
    let zoom = 1.4 + (t * 0.35).sin().abs() * 3.0;
    for y in 0..canvas.rows {
        let ci = (y as f32 / rows - 0.55) * 2.2 / zoom - 0.08;
        for x in 0..canvas.cols {
            let cr = (x as f32 / cols - 0.5) * 3.4 / zoom - 1.75;
            let (mut zr, mut zi) = (0.0f32, 0.0f32);
            let mut iter = 0;
            let max_iter = 20;
            while zr * zr + zi * zi <= 4.0 && iter < max_iter {
                let nr = zr * zr - zi * zi + cr;
                zi = (2.0 * zr.abs() * zi.abs()) + ci;
                zr = nr;
                iter += 1;
            }
            if iter < max_iter {
                let f = iter as f32 / max_iter as f32;
                let col = Rgb::new(40, 2, 10).lerp(Rgb::CRIMSON, f).lerp(Rgb::GOLD, (f * f) * 0.6);
                canvas.add_bg(x, y, col.scale(0.55));
            }
        }
    }
}

/// Turing-Complete Rule 110 Elementary Cellular Automaton strip along a row
#[allow(dead_code)]
pub fn draw_rule110_strip(canvas: &mut Canvas, y: usize, frame: u64, col: Rgb) {
    if y >= canvas.rows || canvas.cols < 8 {
        return;
    }
    let w = canvas.cols;
    let mut row = vec![0u8; w];
    row[w - 2] = 1;
    row[(frame as usize / 2) % w] = 1;
    let gens = ((frame / 2) % 64) as usize + 6;
    for _ in 0..gens {
        let mut next = vec![0u8; w];
        for i in 0..w {
            let l = row[(i + w - 1) % w];
            let c = row[i];
            let r = row[(i + 1) % w];
            let pat = (l << 2) | (c << 1) | r;
            next[i] = ((110u8 >> pat) & 1) as u8;
        }
        row = next;
    }
    for (x, &v) in row.iter().enumerate() {
        if v == 1 {
            canvas.put_char(x, y, '▪', col, None, false);
        }
    }
}

/// Beat-reactive vertical oscilloscope / spectrum edge rails on wide screens (1920x1080!)
pub fn draw_edge_spectrum(canvas: &mut Canvas, ms: u64, energy: f32, col_a: Rgb, col_b: Rgb) {
    if canvas.cols < 92 || canvas.rows < 20 {
        return;
    }
    let t = ms as f32 / 1000.0;
    let top = 13usize.min(canvas.rows.saturating_sub(4));
    let bot = canvas.rows.saturating_sub(2);
    let levels = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];
    for y in top..bot {
        let fy = (y - top) as f32 / (bot - top).max(1) as f32;
        let v_l = ((t * 9.0 + fy * 11.0).sin().abs() * 0.6
            + (t * 4.3 + fy * 23.0).cos().abs() * 0.4)
            * energy;
        let v_r = ((t * 8.4 - fy * 13.0).cos().abs() * 0.6
            + (t * 5.1 + fy * 19.0).sin().abs() * 0.4)
            * energy;
        let il = (v_l.clamp(0.0, 1.0) * 8.0) as usize;
        let ir = (v_r.clamp(0.0, 1.0) * 8.0) as usize;
        let cl = col_a.lerp(col_b, fy).scale(0.8);
        let cr = col_b.lerp(col_a, fy).scale(0.8);
        if il > 0 {
            canvas.put_char(0, y, levels[il], cl, None, false);
        }
        if ir > 0 {
            canvas.put_char(canvas.cols - 1, y, levels[ir], cr, None, false);
        }
    }
}

/// CRT Phosphor Beam Power-Off Collapse
pub fn draw_crt_collapse(canvas: &mut Canvas, prog: f32) {
    let prog = prog.clamp(0.0, 1.0);
    canvas.clear(Rgb::new(2, 4, 8));
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    if prog < 0.65 {
        let f = prog / 0.65;
        let half_w = (cx * (1.0 - f * 0.92)).max(2.0);
        let half_h = ((cy * (1.0 - f).powi(3))).max(0.5);
        canvas.fill_rect(cx - half_w, cy - half_h, half_w * 2.0, half_h * 2.0, Rgb::WHITE);
        canvas.draw_line(cx - half_w, cy, cx + half_w, cy, Rgb::CYAN);
    } else if prog < 0.95 {
        let f = (prog - 0.65) / 0.30;
        let r = (3.5 * (1.0 - f)).max(0.5);
        canvas.draw_circle(cx, cy, r, Rgb::WHITE.scale(1.0 - f * 0.5));
        canvas.plot_glow(cx, cy, Rgb::WHITE);
    }
}

/// Rössler 3D Strange Attractor (vortex ribbon spiralling into chaos)
pub fn draw_rossler_attractor(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.56;
    let scale = (canvas.px_h as f32 / 34.0).min(canvas.px_w as f32 / 46.0);
    let (a, b, c) = (0.2f32, 0.2f32, 5.7f32);
    let (mut x, mut y, mut z) = (0.1f32, 0.0f32, 0.0f32);
    let dt = 0.03f32;
    let (cr, sr) = ((t * 0.5).cos(), (t * 0.5).sin());
    let mut prev: Option<(f32, f32)> = None;
    let steps = 820usize;
    for i in 0..steps {
        let dx = -y - z;
        let dy = x + a * y;
        let dz = b + z * (x - c);
        x += dx * dt;
        y += dy * dt;
        z += dz * dt;
        if x.abs() > 30.0 || y.abs() > 30.0 || z.abs() > 40.0 {
            x = 0.1;
            y = 0.0;
            z = 0.0;
            prev = None;
            continue;
        }
        if i > 40 {
            let rx = x * cr - y * sr;
            let ry = x * sr + y * cr;
            let sx = cx + rx * scale * 1.15;
            let sy = cy - (z * 0.65 - ry * 0.35 - 2.0) * scale;
            if let Some((lx, ly)) = prev {
                let col = col_a.lerp(col_b, i as f32 / steps as f32);
                canvas.draw_line(lx, ly, sx, sy, col);
            }
            prev = Some((sx, sy));
        }
    }
}

/// Halvorsen 3-Fold Cyclically Symmetric Strange Attractor
pub fn draw_halvorsen_attractor(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.52;
    let scale = (canvas.px_h as f32 / 24.0).min(canvas.px_w as f32 / 30.0);
    let a = 1.89f32;
    let (mut x, mut y, mut z) = (-1.48f32, -1.51f32, 2.04f32);
    let dt = 0.008f32;
    let (cr, sr) = ((t * 0.42).cos(), (t * 0.42).sin());
    let (cb, sb) = ((t * 0.27).cos(), (t * 0.27).sin());
    let mut prev: Option<(f32, f32)> = None;
    let steps = 820usize;
    for i in 0..steps {
        let dx = -a * x - 4.0 * y - 4.0 * z - y * y;
        let dy = -a * y - 4.0 * z - 4.0 * x - z * z;
        let dz = -a * z - 4.0 * x - 4.0 * y - x * x;
        x += dx * dt;
        y += dy * dt;
        z += dz * dt;
        if x.abs() > 30.0 || y.abs() > 30.0 || z.abs() > 30.0 {
            x = -1.48;
            y = -1.51;
            z = 2.04;
            prev = None;
            continue;
        }
        if i > 20 {
            let rx = x * cr - z * sr;
            let rz = x * sr + z * cr;
            let ry = y * cb - rz * sb;
            let sx = cx + rx * scale * 1.1;
            let sy = cy - ry * scale * 0.9;
            if let Some((lx, ly)) = prev {
                let col = col_a.lerp(col_b, (i as f32 / steps as f32 + t * 0.1).fract());
                canvas.draw_line(lx, ly, sx, sy, col);
            }
            prev = Some((sx, sy));
        }
    }
}

/// Thomas Cyclically Symmetric Strange Attractor (smooth luminous 3D figure-8 nebula)
#[allow(dead_code)]
pub fn draw_thomas_attractor(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 / 9.2).min(canvas.px_w as f32 / 12.0);
    let b = 0.208186f32;
    let (mut x, mut y, mut z) = (1.1f32, 1.1f32, -0.01f32);
    let dt = 0.12f32;
    let (cr, sr) = ((t * 0.35).cos(), (t * 0.35).sin());
    let mut prev: Option<(f32, f32)> = None;
    let steps = 760usize;
    for i in 0..steps {
        let dx = y.sin() - b * x;
        let dy = z.sin() - b * y;
        let dz = x.sin() - b * z;
        x += dx * dt;
        y += dy * dt;
        z += dz * dt;
        let rx = x * cr - z * sr;
        let sx = cx + rx * scale * 1.05;
        let sy = cy - y * scale * 0.88;
        if let Some((lx, ly)) = prev {
            let col = col_a.lerp(col_b, (i as f32 / steps as f32 + t * 0.18).fract());
            canvas.draw_line(lx, ly, sx, sy, col);
        }
        prev = Some((sx, sy));
    }
}

/// Modular Times-Table Circle Cardioid / Nephroid (i -> (i * m) mod N)
pub fn draw_epicycloid_cardioid(canvas: &mut Canvas, t: f32, base_mult: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let r = (canvas.px_h as f32 * 0.40).min(canvas.px_w as f32 * 0.34);
    let n = 120usize;
    let mult = base_mult + (t * 0.35).sin() * 1.4;
    canvas.draw_circle(cx, cy, r, Rgb::WHITE.scale(0.5));
    for i in 0..n {
        let a0 = (i as f32 / n as f32) * std::f32::consts::TAU + t * 0.15;
        let a1 = ((i as f32 * mult) / n as f32) * std::f32::consts::TAU + t * 0.15;
        let x0 = cx + a0.cos() * r * 1.08;
        let y0 = cy + a0.sin() * r * 0.92;
        let x1 = cx + a1.cos() * r * 1.08;
        let y1 = cy + a1.sin() * r * 0.92;
        let col = col_a.lerp(col_b, (i as f32 / n as f32 + t * 0.12).fract()).scale(0.75);
        canvas.draw_line(x0, y0, x1, y1, col);
    }
}

/// Rotating 3D (p, q) Torus Knot (e.g. Trefoil p=2, q=3 or Cinquefoil p=2, q=5)
pub fn draw_trefoil_knot(canvas: &mut Canvas, t: f32, p: f32, q: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.14).min(canvas.px_w as f32 * 0.115);
    let (cr, sr) = ((t * 0.65).cos(), (t * 0.65).sin());
    let (cb, sb) = ((t * 0.38).cos(), (t * 0.38).sin());
    let steps = 220usize;
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=steps {
        let u = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let r_ring = 2.0 + (q * u).cos();
        let x = r_ring * (p * u).cos();
        let y = r_ring * (p * u).sin();
        let z = -(q * u).sin();
        let rx = x * cr - z * sr;
        let rz = x * sr + z * cr;
        let ry = y * cb - rz * sb;
        let persp = 3.2 / (5.2 - rz);
        let sx = cx + rx * persp * scale * 1.4;
        let sy = cy + ry * persp * scale * 1.15;
        if let Some((lx, ly)) = prev {
            let c = col_a.lerp(col_b, (i as f32 / steps as f32 + t * 0.2).fract());
            canvas.draw_line(lx, ly, sx, sy, c);
            canvas.plot_glow(sx, sy, c.scale(0.65));
        }
        prev = Some((sx, sy));
    }
}

/// 4-Pendulum Damped Harmonograph (Victorian spirograph weave)
pub fn draw_harmonograph(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let rx = canvas.px_w as f32 * 0.20;
    let ry = canvas.px_h as f32 * 0.22;
    let p1 = t * 0.45;
    let p2 = t * 0.28;
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..380 {
        let u = i as f32 * 0.045;
        let damp = (-u * 0.045).exp();
        let x = damp * ((2.0 * u + p1).sin() + (3.01 * u + p2).sin());
        let y = damp * ((2.01 * u).cos() + (3.0 * u - p1).sin());
        let sx = cx + x * rx;
        let sy = cy + y * ry;
        if let Some((lx, ly)) = prev {
            let c = col_a.lerp(col_b, (i as f32 / 380.0 + t * 0.1).fract());
            canvas.draw_line(lx, ly, sx, sy, c.scale(0.85));
        }
        prev = Some((sx, sy));
    }
}

/// Famous Chenciner–Montgomery Periodic 3-Body Figure-Eight Orbit!
pub fn draw_gravity_nbody(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.42).min(canvas.px_w as f32 * 0.34);
    let cols = [col_a, col_b, Rgb::GOLD];

    // Exact Chenciner-Montgomery figure-8 initial state
    let mut px = [0.97000436f32, -0.97000436, 0.0];
    let mut py = [-0.24308753f32, 0.24308753, 0.0];
    let mut vx = [0.46620368f32, 0.46620368, -0.93240737];
    let mut vy = [0.43236573f32, 0.43236573, -0.86473146];
    let dt = 0.015f32;
    let total_steps = ((t * 45.0) as usize % 420) + 120;
    let trail = 75usize;
    let mut prev = [None::<(f32, f32)>; 3];

    for s in 0..total_steps {
        let mut ax = [0.0f32; 3];
        let mut ay = [0.0f32; 3];
        for i in 0..3 {
            for j in 0..3 {
                if i == j {
                    continue;
                }
                let dx = px[j] - px[i];
                let dy = py[j] - py[i];
                let d2 = (dx * dx + dy * dy + 0.01).powf(1.5);
                ax[i] += dx / d2;
                ay[i] += dy / d2;
            }
        }
        for i in 0..3 {
            vx[i] += ax[i] * dt;
            vy[i] += ay[i] * dt;
            px[i] += vx[i] * dt;
            py[i] += vy[i] * dt;
        }
        if s + trail >= total_steps {
            let fade = (s + trail - total_steps) as f32 / trail as f32;
            for i in 0..3 {
                let sx = cx + px[i] * scale * 1.1;
                let sy = cy + py[i] * scale * 0.9;
                if let Some((lx, ly)) = prev[i] {
                    canvas.draw_line(lx, ly, sx, sy, cols[i].scale(fade));
                }
                prev[i] = Some((sx, sy));
            }
        }
    }
    for i in 0..3 {
        let sx = cx + px[i] * scale * 1.1;
        let sy = cy + py[i] * scale * 0.9;
        canvas.draw_circle(sx, sy, 2.5, Rgb::WHITE);
        canvas.plot_glow(sx, sy, cols[i]);
    }
}

/// Sierpiński Triangle Chaos Game Fractal
#[allow(dead_code)]
pub fn draw_sierpinski_chaos(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.54;
    let r = (canvas.px_h as f32 * 0.44).min(canvas.px_w as f32 * 0.36);
    let rot = t * 0.25;
    let verts = [
        (cx + (rot - std::f32::consts::FRAC_PI_2).cos() * r, cy + (rot - std::f32::consts::FRAC_PI_2).sin() * r * 0.9),
        (cx + (rot + 0.5236).cos() * r, cy + (rot + 0.5236).sin() * r * 0.9),
        (cx + (rot + 2.618).cos() * r, cy + (rot + 2.618).sin() * r * 0.9),
    ];
    let mut x = cx;
    let mut y = cy;
    let mut rng = 0x51E2_9140_C0DEu64;
    for i in 0..1400 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let v = (rng % 3) as usize;
        x = (x + verts[v].0) * 0.5;
        y = (y + verts[v].1) * 0.5;
        if i > 12 {
            let c = if v == 0 { col_a } else if v == 1 { col_b } else { Rgb::GOLD };
            canvas.plot_px(x.round() as i32, y.round() as i32, c);
        }
    }
}

/// Hilbert Space-Filling Curve drawing itself live in rainbow gradient
pub fn draw_hilbert_curve(canvas: &mut Canvas, t: f32, order: u32, col_a: Rgb, col_b: Rgb) {
    let n = 1usize << order.min(4);
    let total = n * n;
    let scale_x = (canvas.px_w as f32 * 0.62) / n.max(1) as f32;
    let scale_y = (canvas.px_h as f32 * 0.68) / n.max(1) as f32;
    let scale = scale_x.min(scale_y);
    let x0 = canvas.px_w as f32 * 0.5 - (n as f32 - 1.0) * scale * 0.5;
    let y0 = canvas.px_h as f32 * 0.5 - (n as f32 - 1.0) * scale * 0.5;
    let d2xy = |n: usize, mut d: usize| -> (usize, usize) {
        let mut x = 0usize;
        let mut y = 0usize;
        let mut s = 1usize;
        while s < n {
            let rx = 1 & (d / 2);
            let ry = 1 & (d ^ rx);
            if ry == 0 {
                if rx == 1 {
                    x = s.saturating_sub(1).saturating_sub(x);
                    y = s.saturating_sub(1).saturating_sub(y);
                }
                std::mem::swap(&mut x, &mut y);
            }
            x += s * rx;
            y += s * ry;
            d /= 4;
            s *= 2;
        }
        (x, y)
    };
    let head = (((t * 0.32).fract()) * total as f32) as usize;
    let mut prev: Option<(f32, f32)> = None;
    for d in 0..=head.max(1).min(total - 1) {
        let (gx, gy) = d2xy(n, d);
        let px = x0 + gx as f32 * scale;
        let py = y0 + gy as f32 * scale;
        if let Some((lx, ly)) = prev {
            let col = col_a.lerp(col_b, d as f32 / total as f32);
            canvas.draw_line(lx, ly, px, py, col);
        }
        prev = Some((px, py));
    }
}

/// Poincaré Disk Hyperbolic Geodesic Arcs rotating smoothly
pub fn draw_hyperbolic_poincare(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let r = (canvas.px_h as f32 * 0.40).min(canvas.px_w as f32 * 0.34);
    canvas.draw_circle(cx, cy, r, Rgb::WHITE);
    let arms = 12usize;
    for i in 0..arms {
        let a = t * 0.35 + (i as f32 / arms as f32) * std::f32::consts::TAU;
        let b = a + 1.05 + 0.35 * (t * 0.7).sin();
        let x0 = cx + a.cos() * r * 1.08;
        let y0 = cy + a.sin() * r * 0.92;
        let x1 = cx + b.cos() * r * 1.08;
        let y1 = cy + b.sin() * r * 0.92;
        // Pull midpoint toward center to mimic hyperbolic orthogonal arc
        let pull = 0.25 + 0.15 * (t * 1.2 + i as f32).sin().abs();
        let mx = cx + ((x0 + x1) * 0.5 - cx) * pull;
        let my = cy + ((y0 + y1) * 0.5 - cy) * pull;
        let col = col_a.lerp(col_b, i as f32 / arms as f32);
        let mut prev: Option<(f32, f32)> = None;
        for s in 0..=20 {
            let u = s as f32 / 20.0;
            let iu = 1.0 - u;
            let bx = iu * iu * x0 + 2.0 * iu * u * mx + u * u * x1;
            let by = iu * iu * y0 + 2.0 * iu * u * my + u * u * y1;
            if let Some((lx, ly)) = prev {
                canvas.draw_line(lx, ly, bx, by, col);
            }
            prev = Some((bx, by));
        }
    }
}

/// Live Animated Vector Curl Field Needles
#[allow(dead_code)]
pub fn draw_vector_field(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cols = canvas.px_w as f32;
    let rows = canvas.px_h as f32;
    let step_x = (cols / 14.0).max(8.0);
    let step_y = (rows / 9.0).max(8.0);
    let mut y = step_y * 0.6;
    while y < rows - step_y * 0.4 {
        let mut x = step_x * 0.6;
        while x < cols - step_x * 0.4 {
            let nx = (x / cols - 0.5) * 6.0;
            let ny = (y / rows - 0.5) * 4.5;
            let vx = (ny + t * 1.3).sin();
            let vy = (nx - t * 1.1).cos();
            let len = (vx * vx + vy * vy).sqrt().max(0.01);
            let ux = (vx / len) * (step_x * 0.34);
            let uy = (vy / len) * (step_y * 0.34);
            let col = col_a.lerp(col_b, ((nx + ny + 6.0) / 12.0).clamp(0.0, 1.0)).scale(0.65);
            canvas.draw_line(x - ux, y - uy, x + ux, y + uy, col);
            canvas.plot_px((x + ux).round() as i32, (y + uy).round() as i32, Rgb::WHITE);
            x += step_x;
        }
        y += step_y;
    }
}

/// Recursive Breathing Apollonian-style Circle Packing
#[allow(dead_code)]
pub fn draw_apollonian_gasket(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    fn pack(canvas: &mut Canvas, cx: f32, cy: f32, r: f32, depth: u32, t: f32, col_a: Rgb, col_b: Rgb) {
        if depth == 0 || r < 3.0 {
            return;
        }
        let col = col_a.lerp(col_b, depth as f32 / 4.0);
        canvas.draw_circle(cx, cy, r, col);
        let child_r = r * 0.464;
        let dist = r - child_r;
        for k in 0..3 {
            let a = t * 0.45 * if depth % 2 == 0 { 1.0 } else { -1.0 } + (k as f32) * (std::f32::consts::TAU / 3.0);
            pack(
                canvas,
                cx + a.cos() * dist,
                cy + a.sin() * dist * 0.92,
                child_r,
                depth - 1,
                t,
                col_a,
                col_b,
            );
        }
    }
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let r = (canvas.px_h as f32 * 0.40).min(canvas.px_w as f32 * 0.34);
    pack(canvas, cx, cy, r, 3, t, col_a, col_b);
}

/// Newton Fractal for z^3 - 1 = 0 basins of attraction!
#[allow(dead_code)]
pub fn draw_newton_fractal_bg(canvas: &mut Canvas, t: f32) {
    let cols = canvas.cols.max(1) as f32;
    let rows = canvas.rows.max(1) as f32;
    let rot = t * 0.35;
    let (cr, sr) = (rot.cos(), rot.sin());
    let zoom = 1.6 + 0.5 * (t * 0.5).sin();
    let root_cols = [
        Rgb::new(0, 145, 135),
        Rgb::new(150, 28, 72),
        Rgb::new(135, 108, 35),
    ];
    let roots = [(1.0f32, 0.0f32), (-0.5, 0.8660254), (-0.5, -0.8660254)];
    for y in 0..canvas.rows {
        let ny = (y as f32 / rows - 0.5) * 3.0 / zoom;
        for x in 0..canvas.cols {
            let nx = (x as f32 / cols - 0.5) * 4.4 / zoom;
            let mut zr = nx * cr - ny * sr;
            let mut zi = nx * sr + ny * cr;
            let mut iter = 0usize;
            let max_iter = 10;
            while iter < max_iter {
                // z^2
                let z2r = zr * zr - zi * zi;
                let z2i = 2.0 * zr * zi;
                // z^3 - 1
                let fr = z2r * zr - z2i * zi - 1.0;
                let fi = z2r * zi + z2i * zr;
                // 3 z^2
                let dr = 3.0 * z2r;
                let di = 3.0 * z2i;
                let denom = dr * dr + di * di;
                if denom < 1e-5 {
                    break;
                }
                zr -= (fr * dr + fi * di) / denom;
                zi -= (fi * dr - fr * di) / denom;
                iter += 1;
                let mut done = false;
                for &(rr, ri) in &roots {
                    if (zr - rr).powi(2) + (zi - ri).powi(2) < 0.01 {
                        done = true;
                        break;
                    }
                }
                if done {
                    break;
                }
            }
            let mut best = 0usize;
            let mut best_d = 999.0f32;
            for (i, &(rr, ri)) in roots.iter().enumerate() {
                let d = (zr - rr).powi(2) + (zi - ri).powi(2);
                if d < best_d {
                    best_d = d;
                    best = i;
                }
            }
            let shade = (1.0 - iter as f32 / max_iter as f32) * 0.45 + 0.08;
            canvas.add_bg(x, y, root_cols[best].scale(shade));
        }
    }
}

/// Beat-synced radial Braille firework bursts!
pub fn draw_spark_fireworks(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let pw = canvas.px_w as f32;
    let ph = canvas.px_h as f32;
    for burst in 0..3 {
        let phase = (t * 0.9 + burst as f32 * 0.37).fract();
        let bx = pw * match burst {
            0 => 0.22,
            1 => 0.78,
            _ => 0.50,
        };
        let by = ph * match burst {
            0 => 0.32,
            1 => 0.28,
            _ => 0.24,
        };
        let r = phase * (ph * 0.22).max(10.0);
        let fade = (1.0 - phase).max(0.0);
        let col = if burst % 2 == 0 { col_a } else { col_b }.scale(fade);
        for s in 0..14 {
            let a = (s as f32 / 14.0) * std::f32::consts::TAU + burst as f32;
            let sx = bx + a.cos() * r * 1.1;
            let sy = by + a.sin() * r * 0.9 + phase * phase * 8.0;
            canvas.draw_line(
                bx + a.cos() * r * 0.55 * 1.1,
                by + a.sin() * r * 0.55 * 0.9 + phase * phase * 4.0,
                sx,
                sy,
                col,
            );
            canvas.plot_glow(sx, sy, Rgb::WHITE.scale(fade));
        }
    }
}

/// 3Blue1Brown-style Live Fourier Epicycle -> Horizontal Time-Domain Waveform Synthesizer!
/// `mode`: 0 = Square (odd harmonics), 1 = Sawtooth (all harmonics), 2 = Triangle (alternating odd)
pub fn draw_fourier_wave_synth(canvas: &mut Canvas, t: f32, mode: usize, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.24;
    let cy = canvas.px_h as f32 * 0.5;
    let base_r = (canvas.px_h as f32 * 0.22).min(canvas.px_w as f32 * 0.14).max(8.0);
    let wave_x0 = canvas.px_w as f32 * 0.44;
    let terms = 6usize;

    let mut x = cx;
    let mut y = cy;
    for k in 0..terms {
        let (n, amp) = match mode % 3 {
            0 => {
                let n = (k * 2 + 1) as f32;
                (n, 4.0 / (n * std::f32::consts::PI))
            }
            1 => {
                let n = (k + 1) as f32;
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                (n, (2.0 * s) / (n * std::f32::consts::PI))
            }
            _ => {
                let n = (k * 2 + 1) as f32;
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                (n, (8.0 * s) / (std::f32::consts::PI * std::f32::consts::PI * n * n))
            }
        };
        let r = (base_r * amp).abs();
        let c = col_a.lerp(col_b, k as f32 / terms as f32);
        canvas.draw_circle(x, y, r, c.scale(0.55));
        let ang = n * t * 2.1;
        let nx = x + ang.cos() * (base_r * amp);
        let ny = y + ang.sin() * (base_r * amp);
        canvas.draw_line(x, y, nx, ny, Rgb::WHITE.scale(0.85));
        x = nx;
        y = ny;
    }
    canvas.plot_glow(x, y, Rgb::GOLD);
    // Connecting horizontal projection beam
    canvas.draw_line(x, y, wave_x0, y, Rgb::GOLD.scale(0.75));
    canvas.plot_glow(wave_x0, y, Rgb::WHITE);

    // Drawn scrolling time-domain waveform
    let span = (canvas.px_w as f32 - wave_x0 - 4.0).max(10.0);
    let mut prev: Option<(f32, f32)> = None;
    let steps = 110usize;
    for i in 0..steps {
        let u = i as f32 / steps as f32;
        let wt = t * 2.1 - u * std::f32::consts::TAU * 1.6;
        let mut wy = cy;
        for k in 0..terms {
            let (n, amp) = match mode % 3 {
                0 => {
                    let n = (k * 2 + 1) as f32;
                    (n, 4.0 / (n * std::f32::consts::PI))
                }
                1 => {
                    let n = (k + 1) as f32;
                    let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                    (n, (2.0 * s) / (n * std::f32::consts::PI))
                }
                _ => {
                    let n = (k * 2 + 1) as f32;
                    let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                    (n, (8.0 * s) / (std::f32::consts::PI * std::f32::consts::PI * n * n))
                }
            };
            wy += (n * wt).sin() * (base_r * amp);
        }
        let wx = wave_x0 + u * span;
        let col = col_a.lerp(col_b, u);
        if let Some((lx, ly)) = prev {
            canvas.draw_line(lx, ly, wx, wy, col);
        }
        prev = Some((wx, wy));
    }
}

/// 2D Fourier Epicycle tracing a glowing infinity lemniscate (∞)
pub fn draw_fourier_infinity(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let rx = canvas.px_w as f32 * 0.32;
    let ry = canvas.px_h as f32 * 0.24;
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=180 {
        let u = (i as f32 / 180.0) * std::f32::consts::TAU;
        let d = 1.0 + u.sin().powi(2);
        let x = cx + (u.cos() / d) * rx * 1.25;
        let y = cy + ((u.sin() * u.cos()) / d) * ry * 1.45;
        if let Some((lx, ly)) = prev {
            let col = col_a.lerp(col_b, (i as f32 / 180.0 + t * 0.3).fract());
            canvas.draw_line(lx, ly, x, y, col);
        }
        prev = Some((x, y));
    }
    // Orbiting harmonic phasor tip
    let u = t * 1.8;
    let d = 1.0 + u.sin().powi(2);
    let tx = cx + (u.cos() / d) * rx * 1.25;
    let ty = cy + ((u.sin() * u.cos()) / d) * ry * 1.45;
    canvas.draw_circle(cx, cy, ry * 0.45, col_a.scale(0.45));
    canvas.draw_line(cx, cy, tx, ty, Rgb::GOLD);
    canvas.plot_glow(tx, ty, Rgb::WHITE);
}

/// Figure-8 3D Klein Bottle Immersion
pub fn draw_klein_bottle(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.14).min(canvas.px_w as f32 * 0.11);
    let (ca, sa) = ((t * 0.55).cos(), (t * 0.55).sin());
    let (cb, sb) = ((t * 0.35).cos(), (t * 0.35).sin());
    let r = 2.6f32;
    for ui in (0..26).step_by(1) {
        let u = (ui as f32 / 26.0) * std::f32::consts::TAU;
        let (cu, su) = (u.cos(), u.sin());
        let (cu2, su2) = ((u * 0.5).cos(), (u * 0.5).sin());
        let mut prev: Option<(f32, f32)> = None;
        for vi in 0..=24 {
            let v = (vi as f32 / 24.0) * std::f32::consts::TAU;
            let sv = v.sin();
            let s2v = (2.0 * v).sin();
            let rad = r + cu2 * sv - su2 * s2v * 0.5;
            let x = rad * cu;
            let y = rad * su;
            let z = su2 * sv + cu2 * s2v * 0.5;
            let ry = y * ca - z * sa;
            let rz = y * sa + z * ca;
            let rx = x * cb + rz * sb;
            let rz2 = -x * sb + rz * cb;
            let p = 3.2 / (5.8 - rz2);
            let sx = cx + rx * p * scale * 1.45;
            let sy = cy + ry * p * scale * 1.25;
            if let Some((lx, ly)) = prev {
                let col = col_a.lerp(col_b, ui as f32 / 26.0).scale(0.8);
                canvas.draw_line(lx, ly, sx, sy, col);
            }
            prev = Some((sx, sy));
        }
    }
}

/// Hopf Fibration Circles stereographically projected from S^3 -> R^3 -> Braille
pub fn draw_hopf_fibration(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.24).min(canvas.px_w as f32 * 0.19);
    let (cr, sr) = ((t * 0.45).cos(), (t * 0.45).sin());
    for ring in 0..10 {
        let eta = 0.35 + (ring as f32 / 10.0) * 0.85;
        let phi = (ring as f32 / 10.0) * std::f32::consts::TAU + t * 0.4;
        let col = col_a.lerp(col_b, ring as f32 / 10.0);
        let mut prev: Option<(f32, f32)> = None;
        for s in 0..=40 {
            let xi = (s as f32 / 40.0) * std::f32::consts::TAU;
            let x1 = eta.cos() * xi.cos();
            let x2 = eta.cos() * xi.sin();
            let x3 = eta.sin() * (xi + phi).cos();
            let x4 = eta.sin() * (xi + phi).sin();
            let den = (1.5 - x4).max(0.35);
            let rx = x1 / den;
            let ry = x2 / den;
            let rz = x3 / den;
            let px3 = rx * cr - rz * sr;
            let sx = cx + px3 * scale * 1.15;
            let sy = cy + ry * scale * 0.92;
            if let Some((lx, ly)) = prev {
                canvas.draw_line(lx, ly, sx, sy, col);
            }
            prev = Some((sx, sy));
        }
    }
}

/// 3-Source Wave Interference Caustic Field across the full canvas!
#[allow(dead_code)]
pub fn draw_wave_3source(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cols = canvas.cols.max(1) as f32;
    let rows = canvas.rows.max(1) as f32;
    let s1 = (0.5 + 0.32 * (t * 0.7).cos(), 0.5 + 0.28 * (t * 0.9).sin());
    let s2 = (0.5 + 0.34 * (t * 0.5 + 2.1).cos(), 0.5 + 0.26 * (t * 0.8 + 1.4).sin());
    let s3 = (0.5 + 0.28 * (t * 0.6 + 4.2).cos(), 0.5 + 0.32 * (t * 0.75 + 3.0).sin());
    for y in 0..canvas.rows {
        let ny = y as f32 / rows;
        for x in 0..canvas.cols {
            let nx = x as f32 / cols;
            let d1 = ((nx - s1.0).powi(2) * 2.2 + (ny - s1.1).powi(2)).sqrt();
            let d2 = ((nx - s2.0).powi(2) * 2.2 + (ny - s2.1).powi(2)).sqrt();
            let d3 = ((nx - s3.0).powi(2) * 2.2 + (ny - s3.1).powi(2)).sqrt();
            let v = ((d1 * 22.0 - t * 6.0).sin() + (d2 * 22.0 - t * 5.2).sin() + (d3 * 22.0 - t * 5.8).sin()) / 3.0;
            let glow = ((v + 1.0) * 0.5).powf(2.2);
            canvas.add_bg(x, y, col_a.lerp(col_b, (v + 1.0) * 0.5).scale(glow * 0.42));
        }
    }
}

/// Magnetic Dipole Field Lines (r = R sin^2(theta))
#[allow(dead_code)]
pub fn draw_magnetic_dipole(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let max_r = (canvas.px_h as f32 * 0.44).min(canvas.px_w as f32 * 0.38);
    let rot = t * 0.45;
    let (cr, sr) = (rot.cos(), rot.sin());
    for k in 1..=6 {
        let big_r = max_r * (k as f32 / 5.2);
        let col = col_a.lerp(col_b, k as f32 / 6.0);
        for side in [-1.0f32, 1.0] {
            let mut prev: Option<(f32, f32)> = None;
            for i in 0..=48 {
                let th = (i as f32 / 48.0) * std::f32::consts::PI;
                let r = big_r * th.sin().powi(2);
                let lx = r * th.sin() * side;
                let ly = r * th.cos();
                let px = cx + (lx * cr - ly * sr);
                let py = cy + (lx * sr + ly * cr) * 0.88;
                if let Some((ox, oy)) = prev {
                    canvas.draw_line(ox, oy, px, py, col.scale(0.8));
                }
                prev = Some((px, py));
            }
        }
    }
}

/// Propagating 3D Orthogonal Electromagnetic Wave (E ⊥ B)
pub fn draw_em_wave_3d(canvas: &mut Canvas, t: f32, col_e: Rgb, col_b: Rgb) {
    let pw = canvas.px_w as f32;
    let cy = canvas.px_h as f32 * 0.5;
    let amp = canvas.px_h as f32 * 0.25;
    canvas.draw_line(0.0, cy, pw - 1.0, cy, Rgb::new(80, 95, 130));
    for x in (0..canvas.px_w).step_by(3) {
        let xf = x as f32;
        let phase = xf * 0.08 - t * 6.0;
        let s = phase.sin();
        let ey = cy - s * amp;
        let bx = xf + s * amp * 0.55;
        let by = cy + s * amp * 0.35;
        if x % 6 == 0 {
            canvas.draw_line(xf, cy, xf, ey, col_e);
            canvas.draw_line(xf, cy, bx, by, col_b);
        }
        canvas.plot_glow(xf, ey, col_e);
        canvas.plot_glow(bx, by, col_b);
    }
}

/// Quantum Double-Slit Diffraction Fringe Pattern
#[allow(dead_code)]
pub fn draw_double_slit(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cols = canvas.cols;
    let rows = canvas.rows;
    if cols < 20 || rows < 10 {
        return;
    }
    let sx = (cols as f32 * 0.25) as usize;
    let cy = rows as f32 * 0.5;
    for y in 0..rows {
        let dy = y as f32 - cy;
        let theta = dy / (rows as f32 * 0.5).max(1.0);
        let slit_sep = (theta * (12.0 + 4.0 * (t * 0.8).sin())).cos().powi(2);
        let env = (theta * 1.4).cos().max(0.0).powi(2);
        let intensity = slit_sep * env;
        let col = col_a.lerp(col_b, intensity).scale(0.15 + intensity * 0.85);
        for x in sx..cols {
            let dist = (x - sx) as f32 / (cols - sx).max(1) as f32;
            if x >= cols.saturating_sub(4) {
                canvas.add_bg(x, y, col.scale(1.1));
            } else {
                let wave = ((dist * 18.0 - t * 6.0).sin() * 0.5 + 0.5) * intensity * 0.25;
                canvas.add_bg(x, y, col.scale(wave));
            }
        }
    }
    // Barrier with two slits
    for y in 0..rows {
        let d = (y as f32 - cy).abs();
        if !(d > 2.5 && d < 4.5) {
            canvas.put_char(sx, y, '█', Rgb::new(140, 155, 190), None, false);
        }
    }
}

/// Clifford Strange Attractor swirling smoothly
pub fn draw_clifford_attractor(canvas: &mut Canvas, t: f32, col_a: Rgb, col_b: Rgb) {
    let cx = canvas.px_w as f32 * 0.5;
    let cy = canvas.px_h as f32 * 0.5;
    let scale = (canvas.px_h as f32 * 0.20).min(canvas.px_w as f32 * 0.16);
    let a = -1.7 + 0.35 * (t * 0.45).sin();
    let b = 1.8 + 0.30 * (t * 0.37).cos();
    let c = -0.9 + 0.25 * (t * 0.51).sin();
    let d = -1.2 + 0.25 * (t * 0.41).cos();
    let (mut x, mut y) = (0.1f32, 0.1f32);
    for i in 0..1500 {
        let nx = (a * y).sin() + c * (a * x).cos();
        let ny = (b * x).sin() + d * (b * y).cos();
        x = nx;
        y = ny;
        if i > 10 {
            let sx = cx + x * scale * 1.15;
            let sy = cy + y * scale * 0.92;
            let col = col_a.lerp(col_b, (i as f32 / 1500.0 + t * 0.12).fract());
            canvas.plot_px(sx.round() as i32, sy.round() as i32, col);
        }
    }
}

/// Animated Rotating Truchet Labyrinth Tiles
#[allow(dead_code)]
pub fn draw_truchet_bg(canvas: &mut Canvas, t: f32, col: Rgb) {
    let tick = (t * 1.6) as usize;
    let glyphs = ['╱', '╲'];
    for y in (0..canvas.rows).step_by(1) {
        for x in (0..canvas.cols).step_by(2) {
            let hash = (x.wrapping_mul(37) ^ y.wrapping_mul(17) ^ tick.wrapping_mul(13)) & 1;
            canvas.put_char(x, y, glyphs[hash], col.scale(0.32), None, false);
        }
    }
}

/// Full-width harmonic FFT-style spectrum equalizer sitting above the bottom progress bar
pub fn draw_fft_bars(canvas: &mut Canvas, ms: u64, energy: f32, col_a: Rgb, col_b: Rgb) {
    if canvas.rows < 8 || canvas.cols < 40 {
        return;
    }
    let t = ms as f32 / 1000.0;
    let y_base = canvas.rows.saturating_sub(2);
    let levels = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    for x in 1..canvas.cols.saturating_sub(1) {
        let fx = x as f32 / canvas.cols as f32;
        let bass = (1.0 - (fx - 0.5).abs() * 1.6).max(0.15);
        let h = (((t * 11.0 + fx * 24.0).sin().abs() * 0.5
            + (t * 5.7 + fx * 47.0).cos().abs() * 0.5)
            * energy
            * bass
            * 1.35)
            .clamp(0.0, 1.0);
        let idx = (h * 8.0) as usize;
        if idx > 0 {
            let col = col_a.lerp(col_b, fx);
            canvas.put_char(x, y_base, levels[idx], col, None, idx >= 6);
        }
    }
}
