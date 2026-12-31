use crate::{canvas::{Canvas,Rgb}, timeline::{ease,ramp},geometry::V};
use std::f32::consts::{PI,TAU};

pub fn chess(c:&mut Canvas,pane:usize,p:f32) {
    let cx=(pane+c.cols) as f32*0.5;
    let half=((c.cols-pane) as f32*0.45).min(c.rows as f32*1.18);
    let height=c.rows as f32;
    let project=|file:f32,rank:f32| {
        let z=rank/8.;
        (cx+(file-4.)*half*0.25/(1.48-0.48*z),
            height*(0.20+0.69*z/(1.48-0.48*z)))
    };
    for row in 0..8 {
        for file in 0..8 {
            let (_,y0)=project(0.,row as f32);
            let (_,y1)=project(0.,row as f32+1.);
            for y in y0.round() as usize..y1.round() as usize {
                let fy=row as f32+(y as f32-y0)/(y1-y0);
                let (x0,_)=project(file as f32,fy);
                let (x1,_)=project(file as f32+1.,fy);
                let light=(row+file)%2==0;
                for x in x0.round() as usize..x1.round() as usize {
                    c.put_char(x,y,if light {'░'} else {'·'},Rgb::CYAN.scale(if light {0.52} else {0.19}),None,false);
                }
            }
        }
    }
    // a8 is light. Build each rank from the centre files outwards.
    for (k,row) in [0,1,6,7].into_iter().enumerate() {
        for (j,file) in [3,4,2,5,1,6,0,7].into_iter().enumerate() {
            let q=ease((p-(k*8+j) as f32*0.022)*4.);
            if q==0. {continue}
            let (x,y)=project(file as f32+0.5,row as f32+0.75);
            let piece=if row==1 || row==6 {5} else {[0,1,2,3,4,2,1,0][file]};
            let tops=["╥╥╥","╭◥ "," ◇ ","*v*"," + "," ● "];
            let bases=["▀█▀","╱█ ","╱█╲","╲█╱","╬█╬"," ▴ "];
            let t=y-(1.-q)*5.+0.6*(q*TAU).sin();
            let col=if row<2 {Rgb::CRIMSON} else {Rgb::GOLD};
            c.draw_text(x as isize,y as isize,"░",Rgb::VIOLET.scale(q),None,false);
            if half>20. && c.rows>=32 {
                c.draw_text(x as isize-1,t as isize-1,tops[piece],col.scale(q),None,true);
                c.draw_text(x as isize-1,t as isize,bases[piece],col.scale(q),None,true);
            } else {
                c.draw_text(x as isize,t as isize,["╥","◩","◇","♛","+","●"][piece],col.scale(q),None,true);
            }
        }
    }
}

fn lid_at(u:f32,blink:f32)->f32 {0.51*blink*(1.-u*u)}
pub fn eye(c:&mut Canvas,o:V,r:f32,ms:u64,reduced:bool) {
    let t=(ms-47270) as f32*0.001;
    let failure=ramp(ms,48600,50300);
    let blink=1.-0.98*(ramp(ms,48460,48640)-ramp(ms,48640,48790));
    let gaze=0.24*(t*4.).sin();
    let pupil=0.15+0.05*(t*5.).cos()+0.44*ramp(ms,50120,50950);
    let rx=r*1.23;
    let ry=rx/c.aspect;
    let (sn,cs)=gaze.sin_cos();
    for x in -(rx as i32)..=rx as i32 {
        let u=x as f32/rx;
        let lid=lid_at(u,blink);
        let at=o.0+x as f32;
        for sign in [-1.,1.] {c.plot_glow(at,o.1+ry*lid*sign,Rgb::WHITE)}
        let extent=(lid*ry) as i32;
        for j in -extent..=extent {
            let v=j as f32/ry;
            let z=(1.-u*u-v*v).max(0.).sqrt();
            let a=u*cs-z*sn;
            let b=v+0.09*(t*2.1).sin();
            let d=a.hypot(b);
            let col=if (u+0.16).hypot(v+0.15)<0.046 {Rgb::WHITE}
                else if d<pupil {Rgb::new(8,15,32)}
                else if d<0.44 {
                    let theta=b.atan2(a);
                    let f=(37.*theta+6.*d).sin()+0.53*(73.*theta-12.*d).cos()
                        +0.27*(127.*theta+6.*t).sin();
                    Rgb::CYAN.lerp(Rgb::VIOLET,(d*6.+t).sin()*0.5+0.5)
                        .scale(0.62+f*0.23+0.14*(d*90.+t*4.).sin())
                } else {Rgb::new(156,196,221).scale(z*z*0.83)};
            let shear=if reduced {0.} else {failure*(j as f32*0.21+t*9.).sin()*4.};
            let px=(at+shear) as i32;
            let py=o.1 as i32+j;
            c.plot_px(px,py,col);
            if px>=0 && py>=0 && px%2==0 && py%4==0 {
                c.set_bg(px as usize/2,py as usize/4,col.scale(if d<pupil {0.4} else {0.34}));
            }
            if failure>0. && !reduced && (d-0.44).abs()<0.025 {
                c.plot_px((at+failure*r*0.36) as i32,o.1 as i32+j,Rgb::CRIMSON);
            }
        }
    }
    for i in 0..150 {
        let a=TAU*i as f32/150.;
        let x=o.0+rx*(sn+0.43*a.cos());
        let y=ry*(0.43*a.sin()-0.09*(t*2.1).sin());
        if y.abs()<ry*lid_at((x-o.0)/rx,blink) {
            c.plot_glow(x,o.1+y,Rgb::CYAN);
        }
    }
    for side in [-1.,1.] {
        for i in 0..64 {
            let u=i as f32/64.;
            c.plot_px((o.0+side*rx*(0.85+u*0.48)) as i32,
                (o.1+ry*(u*0.7+0.1*(u*16.+t*3.).sin())) as i32,
                if (u-t*2.).rem_euclid(1.)<0.1 {Rgb::GOLD} else {Rgb::CYAN});
        }
    }
    if !reduced && ms>=49110 && ms%231<56 {c.shake(ms%462<231)}
}

