mod incursion;
mod colony;
mod profile;
mod memory;
mod desktop;
mod boot;
mod micro;
mod count;
mod audio;
mod canvas;
mod lyrics;
mod math_art;
mod notif_ui;
mod physics;
mod popups;
mod recorder;
mod references;
mod scenes;
mod shell_fs;
mod song_visuals;
mod sprites;
mod geometry;
mod timeline;
mod world;
mod orbits;
mod stage;
mod typography;


use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use clap::Parser;
use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{
        disable_raw_mode, enable_raw_mode, size, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use crate::audio::AudioController;
use crate::canvas::Canvas;
#[cfg(test)] use crate::canvas::Rgb;
#[cfg(test)]
use crate::lyrics::cue_at;
use crate::lyrics::{scene_start_ms, LyricCue, SceneId, TRACK_DURATION_MS};

use crate::recorder::{default_record_path, ScreenRecorder};
use crate::references::print_codex;
#[cfg(test)]
use crate::scenes::SceneEngine;
#[cfg(test)]
use crate::shell_fs::ShellSandbox;


#[derive(Parser, Debug)]
#[command(name = "world.execute(me)", version, about =
"world.execute(me); — An ASCII and Braille universe uninstalls itself")]
struct Cli {
    /// Optional local audio file (MP3, FLAC, OGG, WAV) to sync with visuals
    #[arg(short, long, value_name = "FILE")]
    audio: Option<PathBuf>,

    /// Run silent with a monotonic clock
    #[arg(short, long)]
    mute: bool,

    /// Target frame rate (default: 60)
    #[arg(long, default_value_t = 60)]
    fps: u32,

    /// Start at a specific scene number (1..=14)
    #[arg(short, long, value_name = "1..14")]
    scene: Option<usize>,

    /// Loop endlessly when the song finishes
    #[arg(short = 'L', long = "loop")]
    loop_forever: bool,

    /// Print the full Reference Codex and exit
    #[arg(long)]
    list_refs: bool,

    /// Print all 14 choreographed scenes and exit
    #[arg(long)]
    list_scenes: bool,

    /// Subject argument passed into world.execute(<subject>)
    #[arg(long, default_value = "me")]
    subject: String,

    /// Stay in the current terminal and disable desktop capture
    #[arg(long)]
    no_desktop_theme: bool,

    /// Disable inset windows
    #[arg(long)]
    no_popups: bool,

    /// Disable automatic screen recording (enabled by default on live runs)
    #[arg(long)]
    no_record: bool,

    /// Custom output path for the recorded MP4 video
    #[arg(long, value_name = "FILE")]
    record_out: Option<PathBuf>,

    /// Suppress tearing, shake and the final spiral
    #[arg(long)]
    reduced_motion: bool,
    #[arg(long,default_value="auto",value_parser=["auto","low","standard","high","dense","4k"])]
    quality: String,
    /// Report simulation, encoding and frame statistics on stderr
    #[arg(long)]
    profile: bool,
    /// Headless terminal dimensions (columns x rows)
    #[arg(long,default_value="124x36")]
    grid: String,
    /// Start at an absolute song timestamp in milliseconds
    #[arg(long)]
    seek_ms: Option<u64>,
    /// Capture headless ANSI frames in a new directory
    #[arg(long)]
    replay: Option<PathBuf>,
    /// Restore terminal defaults after an uncatchable interruption
    #[arg(long)]
    recover: bool,

