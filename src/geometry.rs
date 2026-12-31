// Stage coordinates use square Braille dots. Only the rasterizer knows cell aspect.
use crate::{
    canvas::{Canvas, Rgb},
    typography::glyph_5x5, timeline::ease,
};
use std::f32::consts::TAU;
#[derive(Clone,Copy,Debug,Default)]
pub struct V(pub f32, pub f32, pub f32);
impl std::ops::Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl std::ops::Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self { self + b * (-1.) }
}
impl std::ops::Mul<f32> for V {
    type Output = Self;
    fn mul(self, b: f32) -> Self { V(self.0 * b, self.1 * b, self.2 * b) }
}
impl V {
    pub fn dot(self, b: V) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    fn cross(self, b: V) -> V {
        V(self.1 * b.2 - self.2 * b.1, self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0)
    }
    pub fn unit(self) -> V { self * (1. / self.dot(self).sqrt().max(1e-6)) }
    pub fn mix(self, b: V, p: f32) -> V { self + (b - self) * p }
    pub fn turn(self, a: f32) -> V {
        let (s, c) = a.sin_cos();
        V(c * self.0 + s * self.2, self.1, c * self.2 - s * self.0)
    }
    pub fn spin(self, axis: V, angle: f32) -> V {
        let (s, w) = (angle * 0.5).sin_cos();
        let q = axis.unit() * s;
        let t = q.cross(self) * 2.;
        self + t * w + q.cross(t)
    }
    pub fn project(self, origin: V, scale: f32, perspective: f32) -> V {
        let f = scale / (1. + self.2 * perspective).max(0.1);
        V(origin.0 + self.0 * f, origin.1 + self.1 * f, self.2)
    }
}
pub fn letters(word: &str) -> Vec<V> {
    let mut out = vec![];
    for (i, ch) in word.chars().enumerate() {
        for (y, row) in glyph_5x5(ch).iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c != ' ' {
                    out.push(V((i * 6 + x) as f32 + 1. - word.len() as f32 * 3.,
                            y as f32 - 2., 0.))
                }
            }
        }
    }
    out
}
struct Mesh {
    vertices: Vec<V>,
    faces: Vec<[usize; 4]>,
}
impl Mesh {
    fn cube() -> Self {
        Self {
            vertices: (0..8).map(|i|
                        V(if i & 1 == 0 { -1. } else { 1. },
                            if i & 2 == 0 { -1. } else { 1. },
                            if i & 4 == 0 { -1. } else { 1. })).collect(),
            faces: vec![[0,2,3,1],[4,5,7,6],[0,1,5,4],[2,6,7,3],[0,4,6,2],[1,3,7,5]],
        }
    }
    fn subdivide(&mut self) {
        for [a, b, c, d] in std::mem::take(&mut self.faces) {
            let base = self.vertices.len();
            for (i, j) in [(a, b), (b, c), (c, d), (d, a)] {
                self.vertices.push(self.vertices[i].mix(self.vertices[j],
                        0.5))
            }
            self.vertices.push(self.vertices[a].mix(self.vertices[c], 0.5));
            for (i, v) in [a, b, c, d].into_iter().enumerate() {
                self.faces.push([v, base + i, base + 4, base + (i + 3) % 4])
            }
        }
    }
    fn extrude(&mut self, f: usize, d: f32) {
        let face = self.faces[f];
        let [a, b, c, _] = face.map(|i| self.vertices[i]);
        let n = (b - a).cross(c - a).unit();
        let tip =
            face.map(|i|
                    {
                        self.vertices.push(self.vertices[i].mix(a.mix(c, 0.5),
                                    0.16 * d) + n * d);
                        self.vertices.len() - 1
                    });
        self.faces[f] = tip;
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.faces.push([face[i], face[j], tip[j], tip[i]])
        }
    }
}
#[derive(Default)]
pub struct Model {
    depth: Vec<f32>,
}
impl Model {
    pub fn draw(&mut self, c: &mut Canvas, center: V, r: f32, p: f32) {
        let mut mesh = Mesh::cube();
        let morph = ease((p - 0.43) * 3.1);
        let mut targets = letters("OBJECT");
        for v in &mut targets { v.1 -= 3.5 }
        targets.extend(letters("CREATION").into_iter().map(|v|
                    v + V(0., 3.5, 0.)));
        for _ in 0..3 { mesh.subdivide() }
        let ext = ease((p - 0.16) * 5.);
        for i in [0, 2, 4, 6, 8, 10, 12, 14] { mesh.extrude(i, ext * 0.86) }
        self.depth.resize(c.cols * c.rows, f32::INFINITY);
        self.depth.fill(f32::INFINITY);
        let sc = (c.px_w as f32 - center.0 - 3.) / 24.;
        let light = V(-0.4, -0.65, -1.).turn(p * 1.5 - 0.8).unit();
        for (i, face) in mesh.faces.iter().enumerate() {
            let target = targets[i % targets.len()];
            let layer = (i / targets.len()) as f32;
            let vs =
                std::array::from_fn::<_, 4,
                        _>(|j|
                        {
                            let mut v = mesh.vertices[face[j]];
                            v.1 -= (1. - ease(p * 6.)) * ((face[j] % 9) as f32 * 0.33);
                            let end =
                                target +
                                    V([-0.51, -0.51, 0.51, 0.51][j],
                                        [-0.51, 0.51, 0.51, -0.51][j] * 1.6 + target.1 * 0.6,
                                        layer * 0.8);
                            (v * r *
                                                0.65).mix(end * sc,
                                        morph).spin(V(0.45, 1., 0.16),
                                    (1. - morph) * (p * 3. + 0.4) +
                                        0.11).project(center, 1., 0.003)
                        });
            let [a, b, d, _] = vs;
            let n = (b - a).cross(d - a).unit();
            let lum = (0.24 + 0.76 * n.dot(light).max(0.)).clamp(0., 1.);
            let color =
                if i < 16 && morph < 0.7 {
                    Rgb::GOLD
                } else { Rgb::CYAN.lerp(Rgb::WHITE, lum * 0.8) };
            if p < 0.17 {
                if i % 8 == 0 { c.plot_glow(a.0, a.1, color) }
                if p > 0.08 { c.draw_line(a.0, a.1, b.0, b.1, color) }
                continue
            }
            for [j, k, l] in [[0, 1, 2], [2, 3, 0]] {
                let [a, b, d] = [vs[j], vs[k], vs[l]];
                let u = b - a;
                let v = d - a;
                let det = u.cross(v).2;
                if det.abs() < 1e-5 { continue }
                for y in
                    ((a.1.min(b.1).min(d.1) / 4.) as
                                usize)..=((a.1.max(b.1).max(d.1) / 4.) as
                                    usize).min(c.rows - 1) {
                    for x in
                        ((a.0.min(b.0).min(d.0) / 2.) as
                                    usize)..=((a.0.max(b.0).max(d.0) / 2.) as
                                        usize).min(c.cols - 1) {
                        let w = V(x as f32 * 2. + 1., y as f32 * 4. + 2., 0.) - a;
                        let s = w.cross(v).2 / det;
                        let t = u.cross(w).2 / det;
                        let z = a.2 + s * u.2 + t * v.2;
                        let old = &mut self.depth[y * c.cols + x];
                        if s >= 0. && t >= 0. && s + t <= 1. && z < *old {
                            *old = z;
                            let ch = b" .:i+*#%@"[(lum * 8.).round() as usize] as char;
                            c.put_char(x, y, ch, color,
                                Some(color.scale(0.08 + lum * 0.34)), true);
                        }
                    }
                }
            }
            if p < 0.46 && i % 4 == 0 {
                c.draw_line(a.0, a.1, b.0, b.1, color)
            }
        }
    }
}
pub struct Fourier(Vec<(i32, V)>);
impl Fourier {
    pub fn new(points: &[V]) -> Self {
        let n = points.len() as i32;
        let mut terms: Vec<_> =
            (-n /
                                2..n -
                                n /
                                    2).map(|k|
                        {
                            let mut sum = V::default();
                            for (j, &v) in points.iter().enumerate() {
                                sum =
                                    sum +
                                        v.spin(V(0., 0., 1.),
                                            -TAU * (k * j as i32) as f32 / n as f32)
                            }
                            (k, sum * (1. / n as f32))
                        }).collect();
        terms.sort_by(|a, b| b.1.dot(b.1).total_cmp(&a.1.dot(a.1)));
        Self(terms)
    }
    pub fn sample(&self, u: f32, n: usize) -> V {
        self.0.iter().take(n).fold(V::default(),
            |p, &(k, v)| p + v.spin(V(0., 0., 1.), u * TAU * k as f32))
    }
    pub fn trace(&self, c: &mut Canvas, o: V, r: f32, t: f32, n: usize) {
        let mut p = o;
        for &(k, v) in self.0.iter().take(n) {
            let q = p + v.spin(V(0., 0., 1.), t * TAU * k as f32) * r;
            if v.dot(v) > 0.001 {
                c.draw_circle(p.0, p.1, v.dot(v).sqrt() * r,
                    Rgb::VIOLET.scale(0.55));
                c.draw_line(p.0, p.1, q.0, q.1, Rgb::GOLD)
            }
            p = q
        }
        c.plot_glow(p.0, p.1, Rgb::WHITE);
        for i in 1..240 {
            let q = o + self.sample(t - i as f32 / 240., n) * r;
            c.draw_line(p.0, p.1, q.0, q.1,
                Rgb::CYAN.lerp(Rgb::VIOLET, i as f32 / 240.));
            p = q
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transforms() {
        let a = V(2., 3., 4.);
        let b = a.spin(V(0., 1., 0.), 1.2) - a.turn(1.2);
        assert!(b.dot(b)<1e-9);
        assert!(a.project(V::default(),1.,0.1).0<a.0);
        let mut m = Mesh::cube();
        m.subdivide();
        assert_eq!(m.faces.len(),24);
        m.extrude(0, 1.);
        assert_eq!(m.faces.len(),28);
        assert_eq!(m.vertices[m.faces[0][0]].2,-2.)
    }
    #[test]
    fn reconstruct() {
        let pts = letters("CODE");
        let f = Fourier::new(&pts);
        for (i, p) in pts.iter().enumerate() {
            let e = f.sample(i as f32 / pts.len() as f32, pts.len()) - *p;
            assert!(e.dot(e)<1e-6)
        }
    }
}

// Smooth union of an iris ring and optical core. A conservative step keeps
// grazing rays from skipping the thin torus on the way to the lens.
fn field(p: V, tilt: f32) -> f32 {
    let p = p.spin(V(1., 0., 0.), tilt);
    let tube = ((p.0.hypot(p.1) - 0.72).hypot(p.2)) - 0.13;
    let core = p.dot(p).sqrt() - 0.43;
    let h = (0.5 + 0.5 * (core - tube) / 0.24).clamp(0., 1.);
    core + (tube - core) * h - 0.24 * h * (1. - h)
}
pub fn lens(c: &mut Canvas, center: V, r: f32, t: f32) {
    if r < 1. { return }
    let tilt = 0.85 * (t * 2.4).sin();
    let light = V(-0.45, -0.65, -0.8).turn(t * 1.5).unit();
    let ramp = b" .:;+iX%#@";
    for y in ((center.1 - r) / 4.) as usize..=((center.1 + r) / 4.) as usize {
        for x in
            ((center.0 - r) / 2.) as usize..=((center.0 + r) / 2.) as usize {
            let eye = V(0., 0., -3.);
            let ray =
                V((2. * x as f32 + 1. - center.0) / r,
                        (4. * y as f32 + 2. - center.1) / r, 3.).unit();
            let mut d = 1.97;
            for _ in 0..32 {
                let p = eye + ray * d;
                let dist = field(p, tilt);
                if dist < 0.004 {
                    let grad = |a| field(p + a, tilt) - field(p - a, tilt);
                    let n =
                        V(grad(V(0.005, 0., 0.)), grad(V(0., 0.005, 0.)),
                                grad(V(0., 0., 0.005))).unit();
                    let rim = (1. + ray.dot(n)).clamp(0., 1.).powi(3);
                    let highlight =
                        n.dot((light - ray).unit()).max(0.).powi(30);
                    let brightness =
                        (0.17 + 0.66 * n.dot(light).max(0.) + rim +
                                    highlight).min(1.);
                    let hue =
                        if p.dot(p) < 0.25 { Rgb::CRIMSON } else { Rgb::CYAN };
                    c.put_char(x, y, ramp[(brightness * 9.) as usize] as char,
                        hue.lerp(Rgb::WHITE, brightness),
                        Some(hue.scale(brightness * 0.35)), true);
                    break
                }
                d += dist * 0.93;
                if d > 4.1 { break }
            }
        }
    }
}
#[test]
fn lens_distance() {
    assert!(field(V(0.,0.,0.),0.)<0.);
    assert!(field(V(0.72,0.,0.),0.)<0.);
    assert!(field(V(0.,0.,2.),0.)>1.)
}
