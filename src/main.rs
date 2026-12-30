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
mod theme;
mod typography;
mod vocaloid;
mod vocoder;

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
use crate::canvas::{Canvas, Rgb};
use crate::lyrics::{cue_at, scene_start_ms, LyricCue, SceneId, TRACK_DURATION_MS};
use crate::popups::PopupDirector;
use crate::recorder::{default_record_path, ScreenRecorder};
use crate::references::print_codex;
use crate::scenes::SceneEngine;
use crate::shell_fs::ShellSandbox;
use crate::theme::ThemeDirector;

#[derive(Parser, Debug)]
#[command(
    name = "world.execute(me)",
    version,
    about = "world.execute(me); — Free-shell ASCII/Braille Navier-Stokes fluid physics, live filesystem lyrics, and hyper-referenced terminal experience"
)]
struct Cli {
    /// Optional local audio file (MP3, FLAC, OGG, WAV) to sync with visuals
    #[arg(short, long, value_name = "FILE")]
    audio: Option<PathBuf>,

    /// Mute built-in procedural 130 BPM D-minor synthesizer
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

    /// Download & pre-render female neural singing vocals (Piper + 24-band ERB Vocoder)
    #[arg(long)]
    setup_voice: bool,

    /// Subject argument passed into world.execute(<subject>)
    #[arg(long, default_value = "me")]
    subject: String,

    /// Disable live desktop theme / notification reactions (keep terminal OSC colors)
    #[arg(long)]
    no_desktop_theme: bool,

    /// Disable recursive Hyprland floating terminal popups
    #[arg(long)]
    no_popups: bool,

    /// Disable automatic screen recording (enabled by default on live runs)
    #[arg(long)]
    no_record: bool,

    /// Custom output path for the recorded MP4 video
    #[arg(long, value_name = "FILE")]
    record_out: Option<PathBuf>,

    /// Run a self-contained floating popup visual mode
    #[arg(long, hide = true)]
    popup: Option<String>,

    /// Duration in milliseconds for --popup mode
    #[arg(long, hide = true, default_value_t = 4000)]
    duration: u64,

    /// Variant seed for --popup mode
    #[arg(long, hide = true, default_value_t = 0)]
    seed: u64,

    /// Parent PID watched by --popup mode for orphan prevention
    #[arg(long, hide = true)]
    parent_pid: Option<u32>,

    /// Optional PID file written by --popup mode for clean closing
    #[arg(long, hide = true)]
    pid_file: Option<PathBuf>,

    /// Run N frames headless to verify physics/rendering and exit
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
            SetTitle("world.execute(me);")
        )?;
        // Force solid opaque obsidian background via OSC 11 (restored on Drop)
        let _ = stdout.write_all(b"\x1b]11;#04060e\x07");
        let _ = stdout.flush();
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = stdout.write_all(b"\x1b]111\x07");
        let _ = stdout.flush();
        let _ = execute!(stdout, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

fn is_nonempty_audio(path: &PathBuf) -> bool {
    path.metadata().map(|m| m.len() > 4096).unwrap_or(false)
}

fn auto_discover_audio() -> Option<PathBuf> {
    let candidates = [
        "world.execute(me).mp3",
        "world.execute(me).flac",
        "world.execute(me).opus",
        "world.execute(me).ogg",
        "world.execute(me).m4a",
        "world.execute(me).wav",
        "world-execute-me.mp3",
    ];
    for name in candidates {
        let p = PathBuf::from(name);
        if is_nonempty_audio(&p) {
            return Some(p);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let home_p = PathBuf::from(home);
        let share_dir = home_p.join(".local/share/world-execute-me");
        for name in candidates {
            let p = share_dir.join(name);
            if is_nonempty_audio(&p) {
                return Some(p);
            }
        }
        // Scan ~/.local/share/world-execute-me, ~/Music, and ~/Downloads for any non-empty *world*execute* audio
        for dir in [share_dir, home_p.join("Music"), home_p.join("Downloads")] {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !is_nonempty_audio(&path) {
                        continue;
                    }
                    if let (Some(name), Some(ext)) = (
                        path.file_name().and_then(|s| s.to_str()),
                        path.extension().and_then(|s| s.to_str()),
                    ) {
                        let lower = name.to_ascii_lowercase();
                        let ext_l = ext.to_ascii_lowercase();
                        if lower.contains("world")
                            && lower.contains("execute")
                            && matches!(
                                ext_l.as_str(),
                                "mp3" | "flac" | "ogg" | "opus" | "m4a" | "wav" | "webm" | "mp4"
                            )
                        {
                            return Some(path);
                        }
                    }
                }
            }
        }
    }
    None
}

