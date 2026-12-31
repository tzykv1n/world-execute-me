// Seven numbered bodies. A fixed-rate spring chain couples the editor's
// virtual processes to the world, from the first charge to loss of gravity.
use crate::{
    canvas::{Canvas, Rgb},
    geometry::V, timeline::{intensity, ramp},
};
const DT: f32 = 1. / 120.;
const SIZE: f32 = 0.068;
#[derive(Clone,Copy,Default)]
struct Body {
    q: V,
    v: V,
}
fn collide(a: &mut Body, b: &mut Body) {
    let d = b.q - a.q;
    let dist = d.dot(d).sqrt();
    if dist >= 2. * SIZE { return }
    let n = if dist < 1e-5 { V(1., 0., 0.) } else { d * (1. / dist) };
    let sep = n * ((2. * SIZE - dist) * 0.5);
    a.q = a.q - sep;
    b.q = b.q + sep;
    let speed = (b.v - a.v).dot(n);
    if speed < 0. {
        let impulse = n * (0.92 * speed);
        a.v = a.v + impulse;
        b.v = b.v - impulse
    }
}
#[derive(Default)]
pub struct Chain {
    bodies: [Body; 7],
    ticks: u64,
}
impl Chain {
    fn step(&mut self) {
        let t = self.ticks as f32 * DT;
        let ms = self.ticks * 1000 / 120;
        let g = ramp(ms, 88000, 103030);
        let pull = 1. - ramp(ms, 161510, 169610);
        let previous = self.bodies;
        for (i, b) in self.bodies.iter_mut().enumerate() {
            let a =
                i as f32 * std::f32::consts::TAU / 7. +
                    t * (0.72 + 0.14 * intensity(ms));
            let orbit = V(a.cos(), a.sin(), 0.);
            let target =
                if ms < 54740 {
                    orbit * 0.91
                } else if ms < 58650 {
                    // The same bodies settle into the current, then two streams join.
                    let u = ramp(ms, 54740, 58650);
                    orbit.mix(V((a * 2.).sin() * 0.35, u - 0.5, 0.), u)
                } else if ms < 88340 {
                    orbit * 0.86
                } else if ms < 110400 {
                    V(a.cos() * 0.92, (a * 3.).sin() * 0.69, 0.)
                } else if ms < 147520 {
                    orbit * (0.9 - 0.6 * ramp(ms, 110400, 117950))
                } else { orbit * 0.94 };
            let mut acc = (target - b.q) * (24. + g * 32.) * pull;
            for (j, other) in previous.iter().enumerate() {
                if j == i { continue }
                let d = other.q - b.q;
                let r2 = d.dot(d) + 0.015;
                acc = acc + d * (0.025 * pull / (r2 * r2.sqrt()));
                if j == (i + 1) % 7 || i == (j + 1) % 7 {
                    acc = acc + d.unit() * ((r2.sqrt() - 0.65) * 4. * pull)
                }
            }
            if (54740..58650).contains(&ms) {
                acc.1 -= 1.5 + 0.5 * (t * 5. + b.q.0).sin()
            }
            b.v = (b.v + acc * DT) * (1. - 3.5 * DT);
            b.q = b.q + b.v * DT;
        }
        for i in 1..7 {
            let (a, b) = self.bodies.split_at_mut(i);
            for x in a { collide(x, &mut b[0]) }
        }
    }
    pub fn draw(&mut self, c: &mut Canvas, o: V, r: f32, ms: u64,
        weight: f32) {
        let tick = ms * 120 / 1000;
        if tick < self.ticks { *self = Self::default() }
        while self.ticks < tick { self.ticks += 1; self.step() }
        if weight < 0.01 { return }
        for (i, b) in self.bodies.iter().enumerate() {
            let p = o + b.q * r;
            let q = o + self.bodies[(i + 1) % 7].q * r;
            let color =
                Rgb::GOLD.lerp(Rgb::CRIMSON, i as f32 / 7.).scale(weight);
            c.draw_line(p.0, p.1, q.0, q.1, color.scale(0.3));
            c.draw_circle(p.0, p.1, 2.5, color);
            c.plot_glow(p.0, p.1, color);
            if (141500..147520).contains(&ms) {
                c.draw_circle(p.0,p.1,6.,Rgb::GOLD);
                for k in 0..=i {
                    let a=k as f32*std::f32::consts::TAU/(i+1) as f32;
                    c.plot_glow(p.0+4.*a.cos(),p.1+4.*a.sin(),Rgb::GOLD);
                }
            }
            if weight > 0.72 {
                c.put_char((p.0 / 2.) as usize, (p.1 / 4.) as usize,
                    (b'1' + i as u8) as char, Rgb::GOLD,
                    Some(Rgb::new(70, 23, 9)), true)
            }
        }
    }
}
#[test]
fn collision_conserves_momentum() {
    let mut a = Body { q: V(-0.02, 0., 0.), v: V(1., 0., 0.) };
    let mut b = Body { q: V(0.02, 0., 0.), v: V(-1., 0., 0.) };
    collide(&mut a, &mut b);
    assert!(a.v.0<0.&&b.v.0>0.);
    assert!((a.v+b.v).0.abs()<1e-6);
    assert!((b.q.0-a.q.0-2.*SIZE).abs()<1e-6)
}
#[test]
fn seek_equivalence() {
    let mut a = Chain::default();
    let mut b = Chain::default();
    let mut c = Canvas::new(64, 20);
    for t in [2500, 10500, 58000, 147520] {
        a.draw(&mut c, V::default(), 1., t, 0.)
    }
    b.draw(&mut c, V::default(), 1., 147520, 0.);
    for i in 0..7 {
        let delta = a.bodies[i].q - b.bodies[i].q;
        assert_eq!(delta.dot(delta),0.)
    }
}