// Coordinates are years on an astronomical scale. Display labels use civil
// dates and geological ages. The gaps widen by orders of magnitude.
const EPOCHS:&[(i64,&str,&str)]=&[
    (2026,"2026","AI"),(1991,"1991","WWW"),(1977,"1977","Voyager"),
    (1969,"1969","Apollo"),(1958,"1958","IC"),(1947,"1947","BJT"),
    (1946,"1946","ENIAC"),(1936,"1936","Turing"),(1905,"1905","Einstein"),
    (1865,"1865","Maxwell"),(1843,"1843","Ada / Engine"),(1687,"1687","Newton"),
    (1450,"1450","type"),(1300,"1300","clock"),(825,"825","al-jabr"),
    (80,"80 AD","Rome"),(-99,"100 BC","Antikythera"),(-299,"300 BC","Euclid"),
    (-2559,"2560 BC","Giza"),(-3199,"3200 BC","Uruk"),(-9999,"10k BC","grain"),
    (-68000,"70 ka","migration"),(-298000,"300 ka","H. sapiens"),
    (-3200000,"3.2 Ma","Afar"),(-55000000,"55 Ma","Eocene"),(-66000000,"66 Ma","K-Pg"),
    (-100000000,"100 Ma","Cretaceous"),(-155000000,"155 Ma","Jurassic"),
    (-225000000,"225 Ma","Triassic"),(-540000000,"540 Ma","Cambrian")];
