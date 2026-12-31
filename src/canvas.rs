use std::fmt::Write as _;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const WHITE: Self = Self { r: 245, g: 248, b: 255 };
    pub const CYAN: Self = Self { r: 0, g: 245, b: 212 };
    pub const CRIMSON: Self = Self { r: 255, g: 42, b: 109 };
    pub const VIOLET: Self = Self { r: 157, g: 78, b: 221 };
    pub const GOLD: Self = Self { r: 255, g: 209, b: 102 };
    pub const MATRIX_GREEN: Self = Self { r: 57, g: 255, b: 20 };
    pub const DEEP_BG: Self = Self { r: 6, g: 8, b: 16 };

    #[inline]
    pub const fn new(r: u8, g: u8, b: u8) -> Self { Self { r, g, b } }

    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: (self.r as f32 + (other.r as f32 - self.r as f32) * t) as u8,
            g: (self.g as f32 + (other.g as f32 - self.g as f32) * t) as u8,
            b: (self.b as f32 + (other.b as f32 - self.b as f32) * t) as u8,
        }
    }

    #[inline]
    pub fn add_clamp(self, other: Self) -> Self {
        Self {
            r: self.r.saturating_add(other.r),
            g: self.g.saturating_add(other.g),
            b: self.b.saturating_add(other.b),
        }
    }

    #[inline]
    pub fn scale(self, s: f32) -> Self {
        let s = s.max(0.0);
        Self {
            r: ((self.r as f32) * s).min(255.0) as u8,
            g: ((self.g as f32) * s).min(255.0) as u8,
            b: ((self.b as f32) * s).min(255.0) as u8,
        }
    }

    #[inline]
    pub fn hsv(h: f32, s: f32, v: f32) -> Self {
        let h = ((h % 1.0) + 1.0) % 1.0;
        let i = (h * 6.0).floor();
        let f = h * 6.0 - i;
        let p = v * (1.0 - s);
        let q = v * (1.0 - f * s);
        let t = v * (1.0 - (1.0 - f) * s);
        let (r, g, b) =
            match (i as i32) % 6 {
                0 => (v, t, p),
                1 => (q, v, p),
                2 => (p, v, t),
                3 => (p, q, v),
                4 => (t, p, v),
                _ => (v, p, q),
            };
        Self {
            r: (r.clamp(0.0, 1.0) * 255.0) as u8,
            g: (g.clamp(0.0, 1.0) * 255.0) as u8,
            b: (b.clamp(0.0, 1.0) * 255.0) as u8,
        }
    }
}

#[derive(Clone, Copy)]
struct TextCell {
    ch: char,
    fg: Rgb,
    bg: Option<Rgb>,
    bold: bool,
}

/// High-resolution hybrid terminal canvas:
/// - Background RGB per character cell (for fluid density, fractals, Chladni fields, CRT scanlines)
/// - 2x4 Braille subpixel mask per character cell (gives 2*W x 4*H crisp vector/particle resolution!)
/// - Foreground ASCII/Unicode text overlay layer (for katakana rain, equations, code, big typography)
pub type Pixel = (char, Rgb, Rgb, bool);
pub struct Canvas {
    previous: Vec<Pixel>,
    pub cols: usize,
    pub rows: usize,
    pub px_w: usize,
    pub px_h: usize,
    pub aspect: f32,
    indexed:bool,
    braille_bits: Vec<u8>,
    braille_r: Vec<u16>,
    braille_g: Vec<u16>,
    braille_b: Vec<u16>,
    braille_hits: Vec<u8>,
    bg_cells: Vec<Rgb>,
    text_layer: Vec<Option<TextCell>>,
}

