use super::*;
use crate::{lyrics::CUES,shell_fs::registry,timeline::*};
use std::collections::HashSet;
fn row(c:&Canvas,y:usize)->String{(0..c.cols).map(|x|c.pixel(y*c.cols+x).0).collect()}
#[test]fn contiguous_script(){
 assert_eq!(CUES.len(),102);
 assert_eq!(CUES.iter().filter(|q|!q.text.is_empty()).count(),98);
 assert_eq!(CUES[0].start_ms,0);
 assert_eq!(CUES.last().unwrap().end_ms,TRACK_DURATION_MS);
 assert_eq!(cue_at(FINAL).start_ms,FINAL);assert_eq!(cue_at(CRT).start_ms,CRT);
 assert_eq!(RESCUE-FAILURE,5000);
 let mut languages=HashSet::new();
 for(i,(q,p))in CUES.iter().zip(registry()).enumerate(){
 assert!(languages.insert(p.language));assert!(!p.source.is_empty());assert!(!p.tool.is_empty());
 if i>0{assert_eq!(q.start_ms,CUES[i-1].end_ms,"cue {i}")}
 if !q.text.is_empty(){assert_eq!(p.output,q.text)}
 for w in q.words{assert!(w.start_ms>=q.start_ms&&w.end_ms<=q.end_ms&&w.start_ms<w.end_ms,"{i}")}
 }
}
#[test]fn purging_and_removal(){
 let mut styles=HashSet::new();for &(ms,name,_,_) in STYLES{assert!(styles.insert(name));assert!(ms<FINAL)}
 assert!(STYLES.windows(2).all(|k|k[0].0<k[1].0));
 let mut c=Canvas::new(100,26);let mut prev=0.;
 for ms in 0..=FINAL{let p=story_progress(ms);assert!(p>=prev);assert_eq!(p==1.,ms==FINAL);prev=p}
 for (ms,text)in [(0,"0%  1y"),(38000,"dpkg -r"),(41900,"Purging configuration"),(74000,"apt remove"),(81000,"Purging configuration"),(FINAL,"100% uninstalled  0s")]{
 uninstall(&mut c,ms,story_progress(ms),"1y");assert!(row(&c,25).contains(text))}
}
#[test]fn vm_rewind(){
 let mut s=ShellSandbox::new();assert!(s.vm.files.len()>400);
 s.update_to(147520);assert_eq!(s.vm.removed,1);assert!(s.vm.files[0].ends_with("/fr"));
 s.update_to(FINAL);assert_eq!(s.vm.files.len(),s.vm.removed);assert!(s.vm.packages.iter().all(|(_,alive)|!*alive));let state=s.vm.state;
 s.update_to(0);assert_eq!(s.vm.removed,0);assert_eq!(s.vm.state,[0;7]);s.update_to(FINAL);assert_eq!(s.vm.state,state)
}
#[test]fn diff_and_resize(){
 let mut c=Canvas::new(64,24);let mut buf=String::new();c.diff(&mut buf);let size=buf.len();buf.clear();c.diff(&mut buf);assert_eq!(buf,"\x1b[0m");
 c.put_char(42,7,'x',Rgb::WHITE,None,true);buf.clear();c.diff(&mut buf);assert!(buf.starts_with("\x1b[8;43H")&&buf.len()<size);buf.clear();c.resize(80,24);c.diff(&mut buf);assert!(buf.len()>size)
}
#[test]fn resize_and_layout(){
 let mut c=Canvas::new(1,1);let mut show=stage::Show::new(1);
 for(w,h)in [(1,1),(63,18),(64,20),(80,24),(100,28),(124,36),(160,44),(200,56)]{
 c.resize(w,h);
 for q in CUES{
 let ms=q.start_ms+120;show.frame(&mut c,ms);
 if let Some(r)=stage::Rect::inset(w,h,ms){assert!(r.y>ShellSandbox::pane_height(h));assert!(r.y+r.h<h-1&&r.x+r.w<=ShellSandbox::pane_width(w,ms))}
 if w>=64&&ms<FINAL&&ShellSandbox::pane_width(w,ms)>0{
 let y=ShellSandbox::pane_height(h);let output:String=[row(&c,y-2),row(&c,y-1)].iter().map(|r|r.chars().skip(2).take(ShellSandbox::pane_width(w,ms)-3).collect::<String>()).collect();
 assert!(output.starts_with(&registry()[CUES.partition_point(|q|q.start_ms<=ms)-1].output),"{ms} {w} {output}")}
 }}
}
#[test]fn shutdown(){
 let mut c=Canvas::new(124,36);let mut show=stage::Show::new(124);
 show.frame(&mut c,FINAL);assert!(row(&c,35).contains("100%"));
 show.frame(&mut c,206600);assert!(row(&c,16).contains('█'));
 show.frame(&mut c,208050);assert!((0..36).all(|y|row(&c,y).trim().is_empty()));
 show.frame(&mut c,FAILURE);assert_eq!(row(&c,18).trim(),"OS not found")
}
#[test]fn bounded_fluid(){
 let mut f=physics::FluidWorld::new();let count=f.particles.len();
 for i in 0..320{f.drop_wave(0.5,0.5,1.);f.step(0.02,0.8,1.,i<150);f.step_glyphs(0.02)}
 assert_eq!(count,f.particles.len());assert!(f.particles.iter().all(|p|p.x.is_finite()&&p.y.is_finite()&&p.vx.is_finite()&&p.vy.is_finite()))
}
