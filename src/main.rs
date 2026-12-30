mod audio;
mod canvas;
mod code_pane;
mod hud;
mod lyrics;
mod math_art;
mod physics;
mod references;
mod scenes;
mod typography;

use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use clap::Parser;
use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{
        disable_raw_mode, enable_raw_mode, size, EnterAlternateScreen, LeaveAlternateScreen,
        SetTitle,
    },
};

use crate::audio::AudioController;
use crate::canvas::Canvas;
use crate::hud::{
    render_bottom_bar, render_code_pane, render_ref_overlay, render_top_bar, Layout,
};
use crate::lyrics::{cue_at, scene_start_ms, SceneId, TRACK_DURATION_MS};
use crate::references::print_codex;
use crate::scenes::SceneEngine;

#[derive(Parser, Debug)]
#[command(
    name = "world.execute(me);",
    version,
    about = "world.execute(me); — Peak ASCII/Braille fluid physics, math art & hyper-referenced terminal visualizer for Mili's GodDrinksJava"
)]
struct Cli {
    /// Optional local audio file (MP3, FLAC, OGG, WAV) to sync with visuals
    #[arg(short, long, value_name = "FILE")]
    audio: Option<PathBuf>,

    /// Mute built-in procedural 130 BPM synthesizer
    #[arg(short, long)]
    mute: bool,

    /// Start in Zen fullscreen mode (hide GodDrinksJava IDE & telemetry)
    #[arg(short, long)]
    zen: bool,

    /// Target frame rate (default: 60)
    #[arg(long, default_value_t = 60)]
    fps: u32,

    /// Start at a specific scene number (1..=14)
    #[arg(short, long, value_name = "1..14")]
    scene: Option<usize>,

    /// Loop endlessly when the song finishes
    #[arg(short = 'L', long = "loop")]
    loop_forever: bool,

    /// Print the full Reference Codex (80+ mainstream & niche references) and exit
    #[arg(long)]
    list_refs: bool,

    /// Print all 14 choreographed scenes and exit
    #[arg(long)]
    list_scenes: bool,

