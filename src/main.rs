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
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{
        disable_raw_mode, enable_raw_mode, size, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use crate::audio::AudioController;
use crate::canvas::{Canvas, Rgb};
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
    #[arg(long,default_value="auto",value_parser=["auto","low","high"])]
    quality: String,
    /// Start at an absolute song timestamp in milliseconds
    #[arg(long)]
    seek_ms: Option<u64>,
    /// Capture headless ANSI frames in a new directory
    #[arg(long)]
    replay: Option<PathBuf>,
    /// Restore terminal defaults after an uncatchable interruption
    #[arg(long)]
    recover: bool,
    #[arg(long,hide=true)]
    inside: bool,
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
        let _ = stdout.flush();
        Ok(guard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = stdout.write_all(b"\x1b[?2026l\x1b[0m");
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

/// Lush, slightly longer initialization with OS detection + animated tipping-fedora ASCII art!
fn run_init_sequence(stdout: &mut io::Stdout, cols: usize, rows: usize,
    recording: bool, stop: &std::sync::atomic::AtomicBool)
    -> io::Result<bool> {
    let (os_name, is_fedora) = detect_os();
    let os_line = format!("OS DETECTED: {}", os_name);
    let steps: Vec<(String, u64)> =
        vec![(os_line, 520),
            ("polyglot code engine: 102 langs (bf..dfy)".to_string(), 380),
            ("free will ... permission pending".to_string(), 360),
            ("mount /dev/reality   UUID 0269".to_string(), 380),
            ("navier-stokes 64x36 + falling glyph splash".to_string(), 360),
            ("fourier epicycles + chaos attractors armed".to_string(), 340),
            ("fsociety connected   /   hood on".to_string(), 360),
            (if recording { "recording requested".to_string() } else
            { "recorder skipped (--no-record)".to_string() }, 340,),
            ("DANGER TO MANIFOLD   130 BPM".to_string(), 520),];

    // Tipping-fedora ASCII art frames (hat gently tilts down & tips back with sparkle!)
    const HAT_IDLE: &[&str] =
        &["          .-''''-.          ", "        .'  _  _  '.        ",
                    "       /   (f)(o)   \\       ",
                    "    __.|____________|.__    ",
                    "  .'______[fedora]______'.  ",
                    "    '--..__________..--'    ",
                    "        \\  ^    ^  /        ",
                    "         |  ----  |         ",
                    "          \\______/          "];
    const HAT_TIP: &[&str] =
        &["             .-''''-.    ✦  ", "           .'  _  _  '.     ",
                    "          /   (f)(o)   \\    ",
                    "       __.|____________|.__ ",
                    "     .'______[fedora]_____'.",
                    "       '--..__________..--' ",
                    "        \\  ^    ~  /  *tip* ",
                    "         |  ----  |         ",
                    "          \\______/          "];
    const HAT_TIP2: &[&str] =
        &["                .-''''-. ✧  ", "              .'  _  _  '.  ",
                    "             /   (f)(o)   \\ ",
                    "          __.|____________|.",
                    "        .'______[fedora]___'",
                    "       / '--..________..--' ",
                    "      | \\  ^    v  /        ",
                    "         |  ----  |   m'OS  ",
                    "          \\______/          "];
    const SPINNER: &[char] =
        &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇',
                    '⠏'];

    let cols = cols.max(1);
    let rows = rows.max(1);
    let mut canvas = Canvas::new(cols, rows);
    let mut buf = String::with_capacity(24_576);
    let fedora_blue = Rgb::new(81, 162, 218);
    let left_x =
        if cols >= 96 && is_fedora {
            6isize
        } else { (cols as isize / 2 - 24).max(2) };
    let art_x = (cols as isize - 32).max(left_x + 48);
    let cy = (rows / 2) as isize - (steps.len() as isize / 2) - 1;
    let total = steps.len();

    for (idx, &(_, wait_ms)) in steps.iter().enumerate() {
        let sub_ticks = (wait_ms / 80).max(2);
        for sub in 0..sub_ticks {
            if stop.load(std::sync::atomic::Ordering::Relaxed) || exit_key()?
                {
                return Ok(false)
            }
            let tick = idx * 6 + sub as usize;
            canvas.clear(Rgb::new(2, 4, 11));

            let t = tick as f32 * 0.08;
            math_art::draw_tron_grid(&mut canvas, t, Rgb::CYAN.scale(0.24));
            for n in 0..220 {
                let a = n as f32 * 2.39996 + t * 0.35;
                let d = (n as f32 * 0.618 + t * 0.22).fract().powi(2);
                canvas.plot_px((cols as f32 * (1. + d * a.cos())) as i32,
                    (rows as f32 * (2. + d * 2. * a.sin())) as i32,
                    Rgb::VIOLET.scale(d));
            }
            // Soft diagonal shimmer starfield
            for s in 0..24 {
                let sx = ((s * 37 + tick * 2) % cols.max(1)) as usize;
                let sy = ((s * 17 + tick / 2) % rows.max(1)) as usize;
                canvas.put_char(sx, sy, if s % 3 == 0 { '·' } else { '˙' },
                    fedora_blue.scale(0.35), None, false);
            }

            // Sleek frame header
            let title = "╔═══ world.execute(me); ═══╗";
            canvas.draw_text(left_x, cy - 3, title, fedora_blue, None, true);

            for (j, (label, _)) in steps.iter().enumerate().take(idx + 1) {
                let done = j < idx;
                let prefix =
                    if done {
                        "✔ ".to_string()
                    } else { format!("{} ", SPINNER[tick % SPINNER.len()]) };
                let col =
                    if done {
                        if j == 0 { fedora_blue } else { Rgb::MATRIX_GREEN }
                    } else { Rgb::GOLD };
                canvas.draw_text(left_x, cy + j as isize, &prefix, col, None,
                    true);
                canvas.draw_text(left_x + 2, cy + j as isize, label,
                    if done { Rgb::WHITE.scale(0.85) } else { Rgb::GOLD }, None,
                    !done);
            }

            // Tipping-fedora ASCII art on the right side (shown when Fedora detected!)
            if is_fedora && cols >= 88 && rows >= 18 {
                let hat =
                    match (idx + (sub as usize / 2)) % 4 {
                        0 => HAT_IDLE,
                        1 => HAT_TIP,
                        2 => HAT_TIP2,
                        _ => HAT_TIP,
                    };
                let hy = (rows / 2) as isize - 4;
                for (li, ln) in hat.iter().enumerate() {
                    let c =
                        if li <= 5 {
                            fedora_blue.lerp(Rgb::CYAN, li as f32 / 6.0)
                        } else { Rgb::WHITE };
                    canvas.draw_text(art_x, hy + li as isize, ln, c, None,
                        li == 4);
                }
            }

            // Smooth TrueColor gradient progress bar
            let bar_w = (cols.saturating_sub(14)).clamp(20, 56);
            let frac_all =
                ((idx as f32) + (sub as f32 / sub_ticks as f32)) /
                    total as f32;
            let fill = (frac_all * bar_w as f32).round() as usize;
            let bar_y = cy + total as isize + 2;
            for i in 0..bar_w {
                let fx = i as f32 / bar_w.max(1) as f32;
                let (ch, col) =
                    if i < fill {
                        ('█', fedora_blue.lerp(Rgb::CYAN, fx))
                    } else { ('─', Rgb::new(34, 48, 72)) };
                canvas.put_char((left_x as usize + i).min(cols - 1),
                    bar_y as usize, ch, col, None, i < fill);
            }
            let pct_txt = format!(" POST {:02}", idx+1);
            canvas.draw_text(left_x + bar_w as isize, bar_y, &pct_txt,
                Rgb::CYAN, None, true);

            // Hidden ARG hex memory line (decodes: "MILI LOVE" + 0x0269=617 + 0x0E6B=3691)
            if bar_y + 2 < rows as isize {
                canvas.draw_text(left_x, bar_y + 2,
                    "MEM: 4D 49 4C 49 20 4C 4F 56 45  02 69 0E 6B  ?v=ESx_hy1n7HA",
                    Rgb::new(66, 98, 138), None, false);
            }

            buf.clear();
            buf.push_str("\x1b[?2026h");
            canvas.render_into(&mut buf, 0, 0);
            buf.push_str("\x1b[?2026l");
            stdout.write_all(buf.as_bytes())?;
            stdout.flush()?;
            std::thread::sleep(Duration::from_millis(80));
        }
    }
    std::thread::sleep(Duration::from_millis(260));
    Ok(true)
}

/// Timed rescue sequence. Enter and emergency keys dismiss it early.
fn run_boot_error_end_screen(stdout: &mut io::Stdout, canvas: &mut Canvas,
    subject: &str, stop: &std::sync::atomic::AtomicBool) -> io::Result<()> {
    let mut buf = String::with_capacity(16_384);
    let lines: &[(&str, Rgb, bool)] =
        &[("American Megatrends BIOS (C) 2016-2026  Rev. 0x0269",
                        Rgb::new(190, 198, 214), true),
                    ("CPU : x86_64 Neural Core @ 130.0 BPM   RAM : 16384M OK",
                        Rgb::new(165, 175, 195), false),
                    ("NVMe0: /dev/nvme0n1p2  [WIPED BY rm -fr /*]",
                        Rgb::CRIMSON, true), ("", Rgb::BLACK, false),
                    ("PXE-E61: Media test failure, check cable", Rgb::GOLD,
                        true),
                    ("PXE-M0F: Exiting Intel Boot Agent.",
                        Rgb::new(180, 188, 204), false),
                    ("error: file '/boot/vmlinuz-linux' not found.", Rgb::WHITE,
                        true),
                    ("error: file '/usr/share/locale/fr' not found.",
                        Rgb::new(220, 130, 145), false),
                    ("UUID 0269 missing / residual tasks = 1",
                        Rgb::new(170, 180, 200), false), ("", Rgb::BLACK, false),
                    ("DUMP : 4D 49 4C 49 20 4C 4F 56 45 20 46 41 52 45 57 45 4C 4C",
                        Rgb::CYAN.scale(0.8), false),
                    ("HEX  : 0x02690E6B  0x00000727  0x5F3759DF  0xCAFEBABE",
                        Rgb::new(98, 128, 168), false),
                    ("META : b64:dGhlX2NhZ2U=   youtu.be/ESx_hy1n7HA",
                        Rgb::new(98, 128, 168), false),
                    ("STOP : 0x000000ED  UNMOUNTABLE_BOOT_VOLUME", Rgb::CRIMSON,
                        true)];
    let started = Instant::now();
    loop {
        if stop.load(std::sync::atomic::Ordering::Relaxed) ||
                started.elapsed().as_secs() >= 8 {
            return Ok(())
        }
        while event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Resize(nw, nh) =>
                    canvas.resize(nw as usize, nh as usize),
                Event::Key(k) if k.kind == KeyEventKind::Press =>
                    match k.code {
                        KeyCode::Enter | KeyCode::Char('q') | KeyCode::Esc =>
                            return Ok(()),
                        KeyCode::Char('c') if
                            k.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(());
                        }
                        _ => {}
                    },
                _ => {}
            }
        }
        canvas.clear(Rgb::new(2, 3, 6));
        let start_y = 2isize;
        for (i, &(txt, col, bold)) in
            lines.iter().take(1 +
                        started.elapsed().as_millis() as usize / 145).enumerate() {
            let y = start_y + i as isize;
            if y >= canvas.rows.saturating_sub(3) as isize { break; }
            canvas.draw_text(2, y, txt, col, None, bold);
        }
        if started.elapsed().as_millis() > 2200 {
            let cursor_on = (started.elapsed().as_millis() / 420) % 2 == 0;
            let prompt_y =
                (start_y + lines.len() as isize +
                            1).min(canvas.rows.saturating_sub(2) as isize);
            let prompt =
                format!("grub rescue> {}{}", subject, if cursor_on { "█" }
                    else { " " });
            canvas.draw_text(2, prompt_y, &prompt, Rgb::WHITE, None, true);
            if canvas.rows >= 20 {
                canvas.draw_text(2, canvas.rows.saturating_sub(1) as isize,
                    "[ENTER] EXIT", Rgb::new(110, 125, 150), None, false);
            }
        }
        buf.clear();
        buf.push_str("\x1b[?2026h");
        canvas.render_into(&mut buf, 0, 0);
        buf.push_str("\x1b[?2026l");
        stdout.write_all(buf.as_bytes())?;
        stdout.flush()?;
        std::thread::sleep(Duration::from_millis(90));
    }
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
    if !cli.inside && !cli.no_desktop_theme &&
            std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        let live =
            std::process::Command::new("hyprctl").arg("version").output().is_ok_and(|r|
                    r.status.success());
        if live {
            // Disposable client. Fullscreen and opacity are properties of this client only.
            let mut cmd = std::process::Command::new("kitty");
            cmd.args(["--start-as=fullscreen", "--override",
                                    "background_opacity=1.0", "--class",
                                    "world-execute-me"]).arg(std::env::current_exe()?).arg("--inside").args(std::env::args_os().skip(1));
            if let Ok(mut child) = cmd.spawn() {
                while child.try_wait()?.is_none() {
                    if stop.load(std::sync::atomic::Ordering::Relaxed) {
                        let _ = child.kill();
                        let _ = child.wait();
                        break
                    }
                    std::thread::sleep(Duration::from_millis(100))
                }
                return Ok(())
            }
        }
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
    let _terminal = TerminalGuard::enter()?;
    let mut stdout = io::stdout();
    let (w, h) = size()?;
    let record = !cli.no_record && !cli.no_desktop_theme;
    if !run_init_sequence(&mut stdout, w as usize, h as usize, record, &stop)?
        {
        return Ok(())
    }
    let (w, h) = size()?;
    let mut canvas = Canvas::new(w as usize, h as usize);
    let mut buf = String::with_capacity(131072);
    let frame = Duration::from_secs_f64(1. / cli.fps.clamp(15, 120) as f64);
    let mut offset = start;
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
        loop {
            let now = Instant::now();
            if stop.load(std::sync::atomic::Ordering::Relaxed) {
                return Ok(())
            }
            while event::poll(Duration::ZERO)? {
                match event::read()? {
                    Event::Resize(w, h) =>
                        canvas.resize(w as usize, h as usize),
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
            show.frame(&mut canvas, ms);
            buf.clear();
            buf.push_str("\x1b[?2026h");
            canvas.diff(&mut buf);
            buf.push_str("\x1b[?2026l");
            if buf.len() > 20 {
                stdout.write_all(buf.as_bytes())?;
                stdout.flush()?
            }
            let cost = now.elapsed();
            if cli.quality == "auto" {
                if cost > frame {
                    slow = (slow + 4).min(64)
                } else { slow = slow.saturating_sub(1) }
                if slow > 28 {
                    show.engine.world.quality = 1
                } else if slow == 0 { show.engine.world.quality = 2 }
            }
            std::thread::sleep(frame.saturating_sub(cost))
        }
        if !cli.loop_forever { break }
        offset = 0;
    }
    let subject: String =
        cli.subject.chars().filter(|c| !c.is_control()).take(40).collect();
    run_boot_error_end_screen(&mut stdout, &mut canvas, &subject, &stop)
}
fn quit(k: event::KeyEvent) -> bool {
    matches!(k.code,KeyCode::Esc|KeyCode::Char('q')) ||
        (k.code == KeyCode::Char('c') &&
                k.modifiers.contains(KeyModifiers::CONTROL))
}
fn exit_key() -> io::Result<bool> {
    while event::poll(Duration::ZERO)? {
        if let Event::Key(k) = event::read()? {
            if quit(k) { return Ok(true) }
        }
    }
    Ok(false)
}
fn configured(cli: &Cli, cols: usize) -> stage::Show {
    let mut s = stage::Show::new(cols);
    s.windows = !cli.no_popups;
    s.engine.world.reduced = cli.reduced_motion;
    s.engine.world.quality = if cli.quality == "low" { 1 } else { 2 };
    s
}
fn replay(cli: &Cli) -> io::Result<()> {
    let mut c = Canvas::new(124, 36);
    let mut s = configured(cli, 124);
    let mut out = String::new();
    if let Some(dir) = &cli.replay { std::fs::create_dir(dir)? }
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
        out.clear();
        c.diff(&mut out);
        bytes += out.len();
        let cost = start.elapsed().as_micros();
        worst = worst.max((cost, ms));
        if (147520..176960).contains(&ms) { exec = exec.max((cost, ms)) }
        if let Some(dir) = &cli.replay {
            if (59200..63600).contains(&ms) || (158700..162300).contains(&ms) || f % 5 == 0 || ms >= 205400 || ms < 7200 {
                out.clear();
                c.render_into(&mut out, 0, 0);
                std::fs::write(dir.join(ms.to_string()), &out)?
            }
        }
    }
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
