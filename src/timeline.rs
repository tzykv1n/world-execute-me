use crate::canvas::{Canvas, Rgb};
pub const FINAL: u64 = 205560;
pub const CRT: u64 = 206850;
pub const FAILURE: u64 = 208100;
pub const RESCUE: u64 = FAILURE + 5000;
pub fn ease(x: f32) -> f32 { let t = x.clamp(0., 1.); t * t * (3. - 2. * t) }
pub fn ramp(ms: u64, a: u64, b: u64) -> f32 {
    ease(ms.saturating_sub(a) as f32 / (b - a) as f32)
}
pub fn intensity(ms: u64) -> f32 {
    let knots =
        [(0, 5), (1330, 10), (5160, 15), (10900, 25), (29280, 30),
                (44040, 40), (49110, 55), (56790, 45), (73530, 60),
                (99000, 74), (110400, 48), (133900, 76), (147520, 85),
                (158790, 100), (176960, 63), (193460, 42), (FINAL, 100),
                (CRT, 100), (FAILURE, 0)];
    for k in knots.windows(2) {
        let [(a, x), (b, y)] = [k[0], k[1]];
        if ms < b {
            return (x as f32 + (y - x) as f32 * ramp(ms, a, b)) * 0.01
        }
    }
    0.
}
// Each entry is a single visit. Theme changes are tied to cue boundaries.
pub const STYLES: &[(u64, &str, char, char)] =
    &[(0, "DOS DELTREE", '■', '·'), (5160, "Amiga Delete", '▰', '▱'),
                (10900, "OS/2 Selective Remove", '▓', '░'),
                (14780, "Win95 Remove", '▌', ' '),
                (22000, "Mac OS Trash", '◆', '◇'),
                (29280, "Solaris pkgrm", '=', ' '),
                (36770, "Debian dpkg -r", '█', '░'),
                (44040, "Win98 Uninstall", '▮', '·'),
                (50950, "FreeBSD pkg delete", '#', '-'),
                (58650, "XP Remove", '▥', ' '),
                (73530, "Ubuntu apt remove", '●', '○'),
                (88340, "Vista Uninstall", '━', '─'),
                (103030, "Fedora dnf remove", '▰', '-'),
                (110400, "Slackware removepkg", '#', '.'),
                (117950, "Gentoo emerge -C", '>', ' '),
                (133900, "NixOS collect-garbage", 'λ', '·'),
                (147520, "Arch pacman -R", '·', '•'),
                (148590, "Haiku pkgman uninstall", '▣', '□'),
                (149780, "TempleOS Del", '+', '.'),
                (150640, "Win7 Uninstall", '▊', '░'),
                (151530, "OpenBSD pkg_delete", '*', '-'),
                (152430, "NeXT Destroy", '▪', ' '),
                (153320, "Win8 Remove", '•', ' '),
                (154310, "Plan 9 rm", '=', '.'),
                (155200, "Alpine apk del", '#', ' '),
                (156180, "NetBSD pkg_delete", '|', '.'),
                (157120, "BeOS Trash", '◼', '·'),
                (158020, "Win10 Remove", '━', ' '),
                (158790, "Android pm uninstall", '»', ' '),
                (161510, "Void xbps-remove", '✕', '·'),
                (169610, "SUSE zypper rm", '▌', '░'),
                (176960, "Win11 Reset", '●', '·'),
                (193460, "moss remove", '━', '─')];
