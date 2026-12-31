use crate::{
    canvas::{Canvas, Rgb},
    geometry::{V, Fourier, Model},
    timeline::{ramp, intensity},
    typography::{draw_styled_banner_at, BannerStyle},
};
use std::f32::consts::TAU;
pub struct World {
    chain: crate::orbits::Chain,
    model: Model,
    points: Vec<V>,
    orbit: Fourier,
    heart: Fourier,
    pub reduced: bool,
    pub quality: usize,
}
impl World {
    pub fn new() -> Self {
        let points =
            (0..1680).map(|i|
                        {
                            let z = (((i%420)*4+i/420) as f32 + 0.5) / 840. - 1.;
                            let r = (1. - z * z).sqrt();
                            V(r, z, 0.).turn(i as f32 * 2.399963)
                        }).collect();
        let series =
            |f: fn(f32) -> V|
                Fourier::new(&(0..96).map(|i|
                                    f(i as f32 * TAU / 96.)).collect::<Vec<_>>());
        Self {
            chain: Default::default(),
            model: Model::default(),
            points,
            orbit: series(|a|
                    V((2. * a).cos() * 0.65 + (5. * a).cos() * 0.35,
                        (3. * a).sin() * 0.68 + (7. * a).sin() * 0.32, 0.)),
            heart: series(|a|
                    V(a.sin().powi(3),
                        (-13. * a.cos() + 5. * (2. * a).cos() + 2. * (3. * a).cos()
                                    + (4. * a).cos()) / 16., 0.)),
            reduced: false,
            quality: 2,
        }
    }
    pub fn draw(&mut self, c: &mut Canvas, ms: u64, pane: usize,
        remaining: f32) {
        let t = ms as f32 * 0.001;
        let k = intensity(ms);
        let o = V((pane + c.cols) as f32, c.px_h as f32 * 0.52, 0.);
        let w = (c.cols - pane) as f32;
        let r = (w * 0.68).min(c.px_h as f32 * 0.32);
        let cyan = Rgb::CYAN;
        let gold = Rgb::GOLD;
        let red = Rgb::CRIMSON;
        let label =
            |c: &mut Canvas, msg: &str|
                {
                    if msg.len() + 2 < c.cols - pane {
                        c.draw_text((o.0 as isize - msg.len() as isize) / 2,
                            c.rows as isize - 4, msg, gold, None,
                            true)
                    }
                };
        if ms < 230 {
            c.clear(Rgb::BLACK);
            c.plot_glow(o.0, o.1, cyan);
            return
        }
        if (67990..70020).contains(&ms) { return }
        let weight =
            match ms {
                1330..3580 => ramp(ms, 1330, 2200),
                10900..14780 => 0.52,
                54740..58650 => 0.85,
                88000..110400 => 0.42,
                141500..147520 => 1.,
                110400..117950 => 0.35 * (1. - ramp(ms, 110400, 114000)),
                147520..169610 => 1. - ramp(ms, 161510, 169610),
                _ => 0.,
            };
        self.chain.draw(c, o, r, ms, weight);
        let burst = ramp(ms, 10900, 11700);
        let gather = ramp(ms, 29280, 30890);
        let flat = ramp(ms, 33010, 34540);
        let wave = ramp(ms, 35900, 37400);
        let infinity = ramp(ms, 40360, 41920);
        let math = (29280..44040).contains(&ms);
        let count =
            if math || (10900..14780).contains(&ms) {
                420 * self.quality
            } else { (remaining * (60. + k * 100.)) as usize };
        let angle = t * 3.4 + infinity * (t - 40.36) * 4.;
        for (i, &v) in self.points.iter().take(count.min(1680)).enumerate() {
            let a = i as f32 * 2.399963;
            let radial = 0.6 + (i as f32 * 0.754877).fract();
            let star = v.turn(t * (0.09 + 0.035 * k)) * radial;
            let mut p = star.project(o, w.min(c.px_h as f32 * 0.62), 0.24);
            if (146400..205560).contains(&ms) {
                let impulse = (1. - ramp(ms,146400,151000))*0.44 + 0.09;
                p = o.mix(p,1.+impulse);
            }
            let mut col =
                cyan.lerp(Rgb::VIOLET,
                        v.1 * 0.5 + 0.5).scale(0.4 + 0.35 * (a + t).cos());
            if (9750..14780).contains(&ms) {
                let zoom = 1. - ramp(ms, 9750, 10890) + burst * 1.45;
                let brain = ramp(ms, 11500, 12500);
                let gyri =
                    1. + 0.09 * (a * 4. + v.1 * 10.).sin() +
                        0.055 * (v.2 * 19.).cos();
                let lobe =
                    V(v.0 * 0.56 + if i % 2 == 0 { 0.47 } else { -0.47 },
                            v.1 * 0.69 + v.2 * 0.19, v.2 * 0.83) * gyri;
                let b = lobe.turn(t * 1.8).project(o, r, 0.21);
                p = o.mix(p, zoom);
                if i % 5 != 0 {
                    p = p.mix(b, brain);
                    col =
                        Rgb::VIOLET.lerp(red,
                                0.5 + 0.5 * v.2).scale(0.7 + 0.3 * v.0);
                    if (v.1 * 3. + t * 6.).sin() > 0.95 {
                        col = Rgb::WHITE;
                        c.draw_line(p.0, p.1, b.0 - 4., b.1 + 2., cyan)
                    }
                }
            } else if math {
                let sphere = v.turn(t * 1.6).spin(V(1., 0., 0.), 0.68);
                let (s, d) = a.sin_cos();
                let ring = V(d, s, 0.);
                let mut pos =
                    sphere.mix(V(sphere.0, sphere.1, 0.),
                            ramp(ms, 33010, 33780)).mix(ring, ramp(ms, 33780, 34540));
                let u = i as f32 / count as f32;
                let freq = TAU * 1.25;
                pos =
                    pos.mix(V(-0.57 + (w / r * 1.4) * u,
                            -0.48 * (angle - u * freq).sin(), 0.), wave);
                let knot = V(1.28 * d, (2. * a).sin() * 0.62, 0.38 * s);
                pos = pos.mix(knot.turn(0.45 * (t * 2.).sin()), infinity);
                let mut projected=pos.project(o,r,0.25);
                projected.1=o.1+(projected.1-o.1)/c.aspect;
                p = p.mix(projected, gather);
                col =
                    cyan.lerp(gold,
                            0.5 + 0.5 * pos.2).scale(0.75 - 0.4 * pos.2);
                if (36770..40360).contains(&ms) {
                    col = col.scale(0.23);
                }
                if flat > 0. && ms < 36770 && i < 65 {
                    let b = angle - i as f32 * 0.023;
                    c.plot_glow(o.0 + b.cos() * r, o.1 - b.sin() * r/c.aspect,
                        gold.scale(1. - i as f32 / 65.))
                }
            }
            if i % 19 == 0 {
                c.plot_glow(p.0, p.1, col)
            } else { c.plot_px(p.0 as i32, p.1 as i32, col) }
        }
        match ms {
            0..3580 => {
                for j in 0..5 {
                    let x = o.0 - w + 6.;
                    let y = o.1 + (j as f32 - 2.) * r * 0.34;
                    let l = w * 0.55;
                    c.draw_line(x, y, x + l, y, cyan.scale(0.36));
                    c.draw_line(x + l, y, o.0, o.1, cyan.scale(0.24));
                    c.plot_glow(x + l * (t * 2. + j as f32 * 0.13).fract(), y,
                        gold)
                }
                if ms >= 1330 {
                    shield(c, o, r, t);
                    label(c, "RX / W^X   0x002A  DENY  ⏚")
                }
            }
            5160..7190 => {
                self.model.draw(c, o, r, (t - 5.16) / 2.03);
            }
            193460..205560 => {
                let fade = ramp(ms,193460,198000)*(1.-0.78*ramp(ms,199200,205560));
                let origin = V(pane as f32, c.px_h as f32*0.72,0.);
                self.model.draw(c,origin,(pane as f32*0.36)*fade,1.1);
            }
            9750..10900 =>
                crate::geometry::lens(c, o, r * (1. - ramp(ms, 10200, 10900)),
                    t),
            10900..14780 => {
                for j in [-1., 1.] {
                    let mut p = o + V(j * w * 0.92, r, 0.);
                    for n in 1..80 {
                        let u = n as f32 / 80.;
                        let b =
                            o +
                                V(j * w * (0.92 - 0.72 * u),
                                    r * (1. - u + 0.13 * (u * 16. + t * 3.).sin()), 0.);
                        c.draw_line(p.0, p.1, b.0, b.1,
                            if (u - t * 2.).rem_euclid(1.) < 0.1 {
                                gold
                            } else { cyan });
                        p = b
                    }
                }
                if ms >= 12470 {
                    let y = c.rows as isize - 9;
                    for x in pane + 2..c.cols {
                        for j in y..y + 5 {
                            c.set_bg(x, j as usize,
                                Rgb::new(13, 48,
                                        130).lerp(Rgb::new(18, 135, 111), (x - pane) as f32 / w))
                        }
                    }
                    draw_styled_banner_at(c, o.0 as isize / 2, y, "SIMULATION",
                        BannerStyle::HalfBlock3D, Rgb::WHITE, cyan, 0)
                }
            }
            18500..22000 => {
                let x = pane as isize + 3;
                c.draw_text(x, 2, " 74 ┃ 8 ", Rgb::WHITE,
                    Some(Rgb::new(3, 60, 32)), false);
                c.draw_text(x, 3, " W  ┃ O ", Rgb::MATRIX_GREEN,
                    Some(Rgb::new(4, 48, 25)), true);
                c.draw_text(x, 4, " 99.1 % ", Rgb::MATRIX_GREEN,
                    None, false)
            }
            29280..36770 => {
                for v in [V(1., 0., 0.), V(0., 1., 0.), V(0., 0., 1.)] {
                    let q =
                        v.turn(t *
                                        1.6).spin(V(1., 0., 0.), 0.68).project(o, r * 1.2, 0.25);
                    let qy = o.1 + (q.1 - o.1) / c.aspect;
                    c.draw_line(o.0, o.1, q.0, qy, cyan)
                }
                if ms >= 33010 {
                    let (x,y)=c.radial_point(o.0,o.1,r,-angle);
                    let p=V(x,y,0.);
                    c.draw_line(o.0, o.1, p.0, p.1, gold);
                    c.plot_glow(p.0, p.1, Rgb::WHITE);
                    let max_len = (w - 8.).max(0.) * 2.;
                    let len = (TAU * r).min(max_len);
                    let base_y = (o.1 + r / c.aspect + 4.).min(c.px_h as f32 - 8.);
                    let x0 = o.0 - len * 0.5;
                    c.draw_line(x0, base_y, x0 + len * ramp(ms, 34540, 36500), base_y, gold);
                    label(c, "C = 2πr   /   ds = r dθ")
                } else { label(c, "R³   x² + y² + z² = r²") }
            }
            36770..40360 => {
                // Shared geometry: circle, rotating radius, circle tangent, projection line,
                // sine curve, and sine tangents all stay inside the open stage and share c.aspect.
                let radius = (r * 0.44).min(w * 0.25);
                let center = (pane * 2) as f32 + radius + 12.;
                let join = center + radius;
                let avail = (c.px_w as f32 - 8. - join).max(w * 0.5);
                let width = avail.min(w * 1.32);
                let (sn, cs) = (-angle).sin_cos();
                let (x, y) = c.radial_point(center, o.1, radius, -angle);

                // Subtle equilibrium baseline & join vertical axis
                c.draw_line(center - radius - 4., o.1, join + width, o.1, cyan.scale(0.18));
                c.draw_line(join, o.1 - radius / c.aspect - 4., join, o.1 + radius / c.aspect + 4., cyan.scale(0.24));

                // Circle, rotating radius, and horizontal projection to wave start
                c.draw_circle(center, o.1, radius, cyan);
                c.draw_line(center, o.1, x, y, gold);
                c.draw_line(x, y, join, y, gold.scale(0.85));

                // True tangent to the circle at (x, y): orthogonal to (cos θ, sin θ) in world space.
                if ms >= 38270 {
                    let tlen = radius * 0.56;
                    let tx = -sn * tlen;
                    let ty = cs * tlen / c.aspect;
                    c.draw_line(x - tx, y - ty, x + tx, y + ty, red);
                }
                c.plot_glow(x, y, Rgb::WHITE);

                // Sine wave sharing the exact same radius, phase, and cell aspect ratio
                let phase = |u: f32| -angle + TAU * 1.25 * u;
                let steps = (width as usize).max(1);
                let mut prev = (join, y);
                for i in 1..=steps {
                    let u = i as f32 / steps as f32;
                    let (_, next_y) = c.radial_point(center, o.1, radius, phase(u));
                    let next = (join + width * u, next_y);
                    c.draw_line(prev.0, prev.1, next.0, next.1, cyan);
                    prev = next;
                }
                c.plot_glow(join, y, gold);

                // Proper analytic tangents on the sine wave with consistent visual half-length
                if ms >= 38270 {
                    let seg = (radius * 0.68).clamp(12., 26.);
                    for i in 0..3 {
                        let u = 0.18 + i as f32 * 0.30;
                        let px = join + width * u;
                        let (_, py) = c.radial_point(center, o.1, radius, phase(u));
                        let slope_world = (radius * phase(u).cos() * TAU * 1.25) / width;
                        let norm = (1. + slope_world * slope_world).sqrt();
                        let dx = seg / norm;
                        let dy = dx * slope_world / c.aspect;
                        c.draw_line(px - dx, py - dy, px + dx, py + dy, red);
                        c.draw_line(px - dx, py - dy + 1., px + dx, py + dy + 1., red.scale(0.55));
                        c.plot_glow(px, py, Rgb::WHITE);
                        c.plot_glow(px, py, gold);
                    }
                    label(c, "d sin θ / dθ = cos θ");
                }
            }
            40360..44040 => {
                for n in 1..9 {
                    let x = o.0 + w * 0.94 * (1. - 2f32.powi(-n));
                    c.draw_line(x, o.1 - r / n as f32, x, o.1 + r / n as f32,
                        red)
                }
                label(c, "1 - 2⁻ⁿ    n → ∞")
            }
            44040..47270 => bridge(c, o, r, w, t),
            47270..50950 => crate::memory::eye(c,o,r,ms,self.reduced),
            50950..54740 => crate::memory::rewind(c,o,r,ms),
            110400..117950 => crate::memory::departure(c,o,r,ms),
            54740..58650 => {
                let d = ramp(ms, 54740, 58650);
                for i in 0..48 {
                    let u = (t * 0.33 + i as f32 * 0.618).fract();
                    let x =
                        o.0 + (i as f32 * 4.).sin() * w * 0.8 +
                            (t * 2. + u * 9.).cos() * 6.;
                    c.draw_circle(x, c.px_h as f32 * (1. - u * u), 1. + u * 2.,
                        cyan.scale(0.5))
                }
                for side in [-1., 1.] {
                    c.draw_circle(o.0 + side * r * (1. - d),
                        o.1 + r * (d - 0.5), r * 0.22,
                        if side < 0. { gold } else { cyan })
                }
                label(c, "P = P₀ + ρgh")
            }
            91440..95280 => self.orbit.trace(c, o, r * 1.07, t * 0.39, 4),
            133900..147520 => {
                if ms >= 146800 {
                    crate::memory::discharge(c,o,r,ms,self.reduced);
                }
                crate::incursion::draw(c,o,w,r,ms,self.reduced);
            }
            103030..110400 => {}
            184330..187970 => self.heart.trace(c, o, r * 0.9, t * 0.32, 8),
            _ => {}
        }
    }
}
fn shield(c: &mut Canvas, o: V, r: f32, t: f32) {
    let mut last = [o; 12];
    for j in 0..=6 {
        let b = TAU * (j as f32 / 12. - 0.25);
        let mut row = [o; 12];
        for (i, p) in row.iter_mut().enumerate() {
            let a = (i as f32 + 0.5 * (j % 2) as f32) * TAU / 12. + t;
            *p =
                V(a.cos() * b.cos(), b.sin(),
                            a.sin() *
                                b.cos()).spin(V(1., 0., 0.),
                        0.4).project(o, r * (1. + 0.06 * (t * 15. - b * 4.).sin()),
                    0.18)
        }
        for i in 0..12 {
            let p = row[i];
            for q in
                [row[(i + 1) % 12], last[i],
                        last[(i + if j % 2 == 0 { 11 } else { 1 }) % 12]] {
                if j > 0 {
                    c.draw_line(p.0, p.1, q.0, q.1,
                        Rgb::CYAN.scale(0.58 - 0.35 * p.2))
                }
            }
        }
        last = row
    }
}
// Node order: AC left/right, positive rail, negative rail. Diodes are anode -> cathode.
const DIODES: [(usize, usize); 4] = [(0, 2), (1, 2), (3, 0), (3, 1)];
fn conducts(i: usize, v: f32) -> bool {
    if v > 0. { i == 0 || i == 3 } else { v < 0. && (i == 1 || i == 2) }
}
fn bridge(c: &mut Canvas, o: V, r: f32, w: f32, t: f32) {
    let phase = t * TAU * 130. / 120.;
    let nodes =
        [o + V(-r * 0.83, 0., 0.), o + V(r * 0.83, 0., 0.),
                o + V(0., -r * 0.68, 0.), o + V(0., r * 0.68, 0.)];
    for (i, &(a, b)) in DIODES.iter().enumerate() {
        let (p, q) = (nodes[a], nodes[b]);
        let u = (q - p).unit();
        let v = V(-u.1, u.0, 0.);
        let m = p.mix(q, 0.5);
        let on = conducts(i, phase.sin());
        let col = if on { Rgb::GOLD } else { Rgb::new(64, 98, 140) };
        c.draw_line(p.0, p.1, q.0, q.1, col);
        for side in [-1., 1.] {
            let l = m - u * 4. + v * (side * 4.);
            let tip = m + u * 3.;
            c.draw_line(l.0, l.1, tip.0, tip.1, col);
            let bar = tip + v * (side * 5.);
            c.draw_line(bar.0, bar.1, tip.0, tip.1, col);
            c.draw_line(m.0 - u.0 * 4., m.1 - u.1 * 4., l.0, l.1, col)
        }
        if on {
            let p = p.mix(q, (t * 4.).fract());
            c.plot_glow(p.0, p.1, Rgb::WHITE)
        }
    }
    c.draw_line(o.0, nodes[2].1, o.0, nodes[3].1, Rgb::CYAN);
    for (p, s) in [(nodes[2], "+"), (o, "[R]"), (nodes[3], "-")] {
        c.draw_text((p.0 / 2.) as isize - s.len() as isize / 2,
            (p.1 / 4.) as isize, s, Rgb::WHITE, None, true)
    }
    let mut cap = 0f32;
    for j in (0..160).rev() {
        let u = j as f32 / 160.;
        let v = (phase - u * TAU * 2.).sin();
        cap = v.abs().max(cap * 0.993);
        let x = o.0 - w * 0.88 + u * w * 1.76;
        for (y, col) in
            [(-0.98 - v * 0.16, Rgb::CYAN),
                    (1.04 - v.abs() * 0.21, Rgb::GOLD),
                    (1.04 - cap * 0.21, Rgb::CRIMSON)] {
            c.plot_px(x as i32, (o.1 + r * y) as i32, col)
        }
    }
    c.draw_text((o.0 / 2.) as isize - 11, c.rows as isize - 4,
        " FULL BRIDGE RECTIFIER ", Rgb::BLACK, Some(Rgb::GOLD), true);
}
#[test]
fn polarity() {
    for (v, hi, lo) in [(1., 0, 1), (-1., 1, 0)] {
        let path: Vec<_> =
            DIODES.iter().enumerate().filter(|(i, _)|
                            conducts(*i, v)).map(|(_, d)| *d).collect();
        assert_eq!(path,[(hi,2),(3,lo)])
    }
}
#[test]
fn sine_wave_matches_circle_radius_and_tangent() {
    for aspect in [0.6f32, 1.0, 1.6] {
        let mut c = Canvas::new(124, 36);
        c.aspect = aspect;
        let radius = 18.0f32;
        let center = 90.0f32;
        let oy = 72.0f32;
        let join = center + radius;
        let width = 100.0f32;
        let angle = 1.1f32;
        let (x, y) = c.radial_point(center, oy, radius, -angle);
        // Radius endpoint must sit exactly on the aspect-corrected circle.
        let dist2 = (x - center).powi(2) + ((y - oy) * aspect).powi(2);
        assert!((dist2 - radius * radius).abs() < 1e-3);
        // At u = 0 the sine wave must start at the exact same y as the radius tip.
        let phase = |u: f32| -angle + TAU * 1.25 * u;
        let (_, y0) = c.radial_point(center, oy, radius, phase(0.0));
        assert!((y0 - y).abs() < 1e-4);
        // Finite-difference slope must agree with analytic tangent dy/du.
        let u = 0.3f32;
        let du = 1e-3f32;
        let (_, ym) = c.radial_point(center, oy, radius, phase(u - du));
        let (_, yp) = c.radial_point(center, oy, radius, phase(u + du));
        let num = (yp - ym) / (2.0 * du);
        let ana = (radius / aspect) * phase(u).cos() * TAU * 1.25;
        assert!((num - ana).abs() < 0.05, "aspect={aspect} num={num} ana={ana}");
        // Circle tangent vector (-sin θ, cos θ / aspect) must be orthogonal to radius in world space.
        let (sn, cs) = (-angle).sin_cos();
        let (rx, ry) = (x - center, (y - oy) * aspect);
        let (tx, ty) = (-sn, cs);
        assert!((rx * tx + ry * ty).abs() < 1e-3, "aspect={aspect} circle tangent not orthogonal");
        // Normalized sine tangent segment must preserve exact slope dy/dx.
        let slope_world = (radius * phase(u).cos() * TAU * 1.25) / width;
        let norm = (1. + slope_world * slope_world).sqrt();
        let dx = 18. / norm;
        let dy = dx * slope_world / aspect;
        assert!(((dy / dx) - (ana / width)).abs() < 1e-3, "aspect={aspect} sine tangent slope mismatch");
        assert!(join > center && width > 0.0);
    }
}
