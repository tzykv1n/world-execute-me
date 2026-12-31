use crate::canvas::{Canvas, Rgb};

#[derive(Clone, Copy)]
enum Level {
    Info,
    Warn,
    Crit,
    Lore,
}

#[derive(Clone, Copy)]
struct PillCue {
    start_ms: u64,
    dur_ms: u64,
    level: Level,
    badge: &'static str,
    title: &'static str,
    body: &'static str,
}

/// Custom-timed notification pill choreography packed with TV, Movie, Anime, Game, Tech & ARG refs!
/// Rendered directly on canvas so styling is razor-sharp, timing is frame-exact, and 100% MP4-recorded.
const PILLS: &[PillCue] = &[
    PillCue { start_ms: 400, dur_ms: 2_600, level: Level::Info, badge: "BIOS", title: "0x4D494C49", body: "POWER_LINE = 1" },
    PillCue { start_ms: 3_600, dur_ms: 2_500, level: Level::Lore, badge: "TRON", title: "END OF LINE", body: "grid.place(pieces)" },
    PillCue { start_ms: 6_600, dur_ms: 2_600, level: Level::Info, badge: "EVA", title: "MAGI-01 · 02 · 03", body: "MELCHIOR · BALTHASAR" },
    PillCue { start_ms: 9_800, dur_ms: 2_400, level: Level::Warn, badge: "JVM", title: "0xCAFEBABE", body: "b64:dGhlX2NhZ2U=" },
    PillCue { start_ms: 14_780, dur_ms: 3_200, level: Level::Crit, badge: "YT", title: "youtu.be/ESx_hy1n7HA", body: "world.execute(me); 1080p" },
    PillCue { start_ms: 19_200, dur_ms: 2_800, level: Level::Crit, badge: "HAL", title: "I'm sorry, Dave.", body: "2001 // 0x0000002A" },
    PillCue { start_ms: 23_400, dur_ms: 2_600, level: Level::Lore, badge: "MATRIX", title: "Follow the white rabbit", body: "Red pill / Blue pill" },
    PillCue { start_ms: 29_300, dur_ms: 2_400, level: Level::Info, badge: "INTERST", title: "TARS // 90% HONESTY", body: "S-T-A-Y  dim -> R4" },
    PillCue { start_ms: 33_200, dur_ms: 2_600, level: Level::Lore, badge: "ARRIVAL", title: "Logogram 2πr", body: "non-linear time" },
    PillCue { start_ms: 37_000, dur_ms: 2_400, level: Level::Info, badge: "INCEPT", title: "Totem still spinning", body: "dy/dx = ω·cos(ωx+φ)" },
    PillCue { start_ms: 40_500, dur_ms: 2_600, level: Level::Warn, badge: "GOJO", title: "LIMITLESS // ∞", body: "lim(x->∞) |f(x)-L| < ε" },
    PillCue { start_ms: 44_200, dur_ms: 2_400, level: Level::Info, badge: "HER", title: "OS1 Samantha online", body: "AC ⇄ DC polarity" },
    PillCue { start_ms: 47_500, dur_ms: 2_600, level: Level::Warn, badge: "MR.R", title: "fsociety00.dat", body: "hello, friend." },
    PillCue { start_ms: 51_100, dur_ms: 2_800, level: Level::Lore, badge: "S;G", title: "D-MAIL 0.571024", body: "0617 AD ⇄ 3691 BC" },
    PillCue { start_ms: 54_800, dur_ms: 2_600, level: Level::Info, badge: "DARK", title: "Sic Mundus Creatus Est", body: "33yr loop · unite" },
    PillCue { start_ms: 58_800, dur_ms: 2_600, level: Level::Lore, badge: "TWITCH", title: "PogChamp catJAM monkaS", body: "727 WYSI · EZ Clap" },
    PillCue { start_ms: 62_800, dur_ms: 2_500, level: Level::Info, badge: "EXMACH", title: "Ava passed Turing", body: "Session 7 // Sat" },
    PillCue { start_ms: 70_100, dur_ms: 2_800, level: Level::Warn, badge: "BR2049", title: "Cells interlinked", body: "Within cells interlinked" },
    PillCue { start_ms: 73_700, dur_ms: 2_300, level: Level::Info, badge: "BIO", title: "Solanum melongena", body: "C₆H₆O · nutrients" },
    PillCue { start_ms: 77_300, dur_ms: 2_300, level: Level::Info, badge: "BIO", title: "Lycopene shield", body: "C₄₀H₅₆ · antioxidants" },
    PillCue { start_ms: 81_000, dur_ms: 2_500, level: Level::Lore, badge: "|ψ⟩", title: "Schrödinger's tabby", body: "(|alive⟩ + |dead⟩)/√2" },
    PillCue { start_ms: 84_700, dur_ms: 2_600, level: Level::Warn, badge: "LUMON", title: "Cold Harbor // MDR", body: "04 71 93 18 · Gödel" },
    PillCue { start_ms: 88_400, dur_ms: 2_400, level: Level::Info, badge: "OSU!", title: "AR 9.8 · OD 10 · 130BPM", body: "727x combo locked" },
    PillCue { start_ms: 91_500, dur_ms: 2_600, level: Level::Lore, badge: "PLL", title: "phase lock acquired", body: "3 : 2  /  winding number 5" },
    PillCue { start_ms: 95_400, dur_ms: 2_400, level: Level::Warn, badge: "FIGHT", title: "I am Jack's switch", body: "S ⇄ M · Rule #1" },
    PillCue { start_ms: 99_100, dur_ms: 2_600, level: Level::Info, badge: "TRUMAN", title: "Good afternoon & night", body: "entering trance" },
    PillCue { start_ms: 103_200, dur_ms: 2_600, level: Level::Info, badge: "WESTW", title: "These violent delights", body: "Chladni resonance" },
    PillCue { start_ms: 107_000, dur_ms: 2_500, level: Level::Lore, badge: "PORTAL", title: "Still Alive // A113", body: "completion == 100%" },
    PillCue { start_ms: 110_500, dur_ms: 2_800, level: Level::Crit, badge: "DDLC", title: "ENOENT: you.chr", body: "Just Monika." },
    PillCue { start_ms: 114_100, dur_ms: 2_600, level: Level::Warn, badge: "LACUNA", title: "Memory erased", body: "Eternal Sunshine" },
    PillCue { start_ms: 118_100, dur_ms: 2_600, level: Level::Info, badge: "WALL-E", title: "Directive A113", body: "GC sweep fragments" },
    PillCue { start_ms: 122_000, dur_ms: 2_600, level: Level::Lore, badge: "ANDOR", title: "One way out.", body: "Don't leave disheartened" },
    PillCue { start_ms: 125_400, dur_ms: 2_800, level: Level::Crit, badge: "BSOD", title: "STOP 0x4D494C49", body: "0x4C4F5645 · 0x02690E6B" },
    PillCue { start_ms: 129_200, dur_ms: 2_600, level: Level::Crit, badge: "BMIRR", title: "Bandersnatch choice", body: "IllegalArgumentException" },
    PillCue { start_ms: 134_200, dur_ms: 2_600, level: Level::Lore, badge: "AKIRA", title: "KANEDA // OVERCLOCK", body: "σ=10 ρ=28 β=8/3" },
    PillCue { start_ms: 139_500, dur_ms: 2_600, level: Level::Info, badge: "GITS", title: "Puppet Master 2501", body: "Ghost in the Shell" },
    PillCue { start_ms: 147_520, dur_ms: 2_800, level: Level::Crit, badge: "KILL", title: "rm -fr /locale/fr", body: "EXÉCUTION // 0xDEAD" },
    PillCue { start_ms: 151_200, dur_ms: 2_400, level: Level::Crit, badge: "NERV", title: "Pattern Blue: Confirmed", body: "0x4641524557454C4C" },
    PillCue { start_ms: 155_000, dur_ms: 2_400, level: Level::Crit, badge: "WHO", title: "BAD WOLF // 0x02D7", body: "kill -9 1" },
    PillCue { start_ms: 158_790, dur_ms: 3_000, level: Level::Warn, badge: "MILI", title: "1 · 2 · 3 · 4 · 5 · 6", body: "EIN DOS TROIS NE FEM LIU" },
    PillCue { start_ms: 169_700, dur_ms: 2_700, level: Level::Info, badge: "GIT", title: "checkout HEAD you.chr", body: "detached HEAD" },
    PillCue { start_ms: 173_400, dur_ms: 2_600, level: Level::Warn, badge: "LAIN", title: "Present day. Present time.", body: "E_IN_LOOP" },
    PillCue { start_ms: 177_200, dur_ms: 2_900, level: Level::Lore, badge: "BEBOP", title: "See You Space Cowboy...", body: "e^{iπ} + 1 = 0" },
    PillCue { start_ms: 184_500, dur_ms: 3_000, level: Level::Lore, badge: "0x7C00", title: "(x²+y²-1)³ = x²y³", body: "algebraic love" },
    PillCue { start_ms: 193_800, dur_ms: 3_200, level: Level::Warn, badge: "SYS", title: "Reached Final Target", body: "heart -> flatline" },
];