/// Smooth monotonic story-driven progress curve: starts at 0.0, ends at 1.0 at end of song,
/// accelerating during drops/solos/execution and slowing dramatically during quiet/tragic beats.
fn story_progress(ms: u64) -> f32 {
    let x = (ms as f32 / TRACK_DURATION_MS as f32).clamp(0.0, 1.0);
    // Integrated piecewise tempo weights matching the song's narrative arcs:
    // Boot(slow), Drop(surge), Geom/Calc(steady), TimeTravel(drift), Chorus(fast),
    // Taxonomy(playful), Solo(sprint), Vibration(ease), YouHaveLeft(crawl!),
    // Illegal(surge), Trance(sprint), Execution(violent surge), LoveEnd(slow->100%)
    // Wildly non-linear narrative curve: creeps in boot, SLAMS forward on drop,
    // stalls in isolation, EXPLODES through Illegal Arguments & EXECUTION x12!
    const KNOTS: &[(f32, f32)] = &[
        (0.000, 0.000), // 00:00 boot
        (0.070, 0.025), // 00:14.8 suspenseful slow power-on crawl
        (0.138, 0.210), // 00:29.3 world.execute(me) EXPLOSIVE surge!
        (0.208, 0.255), // 00:44.0 geometry/calculus drift
        (0.277, 0.395), // 00:58.6 AC/DC & time-travel warp jump!
        (0.330, 0.495), // 01:10.0 chorus 1 rush
        (0.347, 0.502), // 01:13.5 trapped — micro stall!
        (0.417, 0.575), // 01:28.3 taxonomy climb
        (0.486, 0.695), // 01:43.0 rhythm overdrive sprint!
        (0.521, 0.704), // 01:50.4 vibration gentle float
        (0.556, 0.712), // 01:57.9 you have left x5 — agonizing freeze crawl!
        (0.632, 0.825), // 02:13.9 illegal args / BSOD violent jump!
        (0.696, 0.865), // 02:27.5 solo overclock flutter
        (0.835, 0.972), // 02:57.0 EXECUTION x12 supersonic rush!
        (0.969, 0.988), // 03:25.5 algebraic love whisper fade
        (0.976, 0.996), // 03:26.8 final execution snap
        (1.000, 1.000), // 03:32.0 exact 100%!
    ];
    for w in KNOTS.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        if x <= x1 {
            let u = if x1 > x0 { (x - x0) / (x1 - x0) } else { 1.0 };
            // Smoothstep easing inside each narrative arc
            let s = u * u * (3.0 - 2.0 * u);
            return (y0 + (y1 - y0) * s).clamp(0.0, 1.0);
        }
    }
    1.0
}