    /// Run N frames headless to verify physics/rendering and exit (for diagnostics)
    #[arg(long, hide = true)]
    smoke_frames: Option<u64>,
}

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(
            stdout,
            EnterAlternateScreen,
            Hide,
            SetTitle("world.execute(me); // GodDrinksJava [0xCAFEBABE]")
        )?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = execute!(stdout, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

fn auto_discover_audio() -> Option<PathBuf> {
    let candidates = [
        "world.execute(me).mp3",
        "world.execute(me).flac",
        "world.execute(me).ogg",
        "world.execute(me).wav",
        "world-execute-me.mp3",
    ];
    for name in candidates {
        let p = PathBuf::from(name);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let dir = PathBuf::from(home).join(".local/share/world-execute-me");
        for name in candidates {
            let p = dir.join(name);
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    if cli.list_refs {
        print_codex();
        return Ok(());
    }

    if cli.list_scenes {
        for idx in 1..=14 {
            if let Some(sc) = SceneId::from_index(idx) {
                let ms = scene_start_ms(sc);
                println!("  {:>2}. [{:02}:{:02}] {}", idx, (ms / 1000) / 60, (ms / 1000) % 60, sc.name());
            }
        }
        return Ok(());
    }

    if let Some(n) = cli.smoke_frames {
        let mut canvas = Canvas::new(100, 32);
        let mut engine = SceneEngine::new(100);
        let mut out = String::with_capacity(16384);
        for f in 0..n {
            let ms = (f * 3500) % TRACK_DURATION_MS;
            let cue = cue_at(ms);
            engine.update_and_render(&mut canvas, ms, 0.016, f, cue);
            out.clear();
            canvas.render_into(&mut out, 0, 0);
        }
        println!("SMOKE_OK frames={} bytes={}", n, out.len());
        return Ok(());
    }

    let audio_path = cli.audio.or_else(auto_discover_audio);
    let mut audio = AudioController::init(audio_path.as_deref(), cli.mute);

    let _guard = TerminalGuard::enter()?;
    let mut stdout = io::stdout();

    let (tw, th) = size()?;
    let mut zen_mode = cli.zen;
    let mut show_refs = false;
    let mut paused = false;

    let mut song_ms: u64 = cli
        .scene
        .and_then(SceneId::from_index)
        .map(scene_start_ms)
        .unwrap_or(0);
    if song_ms > 0 {
        audio.seek(song_ms);
    }

    let mut layout = Layout::compute(tw as usize, th as usize, zen_mode);
    let mut canvas = Canvas::new(layout.canvas_w, layout.canvas_h);
    let mut engine = SceneEngine::new(layout.canvas_w);

    let fps = cli.fps.clamp(15, 120);
    let frame_dur = Duration::from_secs_f64(1.0 / fps as f64);
    let mut last_tick = Instant::now();
    let mut frame_idx: u64 = 0;
    let mut frame_buf = String::with_capacity(65_536);

    loop {
        let now = Instant::now();
        let dt_dur = now.saturating_duration_since(last_tick);
        last_tick = now;
        let dt = dt_dur.as_secs_f32().clamp(0.001, 0.05);

        // Input polling
        while event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Resize(nw, nh) => {
                    layout = Layout::compute(nw as usize, nh as usize, zen_mode);
                    canvas.resize(layout.canvas_w, layout.canvas_h);
                }
                Event::Key(k) if k.kind == KeyEventKind::Press => {
                    match k.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(());
                        }
                        KeyCode::Char(' ') => {
                            paused = !paused;
                            audio.set_paused(paused);
                        }
                        KeyCode::Char('m') => {
                            audio.toggle_mute();
                        }
                        KeyCode::Char('r') => {
                            show_refs = !show_refs;
                        }
                        KeyCode::Char('f') => {
                            zen_mode = !zen_mode;
                            let (cw, ch) = size()?;
                            layout = Layout::compute(cw as usize, ch as usize, zen_mode);
                            canvas.resize(layout.canvas_w, layout.canvas_h);
                        }
                        KeyCode::Right => {
                            song_ms = (song_ms + 5_000).min(TRACK_DURATION_MS - 500);
                            audio.seek(song_ms);
                        }
                        KeyCode::Left => {
                            song_ms = song_ms.saturating_sub(5_000);
                            audio.seek(song_ms);
                        }
                        KeyCode::Char(']') => {
                            let cur = cue_at(song_ms).scene.index();
                            let next = (cur % 14) + 1;
                            if let Some(sc) = SceneId::from_index(next) {
                                song_ms = scene_start_ms(sc);
                                audio.seek(song_ms);
                            }
                        }
                        KeyCode::Char('[') => {
                            let cur = cue_at(song_ms).scene.index();
                            let prev = if cur <= 1 { 14 } else { cur - 1 };
                            if let Some(sc) = SceneId::from_index(prev) {
                                song_ms = scene_start_ms(sc);
                                audio.seek(song_ms);
                            }
                        }
                        KeyCode::Char(d @ '1'..='9') => {
                            let idx = (d as u8 - b'0') as usize;
                            if let Some(sc) = SceneId::from_index(idx) {
                                song_ms = scene_start_ms(sc);
                                audio.seek(song_ms);
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        if !paused {
            song_ms += dt_dur.as_millis() as u64;
            if song_ms >= TRACK_DURATION_MS {
                if cli.loop_forever {
                    song_ms = 0;
                    audio.seek(0);
                } else {
                    break;
                }
            }
        }
        audio.sync_clock(song_ms);

        let cue = cue_at(song_ms);
        engine.update_and_render(&mut canvas, song_ms, if paused { 0.0 } else { dt }, frame_idx, cue);

        // Synchronized buffered output (zero terminal flicker!)
        frame_buf.clear();
        frame_buf.push_str("\x1b[?2026h");
        render_top_bar(&mut frame_buf, &layout, song_ms, cue, paused, &audio.label);
        render_code_pane(&mut frame_buf, &layout, song_ms, cue);
        canvas.render_into(&mut frame_buf, layout.canvas_x, layout.canvas_y);
        if show_refs {
            render_ref_overlay(&mut frame_buf, &layout, song_ms);
        }
        render_bottom_bar(&mut frame_buf, &layout, song_ms, cue, zen_mode);
        frame_buf.push_str("\x1b[?2026l");

        stdout.write_all(frame_buf.as_bytes())?;
        stdout.flush()?;

        frame_idx = frame_idx.wrapping_add(1);
        let elapsed = now.elapsed();
        if elapsed < frame_dur {
            std::thread::sleep(frame_dur - elapsed);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::CUES;
    use crate::references::REFERENCES;
    use std::collections::HashSet;

    #[test]
    fn lyrics_monotonic_and_refs_valid() {
        let valid_ids: HashSet<&str> = REFERENCES.iter().map(|r| r.id).collect();
        let mut prev_start = 0;
        for (i, cue) in CUES.iter().enumerate() {
            if i > 0 {
                assert!(
                    cue.start_ms >= prev_start,
                    "Cue {} start_ms {} < prev {}",
                    i,
                    cue.start_ms,
                    prev_start
                );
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
    fn all_14_scenes_render_cleanly() {
        let mut canvas = Canvas::new(110, 34);
        let mut engine = SceneEngine::new(110);
        let mut out = String::new();
        for idx in 1..=14 {
            let sc = SceneId::from_index(idx).expect("valid scene");
            let ms = scene_start_ms(sc) + 500;
            let cue = cue_at(ms);
            engine.update_and_render(&mut canvas, ms, 0.016, idx as u64, cue);
            out.clear();
            canvas.render_into(&mut out, 0, 0);
            assert!(!out.is_empty());
        }
    }
}
