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
        if w < 32 || rows < y + 12 { return None }
        Some(Self { x: 2, y, w: w - 2, h: (rows - y - 4).min(16) })
    }
    fn border(self, c: &mut Canvas, col: Rgb) {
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
pub fn execution(c: &mut Canvas, ms: u64, pane: usize) {
    let left = pane + 2;
    let width = c.cols.saturating_sub(left + 1);
    if (158790..161510).contains(&ms) {
        let w = width / 3;
        let y = (c.rows / 2 - 4).max(8);
        for (i, slot) in CUES[79..82].iter().flat_map(|q| q.words).enumerate()
            {
            if ms < slot.start_ms { continue }
            let r =
                Rect {
                    x: left + i % 3 * w,
                    y: y + i / 3 * 5,
                    w: w - 1,
                    h: 4,
                };
            let col = if ms < slot.end_ms { Rgb::GOLD } else { Rgb::CYAN };
            r.border(c, col);
            let label =
                format!("{} {}",i+1,slot.text.trim_end_matches(',').to_uppercase());
            c.draw_text((r.x + (r.w - label.len()) / 2) as isize,
                (r.y + 1) as isize, &label, col, Some(Rgb::BLACK), true);
        }
    } else {
        let idx = CUES.partition_point(|q| q.start_ms <= ms) - 1;
        let variant =
            match idx {
                67..=78 => idx - 67,
                82 => 12,
                83..=86 => 13 + idx - 83,
                _ => 17,
            };
        let cy =
            ((c.rows / 2) as isize -
                            2).max(ShellSandbox::pane_height(c.rows) as isize +
                        2).min(c.rows as isize - 9);
        if c.rows < 23 || c.cols < 86 {
            let label = crate::typography::EXECUTIONS[variant].0;
            c.draw_text((left + (width - label.chars().count()) / 2) as isize,
                cy, &label, Rgb::WHITE, Some(Rgb::BLACK), true);
            return
        }
        let age = ms - CUES[idx].start_ms;
        let center =
            if crate::typography::EXECUTIONS[variant].0.len() * 6 + 4 <= width
                {
                left + width / 2
            } else { c.cols / 2 };
        for y in cy - 1..=cy + 6 {
            for x in 0..c.cols {
                if y > ShellSandbox::pane_height(c.rows) as isize || x > pane
                    {
                    c.set_bg(x, y as usize, Rgb::new(18, 3, 14))
                }
            }
        }
        draw_exec_multilang_art_at(c, Some(center as isize), cy, variant, ms);
        let word = crate::typography::EXECUTIONS[variant].0;
        let x = center.saturating_sub(word.chars().count() / 2);
        if age > 80 {
            c.draw_text(x as isize, cy + 6, word, Rgb::WHITE,
                Some(Rgb::BLACK), true)
        }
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
}
impl Finale {
    fn capture(&mut self, c: &Canvas) {
        self.dims = (c.cols, c.rows);
        let mask = letters("EXECUTION");
        let sx = (c.cols as f32 - 5.) / 54.;
        let sy = (c.rows as f32 * 0.54) / 5.;
        let mut pixels = vec![];
        for y in 0..c.rows {
            for x in 0..c.cols {
                let u = (x as f32 - c.cols as f32 / 2.) / sx;
                let v = (y as f32 - c.rows as f32 / 2.) / sy;
                if mask.iter().any(|a|
                            (a.0 - u).abs() <= 0.5 && (a.1 - v).abs() <= 0.5) {
                    pixels.push(V(x as f32, y as f32, 0.))
                }
            }
        }
        if pixels.is_empty() { return }
        for i in 0..c.rows * c.cols {
            let (ch, fg, bg, _) = c.pixel(i);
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
            let x = (mid.0 + q.0 * off).round();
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
        self.shell.render_overlay(c, ms);
        if self.windows { self.windows(c, ms) }
        if !(147520..169610).contains(&ms) && !(60000..65900).contains(&ms) &&
                !(88340..103030).contains(&ms) {
            crate::notif_ui::render_custom_notification(c, ms)
        }
        crate::render_bottom_glitch_bar(c, ms, cue, f);
    }
    fn windows(&mut self, c: &mut Canvas, ms: u64) {
        if (147520..169610).contains(&ms) {
            if let Some(r) = Rect::inset(c.cols, c.rows, ms) {
                let levels =
                    ((intensity(ms) * 4.) as usize).min((r.h - 1) / 3);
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
                    let line =
                        format!("pid {} / depth {}",28+j,1usize<<((ms/170+j as
                            u64)%12));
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
        if let Some((kind, age, duration, seed)) = crate::popups::inset(ms) {
            if r.h < 10 || ms >= 193460 ||
                    matches!(kind,"exec"|"rmrf"|"count") {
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
