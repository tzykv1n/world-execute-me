use std::f32::consts::TAU;
use crate::{canvas::{Canvas, Rgb}, geometry::V, timeline::ramp};

pub fn draw(c: &mut Canvas, o: V, w: f32, r: f32, ms: u64, reduced: bool) {
    let t = (ms - 133900) as f32 / 1000.;
    let join = ramp(ms, 134000, 140500);
    let fire = ramp(ms, 140500, 143500);
    let clash = ramp(ms, 143500, 144500);
    let release = ramp(ms, 146400, 147520);
    let launch = o.0 - w * 0.14;
    let right = o.0 + w * 0.82;
    let red = Rgb::new(255, 45, 91);
    let blue = Rgb::new(58, 162, 255);

    if fire < 1. {
        for (side, color) in [(-1., red), (1., blue)] {
            let x = o.0 + side * w * (0.61 - join * 0.56);
            let y = o.1 + side * r * 0.22 * (1.-join);
            let radius = r * (0.43 - fire * 0.24);
            for i in 0..620 {
                let z = 2. * (i as f32 + 0.5) / 620. - 1.;
                let angle = i as f32 * 2.399963 + t * (0.5 + 0.3 * side);
                let v = V((1.-z*z).sqrt(), z, 0.).turn(angle);
                if v.2 < 0. { continue; }
                let terrain = (v.0 * 9. + (v.1 * 16.).cos()).sin() + (z * 19.).cos();
                let surface = if terrain > 0.5 { Rgb::MATRIX_GREEN } else { Rgb::CYAN };
                let paint = surface.lerp(color, ramp(ms, 137000, 140000))
                    .scale((0.32 + 0.68 * v.2)*(1.-fire));
                c.plot_px((x+v.0*radius).round() as i32,
                    (y+v.1*radius/c.aspect).round() as i32, paint);
            }
            for i in 0..88 {
                let a = i as f32 * TAU / 88.;
                // Positive and negative radial flow share the planet's origin.
                let phase = (i as f32 * 0.382 + side*t*0.56).rem_euclid(1.);
                let d = radius*(1.+phase*0.74);
                let p=c.radial_point(x,y,d,a+0.13*(t*5.+a*3.).sin());
                c.plot_px(p.0 as i32,p.1 as i32,
                    Rgb::MATRIX_GREEN.lerp(color,join).scale((1.-phase)*join));
            }
        }
    }
    if fire == 0. { return; }

    let purple = Rgb::new(192, 76, 255);
    let outgoing = 1.05 + 0.26 * (t * 5.2).sin();
    let incoming = 1.03 + 0.27 * (t * 4.4).cos();
    let contact = right - (right-launch) * clash * incoming/(incoming+outgoing);
    for (start, end, power, tint) in [
        (launch, launch+(contact-launch)*fire, outgoing, purple),
        (right, right+(contact-right)*clash, incoming, blue),
    ] {
        if (end-start).abs() < 1. { continue; }
        let steps = (end-start).abs() as usize;
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = start+(end-start)*u;
            let half = (r*0.15*(0.4+u)*power*(1.-release)).max(1.);
            let y = o.1 + half*0.44*(t*15.+u*32.).sin();
            let n = (half/c.aspect).ceil() as i32;
            for j in -n..=n {
                let edge = j.abs() as f32/n as f32;
                let light = tint.lerp(Rgb::WHITE,(1.-edge).powi(3));
                c.plot_px(x.round() as i32,y.round() as i32+j,light.scale(0.5+0.5*(1.-edge)));
            }
        }
    }
    let charge = r*(0.16+0.045*(t*16.).sin())*(1.-release);
    c.draw_circle(launch,o.1,charge,purple);
    c.draw_circle(launch,o.1,charge*0.62,Rgb::WHITE);
    c.plot_glow(launch,o.1,Rgb::WHITE);
    let radius = r*(0.12+0.22*clash)*(1.-release);
    c.draw_circle(contact,o.1,radius,Rgb::WHITE);
    if clash > 0. {
        for i in 0..3 {
            let p=(t*2.6+i as f32/3.).fract();
            c.draw_circle(contact,o.1,r*(0.22+1.2*p),
                blue.lerp(purple,p).scale((1.-p)*(1.-release)));
        }
        if !reduced && (t*130./60.).fract() < 0.12 { c.shake((ms/230)%2==0); }
    }
}