// Standard Unicode Braille dot bit layout:
// (0,0)=0x01  (1,0)=0x08
// (0,1)=0x02  (1,1)=0x10
// (0,2)=0x04  (1,2)=0x20
// (0,3)=0x40  (1,3)=0x80
const BRAILLE_MAP: [[u8; 4]; 2] =
    [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

impl Canvas {
    pub fn new(cols: usize, rows: usize) -> Self {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let len = cols * rows;
        Self {
            previous: Vec::new(),
            cols,
            rows,
            px_w: cols * 2,
            px_h: rows * 4,
            aspect: 1.,
            indexed:false,
            braille_bits: vec![0; len],
            braille_r: vec![0; len],
            braille_g: vec![0; len],
            braille_b: vec![0; len],
            braille_hits: vec![0; len],
            bg_cells: vec![Rgb::DEEP_BG; len],
            text_layer: vec![None; len],
        }
    }

    pub fn measure(&mut self) {
        if let Ok(ws)=crossterm::terminal::window_size() {
            if ws.width>0 && ws.height>0 && ws.rows>0 && ws.columns>0 {
                self.aspect=(ws.height as f32*ws.columns as f32/(2.*ws.width as f32*ws.rows as f32)).clamp(0.6,1.6);
            }
        }
        self.indexed=std::env::var("TERM").is_ok_and(|s|s.ends_with("256color"))
            && !std::env::var("COLORTERM").is_ok_and(|s|s=="truecolor" || s=="24bit");
    }
    pub fn resize(&mut self, cols: usize, rows: usize) {
        let cols = cols.max(1);
        let rows = rows.max(1);
        if self.cols == cols && self.rows == rows { return; }
        self.previous.clear();
        self.cols = cols;
        self.rows = rows;
        self.px_w = cols * 2;
        self.px_h = rows * 4;
        let len = cols * rows;
        self.braille_bits.resize(len, 0);
        self.braille_r.resize(len, 0);
        self.braille_g.resize(len, 0);
        self.braille_b.resize(len, 0);
        self.braille_hits.resize(len, 0);
        self.bg_cells.resize(len, Rgb::DEEP_BG);
        self.text_layer.resize(len, None);
    }

    pub fn clear(&mut self, bg: Rgb) {
        self.braille_bits.fill(0);
        self.braille_r.fill(0);
        self.braille_g.fill(0);
        self.braille_b.fill(0);
        self.braille_hits.fill(0);
        self.bg_cells.fill(bg);
        self.text_layer.fill(None);
    }

    #[inline]
    pub fn set_bg(&mut self, cx: usize, cy: usize, color: Rgb) {
        if cx < self.cols && cy < self.rows {
            self.bg_cells[cy * self.cols + cx] = color;
        }
    }

    #[inline]
    pub fn add_bg(&mut self, cx: usize, cy: usize, color: Rgb) {
        if cx < self.cols && cy < self.rows {
            let idx = cy * self.cols + cx;
            self.bg_cells[idx] = self.bg_cells[idx].add_clamp(color);
        }
    }

    #[inline]
    pub fn plot_px(&mut self, x: i32, y: i32, color: Rgb) {
        if x < 0 || y < 0 || x >= self.px_w as i32 || y >= self.px_h as i32 {
            return;
        }
        let ux = x as usize;
        let uy = y as usize;
        let cx = ux >> 1;
        let cy = uy >> 2;
        let idx = cy * self.cols + cx;
        self.braille_bits[idx] |= BRAILLE_MAP[ux & 1][uy & 3];
        self.braille_r[idx] =
            self.braille_r[idx].saturating_add(color.r as u16);
        self.braille_g[idx] =
            self.braille_g[idx].saturating_add(color.g as u16);
        self.braille_b[idx] =
            self.braille_b[idx].saturating_add(color.b as u16);
        self.braille_hits[idx] = self.braille_hits[idx].saturating_add(1);
    }

    /// Plot a thick glowing subpixel point (radius 1)
    #[inline]
    pub fn plot_glow(&mut self, x: f32, y: f32, color: Rgb) {
        let ix = x.round() as i32;
        let iy = y.round() as i32;
        self.plot_px(ix, iy, color);
        let dim = color.scale(0.55);
        self.plot_px(ix + 1, iy, dim);
        self.plot_px(ix - 1, iy, dim);
        self.plot_px(ix, iy + 1, dim);
        self.plot_px(ix, iy - 1, dim);
    }

    pub fn draw_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32,
        color: Rgb) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = dx.abs().max(dy.abs()).ceil() as i32;
        if steps <= 0 {
            self.plot_px(x0.round() as i32, y0.round() as i32, color);
            return;
        }
        let steps = steps.min(800);
        let sx = dx / steps as f32;
        let sy = dy / steps as f32;
        let mut x = x0;
        let mut y = y0;
        for _ in 0..=steps {
            self.plot_px(x.round() as i32, y.round() as i32, color);
            x += sx;
            y += sy;
        }
    }

    pub fn radial_point(&self, cx:f32, cy:f32, radius:f32, angle:f32)->(f32,f32) {
        (cx+radius*angle.cos(),cy+radius*angle.sin()/self.aspect)
    }

    pub fn draw_circle(&mut self, cx: f32, cy: f32, radius: f32, color: Rgb) {
        if radius < 0.5 { return; }
        let steps = (radius * 6.5).clamp(16.0, 360.0) as usize;
        for i in 0..steps {
            let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
            let (x,y) = self.radial_point(cx,cy,radius,a);
            self.plot_px(x.round() as i32, y.round() as i32, color);
        }
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Rgb) {
        let x0 = x.floor() as i32;
        let y0 = y.floor() as i32;
        let x1 = (x + w).ceil() as i32;
        let y1 = (y + h).ceil() as i32;
        for py in y0..y1 { for px in x0..x1 { self.plot_px(px, py, color); } }
    }

    pub fn put_char(&mut self, cx: usize, cy: usize, ch: char, fg: Rgb,
        bg: Option<Rgb>, bold: bool) {
        if cx < self.cols && cy < self.rows {
            self.text_layer[cy * self.cols + cx] =
                Some(TextCell { ch, fg, bg, bold });
        }
    }

    pub fn draw_text(&mut self, cx: isize, cy: isize, s: &str, fg: Rgb,
        bg: Option<Rgb>, bold: bool) {
        if cy < 0 || cy >= self.rows as isize { return; }
        let uy = cy as usize;
        for (i, ch) in s.chars().enumerate() {
            let x = cx + i as isize;
            if x >= 0 && (x as usize) < self.cols {
                self.put_char(x as usize, uy, ch, fg, bg, bold);
            }
        }
    }

    pub fn draw_text_centered(&mut self, cy: isize, s: &str, fg: Rgb,
        bg: Option<Rgb>, bold: bool) {
        let len = s.chars().count() as isize;
        let x = (self.cols as isize - len) / 2;
        self.draw_text(x, cy, s, fg, bg, bold);
    }

    /// Post-process subtle CRT scanlines & optional glitch row displacement / chromatic split
    pub fn apply_post_fx(&mut self, scanlines: bool, glitch: f32,
        frame: u64) {
        if scanlines {
            for y in 0..self.rows {
                if y % 2 == 1 {
                    let row_start = y * self.cols;
                    for x in 0..self.cols {
                        let c = self.bg_cells[row_start + x];
                        self.bg_cells[row_start + x] =
                            Rgb::new((c.r as f32 * 0.86) as u8,
                                (c.g as f32 * 0.86) as u8, (c.b as f32 * 0.88) as u8);
                    }
                }
            }
        }
        if glitch > 0.05 {
            let mut rng =
                frame.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let tear_rows = ((glitch * 8.0) as usize).min(self.rows / 3);
            for _ in 0..tear_rows {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                let y = (rng as usize) % self.rows;
                let shift = ((rng >> 16) % 9) as isize - 4;
                if shift == 0 { continue; }
                let start = y * self.cols;
                let row_bg: Vec<Rgb> =
                    self.bg_cells[start..start + self.cols].to_vec();
                let row_bits: Vec<u8> =
                    self.braille_bits[start..start + self.cols].to_vec();
                for x in 0..self.cols {
                    let sx =
                        (x as isize - shift).rem_euclid(self.cols as isize) as
                            usize;
                    // Chromatic channel shear on pixel & background layer while keeping text crisp
                    self.bg_cells[start + x].r = row_bg[sx].r;
                    self.braille_bits[start + x] = row_bits[sx];
                }
            }
        }
    }

    /// An opaque space in a window is occupied, even when it looks blank.
    pub fn vacant(&self, i: usize) -> bool {
        self.text_layer[i].is_none() && self.braille_bits[i] == 0
    }
    pub fn pixel(&self, idx: usize) -> Pixel {
        if let Some(tc) = self.text_layer[idx] {
            (tc.ch, tc.fg, tc.bg.unwrap_or(self.bg_cells[idx]), tc.bold)
        } else if self.braille_bits[idx] != 0 {
            let hits = self.braille_hits[idx].max(1) as u16;
            let fg =
                Rgb::new((self.braille_r[idx] / hits).min(255) as u8,
                    (self.braille_g[idx] / hits).min(255) as u8,
                    (self.braille_b[idx] / hits).min(255) as u8);
            let ch =
                char::from_u32(0x2800 +
                            self.braille_bits[idx] as u32).unwrap_or(' ');
            (ch, fg, self.bg_cells[idx], false)
        } else { (' ', Rgb::BLACK, self.bg_cells[idx], false) }
    }
    pub fn desktop(&mut self, ms:u64) {
        use crate::timeline::{STYLES,palette};
        let index=STYLES.partition_point(|s|s.0<=ms)-1;
        let elapsed=ms-STYLES[index].0;
        let speed=if ms>=147520 {160} else {580};
        let palettes=[palette(index.saturating_sub(1)),palette(index)];
        for y in 0..self.rows-1 {
            let offset=(elapsed*120/speed) as usize;
            let edge=if offset>=120 { self.cols } else {
                (self.cols*offset/100).saturating_sub(y*self.cols/self.rows/5)
            };
            for x in 0..self.cols {
                let i=y*self.cols+x;
                let (base,accent)=palettes[usize::from(x<edge)];
                let tint=|v:Rgb| Rgb::new(
                    (v.r/4*3).saturating_add(base.r/2),
                    (v.g/4*3).saturating_add(base.g/2),
                    (v.b/4*3).saturating_add(base.b/2));
                self.bg_cells[i]=tint(self.bg_cells[i]);
                if let Some(tc)=&mut self.text_layer[i] {
                    tc.bg=tc.bg.map(tint);
                    if !tc.bold {tc.fg=tc.fg.lerp(accent,0.23)}
                } else if self.braille_bits[i]!=0 {
                    let n=self.braille_hits[i] as u16;
                    for (channel,v) in [(&mut self.braille_r[i],accent.r),
                        (&mut self.braille_g[i],accent.g),(&mut self.braille_b[i],accent.b)] {
                        *channel=(*channel/8*7).saturating_add((v as u16/8)*n);
                    }
                }
            }
        }
    }
    pub fn over(&mut self, src:&Self, x:usize,y:usize) {
        for j in 0..src.rows.min(self.rows.saturating_sub(y)) {
            for i in 0..src.cols.min(self.cols.saturating_sub(x)) {
                let (ch,mut fg,_,bold)=src.pixel(j*src.cols+i);
                if ch==' ' {continue}
                if bold {fg=fg.lerp(Rgb::WHITE,0.14)}
                let bg=self.bg_cells[(y+j)*self.cols+x+i];
                if fg.r.abs_diff(bg.r).max(fg.g.abs_diff(bg.g)).max(fg.b.abs_diff(bg.b))<80 {
                    fg=if bg.g>150 {Rgb::new(14,18,42)} else {fg.lerp(Rgb::WHITE,0.58)};
                }
                self.put_char(x+i,y+j,ch,fg,Some(bg.scale(0.68)),bold);
            }
        }
    }
    pub fn blit(&mut self, src: &Self, x: usize, y: usize) {
        for j in 0..src.rows {
            for i in 0..src.cols {
                let (ch, fg, bg, bold) = src.pixel(j * src.cols + i);
                self.put_char(x + i, y + j, ch, fg, Some(bg), bold)
            }
        }
    }
    /// Whole-frame camera shake with overscan edge-clamping (zero wraparound,
    /// zero exposed blank strips). Moves text, braille, and background coherently.
    pub fn camera_shake(&mut self, dx: isize, dy: isize) {
        if dx == 0 && dy == 0 { return; }
        let cols = self.cols;
        let rows = self.rows;
        let src_text = self.text_layer.clone();
        let src_bg = self.bg_cells.clone();
        let src_bits = self.braille_bits.clone();
        let src_r = self.braille_r.clone();
        let src_g = self.braille_g.clone();
        let src_b = self.braille_b.clone();
        let src_h = self.braille_hits.clone();
        let max_x = cols.saturating_sub(1) as isize;
        let max_y = rows.saturating_sub(1) as isize;
        for y in 0..rows {
            let sy = (y as isize - dy).clamp(0, max_y) as usize;
            let oob_y = y as isize - dy < 0 || y as isize - dy > max_y;
            let dst_row = y * cols;
            let src_row = sy * cols;
            for x in 0..cols {
                let raw_sx = x as isize - dx;
                let oob = oob_y || raw_sx < 0 || raw_sx > max_x;
                let si = src_row + raw_sx.clamp(0, max_x) as usize;
                let di = dst_row + x;
                // Overscan fills exposed edge with the nearest background tone rather than wrapping text.
                self.bg_cells[di] = src_bg[si];
                if oob {
                    self.text_layer[di] = None;
                    self.braille_bits[di] = 0;
                    self.braille_r[di] = 0;
                    self.braille_g[di] = 0;
                    self.braille_b[di] = 0;
                    self.braille_hits[di] = 0;
                } else {
                    self.text_layer[di] = src_text[si];
                    self.braille_bits[di] = src_bits[si];
                    self.braille_r[di] = src_r[si];
                    self.braille_g[di] = src_g[si];
                    self.braille_b[di] = src_b[si];
                    self.braille_hits[di] = src_h[si];
                }
            }
        }
    }
    pub fn render_into(&mut self, out: &mut String, x: usize, y: usize) {
        self.previous.clear();
        self.encode(out, x, y, false)
    }
    pub fn diff(&mut self, out: &mut String) { self.encode(out, 0, 0, true) }
    fn encode(&mut self, out: &mut String, origin_x: usize, origin_y: usize,
        diff: bool) {
        let mut prev_fg: Option<Rgb> = None;
        let mut prev_bg: Option<Rgb> = None;
        let mut prev_bold = false;

        for y in 0..self.rows {
            let mut seek = true;
            let row_off = y * self.cols;
            for x in 0..self.cols {
                let idx = row_off + x;
                let (ch, fg, bg, bold) = self.pixel(idx);
                // Discard imperceptible background noise before dirty-cell comparison.
                let bg=if diff {Rgb::new(bg.r & 248,bg.g & 248,bg.b & 248)} else {bg};
                if diff && idx < self.previous.len() &&
                        self.previous[idx] == (ch, fg, bg, bold) {
                    seek = true;
                    continue;
                }
                if diff {
                    if idx == self.previous.len() {
                        self.previous.push((ch, fg, bg, bold))
                    } else { self.previous[idx] = (ch, fg, bg, bold) }
                }
                if seek {
                    let _ = write!(out,"\x1b[{};{}H",origin_y+y+1,origin_x+x+1);
                    seek = false;
                }

                if bold != prev_bold {
                    if bold {
                        out.push_str("\x1b[1m");
                    } else { out.push_str("\x1b[22m"); }
                    prev_bold = bold;
                }
                if prev_bg != Some(bg) {
                    sgr(out,bg,false,self.indexed);
                    prev_bg = Some(bg);
                }
                if ch != ' ' && prev_fg != Some(fg) {
                    sgr(out,fg,true,self.indexed);
                    prev_fg = Some(fg);
                }
                out.push(ch);
            }
        }
        out.push_str("\x1b[0m");
    }
}

