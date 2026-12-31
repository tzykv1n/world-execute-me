use super::*;use crate::{lyrics::CUES, shell_fs::registry, timeline::*};
use std::collections::HashSet;
fn row(c: &Canvas, y: usize) -> String {
    (0..c.cols).map(|x| c.pixel(y * c.cols + x).0).collect()
}
#[test]
fn contiguous_script() {
    assert_eq!(CUES.len(),102);
    assert_eq!(CUES.iter().filter(|q|!q.text.is_empty()).count(),98);
    assert_eq!(CUES[0].start_ms,0);
    assert_eq!(CUES.last().unwrap().end_ms,TRACK_DURATION_MS);
    assert_eq!(cue_at(FINAL).start_ms,FINAL);
    assert_eq!(cue_at(CRT).start_ms,CRT);
    assert_eq!(RESCUE-FAILURE,5000);
    let mut languages = HashSet::new();
    for (i, (q, p)) in CUES.iter().zip(registry()).enumerate() {
        assert!(languages.insert(p.language));
        assert!(!p.source.is_empty());
        assert!(!p.tool.is_empty());
        if i > 0 { assert_eq!(q.start_ms,CUES[i-1].end_ms,"cue {i}") }
        if !q.text.is_empty() { assert_eq!(p.output,q.text) }
        for w in q.words {
            assert!(w.start_ms>=q.start_ms&&w.end_ms<=q.end_ms&&w.start_ms<w.end_ms,"{i}")
        }
    }
}
#[test]
fn purging_and_removal() {
    let mut styles = HashSet::new();
    for &(ms, name, _, _) in STYLES {
        assert!(styles.insert(name));
        assert!(ms<FINAL)
    }
    assert!(STYLES.windows(2).all(|k|k[0].0<k[1].0));
    let mut c = Canvas::new(100, 26);
    let mut prev = 0.;
    for ms in 0..=FINAL {
        let p = story_progress(ms);
        assert!(p>=prev);
        assert_eq!(p==1.,ms==FINAL);
        prev = p
    }
    for (ms, text) in
        [(0, "0%  1y"), (38000, "dpkg -r"), (41900, "Purging configuration"),
                (74000, "apt remove"), (81000, "Purging configuration"),
                (FINAL, "100% uninstalled  0s")] {
        uninstall(&mut c, ms, story_progress(ms), "1y");
        assert!(row(&c,25).contains(text))
    }
}
#[test]
fn vm_rewind() {
    let mut s = ShellSandbox::new();
    assert!(s.vm.files.len()>400);
    s.update_to(147520);
    assert_eq!(s.vm.removed,1);
    assert!(s.vm.files[0].ends_with("/fr"));
    s.update_to(FINAL);
    assert_eq!(s.vm.files.len(),s.vm.removed);
    assert!(s.vm.packages.iter().all(|(_,alive)|!*alive));
    let state = s.vm.state;
    s.update_to(0);
    assert_eq!(s.vm.removed,0);
    assert_eq!(s.vm.state,[0;7]);
    s.update_to(FINAL);
    assert_eq!(s.vm.state,state)
}
#[test]
fn diff_and_resize() {
    let mut c = Canvas::new(64, 24);
    let mut buf = String::new();
    c.diff(&mut buf);
    let size = buf.len();
    buf.clear();
    c.diff(&mut buf);
    assert_eq!(buf,"\x1b[0m");
    c.put_char(42, 7, 'x', Rgb::WHITE, None, true);
    buf.clear();
    c.diff(&mut buf);
    assert!(buf.starts_with("\x1b[8;43H")&&buf.len()<size);
    buf.clear();
    c.resize(80, 24);
    c.diff(&mut buf);
    assert!(buf.len()>size)
}
#[test]
fn resize_and_layout() {
    let mut c = Canvas::new(1, 1);
    let mut show = stage::Show::new(1);
    show.engine.world.reduced = true;
    for (w, h) in
        [(1, 1), (63, 18), (64, 20), (80, 24), (100, 28), (124, 36),
                (160, 44), (200, 56)] {
        c.resize(w, h);
        for q in CUES {
            let ms = q.start_ms + 120;
            show.frame(&mut c, ms);
            if let Some(r) = stage::Rect::inset(w, h, ms) {
                assert!(r.y>ShellSandbox::pane_height(h));
                assert!(r.y+r.h<h-1&&r.x+r.w<=ShellSandbox::pane_width(w,ms))
            }
            if w >= 64 && ms < FINAL && ShellSandbox::pane_width(w, ms) > 0 {
                let width = ShellSandbox::pane_width(w, ms)-3;
                let mut y = ShellSandbox::pane_height(h)-1;
                for q in CUES.iter().rev().filter(|q| q.start_ms<=ms && !q.text.is_empty()).take(3) {
                    assert!(q.text.is_ascii());
                    y -= q.text.len().div_ceil(width);
                    for (j, part) in q.text.as_bytes().chunks(width).enumerate() {
                        let line = row(&c,y+j);
                        assert!(line.chars().skip(3).collect::<String>().starts_with(std::str::from_utf8(part).unwrap()), "{ms} {w} {line}");
                    }
                }
                assert!(row(&c,y-1).contains("$ "), "{ms} {w}");
            }
        }
    }
}
#[test]
fn shutdown() {
    let mut c = Canvas::new(124, 36);
    let mut show = stage::Show::new(124);
    show.frame(&mut c, FINAL);
    assert!(row(&c,35).contains("100%"));
    show.frame(&mut c, 206600);
    assert!(row(&c,16).contains('█'));
    show.frame(&mut c, 208050);
    assert!((0..36).all(|y|row(&c,y).trim().is_empty()));
    show.frame(&mut c, FAILURE);
    assert_eq!(row(&c,18).trim(),"OS not found")
}
#[test]
fn bounded_fluid() {
    let mut f = physics::FluidWorld::new();
    let count = f.particles.len();
    for i in 0..320 {
        f.drop_wave(0.5, 0.5, 1.);
        f.step(0.02, 0.8, 1., i < 150);
        f.step_glyphs(0.02)
    }
    assert_eq!(count,f.particles.len());
    assert!(f.particles.iter().all(|p|p.x.is_finite()&&p.y.is_finite()&&p.vx.is_finite()&&p.vy.is_finite()))
}

