// Six short exposures on the same plate, then the type breaks out of its frames.
use crate::{canvas::{Canvas, Rgb}, lyrics::CUES, shell_fs::ShellSandbox,
    stage::Rect, timeline::ramp, typography::glyph_5x5};

const INK: [Rgb; 6] = [Rgb::GOLD, Rgb::CRIMSON, Rgb::CYAN,
    Rgb::new(167,150,255), Rgb::new(115,211,255), Rgb::new(255,111,52)];
const MARKS: [&str; 6] = ["0001", ">> <<", " /3 ", "10+01", "1 2 3 5", "0x06"];
// Fixed-cell 네 and 六 avoid ambiguous double-width glyphs in ANSI diffs.
const NE: [&str; 7] = ["#     # #", "#     # #", "#     # #", "#   ### #",
                        "#     # #", "##### # #", "      # #"];
const LIU: [&str; 7] = ["   #     ", "    #    ", "#########", "         ",
                         "   # #   ", "  #   #  ", " #     # "];

fn glyph(n: usize, word: &str, x: usize, y: usize) -> bool {
    match n {
        3 => NE[y].as_bytes()[x] == b'#',
        5 => LIU[y].as_bytes()[x] == b'#',
        _ => x%6 < 5 && glyph_5x5(word.as_bytes()[x/6] as char)[y]
            .chars().nth(x%6) == Some('█'),
    }
}

fn window(c: &mut Canvas, r: Rect, n: usize, word: &str, progress: f32, active: bool) {
    let ink = INK[n].scale(if active { 1. } else { 0.68 });
    r.border(c, ink.scale(0.65));
    let label = MARKS[n];
    c.draw_text((r.x+1) as isize, r.y as isize, label, ink, None, true);
    let native = n == 3 || n == 5;
    let (w,h) = if native { (9,7) } else { (word.len()*6-1,5) };
    let condensed = !native && r.w-2<w && r.w-2>=word.len()*4-1;
    let w = if condensed { word.len()*4-1 } else { w };
    let sx = (r.w-2)/w;
    let sy = (r.h-2)*2/h;
    if sx == 0 || sy == 0 {
        if !native {
            let text = word.to_ascii_uppercase();
            let k = (progress * word.len() as f32).ceil() as usize;
            c.draw_text((r.x+(r.w-word.len())/2) as isize, (r.y+r.h/2) as isize,
                &text[..k], ink, None, true);
            return
        }
    }
    let cols = if native && r.w<11 { 7 } else { w*sx.clamp(1,3) };
    let rows = (h*sy.clamp(1,2)).min((r.h-2)*2);
    let x0 = r.x+(r.w-cols)/2;
    let y0 = r.y+(r.h-rows.div_ceil(2))/2;
    for x in 0..cols {
        for y in (0..rows).step_by(2) {
            let on = |j:usize| {
                if j >= rows { return false }
                let u = x as f32 / cols as f32;
                let v = j as f32 / rows as f32;
                let order = match n {
                    0 => u,                                  // serial relay
                    1 => 1.-(2.*u-1.).abs(),                // opposed shutters
                    2 => (u+v)*0.5,                          // oblique scan
                    3 => (u*3.).floor()/3.+v/3.,            // jamo
                    4 => ((x*5)%cols) as f32/cols as f32,    // interlaced comb
                    _ => v*0.85+u*0.15,                       // brush
                };
                let gx = if native && cols<9 { [0,2,4,5,6,7,8][x] } else { x*w/cols };
                let gx = if condensed { gx/4*6 + [0,2,4,5][gx%4] } else { gx };
                let gy = if rows<h { [0,2,3,4,5,6][j] } else { j*h/rows };
                order <= progress && glyph(n,word,gx,gy)
            };
            let ch = match (on(y),on(y+1)) {
                (true,true) => ['█','▓','█','█','▓','█'][n],
                (true,false) => '▀', (false,true) => '▄', _ => continue,
            };
            c.put_char(x0+x,y0+y/2,ch,ink.lerp(Rgb::WHITE,0.28*(1.-y as f32/rows as f32)),
                Some(ink.scale(0.08)),active);
        }
    }
}

