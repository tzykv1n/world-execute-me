use crate::canvas::{Canvas, Rgb};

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

/// Bad Apple!! (Touhou) stark high-contrast monochrome B&W split + rotating Apple/Yin-Yang silhouette
pub fn draw_bad_apple(canvas: &mut Canvas, t: f32) {
    let cols = canvas.cols.max(1) as f32;
    let rows = canvas.rows.max(1) as f32;
    let aspect = (cols / rows) * 0.5;
    let spin = t * 1.6;
    let (cs, sn) = (spin.cos(), spin.sin());

    for y in 0..canvas.rows {
        let ny = (y as f32 / rows - 0.5) * 2.0;
        for x in 0..canvas.cols {
            let nx = (x as f32 / cols - 0.5) * 2.0 * aspect;
            // Rotate coordinates
            let rx = nx * cs - ny * sn;
            let ry = nx * sn + ny * cs;

            let r2 = rx * rx + ry * ry;
            let in_circle = r2 < 0.72;
            let white = if in_circle {
                // Classic Yin-Yang / Bad Apple rotating contrast
                let top_lobe = rx * rx + (ry - 0.425).powi(2) < 0.18;
                let bot_lobe = rx * rx + (ry + 0.425).powi(2) < 0.18;
                let top_dot = rx * rx + (ry - 0.425).powi(2) < 0.028;
                let bot_dot = rx * rx + (ry + 0.425).powi(2) < 0.028;
                if top_dot {
                    false
                } else if bot_dot {
                    true
                } else if top_lobe {
                    true
                } else if bot_lobe {
                    false
                } else {
                    rx > 0.0
                }
            } else {
                // Diagonal sweeping Bad Apple!! background wipe
                (nx * 0.8 + ny * 0.4 + (t * 1.2).sin() * 0.5) > 0.0
            };

            let bg = if white {
                Rgb::new(242, 244, 248)
            } else {
                Rgb::new(6, 6, 10)
            };
            canvas.set_bg(x, y, bg);
        }
    }
    canvas.draw_text_centered(
        (canvas.rows / 2) as isize + 4,
        "Bad Apple!! // 流れる時の中で [TOUHOU SILHOUETTE]",
        Rgb::CRIMSON,
        Some(Rgb::new(8, 8, 12)),
        true,
    );
}

/// Serial Experiments Lain: Overhead power-lines, telephone poles & humming electric arcs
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
