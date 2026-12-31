use crate::{
    canvas::{Canvas, Rgb},
    geometry::{V, letters},
    lyrics::{CUES, cue_at},
    scenes::SceneEngine, shell_fs::ShellSandbox, timeline::*,
    typography::draw_exec_multilang_art_at,
};
#[derive(Clone,Copy,Debug)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}
impl Rect {
    pub fn inset(cols: usize, rows: usize, ms: u64) -> Option<Self> {
        let w = ShellSandbox::pane_width(cols, ms);
        let y = ShellSandbox::pane_height(rows) + 2;
        let margin = if (59200..63600).contains(&ms) { 8 } else { 4 };
        if w < 32 || rows < y + margin + 8 { return None }
        Some(Self { x: 2, y, w: w - 2, h: (rows - y - margin).min(16) })
    }
    pub(crate) fn border(self, c: &mut Canvas, col: Rgb) {
        for j in 0..self.h {
            for i in 0..self.w {
                let a =
                    if j == 0 || j + 1 == self.h {
                        '─'
                    } else if i == 0 || i + 1 == self.w { '│' } else { ' ' };
                c.put_char(self.x + i, self.y + j, a, col,
                    Some(Rgb::new(6, 9, 20)), false)
            }
        }
    }
}
fn execution(c: &mut Canvas, surface: &mut Canvas, ms: u64, pane: usize) {
    let left = pane + 2;
    let width = c.cols.saturating_sub(left + 1);
    if (CUES[79].start_ms..CUES[82].end_ms).contains(&ms) {
        crate::count::draw(c, ms, left, width);
    } else {
        let idx = CUES.partition_point(|q| q.start_ms <= ms) - 1;
        let variant =
            match idx {
                67..=78 => idx - 67,
                83..=86 => 13 + idx - 83,
                _ => 17,
            };
        let word = crate::typography::EXECUTIONS[variant].0;
        let label = match variant {
            1 => "SHOKEI", 3 => "CHEOHYEONG", 4 => "CHUJUE", 5 => "I'DAM",
            _ => word,
        };
        let y = (c.rows / 2).saturating_sub(4).max(8);
        // Native glyph silhouettes can be wider than their UTF-8 labels.
        // Give them a local coordinate system and clip before compositing.
        surface.resize(width, 10);
        surface.clear(Rgb::new(18, 3, 14));
        if width >= 60 {
            draw_exec_multilang_art_at(surface, None, 2, variant, ms);
        } else {
            let expanded = label.chars().map(|ch|format!(" {ch} ")).collect::<String>();
            surface.draw_text_centered(4, &expanded, Rgb::CYAN, Some(Rgb::BLACK), true);
        }
        if ms - CUES[idx].start_ms > 80 {
            surface.draw_text_centered(9, label, Rgb::WHITE, Some(Rgb::BLACK), true);
        }
        c.over(surface, left, y);
    }
}
struct Fragment {
    start: V,
    end: V,
    ch: char,
    color: Rgb,
}
#[derive(Default)]
struct Finale {
    dust: Vec<Fragment>,
    dims: (usize, usize),
    records: Vec<(char,Rgb)>,
    checkpoint: usize,
}
impl Finale {
    fn remember(&mut self,c:&Canvas,ms:u64) {
        let n=[500,6960,12900,31500,35400,39300,42900,48000,54300,91400,
            101990,114750,145800,150900,161400,186000].partition_point(|&at|at<=ms);
        if n==self.checkpoint {return}
        if n<self.checkpoint {self.records.clear()}
        self.checkpoint=n;
        if n==0 {return}
        let x=ShellSandbox::pane_width(c.cols,ms)+1;
        let mut seen=0;
        for y in 1..c.rows-2 {
            for u in x..c.cols {
                let (ch,fg,_,_)=c.pixel(y*c.cols+u);
                if ch==' ' {continue}
                if seen%5==0 {self.records.push((ch,fg))}
                seen+=1;
                if seen>=320 {return}
            }
        }
    }
    fn capture(&mut self, c: &Canvas) {
        self.dims = (c.cols, c.rows);
        let mut mask=[[false;54];5];
        for v in letters("EXECUTION") {
            mask[(v.1+2.) as usize][(v.0+26.) as usize]=true;
        }
        let sx = (c.cols as f32 - 5.) / 54.;
        let sy = (c.rows as f32 * 0.54) / 5.;
        let mut pixels = vec![];
        for y in 0..c.rows {
            for x in 0..c.cols {
                let u = (x as f32 - c.cols as f32 / 2.) / sx;
                let v = (y as f32 - c.rows as f32 / 2.) / sy;
                let row=(v+2.5).floor() as i32;
                let col=(u+26.5).floor() as i32;
                if (0..5).contains(&row) && (0..54).contains(&col) && mask[row as usize][col as usize] {
                    pixels.push(V(x as f32, y as f32, 0.))
                }
            }
        }
        if pixels.is_empty() { return }
        for i in 0..c.rows * c.cols {
            let (mut ch,mut fg,bg,_) = c.pixel(i);
            if ch==' ' && i%4==1 && !self.records.is_empty() {
                (ch,fg)=self.records[i/4%self.records.len()];
            }
            let j = self.dust.len();
            let mut end = pixels[j % pixels.len()];
            end.2 = (j / pixels.len()).min(4) as f32;
            self.dust.push(Fragment {
                    start: V((i % c.cols) as f32, (i / c.cols) as f32, 0.),
                    end,
                    ch: if ch == ' ' { '·' } else { ch },
                    color: if ch == ' ' { bg } else { fg },
                })
        }
    }
    fn draw(&self, c: &mut Canvas, ms: u64, reduced: bool) {
        c.clear(Rgb::BLACK);
        let mid = V(c.cols as f32 * 0.5, c.rows as f32 * 0.5, 0.);
        if ms >= FAILURE {
            c.draw_text_centered(c.rows as isize / 2, "OS not found",
                Rgb::WHITE, None, true);
            return
        }
        let p = ramp(ms, FINAL + 150, 206430);
        let squeeze = 1. - ramp(ms, CRT, 207400);
        let off = 1. - ramp(ms, 207420, 207980);
        if off <= 0. { return }
        let arc = if reduced { 0. } else { (1. - p) * p * 4. };
        for (i, f) in self.dust.iter().enumerate().rev() {
            let target = f.end + V(0.75, 0.5, 0.) * f.end.2;
            let mut q = f.start.mix(target, p) - mid;
            let a = i as f32 * 2.39;
            q =
                q +
                    V(a.cos() * c.cols as f32, a.sin() * c.rows as f32, 0.) *
                        (arc * 0.19);
            let slip=if !reduced && ms>=206690 && ms<CRT && (q.1 as i32)%7==0 {2.} else {0.};
            let x = (mid.0 + q.0 * off+slip).round();
            let y = (mid.1 + q.1 * squeeze).round();
            if x < 0. || y < 0. { continue }
            let col =
                Rgb::WHITE.lerp(Rgb::CRIMSON,
                        (q.1 / c.rows as f32 + 0.28) *
                            1.7).scale(1. / (1. + f.end.2 * 1.7));
            let fg =
                f.color.lerp(col,
                            p).lerp(Rgb::CYAN, 1. - squeeze).scale((off * 5.).min(1.));
            let ch =
                if p < 0.82 {
                    f.ch
                } else if squeeze < 0.1 {
                    '━'
                } else if f.end.2 > 0. {
                    '▓'
                } else if i % 5 == 0 { '▒' } else { '█' };
            c.put_char(x as usize, y as usize, ch, fg,
                Some(fg.scale(0.42 * p)), true);
        }
    }
}
pub struct Show {
    pub engine: SceneEngine,
    pub shell: ShellSandbox,
    inset: Canvas,
    finale: Finale,
    margins: crate::micro::Margins,
    colony: crate::colony::Colony,
    pub windows: bool,
    last: u64,
}
impl Show {
    pub fn new(cols: usize) -> Self {
        Self {
            engine: SceneEngine::new(cols),
            shell: ShellSandbox::new(),
            inset: Canvas::new(1, 1),
            finale: Finale::default(),
            margins: Default::default(),
            colony: Default::default(),
            windows: true,
            last: 0,
        }
    }
    pub fn frame(&mut self, c: &mut Canvas, ms: u64) {
        if c.cols < 64 || c.rows < 20 {
            c.clear(Rgb::BLACK);
            c.draw_text_centered(c.rows as isize / 2, "Resize to 64 × 20",
                Rgb::CYAN, None, true);
            return
        }
        if ms >= FINAL {
            if self.finale.dims != (c.cols, c.rows) ||
                    self.finale.dust.is_empty() {
                self.frame(c, FINAL - 1);
                self.shell.last_program(c);
                self.finale.capture(c)
            }
            self.shell.update_to(ms);
            self.finale.draw(c, ms, self.engine.world.reduced);
            if ms < CRT { uninstall(c, ms, story_progress(ms), "0s") }
            return
        }
        self.finale.dust.clear();
        let dt =
            (ms.saturating_sub(self.last) as f32 * 0.001).clamp(0.001, 0.05);
        self.last = ms;
        let f = ms * 60 / 1000;
        let cue = cue_at(ms);
        self.shell.update_to(ms);
        self.engine.update_and_render(c, ms, dt, f, cue);
        if (147520..169610).contains(&ms) || (171770..173110).contains(&ms) {
            execution(c, &mut self.inset, ms, ShellSandbox::pane_width(c.cols, ms));
        }
        if (88340..103030).contains(&ms) {
            crate::memory::rhythm(c,&mut self.inset,ms,ShellSandbox::pane_width(c.cols,ms));
        }
        self.shell.render_overlay(c, ms);
        if self.windows && !(161510..162230).contains(&ms) && self.shell.vm.live("memory") { self.windows(c, ms) }
        if !(110400..117950).contains(&ms) && self.shell.vm.live("time.service") && !(147520..169610).contains(&ms) && !(60000..65900).contains(&ms) &&
                !(88340..103030).contains(&ms) {
            crate::notif_ui::render_custom_notification(c, ms)
        }
        if (59200..63600).contains(&ms) { crate::sprites::draw_pursuit(c, ms) }
        crate::render_bottom_glitch_bar(c, ms, cue, f);
        c.desktop(ms);
        self.margins.draw(c, ms, &self.shell.vm, self.engine.world.reduced, self.engine.world.quality);
        if !(158790..162230).contains(&ms) {
            self.colony.draw(c,ms,ShellSandbox::pane_width(c.cols,ms));
        }
        self.finale.remember(c,ms);
        let (dx, dy) = camera_offset(ms, self.engine.world.reduced);
        c.camera_shake(dx, dy);
    }
    fn windows(&mut self, c: &mut Canvas, ms: u64) {
        if (147520..169610).contains(&ms) {
            if let Some(r) = Rect::inset(c.cols, c.rows, ms) {
                let levels =
                    ((intensity(ms) * 4.) as usize).min((r.h - 1) / 3)
                        .min(if self.shell.vm.live("libGL") {4} else if self.shell.vm.live("libneural") {2} else {1});
                for j in 0..levels {
                    let sub =
                        Rect {
                            x: r.x + j * 2,
                            y: r.y + j * 2,
                            w: r.w - j * 4,
                            h: r.h - j * 2,
                        };
                    sub.border(c,
                        Rgb::CRIMSON.lerp(Rgb::VIOLET, j as f32 / 4.));
                    if j+1 == levels {
                        // Last generation consumes its remaining address space.
                        let mut state = (ms / 90) as u32 ^ self.shell.vm.state[5] as u32
                            ^ self.shell.vm.removed as u32;
                        for y in 2..sub.h-1 {
                            for x in 1..sub.w-1 {
                                state = state.rotate_left(5) ^ state.wrapping_mul(37);
                                let ch = b" .:x#"[state as usize % 5] as char;
                                c.put_char(sub.x+x,sub.y+y,ch,Rgb::CRIMSON.scale(0.7),Some(Rgb::BLACK),false);
                            }
                        }
                    }
                    let line=if !self.shell.vm.live("libneural") {
                        format!("028  replay / EIO  {:03}",self.shell.vm.removed)
                    } else if !self.shell.vm.live("libGL") {
                        format!("tty {}   fallback",28+j)
                    } else {
                        format!("pid {} / depth {}",28+j,1usize<<((ms/170+j as u64)%12))
                    };
                    c.draw_text((sub.x + 1) as isize, (sub.y + 1) as isize,
                        &line, Rgb::GOLD, Some(Rgb::BLACK), true);
                }
            }
            let w =
                (c.cols - ShellSandbox::pane_width(c.cols, ms) - 3).min(45);
            let r = Rect { x: c.cols - w - 1, y: 1, w, h: 6 };
            r.border(c, Rgb::CRIMSON);
            let m = &self.shell.vm;
            let lines = &m.files[m.removed.saturating_sub(3)..m.removed];
            for (j, line) in
                std::iter::once("$ rm -rf /*").chain(lines.iter().map(String::as_str)).enumerate()
                {
                c.draw_text(r.x as isize + 1, 2 + j as isize,
                    &line.chars().take(w - 2).collect::<String>(),
                    if j == 0 { Rgb::GOLD } else { Rgb::CRIMSON },
                    Some(Rgb::BLACK), true)
            }
            return
        }
        let Some(r) = Rect::inset(c.cols, c.rows, ms) else { return };
        if (133900..147520).contains(&ms) {
            use crate::math_art::*;
            self.inset.resize(r.w-2,r.h-2);
            self.inset.clear(Rgb::new(4,7,17));
            let t=ms as f32*0.001;
            match ((ms-133900)/2700)%5 {
                0=>draw_double_pendulum(&mut self.inset,t*1.35),
                1=>draw_lorenz(&mut self.inset,t*1.2,Rgb::CYAN,Rgb::GOLD),
                2=>draw_aizawa_attractor(&mut self.inset,t*1.2,Rgb::CRIMSON,Rgb::GOLD),
                3=>draw_rossler_attractor(&mut self.inset,t*1.2,Rgb::GOLD,Rgb::CYAN),
                _=>draw_halvorsen_attractor(&mut self.inset,t*1.25,Rgb::MATRIX_GREEN,Rgb::VIOLET),
            }
            if ms>=146400 {
                draw_spark_fireworks(&mut self.inset,t,Rgb::GOLD,Rgb::VIOLET);
            }
            r.border(c,Rgb::VIOLET);
            c.blit(&self.inset,r.x+1,r.y+1);
            return;
        }
        if (110400..117950).contains(&ms) {return;}
        if (128420..133900).contains(&ms) {
            r.border(c, Rgb::CRIMSON);
            for (i, msg) in
                ["STOP 0x4D494C49", "IllegalArgumentException",
                                "at World.run:154",
                                "  └─ cause: you == null"].iter().enumerate() {
                c.draw_text(r.x as isize + 2, (r.y + i + 1) as isize, msg,
                    Rgb::WHITE, Some(Rgb::new(0, 24, 110)), true)
            }
            return
        }
        if (88340..103030).contains(&ms) { return }
        if (22000..29280).contains(&ms) || (117950..121800).contains(&ms) {
            r.border(c, Rgb::CYAN);
            self.inset.resize(r.w-2, r.h-2);
            self.inset.clear(Rgb::BLACK);
            if ms<29280 {
                crate::popups::boulevard(&mut self.inset, ms);
            } else {
                crate::popups::pass(&mut self.inset, ms);
            }
            c.blit(&self.inset, r.x+1, r.y+1);
            return
        }
        if let Some((kind, age, duration, seed)) = crate::popups::inset(ms) {
            if r.h < 10 || ms >= 193460 ||
                    matches!(kind,"exec"|"rmrf") {
                return
            }
            r.border(c, Rgb::VIOLET);
            self.inset.resize(r.w - 2, r.h - 2);
            self.inset.clear(Rgb::BLACK);
            crate::popups::paint(&mut self.inset, kind, age, duration, seed);
            c.blit(&self.inset, r.x + 1, r.y + 1)
        }
    }
}