// Explicit developer check. No interpreters are run by the live player.
// Only reviewed index/language pairs are eligible, with a read-only /usr
// and disposable /tmp. The host home and application paths are absent.
#[test]
#[ignore = "requires bubblewrap and optional language tools"]
fn isolated_sources() {
    use std::process::{Command, Stdio};
    let mut passed = 0;
    for (i, p) in registry().iter().enumerate() {
        let src = &p.source;
        let mut cmd = Command::new("bwrap");
        cmd.env_clear().env("PATH",
                "/usr/bin").args(["--die-with-parent", "--unshare-pid",
                    "--ro-bind", "/usr", "/usr", "--symlink", "/usr/lib64",
                    "/lib64", "--symlink", "/usr/lib", "/lib", "--symlink",
                    "/usr/bin", "/bin", "--tmpfs", "/tmp", "--dev", "/dev",
                    "--proc", "/proc", "--chdir", "/tmp"]);
        let mut input = None;
        match (i, p.language) {
            (0, "Python") => { cmd.args(["python3", "-I", "-c", src]); }
            (2, "C") => {
                cmd.args(["bash", "-c",
                            "cc -fuse-ld=bfd -x c -o /tmp/test - && /tmp/test"]);
                input =
                    Some(format!("#include <stdio.h>\nint main(void){{{src}}}"))
            }
            (23, "SQL") => {
                cmd.args(["python3", "-I", "-c",
                            "import sqlite3,sys; print(sqlite3.connect(':memory:').execute(sys.argv[1]).fetchone()[0],end='')",
                            src]);
            }
            (25, "JavaScript") => { cmd.args(["node", "-e", src]); }
            (30, "Bash") => { cmd.args(["bash", "--norc", "-c", src]); }
            (37, "Perl") => { cmd.args(["perl", "-e", src]); }
            (38, "Tcl") => { cmd.arg("tclsh"); input = Some(src.to_string()) }
            (42, "AWK") => { cmd.args(["awk", src]); }
            (66, "PostScript") => {
                cmd.args(["gs", "-q", "-dSAFER", "-dNODISPLAY", "-dBATCH",
                            "-c", src]);
            }
            (77, "dc") => { cmd.args(["dc", "-e", src]); }
            (78, "bc") => { cmd.arg("bc"); input = Some(format!("{src}\n")) }
            _ => continue,
        }
        let mut child =
            cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        if let Some(s) = input {
            child.stdin.take().unwrap().write_all(s.as_bytes()).unwrap()
        }
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success(),"{}",p.language);
        assert_eq!(result.stdout,p.output.as_bytes(),"{}",p.language);
        eprintln!("verified {}",p.language);
        passed += 1;
    }
    assert_eq!(passed,11)
}
#[test]
fn distinct_scripts() {
    let mut seen = HashSet::new();
    for (word, _) in &typography::EXECUTIONS[..18] {
        assert!(seen.insert(word));
        assert!(!word.chars().any(|ch|('\u{d00}'..='\u{d7f}').contains(&ch)))
    }
    assert_eq!(typography::EXECUTIONS[0].0,"EXÉCUTION");
}

