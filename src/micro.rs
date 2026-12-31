// Edge theatre. Each actor has a local clock. Rebuild small simulations from
// their seed at the requested tick so even a backwards seek is inexpensive.
use crate::{canvas::{Canvas,Rgb}, shell_fs::{Machine,ShellSandbox},
    stage::Rect, timeline::{FINAL,ramp}};
use std::f32::consts::{PI,TAU};

#[derive(Clone,Copy,PartialEq,Debug)]
enum Kind {
    Tape, Quarry, Sun, Climb, Serpent, Aperture, Cave, Road, Box, Hearth,
    Blocks, Ant, Pendulum, Sort, Signal, Escape, Coast, Salute, Resolve, Duel, Probe, Archive,
}
use Kind::*;
const SCORE: &[(u64,u64,Kind,usize)] = &[
    (1380,7190,Tape,0), (5160,10900,Quarry,1), (10900,19500,Sun,0),
    (14780,21300,Signal,1), (22000,29280,Box,0), (29280,36100,Climb,0),
    (33010,40360,Pendulum,1), (37400,44040,Serpent,0), (44040,47600,Quarry,1),
    (47600,54740,Aperture,0), (50950,58650,Signal,1), (54740,59200,Cave,2),
    (63600,67990,Aperture,0), (70020,73530,Box,0), (73530,80930,Ant,1),
    (77000,84600,Sort,0), (80930,88340,Hearth,1), (88340,95280,Road,0),
    (95280,103030,Serpent,1), (103030,110400,Climb,0), (110400,117950,Sun,1),
    (117950,125330,Blocks,0), (121800,128420,Tape,1), (128420,133900,Hearth,0),
    (133900,141500,Pendulum,1), (141500,147520,Road,0), (147520,158790,Blocks,0),
    (162230,173110,Sun,0), (169610,176960,Aperture,1), (176960,187970,Cave,0),
    (180780,187970,Ant,1), (187970,193460,Box,0), (193460,199200,Hearth,2),
    (199200,FINAL,Escape,2), (19500,25500,Probe,2), (29280,33010,Salute,1),
    (54740,58650,Coast,0), (125330,128420,Duel,1), (128420,133900,Resolve,1),
    (147520,158790,Archive,1), (149780,158790,Resolve,2),
    (162230,169610,Archive,2), (176960,180780,Coast,1),
    (187970,193460,Resolve,2), (193460,203000,Archive,0), (198000,FINAL,Probe,1),
];

pub struct Margins {
    tile: Canvas,
    anchors: [Option<(u64,Rect)>;3],
}
impl Default for Margins {
    fn default() -> Self { Self { tile:Canvas::new(16,4), anchors:[None;3] } }
}
fn overlaps(a:Rect,b:Rect) -> bool {
    a.x < b.x+b.w && b.x < a.x+a.w && a.y < b.y+b.h && b.y < a.y+a.h
}

