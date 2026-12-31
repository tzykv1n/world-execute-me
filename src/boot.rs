use crate::{canvas::{Canvas,Rgb},geometry::V,timeline::ramp,quit};
use crossterm::{event::{self,Event,KeyCode,KeyEventKind},terminal::size};
use std::{io::{self,Write},sync::atomic::{AtomicBool,Ordering},time::{Instant,Duration}};
use std::f32::consts::TAU;
const RED:Rgb=Rgb::new(255,32,35);
const WARNING:&str="DANGER TO MANIFOLD";
const END:u64=5200;
const READY:u64=4400;

fn performer(c:&mut Canvas,ms:u64) {
    let t=ms as f32*0.001;
    let form=ramp(ms,420,1460)*(1.-ramp(ms,4210,5140));
    let lift=ramp(ms,1450,2400)-ramp(ms,3550,4370);
    let tip=0.18-0.15*ramp(ms,1950,2350)+0.54*ramp(ms,2350,3100)
        -0.64*ramp(ms,3100,3700)+0.1*ramp(ms,3700,4050);
    let r=(c.px_w as f32*0.084).min(c.px_h as f32*0.16);
    let o=V(c.px_w as f32*0.765,c.px_h as f32*0.49,0.);
    let teal=Rgb::CYAN.scale(form);
    let at=|x:f32,y:f32| (o.0+r*x,o.1+r*y);
    for i in 0..160 {
        let u=i as f32/160.;
        let a=TAU*u;
        let (x,y)=at(0.58*a.cos(),0.69*a.sin()+0.12*lift);
        c.plot_px(x as i32,y as i32,teal);
        for side in [-1.,1.] {
            for k in 0..4 {
                let dx=side*(0.5+u*1.42+0.28*(u*6.-t*3.+k as f32*0.19).sin()+0.24*lift*u);
                let (x,y)=at(dx,-0.42+u*2.66+k as f32*0.04);
                let spread=(1.-form)*r*2.;
                c.plot_px((x+spread*(a*17.).cos()) as i32,(y+spread*(a*11.).sin()) as i32,
                    teal.lerp(Rgb::VIOLET.scale(form),u));
            }
        }
    }
    for side in [-1.,1.] {
        let (x,y)=at(0.22*side,0.1+0.12*lift);
        c.plot_glow(x,y,teal);
        let (x,y)=at(side*0.84,2.);
        c.draw_line(o.0,o.1+r*0.62,x,y,teal);
    }
    let hand=at(0.93,-0.86*lift-0.48);
    let elbow=at(1.21,0.98-0.56*lift);
    c.draw_line(o.0,o.1+r,elbow.0,elbow.1,teal);
    c.draw_line(elbow.0,elbow.1,hand.0,hand.1,teal);
    // A pinched felt shell, recessed crease and curled oval brim.
    let mut depth=vec![f32::INFINITY;c.cols*c.rows];
    for j in 0..16 {
        let a=j as f32/16.;
        let (x,y)=at(0.,0.81+a);
        c.draw_line(x-a*r*0.52,y,x+a*r*0.52,y,teal.scale(0.65-a*0.4));
    }
    let origin=V(o.0+r*0.24*lift,hand.1,0.);
    for j in 0..50 {
        let brim=j<14;
        let u=if brim {j as f32/13.} else {(j-14) as f32/35.};
        for i in 0..240 {
            let a=i as f32*TAU/240.;
            let (sn,cs)=a.sin_cos();
            let radius=if brim {0.87+u*0.62} else {0.94-0.19*u-0.17*u*sn.abs().powi(8)};
            let y=if brim {u*u*(0.17*sn-0.19*cs*cs)} else {-u+0.18*u*u*sn*sn};
            let v=V(cs*radius,y,sn*radius*0.81).spin(V(1.,0.,0.),tip)
                .turn(0.32*lift).project(origin,r,0.15);
            let (x,y)=((v.0/2.) as usize,(v.1/4.) as usize);
            if x>=c.cols || y>=c.rows {continue}
            let z=&mut depth[y*c.cols+x];
            if *z<=v.2 {continue}
            *z=v.2;
            let band=!brim && u<0.3;
            let light=(0.56+0.34*(a+t).cos()+u*0.1).clamp(0.,1.);
            let color=if band {teal} else {Rgb::new(95,145,255).lerp(Rgb::WHITE,light).scale(form)};
            c.put_char(x,y,if band {'='} else if brim && u>0.83 {'━'} else if brim {'▒'} else {b".:+x%#@"[(light*6.) as usize] as char},
                color,None,true);
        }
    }
}