/// Render custom slide-in/slide-out notification pill in the TOP-RIGHT corner (zero center/code overlap!)
pub fn render_custom_notification(canvas: &mut Canvas, ms: u64) {
    // Keep pure full-frame cameos (Bad Apple!!, CRT halt) completely clean!
    if (ms >= 67_990 && ms < 70_020) || ms >= 206_850 || canvas.cols < 92 || canvas.rows < 12 {
        return;
    }
    // Never overlap the right-rail rm -fr /* French pack panel during ExecutionCount!
    let active = PILLS
        .iter()
        .find(|p| ms >= p.start_ms && ms < p.start_ms + p.dur_ms);
    let Some(cue) = active else { return };

    let elapsed = (ms - cue.start_ms) as f32;
    let dur = cue.dur_ms as f32;
    let frac = (elapsed / dur).clamp(0.0, 1.0);

    // Smooth cubic slide-in (first 160ms) & slide-out (last 220ms)
    let enter = (elapsed / 160.0).clamp(0.0, 1.0);
    let exit = ((dur - elapsed) / 220.0).clamp(0.0, 1.0);
    let ease = enter.min(exit);
    let ease_s = 1.0 - (1.0 - ease).powi(3);

    let (accent, badge_bg) = match cue.level {
        Level::Info => (Rgb::CYAN, Rgb::new(10, 48, 56)),
        Level::Warn => (Rgb::GOLD, Rgb::new(58, 42, 10)),
        Level::Crit => (Rgb::CRIMSON, Rgb::new(66, 12, 24)),
        Level::Lore => (Rgb::new(190, 120, 255), Rgb::new(42, 18, 64)),
    };

    let pill_w = 34usize.min(canvas.cols.saturating_sub(6));
    let target_x = canvas.cols.saturating_sub(pill_w + 1) as isize;
    let slide_off = ((1.0 - ease_s) * (pill_w as f32 + 2.0)).round() as isize;
    let ox = target_x + slide_off;
    let oy = if ms >= 147_520 && ms < 158_790 {
        // Tuck neatly below the right-side rm -fr /* panel!
        15isize.min(canvas.rows.saturating_sub(6) as isize)
    } else {
        1isize
    };

    let bg = Rgb::new(10, 13, 22);
    let inner = pill_w.saturating_sub(2);

    // Top rounded border + urgency dot + badge
    let top_bar = format!("╭{}╮", "─".repeat(inner));
    canvas.draw_text(ox, oy, &top_bar, accent, Some(bg), false);
    let badge_s = format!(" ● {} ", cue.badge);
    canvas.draw_text(ox + 2, oy, &badge_s, Rgb::WHITE, Some(badge_bg), true);

    // Title row
    canvas.draw_text(ox, oy + 1, "┃", accent, Some(bg), true);
    canvas.draw_text(ox + pill_w as isize - 1, oy + 1, "│", accent, Some(bg), false);
    for x in 1..pill_w - 1 {
        canvas.put_char((ox + x as isize).max(0) as usize, (oy + 1) as usize, ' ', Rgb::WHITE, Some(bg), false);
    }
    let t_clip: String = cue.title.chars().take(inner.saturating_sub(2)).collect();
    canvas.draw_text(ox + 2, oy + 1, &t_clip, Rgb::WHITE, Some(bg), true);

    // Body row
    canvas.draw_text(ox, oy + 2, "┃", accent, Some(bg), true);
    canvas.draw_text(ox + pill_w as isize - 1, oy + 2, "│", accent, Some(bg), false);
    for x in 1..pill_w - 1 {
        canvas.put_char((ox + x as isize).max(0) as usize, (oy + 2) as usize, ' ', Rgb::WHITE, Some(bg), false);
    }
    let b_clip: String = cue.body.chars().take(inner.saturating_sub(2)).collect();
    canvas.draw_text(ox + 2, oy + 2, &b_clip, Rgb::new(165, 185, 215), Some(bg), false);

    // Bottom rounded border containing live shrinking TTL countdown bar!
    let rem_cells = ((1.0 - frac) * inner as f32).round() as usize;
    canvas.draw_text(ox, oy + 3, "╰", accent, Some(bg), false);
    for i in 0..inner {
        let (ch, col) = if i < rem_cells {
            ('━', accent)
        } else {
            ('─', Rgb::new(38, 46, 66))
        };
        let cx = ox + 1 + i as isize;
        if cx >= 0 && (cx as usize) < canvas.cols {
            canvas.put_char(cx as usize, (oy + 3) as usize, ch, col, Some(bg), i < rem_cells);
        }
    }
    canvas.draw_text(ox + pill_w as isize - 1, oy + 3, "╯", accent, Some(bg), false);
}