impl Margins {
    pub fn draw(&mut self, c:&mut Canvas, ms:u64, vm:&Machine, reduced:bool, quality:usize) {
        let pane = ShellSandbox::pane_width(c.cols,ms);
        let top = ShellSandbox::pane_height(c.rows)+2;
        let mut placed = [None;3];
        for &(start,end,kind,lane) in SCORE {
            if !(start..end).contains(&ms) || (quality==1 && placed.iter().any(Option::is_some)) {
                continue
            }
            let (w,h) = match kind { Signal => (16,2), Road|Box|Escape => (16,3), _ => (16,4) };
            self.tile.resize(w,h);
            self.tile.clear(Rgb::BLACK);
            let age = ms-start;
            let tick=if reduced {180} else if quality==1 {84} else {32};
            let t=age/tick*tick;
            paint(&mut self.tile,kind,t,end-start,ms,vm);
            let fade = ramp(age,0,220) * if end==FINAL {1.} else {1.-ramp(ms,end-260,end)};
            let right = c.cols-w-2;
            let bottom = c.rows-h-3;
            let slots = [(pane+2,1),(right,bottom),(3,top),(right,1),(3,bottom),
                (pane+2,bottom),(pane-w-1,top),(right,6)];
            let mut best = None;
            for j in 0..slots.len() {
                let (x,y) = slots[(j+lane)%slots.len()];
                let r = Rect {x,y,w,h};
                if (5160..7190).contains(&ms) && x>pane && y+h>6 {continue}
                if (88340..103030).contains(&ms) && (x<pane || y>5) {continue}
                if y>bottom || x>right || placed.iter().flatten().any(|&a| overlaps(a,r)) { continue }
                // Exclude opaque window padding as well as actual glyphs.
                let mut blocked = 0;
                for v in y..y+h {
                    for u in x..x+w {
                        blocked += usize::from(!c.vacant(v*c.cols+u));
                    }
                }
                if blocked*3>w*h { continue }
                let held = self.anchors[lane].is_some_and(|(id,a)| id==start && x==a.x && y==a.y);
                let cost = if held { 0 } else { blocked+1+j };
                if best.is_none_or(|(score,_)| cost<score) { best=Some((cost,r)) }
            }
            let Some((_,r)) = best else { continue };
            placed[lane]=Some(r);
            self.anchors[lane]=Some((start,r));
            for j in 0..w*h {
                let (ch,ink,_,_) = self.tile.pixel(j);
                let (x,y) = (r.x+j%w,r.y+j/w);
                if ch!=' ' && c.vacant(y*c.cols+x) {
                    c.put_char(x,y,ch,ink.scale(fade*0.83),None,false);
                }
            }
        }
    }
}