#[test]
fn removal_precedes_purge() {
    let mut shell = ShellSandbox::new();
    for (i, name, start, end) in [(0,"plotter",40360,44040),(1,"libpulse-dev",80930,88340)] {
        shell.update_to(start-1);
        assert!(shell.vm.live(name));
        shell.update_to(start);
        assert!(!shell.vm.live(name) && shell.vm.config[i]);
        shell.update_to(end);
        assert!(!shell.vm.config[i]);
    }
}

#[test]
fn rossler_reaches_the_fold_in_an_inset() {
    let mut c = Canvas::new(44,14);
    for t in [0.,10.,35.,44.,165.] {
        c.clear(Rgb::BLACK);
        crate::math_art::draw_rossler_attractor(&mut c,t,Rgb::GOLD,Rgb::CYAN);
        assert!((0..44*14).filter(|&i| !c.vacant(i)).count()>45);
    }
}

#[test]
fn rhythm_regions_and_independent_vocals() {
    let mut tile = Canvas::new(1,1);
    for (w,h) in [(64,20),(124,36),(384,108)] {
        let mut signatures=HashSet::new();
        for q in CUES.iter().filter(|q|(88340..103030).contains(&q.start_ms)) {
            let mut c=Canvas::new(w,h);
            let ms=q.start_ms+(q.end_ms-q.start_ms)/2;
            let pane=ShellSandbox::pane_width(w,ms);
            memory::rhythm(&mut c,&mut tile,ms,pane);
            let split=(h-3)/2;
            let marks=|a,b,x,y| (a..b).map(|j|row(&c,j).chars().skip(x).take(y-x).collect::<String>()).collect::<String>();
            let lyric=marks(0,split,pane,w);
            assert!(!lyric.trim().is_empty() && signatures.insert(lyric));
            assert!(!marks(split+1,h-2,pane,w).trim().is_empty());
            assert!(marks(0,ShellSandbox::pane_height(h)+1,0,pane).trim().is_empty());
            assert!(row(&c,h-3).contains('[') || row(&c,h-3).contains('>'));
            assert!(row(&c,h-1).trim().is_empty());
        }
        assert_eq!(signatures.len(),8);
    }
}
#[test]
fn overlay_preserves_negative_space_and_palette_moves() {
    let mut c=Canvas::new(124,36);
    let mut layer=Canvas::new(80,9);
    c.clear(Rgb::GOLD);
    c.put_char(55,4,'*',Rgb::WHITE,None,false);
    layer.draw_text(7,4,"x",Rgb::CYAN,None,false);
    c.over(&layer,44,0);
    assert_eq!(c.pixel(4*124+55).0,'*');
    assert_eq!(c.pixel(4*124+51).0,'x');
    assert_eq!(STYLES.len(),46);
    c.clear(Rgb::BLACK);
    c.desktop(103280);
    assert_ne!(c.pixel(0).2,c.pixel(123).2);
}
#[test]
fn departure_follows_endpoint_loss() {
    let mut c=Canvas::new(124,36);
    let mut s=stage::Show::new(124);
    for (ms,state) in [(112000,"SYN"),(113000,"EPIPE")] {
        s.frame(&mut c,ms);
        assert!((0..c.rows).any(|y|row(&c,y).contains(state)));
    }
}