fn paradox(epoch:usize)->(bool,bool) {(epoch<8,epoch>=4)}
pub fn rewind(c:&mut Canvas,o:V,r:f32,ms:u64) {
    let p=(ms-50950) as f32/3790.;
    let f=p*(EPOCHS.len()-1) as f32;
    let k=f.round() as usize;
    let width=c.px_w as f32-o.0;
    let base=(c.rows*2/3) as isize;
    let pitch=(width*0.34).max(14.);
    let center=(o.0/2.) as isize;
    let left=(o.0-width) as isize/2+1;
    let axis=base as f32*4.;
    c.draw_line(o.0-width,axis,o.0+width-2.,axis,Rgb::CYAN);
    for (i,&(_,date,name)) in EPOCHS.iter().enumerate() {
        let x=center+((i as f32-f)*pitch).round() as isize;
        if x-6<left || x+6>=c.cols as isize {continue}
        let col=if i==k {Rgb::GOLD} else {Rgb::CYAN};
        c.draw_text(x,base,"┼",col,None,true);
        for (j,label) in [date,name].iter().enumerate() {
            c.draw_text(x-label.len() as isize/2,base+1+j as isize,label,col,None,i==k);
        }
    }
    let y=axis-r*0.56;
    if k<12 {
        for j in 0..(12-k) {
            let x=o.0+(j as f32-5.5)*r*0.13;
            c.draw_line(x,y-r*0.38,x,y+r*0.36,Rgb::VIOLET);
            c.plot_glow(x,y+(f+j as f32).sin()*0.3*r,Rgb::CYAN);
        }
    } else if k<18 {
        for j in 0..32 {
            let a=j as f32*TAU/32.-f*0.27;
            c.draw_line(o.0+r*0.29*a.cos(),y+r*0.29*a.sin(),o.0+r*0.4*a.cos(),y+r*0.4*a.sin(),Rgb::GOLD);
        }
        c.draw_circle(o.0,y,r*0.3,Rgb::CYAN);
    } else if k<24 {
        for j in 0..8 {
            let w=r*0.07*j as f32;
            c.draw_line(o.0-w,y-r*0.32+w,o.0+w,y-r*0.32+w,Rgb::GOLD);
        }
    } else {
        let x=center+(0.22*width*(p*8.).sin()) as isize;
        for (i,line) in ["    __"," __/ o>","<____/ ",if ms%180<90 {" /  |"} else {" |  /"}].iter().enumerate() {
            c.draw_text(x-3,base-5+i as isize,line,Rgb::GOLD,None,true)
        }
        c.plot_glow(o.0+r*(f-25.),y+r*(25.-f),Rgb::WHITE);
    }
    // A parallel ribbon of tools transforms as their epochs cross the axis.
    let relics=["[∑]","@://","◉╲","╱▲╲","≡▣≡","─┤>","(Ω)","[01]","mc²","∇×E","{B₇}","GM/r²",
        "Aa","◷","x²","∩∩∩","⚙","△","╱╲","‹‹","Ψ","···","⋀","⋀","∩","☄","λ","λ","λ","≈≈"];
    for (i,icon) in relics.iter().enumerate() {
        let x=center+((i as f32-f)*pitch).round() as isize;
        if x>left+5 && x+5<c.cols as isize {
            c.draw_text(x-1,base-1,icon,if i==k {Rgb::WHITE} else {Rgb::VIOLET},None,true)
        }
    }
    let (parent,traveller)=paradox(k);
    if parent {c.draw_text(left,base-2,"028",Rgb::CYAN,None,true)}
    if traveller {
        let next=o.0+r*(f*0.3).sin();
        c.draw_line(left as f32*2.,axis-4.,next,axis-14.,Rgb::CRIMSON);
        c.draw_text(next as isize/2,base-4,"↶028",Rgb::CRIMSON,None,true)
    }
}

pub fn departure(c:&mut Canvas,o:V,r:f32,ms:u64) {
    let t=(ms-110400) as f32*0.001;
    let travel=ramp(ms,110640,111980);
    let phase=t*PI*0.68;
    let ghost=o+V(0.44*r,0.,0.);
    let a=o+V(phase.cos(),phase.sin()*0.7,0.)*r*0.54;
    let b=o*2.-a;
    let me=a.mix(ghost+V(phase.cos(),phase.sin()*0.72,0.)*r*0.64,travel);
    let you=b.mix(ghost,travel)+V(ramp(ms,111980,112890)*r,0.,0.);
    c.draw_circle(me.0,me.1,r*0.23,Rgb::CYAN);
    c.plot_glow(me.0,me.1,Rgb::WHITE);
    let end=if ms<111980 {you} else {ghost};
    let q=if ms<111980 {1.} else {(t*2.).fract()*0.87};
    for i in 0..(q*90.) as usize {
        let u=i as f32/90.;
        let v=me.mix(end,u);
        c.plot_px(v.0 as i32,(v.1+r*0.08*(u*PI).sin()*(u*18.-t*8.).sin()) as i32,Rgb::CYAN);
    }
    if ms<112890 {c.draw_circle(you.0,you.1,r*0.23,Rgb::GOLD)}
    if ms>=111980 {
        for i in 0..48 {
            let f=i as f32*2.4;
            let d=r*(0.14+0.16*ramp(ms,111980,117950)*(f*3.).sin());
            c.plot_px((ghost.0+d*f.cos()) as i32,(ghost.1+d*f.sin()) as i32,
                Rgb::GOLD.scale(1.-ramp(ms,111980,117950)));
        }
        c.draw_text((ghost.0/2.) as isize-6,(ghost.1/4.) as isize+3,
            if ms<112890 {"SYN ..."} else {"EPIPE  /you"},Rgb::CRIMSON,None,false);
    }
}
#[test]
fn backwards_and_orphaned() {
    assert!(EPOCHS.windows(2).all(|p|p[0].0>p[1].0));
    assert!(EPOCHS[28].0-EPOCHS[29].0>100_000_000);
    assert_eq!(paradox(5),(true,true));
    assert_eq!(paradox(10),(false,true));
}
pub fn rhythm(c:&mut Canvas,layer:&mut Canvas,ms:u64,pane:usize) {
    use crate::{math_art::{draw_osu_gameplay,piano},song_visuals::*,geometry::letters};
    let w=c.cols-pane-2;
    let h=(c.rows-3)/2;
    let t=ms as f32*0.001;
    layer.resize(w,h);
    layer.clear(Rgb::BLACK);
    let center=V(w as f32,h as f32*2.,0.);
    let r=(h as f32*1.53).min(w as f32*0.62);
    match ms {
        88340..91440 | 97320..98930 => {
            let role=ms>=97320;
            let a=letters(if role {"S"} else {"F"});
            let b=letters("M");
            let form=if role {ramp(ms,97320,97560)} else {ramp(ms,88340,90150)};
            let p=if role {ramp(ms,97900,98320)} else {ramp(ms,90480,90920)};
            for i in 0..144 {
                let angle=TAU*i as f32/144.;
                let orbit=V(angle.cos(),angle.sin(),(3.*angle+t).cos()).turn(t);
                let pos=a[i%a.len()].mix(b[i%b.len()],p)*0.36;
                let q=orbit.mix(pos,form).turn(PI*2.*p).project(center,r,0.22);
                let ink=Rgb::CYAN.lerp(Rgb::GOLD,i as f32/144.);
                layer.plot_glow(q.0,q.1,ink);
                if form>0.85 {
                    let thick=((r*0.16) as usize).max(1);
                    layer.draw_text((q.0/2.) as isize-(thick/2) as isize,(q.1/4.) as isize,
                        &"█".repeat(thick),ink,None,true);
                }
            }
            layer.draw_text(1,0,"id 028",Rgb::CYAN,None,false);
        }
        91440..93520 => {
            for i in 0..9 {
                let a=t+i as f32*TAU/9.;
                let end=center+V(a.cos(),a.sin(),0.)*r;
                let q=center.mix(end,ramp(ms,91440,92700));
                layer.draw_line(center.0,center.1,q.0,q.1,Rgb::VIOLET);
                layer.plot_glow(q.0,q.1,if i==4 {Rgb::WHITE} else {Rgb::CYAN});
            }
        }
        93520..95280=>draw_am_pm_arc(layer,0,t,ms>=94340),
        95280..97320=>draw_role_swap(layer,0,t,ramp(ms,95280,97320)),
        98930..101130=>draw_trance_mandala(layer,0,t),
        _=> {
            draw_trance_mandala(layer,0,t);
            for i in 0..240 {
                let a=TAU*i as f32/240.;
                layer.plot_glow(center.0+r*(a*3.+t).sin(),center.1+r*(a*2.).sin(),Rgb::GOLD);
            }
        }
    }
    c.over(layer,pane+1,0);
    layer.clear(Rgb::BLACK);
    draw_osu_gameplay(layer,ms,t,crate::lyrics::BPM);
    c.over(layer,pane+1,h+1);
    let y=crate::shell_fs::ShellSandbox::pane_height(c.rows)+1;
    layer.resize(pane-2,c.rows-y-2);
    layer.clear(Rgb::BLACK);
    piano(layer,ms);
    c.over(layer,2,y);
}