fn rule(bits:u16) -> u16 {
    let mut next = 0;
    for x in 0..16 {
        // Wolfram ordering: the left neighbour is the high bit.
        let ring = bits.rotate_right(x);
        let triplet = (ring>>15)*4 + (ring&1)*2 + ((ring>>1)&1);
        next |= ((110 >> triplet)&1)<<x;
    }
    next
}
fn paint(c:&mut Canvas, kind:Kind, t:u64, duration:u64, ms:u64, vm:&Machine) {
    let u = t as f32/duration as f32;
    let s = t as f32*0.001;
    let (ice,amber,red,violet) = (Rgb::CYAN,Rgb::GOLD,Rgb::CRIMSON,Rgb::VIOLET);
    let mut put = |x:isize,y:isize,msg:&str,col| c.draw_text(x,y,msg,col,None,false);
    match kind {
        Tape => {
            // A completed row is the seed of the second automaton.
            let mut a = if ms>=121800 { 0xf0f0 } else { 1u16<<13 };
            for i in 0..t/145+4 {
                if i>=t/145 {
                    for x in 0..16 {
                        if a&(1<<x)!=0 { put(x,(i-t/145) as isize,"▄",ice.scale(0.33+0.15*(i-t/145) as f32)) }
                    }
                }
                a=rule(a);
            }
        }
        Ant => {
            let (mut x,mut y,mut d) = (16,8,0usize);
            let mut cells = [0u32;16];
            for _ in 0..t/14 {
                d=(d+if cells[y]&(1<<x)==0 {1} else {3})%4;
                cells[y]^=1<<x;
                x=(x+[0,1,0,31][d])%32;
                y=(y+[15,0,1,0][d])%16;
            }
            for (j,row) in cells.iter().enumerate() {
                for i in 0..32 { if row&(1<<i)!=0 { c.plot_px(i,j as i32,ice) } }
            }
            c.plot_glow(x as f32,y as f32,amber);
        }
        Sort => {
            let mut a=[5,11,2,14,4,12,3,6,15,8,10,9,1,13,7,16];
            let steps = (120.*u) as usize;
            let mut n=0;
            let mut active=0;
            for i in (1..16).rev() {
                for j in 0..i {
                    if n<steps && a[j]>a[j+1] { a.swap(j,j+1) }
                    if n==steps { active=j }
                    n+=1;
                }
            }
            for (x,h) in a.into_iter().enumerate() {
                for y in 16-h..16 { c.plot_px(x as i32*2,y,if x==active {amber} else {ice}) }
            }
        }
        Pendulum => {
            // Semi-implicit Euler for a fan of five different lengths.
            for i in 0..5 {
                let l=5.+2.*i as f32;
                let (mut a,mut v)=(0.95_f32,0.);
                for _ in 0..t/10 { v-=0.01*90./l*a.sin(); a+=0.01*v }
                let x=15.+l*a.sin();
                let y=1.+l*a.cos();
                c.draw_line(15.,1.,x,y,violet.scale(0.5));
                c.plot_glow(x,y,amber.lerp(ice,i as f32/4.));
            }
        }
        Sun => {
            // Tangential escape at the actual end of the gravity package.
            let unbound = !vm.live("gravity");
            let coast = if unbound { ms.saturating_sub(169610) as f32*0.001 } else {0.};
            let phase = (s-coast).rem_euclid(3.8);
            let nova = ((phase-3.1)/0.7).max(0.);
            c.draw_circle(15.,8.,1.5+nova*nova*12.,amber.lerp(red,nova));
            for i in 0..3 {
                let r=4.+i as f32*3.;
                let omega=24./r.powf(1.5);
                let a=phase*omega+i as f32*2.4;
                c.plot_glow(15.+r*(a.cos()-coast*omega*a.sin()),
                    8.+0.65*r*(a.sin()+coast*omega*a.cos()),ice);
            }
        }
        Signal => {
            let msg = if ms<30000 { ["[74 W]","[75 Re]","[76 Os]","[77 Ir]"] }
                else { ["2038 +1s","Y2K : 00","1202 AGC","-100  gear"] };
            put(0,0,msg[(4.*u) as usize%4],amber);
            put(0,1,if ms<30000 {"99.1%  /tau.ceti"} else {"  33y  <<  88mph"},violet);
        }
        Quarry => {
            for j in 0..3 {
                for i in 0..5-j {
                    let k = j*5+i;
                    if u*36.<k as f32 { continue }
                    let v = (u-0.56-i as f32*0.035).max(0.);
                    let x=2+i*2+j;
                    if v==0. { put(x,3-j,"▐█",ice.scale(1.-j as f32*0.22)) }
                    else { put(x+(v*13.) as isize,3-j-(v*9.) as isize,"·",amber) }
                }
            }
            if u>0.48 && u<0.77 { put((u*50.) as isize-24,0,"ϟ",amber) }
        }
        Climb => {
            for x in 0..16 { if !(7..12).contains(&x) { put(x,3-x/5,"╱",violet) } }
            let p = ramp(t,duration*6/10,duration*8/10);
            let x = if u<0.6 { (2.*u/0.6+6.*(u/0.6*PI).sin()) as isize }
                else { (2.+11.*p) as isize };
            if u>0.3 && u<0.82 { put(7,1,"°",red.scale(0.6)) }
            if p>0. && p<1. { put(x-4,0,"··━━",ice) }
            put(x,if p>0. {0} else {2-x/4},"i",red);
        }
        Serpent => {
            for j in 0..32 {
                c.plot_px(j,11+(3.*(j as f32*0.43-s*3.).sin()) as i32,ice);
            }
            c.draw_text(0,1,"Aı",amber,None,true);
            c.draw_text(2+(12.*(u*PI).sin()) as isize,1+(u*TAU).sin().round() as isize,
                ["|","/","—","╲"][t as usize/85%4],Rgb::WHITE,None,true);
        }
        Coast => {
            for i in 0..32 {
                let x=i as f32;
                for j in 0..3 {
                    let h=10.+j as f32*2.+(x*0.38+s*2.+j as f32).sin();
                    c.plot_px(i,h as i32,amber.lerp(ice,x/31.));
                }
            }
            c.draw_circle(18.,4.+6.*u,3.,amber);
            c.draw_text(0,1,"⌂⌂ ║",amber,None,false);
            c.draw_text(0,2,"▓▓▓▀",violet,None,false);
            c.draw_text((s*3.%12.) as isize,0,"·  '",amber,None,false);
        }
        Salute => {
            c.draw_circle(16.,3.,2.+u,amber);
            for i in 0..8 {
                let a=s+i as f32*TAU/8.;
                c.plot_px((16.+a.cos()*5.) as i32,(3.+a.sin()*5.) as i32,amber);
            }
            c.draw_text(6,2,if u<0.25 {" /▣╲ "} else {"╲ ▣ /"},Rgb::WHITE,None,true);
            c.draw_text(7,3,"╱╂╲",amber,None,true);
        }
        Resolve => {
            let spared=t>duration*2/3;
            put(0,0,"╭──── 028 ─────╮",ice);
            put(0,3,if spared {"╰─SAVE 01   +1─╯"} else {"╰─ FIGHT  HOLD─╯"},amber);
            for i in 0..5 {
                let x=1+((i*3+t/130)%14) as isize;
                if !spared && (x-8).abs()>1 {put(x,1+(i%2) as isize,"♦",Rgb::WHITE)}
            }
            put(8,1+(t/420%2) as isize,"♥",red);
        }
        Duel => {
            let rush=ramp(t,100,1300);
            let x=(rush*6.) as isize;
            put(x,1,">/",ice);
            put(14-x,1,if t<1420 {"╲<"} else {" ·"},red);
            if (1300..1510).contains(&t) {put(7,0,"✧",amber)}
            if t>1440 {put(0,3,"tick 028 +1 late",red)}
        }
        Probe => {
            let x=(u*11.) as isize;
            put(x,1,"╲│ >",Rgb::WHITE);
            put(x+1,2,"◉",amber);
            if u<0.75 {put(0,3,"1977 / 16⅔ rpm",amber)}
        }
        Archive => {
            let name=["/451/books","/babel/∞","/1984/101","/www/410","/irc/last","/save/01"][(u*6.) as usize%6];
            put(0,1,name,ice);
            put(0,2,if vm.live("memory") {"read  1/1"} else {"read  0/1"},red);
        }
        Aperture => portals(c,ms,t),
        Cave => {
            put(0,3,"╨┈┈╥┈┈╨┈┈┈╨┈┈╥┈",violet);
            let hop=|p:f32| 2-(2.*(PI*(p*3.).fract()).sin()).round() as isize;
            let x=(u*14.) as isize;
            put(x-2,hop((u-0.1).max(0.)),"⋄",violet);
            if (u*3.).fract()>0.88 { put(x,3,"↓",amber) }
            put(x,hop(u),"Δ",Rgb::WHITE);
            for i in 0..(u*3.) as isize { put(13+i,0,"▰",ice) }
            put((s*4.%12.) as isize,1,"·",ice);
        }
        Road => {
            let driver = (3.*u) as usize;
            let wanted = 1+((u*4.) as usize+vm.state[5] as usize%2).min(4);
            put(0,2,"─ ─ ─ ─ ─ ─ ─ ─ ",ice);
            put(10,0,&"★".repeat(wanted),red);
            put((u*12.) as isize,1,["oA-o","oB-o","oC-o"][driver],[ice,red,amber][driver]);
        }
        Box => {
            let x = (u*13.) as isize;
            put(12,1,"<o>",ice);
            put(x,2,"[=]",amber);
            if x>=8 { put(13,0,"!",red) }
        }
        Hearth => {
            let f = ramp(t,duration/4,duration/2);
            for i in 0..22 {
                let a = i as f32*TAU/22.;
                let r=5.+f*(i%4) as f32;
                c.plot_px((9.+r*a.cos()) as i32,(8.+r*a.sin()) as i32,amber);
                let age = (s+i as f32*0.37).fract();
                c.plot_px(23+((5.*a.sin()+s.sin())*(1.-age)) as i32,
                    14-(age*12.) as i32,red.lerp(amber,age));
            }
            c.draw_text((u*10.) as isize,2,if u<0.55 {"†  28"} else {"+28"},ice,None,false);
        }
        Blocks => {
            // The deletion cursor speeds up the drop clock.
            let lost = vm.removed as f32/vm.files.len() as f32;
            let p=(2.*u+2.*lost*lost).fract();
            let n=(p*5.) as usize;
            for i in 0..4.min(n+1) {
                let y = if i<n { 3 } else { (3.*(p*5.).fract().powi(2)) as isize };
                for j in 0..4 {
                    let x=(i*4+j) as isize;
                    if n==4 { put(x,3-((p-0.8)*((i+j)%4+1) as f32*5.) as isize,"·",amber) }
                    else { put(x,y,"▀",[ice,violet,amber,red][i]) }
                }
            }
        }
        Escape => {
            let p = (1.-(1.-u).powi(3))*10.;
            put(0,2,"┈┈┈┈┈┈┈┈┈┈┈┈┈┈┤",violet);
            put(p as isize,1,if u<0.8 {"[me]"} else {"[m·]"},amber);
            if u>0.8 { put(14,(t/170%2) as isize,"e",ice) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elementary_rule_and_loop() {
        // With dead neighbours, a lone dot grows to its left.
        assert_eq!(rule(1<<7),0b11<<6);
        assert_eq!(rule(1),0x8001);
        assert_eq!(rule(u16::MAX),0);
        let mut sim = ShellSandbox::new();
        let mut tile = Canvas::new(16,4);
        let mut sample = |t,ms| {
            tile.clear(Rgb::BLACK);
            sim.update_to(ms);
            paint(&mut tile,Sun,t,10880,ms,&sim.vm);
            (0..64).map(|k|tile.pixel(k)).collect::<Vec<_>>()
        };
        assert_eq!(sample(0,162230),sample(3800,166030));
        assert_ne!(sample(3000,165230),sample(10600,172830));
    }

    #[test]
    fn occupied_cells_and_resize() {
        let mut margins = Margins::default();
        let mut shell = ShellSandbox::new();
        let mut c = Canvas::new(1,1);
        for (cols,rows) in [(124,36),(64,20),(200,50),(80,24)] {
            c.resize(cols,rows);
            for &(start,end,kind,_) in SCORE {
                let ms = (start+end)/2;
                shell.update_to(ms);
                c.clear(Rgb::BLACK);
                shell.render_overlay(&mut c,ms);
                for i in (0..cols*rows).step_by(13) {
                    c.put_char(i%cols,i/cols,' ',Rgb::WHITE,Some(Rgb::VIOLET),true);
                }
                c.plot_px(104,8,Rgb::CRIMSON);
                let before = (0..cols*rows).map(|i|(c.vacant(i),c.pixel(i))).collect::<Vec<_>>();
                margins.draw(&mut c,ms,&shell.vm,false,2);
                let mut visible = 0;
                for (i,(empty,old)) in before.into_iter().enumerate() {
                    if old != c.pixel(i) {
                        assert!(empty && i/cols<rows-3,"{kind:?} {ms} {i}");
                        visible+=1;
                    }
                }
                assert!(visible>0,"{cols} {ms} {kind:?}");
            }
        }
        for i in 0..c.cols*c.rows {
            c.put_char(i%c.cols,i/c.cols,'#',Rgb::GOLD,None,true);
        }
        margins.draw(&mut c,FINAL-1,&shell.vm,false,2);
        assert!((0..c.cols*c.rows).all(|i|c.pixel(i).0=='#'));
    }
}
// Local portal frames are related by a quarter turn. Integrate free flight
// between crossings analytically. Both position and tangent rotate together.
fn transit(x:f32,y:f32)->(f32,f32) { (y,-x) }
fn portals(c:&mut Canvas,ms:u64,t:u64) {
    let blue=Rgb::new(35,130,255);
    let orange=Rgb::new(255,121,12);
    let unstable=ms>=169610;
    let speed=if unstable {1.8} else {1.};
    let s=t as f32*0.001*speed;
    for i in 0..40 {
        let a=i as f32*TAU/40.;
        let d=if unstable {(s*9.).sin()} else {0.};
        c.plot_px((2.+a.cos()*1.6) as i32,(7.+a.sin()*(6.+d)) as i32,blue);
        c.plot_px((23.+a.cos()*(6.+d)) as i32,(1.+a.sin()) as i32,orange);
    }
    for i in 0..3 {
        let distance=(s*14.+i as f32*10.).rem_euclid(33.);
        let offset=i as f32*2.-2.;
        let (x,y)=if distance<20. {(22.-distance,7.+offset)} else {
            let (u,v)=transit(20.-distance,offset);
            (23.+u,1.+v)
        };
        let color=if ms>=63600 && ms<67990 && i==0 {Rgb::GOLD} else {blue.lerp(orange,distance/33.)};
        c.plot_glow(x,y,color);
    }
}

#[test]
fn portal_velocity_and_offset() {
    assert_eq!(transit(3.,4.),(4.,-3.));
    let (u,v)=transit(-14.,0.);
    assert_eq!(u*u+v*v,196.);
}
