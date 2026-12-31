#[test]
fn audit_replay(){
 let mut c=Canvas::new(124,36);let mut e=SceneEngine::new(124);let mut s=ShellSandbox::new();let mut o=String::new(); let now=Instant::now();let mut bytes=0;
 for f in 0..2124 {let ms=f*100;s.update_to(ms);e.update_and_render(&mut c,ms,0.05,f,cue_at(ms));s.render_overlay(&mut c,ms);notif_ui::render_custom_notification(&mut c,ms);render_bottom_glitch_bar(&mut c,ms,cue_at(ms),f);o.clear();c.render_into(&mut o,0,0);bytes+=o.len();if f%5==0{std::fs::write(format!("frames/{ms}"),&o).unwrap()}}
 println!("elapsed {:?} bytes {bytes}",now.elapsed());
}