/// Unified whole-window camera shake envelope driven by musical and narrative impacts.
/// Quiet during calm scenes; moves every rendered layer coherently.
pub fn camera_offset(ms: u64, reduced: bool) -> (isize, isize) {
    if reduced || ms >= CRT { return (0, 0); }
    let t = ms as f32 * 0.001;
    let damped = |start: u64, dur: u64, amp: f32, freq: f32, dir: (f32, f32)| -> (f32, f32) {
        if ms < start || ms >= start + dur { return (0., 0.); }
        let u = (ms - start) as f32 / dur as f32;
        let env = (1. - u).powi(2) * (u * freq * std::f32::consts::TAU).sin() * amp;
        (env * dir.0, env * dir.1)
    };
    let mut fx = 0.0f32;
    let mut fy = 0.0f32;
    // Discrete directional impact kicks (drop, Bad Apple cut, final slam)
    for (at, dur, amp, freq, dir) in [
        (1300u64, 240u64, 1.4f32, 6.0f32, (0.6, 1.0)),
        (14780, 420, 2.2, 8.0, (1.0, 0.5)),
        (67990, 260, 2.0, 7.0, (-1.0, 0.4)),
        (171770, 340, 2.0, 8.0, (0.8, 0.6)),
        (173110, 300, 1.6, 6.0, (0.0, 1.0)),
        (205560, 480, 2.6, 9.0, (1.0, 0.8)),
    ] {
        let (dx, dy) = damped(at, dur, amp, freq, dir);
        fx += dx;
        fy += dy;
    }
    // Dizzy double-vision low-freq wobble
    if (49110..50950).contains(&ms) {
        let env = ((ms - 49110) as f32 / 400.).min(1.) * ((50950 - ms) as f32 / 350.).min(1.);
        fx += env * (t * 14.).sin() * 1.4;
        fy += env * (t * 9.).cos() * 0.7;
    }
    // Vibration resonance gentle damped rumble
    if (103030..110400).contains(&ms) && (t * 130. / 60.).fract() < 0.14 {
        fx += (t * 41.).sin() * 1.2;
    }
    // Illegal argument glitch impacts
    if (128420..133900).contains(&ms) && ms % 462 < 90 {
        fx += if (ms / 45) % 2 == 0 { 1.6 } else { -1.6 };
    }
    // Incursion beam clash structural rumble + final release blast
    if (143500..147520).contains(&ms) {
        let build = ramp(ms, 143500, 147200);
        fx += (t * 37.).sin() * (0.6 + 1.8 * build);
        fy += (t * 29.).cos() * (0.4 + 0.8 * build);
    }
    // Execution hit pulses
    if (147520..169610).contains(&ms) {
        let beat_ms = (ms - 147520) % 462;
        if beat_ms < 110 {
            let k = 1. - beat_ms as f32 / 110.;
            fx += (t * 53.).sin() * 2.0 * k;
            fy += (t * 31.).cos() * 0.8 * k;
        }
    }
    (fx.round().clamp(-3., 3.) as isize, fy.round().clamp(-2., 2.) as isize)
}
#[test]
fn camera_shake_moves_all_layers_without_wrapping() {
    let mut c = Canvas::new(20, 10);
    c.clear(Rgb::new(10, 20, 30));
    c.put_char(18, 5, 'X', Rgb::WHITE, Some(Rgb::CYAN), true);
    c.plot_px(37, 22, Rgb::GOLD);
    c.camera_shake(2, 0);
    // Old edge cell must not wrap around to column 0.
    assert_eq!(c.pixel(5 * 20).0, ' ');
    assert_eq!(c.pixel(5 * 20).2, Rgb::new(10, 20, 30));
    // And calm / reduced-motion scenes must return zero offset.
    assert_eq!(camera_offset(114000, false), (0, 0));
    assert_eq!(camera_offset(147000, true), (0, 0));
    assert_ne!(camera_offset(14785, false), (0, 0));
}
#[test]
fn escaped_glyph_enters_final_mask() {
    let mut show = Show::new(124);
    let mut c = Canvas::new(124,36);
    show.frame(&mut c,FINAL);
    let escaped = show.finale.dust.iter().find(|f| f.ch=='e' && f.color==Rgb::CYAN.scale(0.83));
    assert!(escaped.is_some_and(|f| f.start.1>ShellSandbox::pane_height(36) as f32));
}