pub fn discharge(c:&mut Canvas,o:V,r:f32,ms:u64,reduced:bool) {
    let power=ramp(ms,141500,146800);
    let blast=ramp(ms,146800,147520);
    let t=(ms-141500) as f32/1000.;
    let color=Rgb::GOLD.lerp(Rgb::WHITE,power*0.65);
    for i in 0..180 {
        let a=i as f32*2.4;
        let d=r*((i as f32*0.19-t*0.64).rem_euclid(1.)+0.16+blast);
        let theta=a+d*0.012*power;
        c.plot_glow(o.0+d*theta.cos(),o.1+d*theta.sin(),color);
    }
    for k in 0..7 {
        let mut last=o;
        for i in 1..16 {
            let a=k as f32*TAU/7.+t+0.13*(i as f32*43.+t*8.).cos();
            let d=r*power*i as f32/18.;
            let next=o+V(a.cos(),a.sin(),0.)*d;
            c.draw_line(last.0,last.1,next.0,next.1,color);
            last=next;
        }
    }
    let rad=r*(0.34+0.08*(14.*t).sin()+blast);
    c.draw_circle(o.0,o.1,rad,color);
    for i in 0..8 {
        let a=i as f32*TAU/8.;
        c.draw_line(o.0,o.1,o.0+r*a.cos()*0.19,o.1+r*a.sin()*0.19/c.aspect,Rgb::GOLD)
    }
    if ms>145000 {
        for i in 0..180 {
            let x=i as f32/180.;
            let a=x*TAU*1.6+t;
            let y=(a.sin()+0.26*(3.*a).sin())*r*0.55;
            c.plot_glow(o.0+r*(x*2.-1.),o.1+y,color);
        }
    }
    if !reduced && ms>=146800 && ms%140<40 {c.shake(ms%280<140)}
    c.draw_text((o.0/2.) as isize-7,c.rows as isize-4,&format!("PWR {:05}",(power*10028.) as u32),
        Rgb::WHITE,None,true)
}
