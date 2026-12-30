use crate::canvas::{Canvas, Rgb};

pub const FG_W: usize = 64;
pub const FG_H: usize = 36;
const FG_LEN: usize = FG_W * FG_H;

#[derive(Clone, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub kind: u8, // 0 = `me` (cyan/primary), 1 = `you` (crimson/secondary), 2 = spark
}

pub struct FluidWorld {
    u: Vec<f32>,
    v: Vec<f32>,
    u_prev: Vec<f32>,
    v_prev: Vec<f32>,
    p: Vec<f32>,
    div: Vec<f32>,
    curl: Vec<f32>,
    dye_a: Vec<f32>,
    dye_b: Vec<f32>,
    dye_a_prev: Vec<f32>,
    dye_b_prev: Vec<f32>,

    // 2D Wave interference solver (for rain / vibration / Chladni)
    wave_curr: Vec<f32>,
    wave_prev: Vec<f32>,

    pub particles: Vec<Particle>,
    pub falling_glyphs: Vec<FallingGlyph>,
    rng: u64,
}

#[derive(Clone, Copy)]
pub struct FallingGlyph {
    pub ch: char,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub splashed: bool,
    pub life: f32,
    pub col: Rgb,
}

impl FluidWorld {
    pub fn new() -> Self {
        let mut particles = Vec::with_capacity(1400);
        let mut rng = 0xCAFE_BABE_1998_1337u64;
        for i in 0..1400 {
            let rx = Self::rand_f32(&mut rng);
            let ry = Self::rand_f32(&mut rng);
            particles.push(Particle {
                x: rx,
                y: ry,
                vx: 0.0,
                vy: 0.0,
                life: Self::rand_f32(&mut rng),
                kind: if i % 2 == 0 { 0 } else { 1 },
            });
        }
        Self {
            u: vec![0.0; FG_LEN],
            v: vec![0.0; FG_LEN],
            u_prev: vec![0.0; FG_LEN],
            v_prev: vec![0.0; FG_LEN],
            p: vec![0.0; FG_LEN],
            div: vec![0.0; FG_LEN],
            curl: vec![0.0; FG_LEN],
            dye_a: vec![0.0; FG_LEN],
            dye_b: vec![0.0; FG_LEN],
            dye_a_prev: vec![0.0; FG_LEN],
            dye_b_prev: vec![0.0; FG_LEN],
            wave_curr: vec![0.0; FG_LEN],
            wave_prev: vec![0.0; FG_LEN],
            particles,
            falling_glyphs: Vec::with_capacity(96),
            rng,
        }
    }

    /// Spawn a falling ASCII/Unicode letter that splashes into the live fluid surface!
    /// Kept to the open right/center region so it never collides with the left code-editor pane.
    pub fn spawn_falling_word(&mut self, word: &str, col: Rgb) {
        if word.is_empty() || self.falling_glyphs.len() > 48 {
            return;
        }
        let chars: Vec<char> = word.chars().take(10).collect();
        let base_x = 0.34 + Self::rand_f32(&mut self.rng) * 0.58;
        for (i, ch) in chars.iter().enumerate() {
            if ch.is_whitespace() {
                continue;
            }
            let spread = (i as f32 - chars.len() as f32 * 0.5) * 0.018;
            let jitter_y = -Self::rand_f32(&mut self.rng) * 0.06;
            self.falling_glyphs.push(FallingGlyph {
                ch: *ch,
                x: (base_x + spread).clamp(0.28, 0.96),
                y: 0.06 + jitter_y,
                vx: (Self::rand_f32(&mut self.rng) - 0.5) * 0.04,
                vy: 0.16 + Self::rand_f32(&mut self.rng) * 0.16,
                splashed: false,
                life: 1.0,
                col,
            });
        }
    }

    /// Step falling letters: fall under gravity, splash velocity/dye/ripples into fluid, then swirl with (u, v)!
    pub fn step_glyphs(&mut self, dt: f32) {
        let dt = dt.clamp(0.004, 0.04);
        let mut splashes: Vec<(f32, f32, f32, f32, Rgb)> = Vec::new();
        for g in &mut self.falling_glyphs {
            if !g.splashed {
                g.vy += 0.55 * dt;
                g.x += g.vx * dt;
                g.y += g.vy * dt;
                let surface_y = 0.62 + 0.06 * (g.x * 9.0).sin();
                if g.y >= surface_y {
                    g.splashed = true;
                    g.vy *= -0.18;
                    splashes.push((g.x, g.y, g.vx, g.vy, g.col));
                }
            } else {
                let gx = (g.x * (FG_W - 1) as f32).clamp(1.0, (FG_W - 2) as f32) as usize;
                let gy = (g.y * (FG_H - 1) as f32).clamp(1.0, (FG_H - 2) as f32) as usize;
                let idx = Self::idx(gx, gy);
                g.vx = g.vx * 0.90 + self.u[idx] * 0.12;
                g.vy = g.vy * 0.88 + self.v[idx] * 0.12 + 0.05 * dt;
                g.x += g.vx * dt;
                g.y += g.vy * dt;
                g.life -= 0.42 * dt;
            }
        }
        for (sx, sy, vx, vy, _) in splashes {
            self.inject(sx, sy, vx * 4.0, (vy.abs() + 0.8) * 1.4, 0.9, 0.5, 2);
            self.drop_wave(sx, sy, 2.2);
            self.impulse_ring(sx, sy, 0.95, 0.35, 0.35);
        }
        self.falling_glyphs.retain(|g| g.life > 0.05 && g.y < 1.1 && g.x > -0.1 && g.x < 1.1);
    }