/// AerynOS (`moss`) style bottom installation bar:
/// Chronological reference packages (oldest -> newest) + non-linear progress + `EST` decaying `1y -> 0s`!
fn render_bottom_glitch_bar(canvas: &mut Canvas, ms: u64, cue: &LyricCue, _frame: u64) {
    if canvas.rows < 4 || canvas.cols < 36 {
        return;
    }
    if (ms >= 67_990 && ms < 70_020) || ms >= 206_850 {
        return;
    }
    const PKGS: &[&str] = &[
        "1950 turing",
        "1957 fortran",
        "1959 cobol",
        "1962 spacewar",
        "1966 chladni",
        "1970 conway-life",
        "1972 pong",
        "1977 mandelbrot",
        "1980 pac-man",
        "1984 amiga-boing",
        "1984 tetris",
        "1987 rickroll",
        "1991 lorenz",
        "1993 doom-fire",
        "1993 brainfuck",
        "1995 ghost-shell",
        "1995 evangelion",
        "1998 lain-wired",
        "1999 the-matrix",
        "2001 hal-9000",
        "2004 touhou",
        "2007 portal",
        "2007 osu-std",
        "2008 bad-apple",
        "2009 dafny",
        "2010 steins-gate",
        "2011 nyan-cat",
        "2015 rust-1.0",
        "2015 undertale",
        "2016 world.exec",
        "2017 ddlc-you.chr",
        "2017 nier-yorha",
        "2020 among-us",
        "2021 lean4",
        "2023 balatro",
        "2024 uiua",
        "2025 severance",
        "2026 silksong",
    ];
    let y = canvas.rows.saturating_sub(1) as isize;
    let cols = canvas.cols;
    let prog = story_progress(ms);
    let pct = (prog * 100.0).round().clamp(0.0, 100.0) as u32;
    let pkg_idx = ((prog * (PKGS.len() as f32)).floor() as usize).min(PKGS.len() - 1);

    // Non-linear EST countdown starting at 1y -> 0s!
    let rem = (1.0 - prog).clamp(0.0, 1.0);
    let est = if rem >= 0.96 {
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
    } else if rem >= 0.01 {
        "2s"
    } else {
        "0s"
    };

    let accent = match cue.scene {
        SceneId::ChallengeIllegal | SceneId::ExecutionCount => Rgb::CRIMSON,
        SceneId::YouHaveLeft => Rgb::new(110, 145, 195),
        SceneId::BootPowerOn => Rgb::MATRIX_GREEN,
        SceneId::PolarityTimeTravel => Rgb::GOLD,
        _ => Rgb::CYAN,
    };

    let bg = Rgb::new(3, 5, 10);
    let left_txt = if cols >= 92 {
        format!("Installing [{:02}/{}] {} ", pkg_idx + 1, PKGS.len(), PKGS[pkg_idx])
    } else {
        format!("[{:02}/{}] ", pkg_idx + 1, PKGS.len())
    };
    let right_txt = format!(" {:3}% EST {:>5}", pct, est);
    let bar_w = cols.saturating_sub(left_txt.chars().count() + right_txt.chars().count() + 4);

    canvas.draw_text(1, y, &left_txt, accent, Some(bg), true);
    if bar_w >= 8 {
        let bx = 1 + left_txt.chars().count();
        canvas.put_char(bx, y as usize, '[', Rgb::new(72, 92, 122), Some(bg), false);
        let inner = bar_w.saturating_sub(2);
        let exact = prog * inner as f32;
        let full = exact.floor() as usize;
        let partials = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];
        let frac = ((exact - full as f32) * 8.0) as usize;
        for i in 0..inner {
            let (ch, fg) = if i < full {
                ('━', accent.lerp(Rgb::MATRIX_GREEN, i as f32 / inner.max(1) as f32))
            } else if i == full && frac > 0 {
                (partials[frac.min(7)], Rgb::WHITE)
            } else {
                ('─', Rgb::new(36, 46, 68))
            };
            canvas.put_char(bx + 1 + i, y as usize, ch, fg, Some(bg), i <= full);
        }
        canvas.put_char(bx + 1 + inner, y as usize, ']', Rgb::new(72, 92, 122), Some(bg), false);
    }
    canvas.draw_text(
        cols.saturating_sub(right_txt.chars().count() + 1) as isize,
        y,
        &right_txt,
        Rgb::GOLD,
        Some(bg),
        true,
    );
}

/// Detect real OS name & id from `/etc/os-release`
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
        if let Some(p) = pretty {
            return (p, is_fedora);
        }
    }
    ("Linux Workstation".to_string(), false)
}