    /// Run N frames headless to verify physics/rendering and exit
    #[arg(long, hide = true)]
    smoke_frames: Option<u64>,
}

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let guard = Self;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, Hide,
                crossterm::terminal::DisableLineWrap)?;
        // Sync default terminal background (e.g. Kitty padding strip) to deep canvas color.
        let _ = stdout.write_all(b"\x1b]11;#060810\x07");
        let _ = stdout.flush();
        Ok(guard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = stdout.write_all(b"\x1b]111\x07\x1b[?2026l\x1b[0m");
        let _ = stdout.flush();
        let _ =
            execute!(stdout, Show, crossterm::terminal::EnableLineWrap,
                LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

fn is_nonempty_audio(path: &PathBuf) -> bool {
    path.metadata().map(|m| m.len() > 4096).unwrap_or(false)
}

fn auto_discover_audio() -> Option<PathBuf> {
    let candidates =
        ["world.execute(me).mp3", "world.execute(me).flac",
                "world.execute(me).opus", "world.execute(me).ogg",
                "world.execute(me).m4a", "world.execute(me).wav",
                "world-execute-me.mp3"];
    for name in candidates {
        let p = PathBuf::from(name);
        if is_nonempty_audio(&p) { return Some(p); }
    }
    if let Ok(home) = std::env::var("HOME") {
        let home_p = PathBuf::from(home);
        let share_dir = home_p.join(".local/share/world-execute-me");
        for name in candidates {
            let p = share_dir.join(name);
            if is_nonempty_audio(&p) { return Some(p); }
        }
        // Scan ~/.local/share/world-execute-me, ~/Music, and ~/Downloads for any non-empty *world*execute* audio
        for dir in [share_dir, home_p.join("Music"), home_p.join("Downloads")]
            {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !is_nonempty_audio(&path) { continue; }
                    if let (Some(name), Some(ext)) =
                            (path.file_name().and_then(|s| s.to_str()),
                                path.extension().and_then(|s| s.to_str())) {
                        let lower = name.to_ascii_lowercase();
                        let ext_l = ext.to_ascii_lowercase();
                        if lower.contains("world") && lower.contains("execute") &&
                                matches!(ext_l.as_str(), "mp3" | "flac" | "ogg" | "opus" |
                                    "m4a" | "wav" | "webm" | "mp4") {
                            return Some(path);
                        }
                    }
                }
            }
        }
    }
    None
}

use timeline::story_progress;
fn render_bottom_glitch_bar(canvas: &mut Canvas, ms: u64, _cue: &LyricCue,
    _frame: u64) {
    if canvas.rows < 4 || canvas.cols < 36 { return; }
    if ms >= timeline::FINAL { return; }
    let prog = story_progress(ms);
    // Non-linear EST countdown starting at 1y -> 0s!
    let rem = (1.0 - prog).clamp(0.0, 1.0);
    let est =
        if rem >= 0.96 {
            "1y"
        } else if rem >= 0.88 {
            "8mo"
        } else if rem >= 0.78 {
            "3mo"
        } else if rem >= 0.68 {
            "3w"
        } else if rem >= 0.56 {
            "6d"
        } else if rem >= 0.44 {
            "18h"
        } else if rem >= 0.32 {
            "4h12m"
        } else if rem >= 0.22 {
            "48m"
        } else if rem >= 0.14 {
            "7m"
        } else if rem >= 0.08 {
            "42s"
        } else if rem >= 0.04 {
            "9s"
        } else if rem >= 0.01 { "2s" } else { "1s" };

    timeline::uninstall(canvas, ms, prog, est);
}