pub fn draw(c: &mut Canvas, ms: u64, left: usize, width: usize) {
    let w = width/3;
    let h = ((c.rows-10)/2).min(11);
    let top = 8+(c.rows-10-2*h)/2;
    let hit=CUES[82].start_ms;
    let mut plate=(ms>=hit).then(||Canvas::new(width,2*h));
    for (i, slot) in CUES[79..82].iter().flat_map(|q| q.words).enumerate() {
        if ms < slot.start_ms { break }
        let r = Rect { x:left+i%3*w, y:top+i/3*h, w:w-1, h };
        let p = ramp(ms,slot.start_ms,slot.start_ms+200-i as u64*15);
        let word=slot.text.trim_end_matches(',');
        if let Some(ref mut surface)=plate {
            window(surface,Rect{x:r.x-left,y:r.y-top,..r},i,word,p,false)
        } else {
            window(c,r,i,word,p,ms<slot.end_ms)
        }
    }
    let Some(surface)=plate else {return};
    let mut debris = Vec::with_capacity(6*w*h);
    for y in top..top+2*h {
        for x in left..left+3*w {
            if (x-left)%w == w-1 { continue }
            let (ch,fg,_,_) = surface.pixel((y-top)*width+x-left);
            if ch != ' ' { debris.push((x,y,ch,fg)) }

        }
    }
    let band = ShellSandbox::pane_height(c.rows)+1;
    let height = (c.rows-2-band).min((c.cols/12).max(5));
    let y0 = band + (c.rows-2-band-height)/6;
    let p = ramp(ms,hit,hit+410);
    let mut k = 0;
    for y in 0..height {
        for x in 0..c.cols {
            let u = x*54/c.cols;
            let v = y*5/height;
            let on = glyph(0,"EXECUTION",u,v);
            if !on { continue }
            let (a,b,ch,ink) = debris[k%debris.len()];
            k+=1;
            let mix = |from:usize,to:usize| (from as f32*(1.-p)+to as f32*p).round() as usize;
            let tx = mix(a,x);
            let ty = mix(b,y+y0);
            if tx < left && ty < band { continue }
            c.put_char(tx,ty,if p<0.88 { ch } else { '█' },
                ink.lerp(Rgb::WHITE.lerp(Rgb::CRIMSON,v as f32/5.),p),None,true);
        }
    }
}

#[test]
fn six_exposures_stay_in_their_lane() {
    let starts = [158790,159230,159660,160080,160450,160910];
    for (i,slot) in CUES[79..82].iter().flat_map(|q|q.words).enumerate() {
        assert_eq!(slot.start_ms,starts[i]);
        if i == 3 { assert_eq!(slot.text,"ne"); assert!(glyph(i,"",8,6)) }
        if i == 5 { assert_eq!(slot.text,"liu"); assert!(glyph(i,"",0,2)) }
    }
    for (cols,rows) in [(64,20),(66,21),(80,24),(124,36),(240,65)] {
        let mut c = Canvas::new(cols,rows);
        let left = ShellSandbox::pane_width(cols,159000)+2;
        for ms in (158790..162230).step_by(30) {
            c.clear(Rgb::BLACK);
            draw(&mut c,ms,left,cols-left-1);
            for i in 0..cols*rows {
                if c.pixel(i).0==' ' { continue }
                assert!(i/cols>=8 && i/cols<rows-2);
                assert!(i%cols>=left || (ms>=161510 && i/cols>ShellSandbox::pane_height(rows)));
            }
        }
    }
}

#[test]
fn convergence_preserves_fire_outside_the_letters() {
    let mut c=Canvas::new(124,36);
    for x in 51..122 { c.put_char(x,31,'^',Rgb::CRIMSON,None,true) }
    draw(&mut c,162000,50,73);
    assert!((51..122).all(|x| c.pixel(31*124+x).0=='^'));
}