fn sgr(out:&mut String,c:Rgb,fg:bool,indexed:bool) {
    if indexed {
        let channel=|v:u8| if v<48 {0} else {((v as u16+5)/40).saturating_sub(1).min(5)};
        let code=16+36*channel(c.r)+6*channel(c.g)+channel(c.b);
        let _=write!(out,"\x1b[{};5;{code}m",if fg {38} else {48});
        return
    }
    static DEC:std::sync::OnceLock<[String;256]>=std::sync::OnceLock::new();
    let decimal=DEC.get_or_init(||std::array::from_fn(|i|i.to_string()));
    out.push_str(if fg {"\x1b[38;2;"} else {"\x1b[48;2;"});
    out.push_str(&decimal[c.r as usize]);out.push(';');
    out.push_str(&decimal[c.g as usize]);out.push(';');
    out.push_str(&decimal[c.b as usize]);out.push('m');
}

#[test]
fn radial_coordinates_respect_cell_metric() {
    for aspect in [0.6,1.,1.6] {
        let mut c=Canvas::new(124,36);
        c.aspect=aspect;
        for i in 0..360 {
            let a=i as f32*std::f32::consts::TAU/360.;
            let (x,y)=c.radial_point(80.,50.,20.,a);
            assert!(((x-80.).powi(2)+((y-50.)*aspect).powi(2)-400.).abs()<0.001);
            assert!((y-(50.+20.*a.sin()/aspect)).abs()<0.0001);
        }
    }
}