/// Lush, slightly longer initialization with OS detection + animated tipping-fedora ASCII art!
fn run_init_sequence(stdout: &mut io::Stdout, cols: usize, rows: usize, recording: bool) -> io::Result<()> {
    let (os_name, is_fedora) = detect_os();
    let os_line = format!("OS DETECTED: {}", os_name);
    let steps: Vec<(String, u64)> = vec![
        (os_line, 520),
        ("polyglot code engine: 102 langs (bf..dfy)".to_string(), 380),
        ("noctalia bar-hide / widgets-hide / dnd=off".to_string(), 360),
        ("hyprctl gaps=0 blur=0 opacity=1.0".to_string(), 380),
        ("navier-stokes 64x36 + falling glyph splash".to_string(), 360),
        ("fourier epicycles + chaos attractors armed".to_string(), 340),
        ("kitty -1 perimeter popup pool (no overlap)".to_string(), 360),
        (
            if recording {
                "recorder armed (1920x1080 h264)".to_string()
            } else {
                "recorder skipped (--no-record)".to_string()
            },
            340,
        ),
        ("audio clock locked @ 130.0 BPM // GO!".to_string(), 520),
    ];

    // Tipping-fedora ASCII art frames (hat gently tilts down & tips back with sparkle!)
    const HAT_IDLE: &[&str] = &[
        "          .-''''-.          ",
        "        .'  _  _  '.        ",
        "       /   (f)(o)   \\       ",
        "    __.|____________|.__    ",
        "  .'______[fedora]______'.  ",
        "    '--..__________..--'    ",
        "        \\  ^    ^  /        ",
        "         |  ----  |         ",
        "          \\______/          ",
    ];
    const HAT_TIP: &[&str] = &[
        "             .-''''-.    ✦  ",
        "           .'  _  _  '.     ",
        "          /   (f)(o)   \\    ",
        "       __.|____________|.__ ",
        "     .'______[fedora]_____'.",
        "       '--..__________..--' ",
        "        \\  ^    ~  /  *tip* ",
        "         |  ----  |         ",
        "          \\______/          ",
    ];
    const HAT_TIP2: &[&str] = &[
        "                .-''''-. ✧  ",
        "              .'  _  _  '.  ",
        "             /   (f)(o)   \\ ",
        "          __.|____________|.",
        "        .'______[fedora]___'",
        "       / '--..________..--' ",
        "      | \\  ^    v  /        ",
        "         |  ----  |   m'OS  ",
        "          \\______/          ",
    ];
    const SPINNER: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

    let mut canvas = Canvas::new(cols, rows);
    let mut buf = String::with_capacity(24_576);
    let fedora_blue = Rgb::new(81, 162, 218);
    let left_x = if cols >= 96 && is_fedora { 6isize } else { (cols as isize / 2 - 24).max(2) };
    let art_x = (cols as isize - 32).max(left_x + 48);
    let cy = (rows / 2) as isize - (steps.len() as isize / 2) - 1;
    let total = steps.len();

    for (idx, &(_, wait_ms)) in steps.iter().enumerate() {
        let sub_ticks = (wait_ms / 80).max(2);
        for sub in 0..sub_ticks {
            let tick = idx * 6 + sub as usize;
            canvas.clear(Rgb::new(2, 4, 11));

            // Soft diagonal shimmer starfield
            for s in 0..24 {
                let sx = ((s * 37 + tick * 2) % cols.max(1)) as usize;
                let sy = ((s * 17 + tick / 2) % rows.max(1)) as usize;
                canvas.put_char(sx, sy, if s % 3 == 0 { '·' } else { '˙' }, fedora_blue.scale(0.35), None, false);
            }

            // Sleek frame header
            let title = "╔═══ world.execute(me); ═══╗";
            canvas.draw_text(left_x, cy - 3, title, fedora_blue, None, true);

            for (j, (label, _)) in steps.iter().enumerate().take(idx + 1) {
                let done = j < idx;
                let prefix = if done {
                    "✔ ".to_string()
                } else {
                    format!("{} ", SPINNER[tick % SPINNER.len()])
                };
                let col = if done {
                    if j == 0 { fedora_blue } else { Rgb::MATRIX_GREEN }
                } else {
                    Rgb::GOLD
                };
                canvas.draw_text(left_x, cy + j as isize, &prefix, col, None, true);
                canvas.draw_text(left_x + 2, cy + j as isize, label, if done { Rgb::WHITE.scale(0.85) } else { Rgb::GOLD }, None, !done);
            }

            // Tipping-fedora ASCII art on the right side (shown when Fedora detected!)
            if is_fedora && cols >= 88 && rows >= 18 {
                let hat = match (idx + (sub as usize / 2)) % 4 {
                    0 => HAT_IDLE,
                    1 => HAT_TIP,
                    2 => HAT_TIP2,
                    _ => HAT_TIP,
                };
                let hy = (rows / 2) as isize - 4;
                for (li, ln) in hat.iter().enumerate() {
                    let c = if li <= 5 { fedora_blue.lerp(Rgb::CYAN, li as f32 / 6.0) } else { Rgb::WHITE };
                    canvas.draw_text(art_x, hy + li as isize, ln, c, None, li == 4);
                }
            }

            // Smooth TrueColor gradient progress bar
            let bar_w = (cols.saturating_sub(14)).clamp(20, 56);
            let frac_all = ((idx as f32) + (sub as f32 / sub_ticks as f32)) / total as f32;
            let fill = (frac_all * bar_w as f32).round() as usize;
            let bar_y = cy + total as isize + 2;
            for i in 0..bar_w {
                let fx = i as f32 / bar_w.max(1) as f32;
                let (ch, col) = if i < fill {
                    ('█', fedora_blue.lerp(Rgb::CYAN, fx))
                } else {
                    ('─', Rgb::new(34, 48, 72))
                };
                canvas.put_char((left_x as usize + i).min(cols - 1), bar_y as usize, ch, col, None, i < fill);
            }
            let pct_txt = format!(" {:3}%", (frac_all * 100.0).round() as u32);
            canvas.draw_text(left_x + bar_w as isize, bar_y, &pct_txt, Rgb::CYAN, None, true);

            // Hidden ARG hex memory line (decodes: "MILI LOVE" + 0x0269=617 + 0x0E6B=3691)
            if bar_y + 2 < rows as isize {
                canvas.draw_text(
                    left_x,
                    bar_y + 2,
                    "MEM: 4D 49 4C 49 20 4C 4F 56 45  02 69 0E 6B  ?v=ESx_hy1n7HA",
                    Rgb::new(66, 98, 138),
                    None,
                    false,
                );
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
    Ok(())
}

/// Authentic UEFI / BIOS / GRUB Rescue boot error screen held until Enter, q, Esc, or Ctrl+C!
fn run_boot_error_end_screen(
    stdout: &mut io::Stdout,
    canvas: &mut Canvas,
    subject: &str,
) -> io::Result<()> {
    let mut buf = String::with_capacity(16_384);
    let lines: &[(&str, Rgb, bool)] = &[
        ("American Megatrends BIOS (C) 2016-2026  Rev. 0x0269", Rgb::new(190, 198, 214), true),
        ("CPU : x86_64 Neural Core @ 130.0 BPM   RAM : 16384M OK", Rgb::new(165, 175, 195), false),
        ("NVMe0: /dev/nvme0n1p2  [WIPED BY rm -fr /*]", Rgb::CRIMSON, true),
        ("", Rgb::BLACK, false),
        ("PXE-E61: Media test failure, check cable", Rgb::GOLD, true),
        ("PXE-M0F: Exiting Intel Boot Agent.", Rgb::new(180, 188, 204), false),
        ("error: file '/boot/vmlinuz-linux' not found.", Rgb::WHITE, true),
        ("error: file '/usr/share/locale/fr' not found.", Rgb::new(220, 130, 145), false),
        ("Entering rescue mode...", Rgb::new(170, 180, 200), false),
        ("", Rgb::BLACK, false),
        ("DUMP : 4D 49 4C 49 20 4C 4F 56 45 20 46 41 52 45 57 45 4C 4C", Rgb::CYAN.scale(0.8), false),
        ("HEX  : 0x02690E6B  0x00000727  0x5F3759DF  0xCAFEBABE", Rgb::new(98, 128, 168), false),
        ("META : b64:dGhlX2NhZ2U=   youtu.be/ESx_hy1n7HA", Rgb::new(98, 128, 168), false),
        ("STOP : 0x000000ED  UNMOUNTABLE_BOOT_VOLUME", Rgb::CRIMSON, true),
    ];
    let started = Instant::now();
    loop {
        while event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Resize(nw, nh) => canvas.resize(nw as usize, nh as usize),
                Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                    KeyCode::Enter | KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                    KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(());
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        canvas.clear(Rgb::new(2, 3, 6));
        let start_y = 2isize;
        for (i, &(txt, col, bold)) in lines.iter().enumerate() {
            let y = start_y + i as isize;
            if y >= canvas.rows.saturating_sub(3) as isize {
                break;
            }
            canvas.draw_text(2, y, txt, col, None, bold);
        }
        let cursor_on = (started.elapsed().as_millis() / 420) % 2 == 0;
        let prompt_y = (start_y + lines.len() as isize + 1).min(canvas.rows.saturating_sub(2) as isize);
        let prompt = format!("grub rescue> {}.{}", subject, if cursor_on { "█" } else { " " });
        canvas.draw_text(2, prompt_y, &prompt, Rgb::WHITE, None, true);
        if canvas.rows >= 20 {
            canvas.draw_text(
                2,
                canvas.rows.saturating_sub(1) as isize,
                "[ENTER] REBOOT / EXIT",
                Rgb::new(110, 125, 150),
                None,
                false,
            );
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

    if let Some(ref kind) = cli.popup {
        return popups::run_popup(kind, cli.duration, cli.seed, cli.parent_pid, cli.pid_file);
    }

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

    if cli.setup_voice {
        if let Err(e) = vocoder::setup_piper_voice() {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
        if let Some(p) = vocoder::cache_path() {
            let _ = std::fs::remove_file(&p);
        }
        println!("[world.execute(me);] Rendering 24-band ERB singing vocoder vocals...");
        match vocoder::build_vocoder_cache_if_needed() {
            Some(p) => println!("✔ Singing vocals ready: {}", p.display()),
            None => {
                eprintln!("error: vocoder rendering failed");
                std::process::exit(1);
            }
        }
        return Ok(());
    }

    if let Some(n) = cli.smoke_frames {
        let mut canvas = Canvas::new(100, 32);
        let mut engine = SceneEngine::new(100);
        let mut sandbox = ShellSandbox::new();
        let mut out = String::with_capacity(16384);
        for f in 0..n {
            let ms = (f * 3500) % TRACK_DURATION_MS;
            let cue = cue_at(ms);
            sandbox.update_to(ms);
            engine.update_and_render(&mut canvas, ms, 0.016, f, cue);
            sandbox.render_overlay(&mut canvas, ms);
            render_bottom_glitch_bar(&mut canvas, ms, cue, f);
            out.clear();
            canvas.render_into(&mut out, 0, 0);
        }
        println!("SMOKE_OK frames={} bytes={}", n, out.len());
        return Ok(());
    }

    let mut song_ms: u64 = cli
        .scene
        .and_then(SceneId::from_index)
        .map(scene_start_ms)
        .unwrap_or(0);

    let audio_path = cli.audio.or_else(auto_discover_audio);
    let mut sandbox = ShellSandbox::new();
    let mut recorded_file: Option<PathBuf> = None;

    {
        let _guard = TerminalGuard::enter()?;
        let mut _theme = if !cli.no_desktop_theme {
            Some(ThemeDirector::enter())
        } else {
            None
        };
        let mut _popups = PopupDirector::enter(!cli.no_desktop_theme && !cli.no_popups);
        let mut stdout = io::stdout();

        let (tw, th) = size()?;
        let _recorder = if !cli.no_record && !cli.no_desktop_theme {
            let out_path = cli.record_out.clone().unwrap_or_else(default_record_path);
            let r = ScreenRecorder::start(out_path.clone(), audio_path.as_deref());
            if r.is_some() {
                recorded_file = Some(out_path);
            }
            r
        } else {
            None
        };

        // Run atmospheric initialization sequence BEFORE audio/song begins!
        run_init_sequence(&mut stdout, tw as usize, th as usize, _recorder.is_some())?;

        // Re-read terminal size after Noctalia bar-hide & Hyprland zero-gaps expand the window!
        let (tw, th) = size()?;
        let mut canvas = Canvas::new(tw as usize, th as usize);
        let mut engine = SceneEngine::new(tw as usize);
        let audio = AudioController::init(audio_path.as_deref(), cli.mute, song_ms);

        let fps = cli.fps.clamp(15, 120);
        let frame_dur = Duration::from_secs_f64(1.0 / fps as f64);
        let start_offset_ms = song_ms;
        let mut play_origin = Instant::now();
        let mut last_tick = play_origin;
        let mut frame_idx: u64 = 0;
        let mut frame_buf = String::with_capacity(65_536);

        loop {
            let now = Instant::now();
            let dt_dur = now.saturating_duration_since(last_tick);
            last_tick = now;
            let dt = dt_dur.as_secs_f32().clamp(0.001, 0.05);

            // Silent exit keys only
            while event::poll(Duration::from_millis(0))? {
                match event::read()? {
                    Event::Resize(nw, nh) => {
                        canvas.resize(nw as usize, nh as usize);
                    }
                    Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(());
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }

            if let Some(ams) = audio.audio_time_ms() {
                song_ms = ams;
            } else {
                // Compensate ~120ms for external ffmpeg|pw-play startup buffer so visuals lock tightly to audio!
                let pipe_lag = if audio_path.is_some() && !cli.mute { 120u64 } else { 0u64 };
                song_ms = start_offset_ms + play_origin.elapsed().as_millis().saturating_sub(pipe_lag as u128) as u64;
            }
            if song_ms >= TRACK_DURATION_MS {
                if cli.loop_forever {
                    song_ms = 0;
                    play_origin = Instant::now();
                    audio.jump_to(0);
                    sandbox = ShellSandbox::new();
                } else {
                    break;
                }
            }
            audio.sync_clock(song_ms);
            sandbox.update_to(song_ms);

            let cue = cue_at(song_ms);
            if let Some(ref mut td) = _theme {
                td.update(song_ms, cue.scene, &cli.subject, cue.text);
            }
            _popups.sync_to(song_ms);
            engine.update_and_render(&mut canvas, song_ms, dt, frame_idx, cue);
            sandbox.render_overlay(&mut canvas, song_ms);
            notif_ui::render_custom_notification(&mut canvas, song_ms);
            render_bottom_glitch_bar(&mut canvas, song_ms, cue, frame_idx);

            frame_buf.clear();
            frame_buf.push_str("\x1b[?2026h");
            canvas.render_into(&mut frame_buf, 0, 0);
            frame_buf.push_str("\x1b[?2026l");

            stdout.write_all(frame_buf.as_bytes())?;
            stdout.flush()?;

            frame_idx = frame_idx.wrapping_add(1);
            let elapsed = now.elapsed();
            if elapsed < frame_dur {
                std::thread::sleep(frame_dur - elapsed);
            }
        }
        let _ = run_boot_error_end_screen(&mut stdout, &mut canvas, &cli.subject);
    }

    // Free-shell trace after rm -rf /* wipes the OS
    println!("rm: cannot stat '/boot/vmlinuz-linux': No such file or directory");
    println!("Operating System Not Found.");
    println!("{}.", cli.subject);
    if let Some(ref rec) = recorded_file {
        println!("[recorded] {}", rec.display());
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
    fn story_progress_monotonic_and_bounds() {
        assert!((story_progress(0) - 0.0).abs() < 1e-4);
        assert!((story_progress(TRACK_DURATION_MS) - 1.0).abs() < 1e-4);
        let mut prev = 0.0f32;
        for ms in (0..=TRACK_DURATION_MS).step_by(500) {
            let p = story_progress(ms);
            assert!(p >= prev - 1e-6, "non-monotonic at {}ms: {} < {}", ms, p, prev);
            prev = p;
        }
    }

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
        for (frame, ms) in (0..=TRACK_DURATION_MS).step_by(1_500).enumerate() {
            let cue = cue_at(ms);
            engine.update_and_render(&mut canvas, ms, 0.016, frame as u64, cue);
            sandbox.render_overlay(&mut canvas, ms);
            out.clear();
            canvas.render_into(&mut out, 0, 0);
            assert!(!out.is_empty());
        }
    }

    #[test]
    fn code_pane_hides_on_cameos_and_world_execute_readable() {
        assert_eq!(ShellSandbox::pane_width(140, 68_500), 0); // Bad Apple!! ("run the execution")
        assert!(ShellSandbox::pane_width(140, 92_000) > 0); // Rick Astley lives in subshell popup!
        assert!(ShellSandbox::pane_width(140, 170_000) > 0); // Code pane stays for "have you back"
        assert_eq!(ShellSandbox::pane_width(140, 207_000), 0); // Halt CRT
        assert!(ShellSandbox::pane_width(140, 18_000) > 0);

        for (cols, rows) in [(100usize, 28usize), (160usize, 44usize)] {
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
                    if ch == 'm' || ch == 'H' {
                        in_esc = false;
                    }
                } else {
                    plain.push(ch);
                }
            }
            assert!(
                plain.contains("exe.java"),
                "missing code editor tab at {}x{}",
                cols,
                rows
            );
            assert!(
                plain.contains("world.execute(me);"),
                "world.execute(me); obscured or missing at {}x{}",
                cols,
                rows
            );
        }
    }
}