fn detect_os() -> (String, bool) {
    if let Ok(txt) = std::fs::read_to_string("/etc/os-release") {
        let mut pretty = None;
        let mut is_fedora = false;
        for line in txt.lines() {
            if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                pretty = Some(rest.trim_matches('"').to_string());
            } else if let Some(rest) = line.strip_prefix("ID=") {
                if rest.trim_matches('"').eq_ignore_ascii_case("fedora") {
                    is_fedora = true;
                }
            }
        }
        if let Some(p) = pretty { return (p, is_fedora); }
    }
    ("Linux Workstation".to_string(), false)
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    if cli.list_refs { print_codex(); return Ok(()); }

    if cli.list_scenes {
        for idx in 1..=14 {
            if let Some(sc) = SceneId::from_index(idx) {
                let ms = scene_start_ms(sc);
                println!("  {:>2}. [{:02}:{:02}] {}", idx, (ms / 1000) / 60,
                (ms / 1000) % 60, sc.name());
            }
        }
        return Ok(());
    }

    if cli.recover {
        desktop::Desktop::recover();
        let _guard = TerminalGuard;
        let _ = std::process::Command::new("stty").arg("sane").status();
        return Ok(())
    }
    shell_fs::registry();
    if cli.replay.is_some() || cli.smoke_frames.is_some() {
        return replay(&cli)
    }
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    for sig in
        [signal_hook::consts::SIGTERM, signal_hook::consts::SIGHUP,
                signal_hook::consts::SIGINT, signal_hook::consts::SIGQUIT] {
        signal_hook::flag::register(sig, stop.clone())?;
    }
    let path = cli.audio.clone().or_else(auto_discover_audio);
    let duration =
        if cli.mute {
            TRACK_DURATION_MS
        } else {
            audio::duration(path.as_deref().ok_or_else(||
                                io::Error::other("No local track. Use --audio or --mute"))?)?
        };
    let start =
        cli.seek_ms.or_else(||
                        cli.scene.and_then(SceneId::from_index).map(scene_start_ms)).unwrap_or(0).min(duration
                - 1);
    let mut desktop = None;
    let _terminal = TerminalGuard::enter()?;
    let mut stdout = io::stdout();
    let (w, h) = size()?;
    let record = !cli.no_record && !cli.no_desktop_theme;
    let mut canvas = Canvas::new(w as usize, h as usize);
    canvas.measure();
    boot::run(&mut stdout,&mut canvas,None,record,&stop,|| {
        desktop = Some(desktop::Desktop::enter(!cli.no_desktop_theme));
    })?;
    if stop.load(std::sync::atomic::Ordering::Relaxed) { return Ok(()) }
    let mut buf = String::with_capacity(131072);
    let frame = Duration::from_secs_f64(1. / cli.fps.clamp(15, 120) as f64);
    let mut offset = start;
    let mut stats=profile::Profile::default();
    loop {
        let mut show = configured(&cli, canvas.cols);
        let mut audio =
            AudioController::init(path.as_deref(), cli.mute, offset)?;
        let _recorder =
            if record {
                ScreenRecorder::start(cli.record_out.clone().unwrap_or_else(default_record_path),
                    if cli.mute { None } else { path.as_deref() }, offset)
            } else { None };
        let mut tail = None;
        let mut slow = 0u32;
        let mut last_style = usize::MAX;
        loop {
            let now = Instant::now();
            if stop.load(std::sync::atomic::Ordering::Relaxed) {
                return Ok(())
            }
            while event::poll(Duration::ZERO)? {
                match event::read()? {
                    Event::Resize(w, h) =>
                        {canvas.resize(w as usize, h as usize);canvas.measure()},
                    Event::Key(k) if quit(k) => return Ok(()),
                    _ => {}
                }
            }
            let ms =
                if let Some(end) = tail {
                    duration + now.duration_since(end).as_millis() as u64
                } else {
                    let pos = audio.position(duration)?;
                    if pos >= duration { tail = Some(now) }
                    pos
                };
            if ms >= duration.max(timeline::RESCUE) { break }
            let style = timeline::style_index(ms);
            if style != last_style {
                last_style = style;
                if let Some(d) = &desktop {
                    d.theme_border(timeline::palette(style).1);
                }
            }
            show.frame(&mut canvas, ms);
            let draw=now.elapsed();
            buf.clear();
            buf.push_str("\x1b[?2026h");
            canvas.diff(&mut buf);
            buf.push_str("\x1b[?2026l");
            let encode=now.elapsed()-draw;
            if cli.profile && ms<timeline::FAILURE {
                stats.record(ms,now,draw,encode,if buf.len()>20 {buf.len()} else {0},true);
            }
            if buf.len() > 20 {
                stdout.write_all(buf.as_bytes())?;
                stdout.flush()?
            }
            let cost = now.elapsed();
            if cli.quality != "low" {
                if cost > frame {
                    slow = (slow + 4).min(64)
                } else { slow = slow.saturating_sub(1) }
                if slow > 28 {
                    show.engine.world.quality = 1
                } else if slow == 0 { show.engine.world.quality = detail(&cli,canvas.cols) }
            }
            std::thread::sleep(frame.saturating_sub(cost))
        }
        if !cli.loop_forever { break }
        offset = 0;
    }
    let subject: String =
        cli.subject.chars().filter(|c| !c.is_control()).take(40).collect();
    boot::run(&mut stdout,&mut canvas,Some(&subject),false,&stop,|| {})?;
    drop(_terminal);
    if cli.profile {stats.report(true)}
    Ok(())
}
fn quit(k: event::KeyEvent) -> bool {
    matches!(k.code,KeyCode::Esc|KeyCode::Char('q')) ||
        (k.code == KeyCode::Char('c') &&
                k.modifiers.contains(KeyModifiers::CONTROL))
}
fn detail(cli:&Cli,cols:usize)->usize {
    match cli.quality.as_str() {
        "low"=>1,"4k"=>4,"dense"|"high"=>3,"auto" if cols>=280=>4,
        "auto" if cols>=180=>3,_=>2,
    }
}
fn configured(cli: &Cli, cols: usize) -> stage::Show {
    let mut s = stage::Show::new(cols);
    s.windows = !cli.no_popups;
    s.engine.world.reduced = cli.reduced_motion;
    s.engine.world.quality = detail(cli,cols);
    s
}
fn replay(cli: &Cli) -> io::Result<()> {
    let (cols,rows)=cli.grid.split_once('x').and_then(|(a,b)|Some((a.parse::<usize>().ok()?,b.parse::<usize>().ok()?)))
        .filter(|&(x,y)|(64..=640).contains(&x)&&(20..=240).contains(&y))
        .ok_or_else(||io::Error::other("grid must be 64x20 through 640x240"))?;
    let mut c = Canvas::new(cols,rows);
    let mut s = configured(cli,cols);
    let mut stats=profile::Profile::default();
    let mut out = String::new();
    if let Some(dir) = &cli.replay { std::fs::create_dir(dir)? }
    if let Some(dir)=&cli.replay {
        for t in (0..5200).step_by(200) {
            boot::opening(&mut c,t,"Fedora Linux",true,false);
            out.clear();c.render_into(&mut out,0,0);
            std::fs::write(dir.join(format!("intro-{t}")),&out)?;
            boot::recovery(&mut c,t,"me");
            out.clear();c.render_into(&mut out,0,0);
            std::fs::write(dir.join(format!("boot-{t}")),&out)?;
        }
    }
    let n = cli.smoke_frames.unwrap_or(2124);
    let mut bytes = 0;
    let mut worst = (0, 0);
    let mut exec = (0, 0);
    let now = Instant::now();
    for f in 0..n {
        let ms =
            if cli.replay.is_some() {
                f * 100
            } else { f * TRACK_DURATION_MS / n };
        let start = Instant::now();
        s.frame(&mut c, ms);
        let draw=start.elapsed();
        out.clear();
        c.diff(&mut out);
        bytes += out.len();
        if cli.profile {stats.record(ms,start,draw,start.elapsed()-draw,out.len(),false)}
        let cost = start.elapsed().as_micros();
        worst = worst.max((cost, ms));
        if (147520..176960).contains(&ms) { exec = exec.max((cost, ms)) }
        if let Some(dir) = &cli.replay {
            if (47270..54740).contains(&ms) || (88340..103030).contains(&ms) || (59200..63600).contains(&ms) || (158700..162300).contains(&ms) || f % 5 == 0 || ms >= 205400 || ms < 7200 {
                out.clear();
                c.render_into(&mut out, 0, 0);
                std::fs::write(dir.join(ms.to_string()), &out)?
            }
        }
    }
    if cli.profile {stats.report(false)}
    println!("SMOKE_OK frames={n} bytes={bytes} time={:?} worst_us_ms={worst:?} execution_us_ms={exec:?}",now.elapsed());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::CUES;
    use crate::references::REFERENCES;
    use std::collections::HashSet;

    #[test]
    fn story_progress_monotonic_and_bounds() {
        assert!((story_progress(0) - 0.0).abs() < 1e-4);
        assert!((story_progress(TRACK_DURATION_MS) - 1.0).abs() < 1e-4);
        let mut prev = 0.0f32;
        for ms in (0..=TRACK_DURATION_MS).step_by(500) {
            let p = story_progress(ms);
            assert!(p >= prev - 1e-6, "non-monotonic at {}ms: {} < {}", ms, p,
            prev);
            prev = p;
        }
    }

    #[test]
    fn lyrics_monotonic_and_refs_valid() {
        let valid_ids: HashSet<&str> =
            REFERENCES.iter().map(|r| r.id).collect();
        let mut prev_start = 0;
        for (i, cue) in CUES.iter().enumerate() {
            if i > 0 {
                assert!(cue.start_ms >= prev_start,
                "Cue {} start_ms {} < prev {}", i, cue.start_ms, prev_start);
            }
            assert!(cue.end_ms > cue.start_ms);
            assert!(cue.end_ms <= TRACK_DURATION_MS);
            for &r in cue.refs {
                assert!(valid_ids.contains(r), "Unknown reference ID: {}", r);
            }
            prev_start = cue.start_ms;
        }
    }

    #[test]
    fn all_14_scenes_render_and_sandbox_works() {
        let mut canvas = Canvas::new(110, 34);
        let mut engine = SceneEngine::new(110);
        let mut sandbox = ShellSandbox::new();
        let mut out = String::new();
        for idx in 1..=14 {
            let sc = SceneId::from_index(idx).expect("valid scene");
            let ms = scene_start_ms(sc) + 500;
            let cue = cue_at(ms);
            sandbox.update_to(ms);
            engine.update_and_render(&mut canvas, ms, 0.016, idx as u64, cue);
            sandbox.render_overlay(&mut canvas, ms);
            render_bottom_glitch_bar(&mut canvas, ms, cue, idx as u64);
            out.clear();
            canvas.render_into(&mut out, 0, 0);
            assert!(!out.is_empty());
        }
        // Sweep across every 1.5s of the entire 212s song to verify every custom beat renders cleanly
        for (frame, ms) in (0..=TRACK_DURATION_MS).step_by(1_500).enumerate()
            {
            let cue = cue_at(ms);
            engine.update_and_render(&mut canvas, ms, 0.016, frame as u64,
                cue);
            sandbox.render_overlay(&mut canvas, ms);
            out.clear();
            canvas.render_into(&mut out, 0, 0);
            assert!(!out.is_empty());
        }
    }

    #[test]
    fn code_pane_hides_on_cameos_and_world_execute_readable() {
        assert_eq!(ShellSandbox::pane_width(140, 68_500),
        0); // Bad Apple!! ("run the execution")
        assert!(ShellSandbox::pane_width(140, 92_000) > 0);
        assert!(ShellSandbox::pane_width(140, 170_000) >
        0); // Code pane stays for "have you back"
        assert_eq!(ShellSandbox::pane_width(140, 207_000), 0); // Halt CRT
        assert!(ShellSandbox::pane_width(140, 18_000) > 0);

        for (cols, rows) in [(100usize, 28usize), (160usize, 44usize)] {
            let cols = cols.max(1);
            let rows = rows.max(1);
            let mut canvas = Canvas::new(cols, rows);
            let mut engine = SceneEngine::new(cols);
            let sandbox = ShellSandbox::new();
            let ms = 18_000u64;
            let cue = cue_at(ms);
            engine.update_and_render(&mut canvas, ms, 0.016, 42, cue);
            sandbox.render_overlay(&mut canvas, ms);
            let mut ansi = String::new();
            canvas.render_into(&mut ansi, 0, 0);
            // Strip ANSI escape codes to verify visible text
            let mut plain = String::with_capacity(ansi.len());
            let mut in_esc = false;
            for ch in ansi.chars() {
                if ch == '\x1b' {
                    in_esc = true;
                } else if in_esc {
                    if ch == 'm' || ch == 'H' { in_esc = false; }
                } else { plain.push(ch); }
            }
            assert!(plain.contains("exe.java"),
            "missing code editor tab at {}x{}", cols, rows);
            assert!(plain.contains("world.execute(me);"),
            "world.execute(me); obscured or missing at {}x{}", cols, rows);
        }
    }
}
#[cfg(test)]
mod verification;
