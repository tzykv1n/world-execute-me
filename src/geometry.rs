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
#[cfg(test)]
struct Mesh {
    vertices: Vec<V>,
    faces: Vec<[usize; 4]>,
}
#[cfg(test)]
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
// Each face retains its frame member's serial. Amber originals cross the
// water, while cyan replacements take the vacated stations in order.
const MEMBERS:usize=13;
struct Yard {
    faces:Vec<(usize,[V;4])>,
    depth:Vec<f32>,
}
fn transfer(serial:usize,p:f32)->(f32,f32) {
    let step=(p-0.21)*MEMBERS as f32/0.52-serial as f32;
    (ease(step/2.1),ease((step-0.24)/0.76))
}
impl Default for Yard {
    fn default()->Self {
        let mut faces=vec![];
        let mut strip=|id, a:V,b:V,width:V|faces.push((id,[a,b,b+width,a+width]));
        for i in 0..5 {
            let x=i as f32*0.4-1.;
            let bow=|x:f32|0.21-0.19*x*x;
            for side in [-1.,1.] {
                let hull=|x:f32|V(x,bow(x),side*0.37*(1.-x*x));
                strip(i,hull(x),hull(x+0.4),V(-x*0.12,0.23,-side*0.15));
            }
            strip(5,V(x,bow(x),-0.25),V(x+0.4,bow(x+0.4),-0.25),V(0.,0.,0.5));
        }
        strip(6,V(-0.06,-1.13,0.),V(-0.06,0.24,0.),V(0.052,0.,0.));
        strip(7,V(-0.77,-0.83,0.),V(0.47,-0.83,0.),V(0.,0.055,0.));
        strip(8,V(-0.94,0.06,0.),V(-1.05,0.45,0.),V(0.12,0.,0.));
        for side in [-1.,1.] {
            strip(9,V(-0.04,-1.,0.),V(side*0.9,0.11,0.),V(0.025,0.,0.));
        }
        strip(12,V(-0.04,-1.13,0.),V(0.32,-1.09,0.),V(0.,0.1,0.));
        for j in 0..12 {
            let u=j as f32/12.;
            let z=-0.1-0.24*(u*std::f32::consts::PI).sin();
            strip(10,V(-0.71+u*0.18,-0.77+u*0.86,z),V(-0.09,-0.77+u*0.86,z),V(0.,0.077,0.));
            strip(11,V(0.01,-0.93+u, z),V(0.05+0.71*u,-0.93+u,z),V(0.,0.09,0.));
        }
        Self {faces,depth:vec![]}
    }
}
#[derive(Default)]
pub struct Model(Yard);
impl Model {
    pub fn draw(&mut self,c:&mut Canvas,center:V,r:f32,p:f32) {
        let yard=&mut self.0;
        yard.depth.resize(c.cols*c.rows,f32::INFINITY);
        yard.depth.fill(f32::INFINITY);
        let span=if p>1. {center.0} else {c.px_w as f32-center.0};
        let pair=ease((p-0.14)*4.);
        let rise=ease((p-0.66)*5.);
        let size=r*(1.-pair*0.39-rise*0.08);
        for &(id,face) in &yard.faces {
            let (cross,fit)=transfer(id,p);
            for replacement in [false,true] {
                if replacement && fit==0. {continue}
                let q=if replacement {0.} else {cross};
                let flight=4.*q*(1.-q);
                let seed=id as f32*2.4;
                let gather=1.-ease((p-id as f32*0.005)*7.);
                let shift=V(span*(pair*0.48-q*0.96)+r*gather*seed.cos(),
                    -r*(rise*0.47+flight*0.85)+r*gather*seed.sin()
                    +if replacement {(1.-fit)*r*0.65} else {0.},0.);
                let vs=face.map(|v|v.turn(0.48*(p*5.).cos()+q*0.34+flight*2.)
                    .spin(V(1.,0.,0.),0.28).project(center+shift,size,0.21));
                let [a,b,d,_]=vs;
                let n=(b-a).cross(d-a).unit();
                let lum=0.4+0.6*n.dot(V(-0.4,-0.65,-1.).turn(p*2.).unit()).abs();
                let color=if replacement {Rgb::CYAN} else {Rgb::GOLD};
                let color=color.lerp(Rgb::WHITE,lum*0.43).scale(if replacement {fit} else {1.});
                if gather>0.64 { c.plot_glow(a.0,a.1,color); continue }
                c.draw_line(a.0,a.1,b.0,b.1,color);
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
                        let old = &mut yard.depth[y * c.cols + x];
                        if s >= 0. && t >= 0. && s + t <= 1. && z < *old {
                            *old = z;
                            let ch = b".:i+*#%#@"[(lum * 8.).round() as usize] as char;
                            c.put_char(x, y, ch, color,
                                None, true);
                        }
                    }
                }
            }
            }
        }
        if rise>0. && p<=1. {
            let sx=(span-3.)/48.;
            let sy=(r*0.78/20.).min(sx*0.71);
            for (i,v) in letters("OBJECT CREATION").into_iter().enumerate() {
                let a=center+V(if i%2==0 {-span*0.48} else {span*0.48},0.,0.);
                let end=center+V(v.0*sx,r*0.46+v.1*sy*4.,0.);
                let point=a.mix(end,rise);
                c.fill_rect(point.0,point.1,sx.max(1.),(sy*3.).max(1.),
                    if i%2==0 {Rgb::GOLD} else {Rgb::CYAN});
            }
        }
    }
}
#[test]
fn original_members_are_conserved() {
    let yard=Yard::default();
    for i in 0..MEMBERS {
        assert!(yard.faces.iter().any(|(id,_)| *id==i));
        assert_eq!(transfer(i,0.),(0.,0.));
        assert_eq!(transfer(i,1.),(1.,1.));
        if i>0 {assert!(transfer(i,0.5).0<=transfer(i-1,0.5).0)}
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