    pub fn render_glyphs(&self, canvas: &mut Canvas) {
        let cols = canvas.cols as f32;
        let rows = canvas.rows as f32;
        for g in &self.falling_glyphs {
            let cx = (g.x * (cols - 1.0)).round() as isize;
            let cy = (g.y * (rows - 1.0)).round() as isize;
            if cx >= 0 && cx < canvas.cols as isize && cy >= 0 && cy < canvas.rows as isize {
                let col = if g.splashed {
                    g.col.lerp(Rgb::WHITE, 0.35).scale(g.life.clamp(0.0, 1.0))
                } else {
                    g.col
                };
                canvas.put_char(cx as usize, cy as usize, g.ch, col, None, !g.splashed);
                if g.splashed && g.life > 0.5 {
                    canvas.plot_glow(g.x * canvas.px_w as f32, g.y * canvas.px_h as f32, col.scale(0.6));
                }
            }
        }
    }

    #[inline]
    fn rand_f32(state: &mut u64) -> f32 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        ((*state >> 40) as f32) / ((1u32 << 24) as f32)
    }

    #[inline]
    fn idx(x: usize, y: usize) -> usize {
        y * FG_W + x
    }

    pub fn inject(&mut self, nx: f32, ny: f32, vx: f32, vy: f32, a: f32, b: f32, radius: isize) {
        let cx = (nx.clamp(0.05, 0.95) * (FG_W - 1) as f32) as isize;
        let cy = (ny.clamp(0.05, 0.95) * (FG_H - 1) as f32) as isize;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let x = cx + dx;
                let y = cy + dy;
                if x > 0 && x < (FG_W - 1) as isize && y > 0 && y < (FG_H - 1) as isize {
                    let dist2 = (dx * dx + dy * dy) as f32;
                    let r2 = (radius * radius).max(1) as f32;
                    if dist2 <= r2 {
                        let w = 1.0 - (dist2 / r2).sqrt();
                        let i = Self::idx(x as usize, y as usize);
                        self.u[i] += vx * w;
                        self.v[i] += vy * w;
                        self.dye_a[i] = (self.dye_a[i] + a * w).min(3.0);
                        self.dye_b[i] = (self.dye_b[i] + b * w).min(3.0);
                    }
                }
            }
        }
    }

    pub fn impulse_ring(&mut self, nx: f32, ny: f32, strength: f32, dye_a: f32, dye_b: f32) {
        let spokes = 16;
        for k in 0..spokes {
            let ang = (k as f32 / spokes as f32) * std::f32::consts::TAU;
            let px = nx + ang.cos() * 0.08;
            let py = ny + ang.sin() * 0.08;
            self.inject(
                px,
                py,
                ang.cos() * strength,
                ang.sin() * strength,
                dye_a,
                dye_b,
                2,
            );
        }
    }

    pub fn drop_wave(&mut self, nx: f32, ny: f32, amp: f32) {
        let cx = (nx.clamp(0.05, 0.95) * (FG_W - 1) as f32) as usize;
        let cy = (ny.clamp(0.05, 0.95) * (FG_H - 1) as f32) as usize;
        self.wave_curr[Self::idx(cx, cy)] += amp;
    }

    pub fn clear_you_dye(&mut self) {
        for v in &mut self.dye_b {
            *v *= 0.88;
        }
        for p in &mut self.particles {
            if p.kind == 1 {
                p.vy -= 0.008; // evaporate upward
            }
        }
    }

    pub fn step(&mut self, dt: f32, swirl_boost: f32, attraction: f32, you_alive: bool) {
        let dt = dt.clamp(0.004, 0.033);

        // 1. Vorticity confinement (keeps fluid swirls alive!)
        for y in 1..FG_H - 1 {
            for x in 1..FG_W - 1 {
                let i = Self::idx(x, y);
                let dw_dy = (self.v[i + 1] - self.v[i - 1]) * 0.5;
                let du_dy = (self.u[i + FG_W] - self.u[i - FG_W]) * 0.5;
                self.curl[i] = dw_dy - du_dy;
            }
        }
        let vort_strength = 4.5 + swirl_boost * 6.0;
        for y in 2..FG_H - 2 {
            for x in 2..FG_W - 2 {
                let i = Self::idx(x, y);
                let dx = (self.curl[i + 1].abs() - self.curl[i - 1].abs()) * 0.5;
                let dy = (self.curl[i + FG_W].abs() - self.curl[i - FG_W].abs()) * 0.5;
                let len = (dx * dx + dy * dy).sqrt() + 1e-5;
                let nx = dx / len;
                let ny = dy / len;
                let c = self.curl[i];
                self.u[i] += ny * c * vort_strength * dt;
                self.v[i] -= nx * c * vort_strength * dt;
            }
        }

        // 2. Project velocity (incompressible Navier-Stokes)
        self.project();

        // 3. Advect velocity
        self.u_prev.copy_from_slice(&self.u);
        self.v_prev.copy_from_slice(&self.v);
        Self::advect_field(&self.u_prev, &self.u_prev, &self.v_prev, &mut self.u, dt, 0.992);
        Self::advect_field(&self.v_prev, &self.u_prev, &self.v_prev, &mut self.v, dt, 0.992);
        self.project();

        // 4. Advect dye channels
        self.dye_a_prev.copy_from_slice(&self.dye_a);
        self.dye_b_prev.copy_from_slice(&self.dye_b);
        Self::advect_field(&self.dye_a_prev, &self.u, &self.v, &mut self.dye_a, dt, 0.975);
        Self::advect_field(&self.dye_b_prev, &self.u, &self.v, &mut self.dye_b, dt, 0.972);

        // 5. Step 2D Wave Field
        for y in 1..FG_H - 1 {
            for x in 1..FG_W - 1 {
                let i = Self::idx(x, y);
                let lap = self.wave_curr[i - 1]
                    + self.wave_curr[i + 1]
                    + self.wave_curr[i - FG_W]
                    + self.wave_curr[i + FG_W]
                    - 4.0 * self.wave_curr[i];
                let next = (2.0 * self.wave_curr[i] - self.wave_prev[i] + 0.24 * lap) * 0.985;
                self.wave_prev[i] = next.clamp(-2.5, 2.5);
            }
        }
        std::mem::swap(&mut self.wave_curr, &mut self.wave_prev);

        // 6. Advect tracer particles through velocity field
        for idx in 0..self.particles.len() {
            let p = &mut self.particles[idx];
            let (fu, fv) = Self::sample_vel(&self.u, &self.v, p.x, p.y);
            // Optional central attraction (for "unite" / heart / cage)
            let dx = 0.5 - p.x;
            let dy = 0.5 - p.y;
            p.vx = p.vx * 0.85 + fu * 0.015 + dx * attraction * dt;
            p.vy = p.vy * 0.85 + fv * 0.015 + dy * attraction * dt;
            p.x += p.vx;
            p.y += p.vy;
            p.life -= dt * 0.35;

            let out = p.x < 0.01 || p.x > 0.99 || p.y < 0.01 || p.y > 0.99 || p.life <= 0.0;
            if out {
                let rx = Self::rand_f32(&mut self.rng);
                let ry = Self::rand_f32(&mut self.rng);
                p.x = 0.1 + rx * 0.8;
                p.y = 0.1 + ry * 0.8;
                p.vx = 0.0;
                p.vy = 0.0;
                p.life = 0.5 + Self::rand_f32(&mut self.rng) * 0.8;
                if !you_alive && p.kind == 1 {
                    p.kind = 2; // dim ghost spark
                }
            }
        }
    }

    fn project(&mut self) {
        for y in 1..FG_H - 1 {
            for x in 1..FG_W - 1 {
                let i = Self::idx(x, y);
                self.div[i] = -0.5
                    * (self.u[i + 1] - self.u[i - 1] + self.v[i + FG_W] - self.v[i - FG_W]);
                self.p[i] = 0.0;
            }
        }
        for _ in 0..8 {
            for y in 1..FG_H - 1 {
                for x in 1..FG_W - 1 {
                    let i = Self::idx(x, y);
                    self.p[i] = (self.div[i]
                        + self.p[i - 1]
                        + self.p[i + 1]
                        + self.p[i - FG_W]
                        + self.p[i + FG_W])
                        * 0.25;
                }
            }
        }
        for y in 1..FG_H - 1 {
            for x in 1..FG_W - 1 {
                let i = Self::idx(x, y);
                self.u[i] -= 0.5 * (self.p[i + 1] - self.p[i - 1]);
                self.v[i] -= 0.5 * (self.p[i + FG_W] - self.p[i - FG_W]);
            }
        }
    }

    fn advect_field(src: &[f32], u: &[f32], v: &[f32], dst: &mut [f32], dt: f32, decay: f32) {
        let max_x = (FG_W - 2) as f32;
        let max_y = (FG_H - 2) as f32;
        for y in 1..FG_H - 1 {
            for x in 1..FG_W - 1 {
                let i = Self::idx(x, y);
                let bx = (x as f32 - dt * 22.0 * u[i]).clamp(0.5, max_x + 0.5);
                let by = (y as f32 - dt * 22.0 * v[i]).clamp(0.5, max_y + 0.5);
                let x0 = bx.floor() as usize;
                let y0 = by.floor() as usize;
                let x1 = (x0 + 1).min(FG_W - 1);
                let y1 = (y0 + 1).min(FG_H - 1);
                let sx = bx - x0 as f32;
                let sy = by - y0 as f32;
                let v00 = src[Self::idx(x0, y0)];
                let v10 = src[Self::idx(x1, y0)];
                let v01 = src[Self::idx(x0, y1)];
                let v11 = src[Self::idx(x1, y1)];
                let top = v00 + sx * (v10 - v00);
                let bot = v01 + sx * (v11 - v01);
                dst[i] = (top + sy * (bot - top)) * decay;
            }
        }
    }

    #[inline]
    fn sample_vel(u: &[f32], v: &[f32], nx: f32, ny: f32) -> (f32, f32) {
        let fx = (nx * (FG_W - 1) as f32).clamp(0.0, (FG_W - 2) as f32);
        let fy = (ny * (FG_H - 1) as f32).clamp(0.0, (FG_H - 2) as f32);
        let x0 = fx as usize;
        let y0 = fy as usize;
        let i = Self::idx(x0, y0);
        (u[i], v[i])
    }

    #[inline]
    fn sample_scalar(field: &[f32], nx: f32, ny: f32) -> f32 {
        let fx = (nx * (FG_W - 1) as f32).clamp(0.0, (FG_W - 2) as f32);
        let fy = (ny * (FG_H - 1) as f32).clamp(0.0, (FG_H - 2) as f32);
        let x0 = fx as usize;
        let y0 = fy as usize;
        let sx = fx - x0 as f32;
        let sy = fy - y0 as f32;
        let i00 = field[Self::idx(x0, y0)];
        let i10 = field[Self::idx(x0 + 1, y0)];
        let i01 = field[Self::idx(x0, y0 + 1)];
        let i11 = field[Self::idx(x0 + 1, y0 + 1)];
        let top = i00 + sx * (i10 - i00);
        let bot = i01 + sx * (i11 - i01);
        top + sy * (bot - top)
    }

    pub fn render_fluid_bg(
        &self,
        canvas: &mut Canvas,
        col_a: Rgb,
        col_b: Rgb,
        base_bg: Rgb,
        wave_tint: Option<Rgb>,
    ) {
        let cols = canvas.cols.max(1) as f32;
        let rows = canvas.rows.max(1) as f32;
        for y in 0..canvas.rows {
            let ny = y as f32 / rows;
            for x in 0..canvas.cols {
                let nx = x as f32 / cols;
                let a = Self::sample_scalar(&self.dye_a, nx, ny).clamp(0.0, 1.4);
                let b = Self::sample_scalar(&self.dye_b, nx, ny).clamp(0.0, 1.4);
                let mut c = base_bg
                    .add_clamp(col_a.scale(a * 0.42))
                    .add_clamp(col_b.scale(b * 0.42));
                if let Some(wt) = wave_tint {
                    let w = Self::sample_scalar(&self.wave_curr, nx, ny).abs().min(1.0);
                    c = c.add_clamp(wt.scale(w * 0.55));
                }
                canvas.set_bg(x, y, c);
            }
        }
    }

    pub fn render_particles(&self, canvas: &mut Canvas, col_a: Rgb, col_b: Rgb, draw_trails: bool) {
        let pw = canvas.px_w as f32;
        let ph = canvas.px_h as f32;
        for p in &self.particles {
            let px = p.x * pw;
            let py = p.y * ph;
            let c = match p.kind {
                0 => col_a,
                1 => col_b,
                _ => Rgb::new(110, 120, 145),
            };
            let fade = p.life.clamp(0.25, 1.0);
            let col = c.scale(fade);
            if draw_trails {
                let tx = px - p.vx * pw * 2.2;
                let ty = py - p.vy * ph * 2.2;
                canvas.draw_line(tx, ty, px, py, col);
            } else {
                canvas.plot_px(px.round() as i32, py.round() as i32, col);
            }
        }
    }
}