// Progress measures weighted work, not the number of paths.
pub fn story_progress(ms: u64) -> f32 {
    let knots =
        [(0, 0.), (14780, 0.025), (29280, 0.16), (44040, 0.22), (58650, 0.31),
                (67990, 0.345), (70020, 0.345), (88340, 0.41), (103030, 0.48),
                (110400, 0.49), (117950, 0.49), (133900, 0.57),
                (147520, 0.61), (158790, 0.88), (176960, 0.93),
                (193460, 0.955), (FINAL, 1.)];
    for pair in knots.windows(2) {
        let (a, x) = pair[0];
        let (b, y) = pair[1];
        if ms < b { return (x + (y - x) * ramp(ms, a, b)).min(0.99999) }
    }
    1.
}
pub const PACKAGES: &[(u64, &str)] =
    &[(0, "cursor.bak"), (5160, "cube.undo"), (9750, "grid.cache"),
                (14780, "temp/manifest"), (22000, "demo.avi"),
                (29280, "tooltips"), (36770, "plotter"),
                (44040, "mesh-editor"), (50950, "old-drivers"),
                (58650, "java-vm"), (73530, "libpulse-dev"),
                (88340, "lua-runtime"), (103030, "rhythm.so"),
                (110400, "you.chr"), (117950, "libtrust"),
                (133900, "libproof"), (147520, "fr_FR"), (148590, "left-pad"),
                (149780, "libGL"), (152430, "libneural"),
                (155200, "starfield"), (158790, "tau"), (161510, "gravity"),
                (169610, "time.service"), (176960, "causality"),
                (187970, "memory"), (193460, "consciousness"),
                (203000, "reality")];
pub fn package(ms: u64) -> &'static str {
    PACKAGES[PACKAGES.partition_point(|a| a.0 <= ms) - 1].1
}
pub fn purge(ms: u64) -> Option<&'static str> {
    match ms {
        40360..44040 => Some("dpkg: Purging configuration files for plotter"),
        80930..88340 =>
            Some("apt: Purging configuration files for libpulse-dev"),
        _ => None,
    }
}
pub fn uninstall(c: &mut Canvas, ms: u64, p: f32, eta: &str) {
    let package = package(ms);
    let i = STYLES.partition_point(|s| s.0 <= ms) - 1;
    let (_, title, full, empty) = STYLES[i];
    let broken = (147520..176960).contains(&ms);
    let fault =
        match ms {
            85000..85500 => "checksum?",
            110400..111800 => "WAIT",
            128420..129600 => "libme conflict",
            147520..148590 => "fr_FR",
            148590..176960 =>
                ["NaN", "-1y", "SIGTERM", "0/0", "ELOOP", "rollback",
                            "2^63 s", "lib?u"][i % 8],
            _ => "",
        };
    let fg =
        if broken {
            Rgb::CRIMSON.lerp(Rgb::GOLD, (ms % 250) as f32 / 250.)
        } else { Rgb::hsv((i as f32 * 0.173 + 0.37).fract(), 0.61, 1.) };
    let bg =
        match i {
            0 | 3 | 6 | 7 => Rgb::new(5, 21, 95),
            1 | 4 | 9 => Rgb::new(47, 55, 74),
            _ => Rgb::new(5, 8, 15),
        };
    let right =
        if ms >= FINAL {
            " 100% uninstalled  0s ".into()
        } else if !fault.is_empty() {
            format!(" {fault} ")
        } else if matches!(i,1|2|4|8|18|23) {
            String::new()
        } else { format!(" {:3}%  {} ",(100.*p).floor()as usize,eta) };
    let left =
        if let Some(purge) = purge(ms) {
            format!(" {purge} ")
        } else if ms < 5160 {
            format!(" {title} / Uninstalling {package} ")
        } else { format!(" {title} / {package} ") };
    let w = c.cols.saturating_sub(left.chars().count() + right.len());
    let y = c.rows - 1;
    let count = (p * w as f32) as usize;
    c.draw_text(0, y as isize, &left, fg, Some(bg), true);
    for x in 0..w {
        let ch =
            if broken && (x as u64 * 13 + ms / 45) % 17 == 0 {
                '?'
            } else if x == count && i == 16 {
                'C'
            } else if x < count { full } else { empty };
        c.put_char(left.chars().count() + x, y, ch,
            if x < count {
                fg.lerp(Rgb::WHITE, 0.3 * x as f32 / w as f32)
            } else { fg.scale(0.4) }, Some(bg), false)
    }
    c.draw_text((c.cols - right.len()) as isize, y as isize, &right,
        Rgb::GOLD, Some(bg), true)
}