pub fn opening(c:&mut Canvas,ms:u64,os:&str,fedora:bool,record:bool) {
    c.clear(Rgb::new(3,7,14));
    let t=ms as f32*0.001;
    let grow=ramp(ms,40,1020);
    let x=grow*(c.px_w-1) as f32;
    let y=grow*(c.px_h-1) as f32;
    let ink=Rgb::CYAN.scale(0.48-0.37*grow);
    // The expanding field is suggested by its growing population and floor grid.
    // Keep the edges open so the takeover does not look like an inset monitor.
    for i in 0..(grow*160.) as usize {
        let a=i as f32*2.4;
        c.plot_px(((a.cos()*t*7.+(i*41) as f32).rem_euclid(c.px_w as f32)) as i32,
            (i*31%c.px_h) as i32,Rgb::WHITE.scale(0.45+0.4*(t+a).sin()));
    }
    let base=c.px_h as f32*0.85;
    for i in 0..c.px_w {
        let u=i as f32;
        if ms>880 && i%16==0 {c.draw_line(u,base,u*1.6-x*0.3,y,ink)}
        if ms>1260 {
            let a=u*0.12-t*7.;
            let spike=if ms<1720 {9.} else {2.};
            c.plot_px(i as i32,(base+spike*(a.sin()+(a*2.1).cos())) as i32,Rgb::CYAN);
        }
        if ms>2640 && i%4==0 {
            let a=u*0.18+t;
            c.plot_px((x*0.46+a.cos()*20.) as i32,(base*0.68+10.*a.sin()) as i32,Rgb::GOLD);
        }
    }
    if fedora && c.cols>=60 && c.rows>=17 && ms>420 {performer(c,ms)}
    let msgs=[(0,"$ world.execute(me)"),(360,os),(820,"/dev/reality   UUID 0269"),
        (1240,WARNING),(1740,"bus recovered    1.21 GW"),(2060,"voice/01     carrier lock"),
        (2500,"memory pages   4 8 15 16 23 42"),(2920,"last-good.img    read only"),
        (3370,"session 028   refs 1/1"),(3790,"fsociety connected"),(4200,"hood on"),
        (4550,if record {"capture requested"} else {"clock armed"})];
    for (i,(at,msg)) in msgs.into_iter().enumerate() {
        if ms<at || (i==0 && ms>930) {continue}
        let red=msg==WARNING;
        let line:String=msg.chars().take((c.cols/2).max(20).min(c.cols.saturating_sub(3))).collect();
        c.draw_text(2,1+i as isize,&line,if red {RED} else if i==1 {Rgb::WHITE} else {Rgb::CYAN},None,red);
    }
}
pub fn recovery(c:&mut Canvas,ms:u64,subject:&str) {
    let phase=[1000,1800,2450,2940,3310,3610,3810,3950,READY].partition_point(|&a|ms>=a);
    let blue=matches!(phase,0|3|6);
    c.clear(if blue {Rgb::new(8,66,160)} else {Rgb::new(2,3,6)});
    if ms>=READY {
        for (i,line) in ["error: unknown filesystem","UUID 0269    /deck/01   ro",
            "clock parent: --    task 028","memory: 1 page / cell 21","", &format!("grub rescue> {subject}")].iter().enumerate() {
            c.draw_text(2,2+i as isize,line,if i==5 {Rgb::WHITE} else {Rgb::new(150,167,181)},None,i==5)
        }
    } else {
        let msg=["Restarting    73%","[  0.0028] mount /dev/reality : ENOENT","UEFI / 1986   disk 00   UUID 0269",
            "Restarting    31%","[ -0.0028] kernel: no root device","PXE  UUID 6902   media absent",
            "Recovery   0%","DANG_R TO MAN_FOLD","boot: no such partition"][phase];
        let cy=c.rows as isize/2;
        c.draw_text_centered(cy,msg,Rgb::WHITE,None,true);
        if blue { c.draw_text_centered(cy-2,["◜","◝","◞","◟"][(ms/90%4) as usize],Rgb::CYAN,None,true) }
    }
}
pub fn run(out:&mut io::Stdout,c:&mut Canvas,subject:Option<&str>,record:bool,stop:&AtomicBool,
    mut expand:impl FnMut())->io::Result<()> {
    let (os,fedora)=crate::detect_os();
    let start=Instant::now();
    let mut buf=String::new();
    let mut settled=false;
    let mut expanded=false;
    loop {
        let ms=start.elapsed().as_millis() as u64;
        if stop.load(Ordering::Relaxed) || (subject.is_none() && ms>=END) {return Ok(())}
        if subject.is_none() && !expanded && ms>=760 {
            expand();
            expanded=true;
        }
        let (w,h)=size()?;
        if (w as usize,h as usize)!=(c.cols,c.rows) {c.resize(w as usize,h as usize); c.measure();settled=false;}
        if !settled {
            if let Some(s)=subject {recovery(c,ms,s);settled=ms>=READY}
            else {opening(c,ms,&os,fedora,record)}
            buf.clear();
            buf.push_str("\x1b[?2026h");
            c.diff(&mut buf);
            buf.push_str("\x1b[?2026l");
            out.write_all(buf.as_bytes())?;
            out.flush()?;
        }
        if event::poll(Duration::from_millis(if settled {120} else {24}))? {
            match event::read()? {
                Event::Key(k) if quit(k) => { stop.store(true,Ordering::Relaxed);return Ok(()) },
                Event::Key(k) if (settled && k.code==KeyCode::Enter && k.kind==KeyEventKind::Press) => return Ok(()),
                Event::Resize(_,_)=>settled=false,
                _=>{}
            }
        }
    }
}

#[test]
fn manifold_and_tip() {
    let mut c=Canvas::new(124,36);
    let mut sample=|ms,fedora| {
        opening(&mut c,ms,"Fedora",fedora,false);
        let mut n=0;
        for (x,ch) in WARNING.chars().enumerate() {
            let p=c.pixel(4*124+x+2);
            if p.0==ch && p.1==RED {n+=1}
        }
        (n,(65..124*36).filter(|i|i%124>70).map(|i|c.pixel(i).0).collect::<String>())
    };
    assert_eq!(sample(1200,true).0,0);
    assert_eq!(sample(1300,true).0,WARNING.len());
    let up=sample(2200,true).1;
    let tip=sample(3100,true).1;
    assert!(up.contains('━') && up!=tip && !sample(3100,false).1.contains('━'));
}
#[test]
fn incompatible_boot_and_quiet_rescue() {
    let mut c=Canvas::new(80,24);
    for (ms,text) in [(300,"Restarting"),(1300,"mount"),(2100,"UEFI"),(3000,"kernel"),
        (READY,"grub rescue> me"),(86_400_000,"grub rescue> me")] {
        recovery(&mut c,ms,"me");
        assert!((0..80*24).map(|i|c.pixel(i).0).collect::<String>().contains(text));
    }
}
