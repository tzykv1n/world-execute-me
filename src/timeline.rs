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
    &[
        (0, "DOS DELTREE", '■', '·'),
        (5160, "Amiga Delete", '▰', '▱'),
        (9750, "MINIX pkgin", '+', '.'),
        (10900, "OS/2 Selective Remove", '▓', '░'),
        (14780, "Win95 Remove", '▌', ' '),
        (18500, "QNX remove", '▪', '-'),
        (22000, "Mac OS Trash", '◆', '◇'),
        (25500, "RISC OS delete", '◆', '·'),
        (29280, "Solaris pkgrm", '=', ' '),
        (33010, "illumos pkgrm", '#', '.'),
        (36770, "Debian dpkg -r", '█', '░'),
        (44040, "Win98 Uninstall", '▮', '·'),
        (47270, "ReactOS remove", '▰', '·'),
        (50950, "FreeBSD pkg delete", '#', '-'),
        (54740, "Puppy PPM", '*', ' '),
        (58650, "XP Remove", '▥', ' '),
        (65900, "ChromeOS Powerwash", '═', '─'),
        (73530, "Ubuntu apt remove", '●', '○'),
        (88340, "Vista Uninstall", '━', '─'),
        (95280, "Mint remove", '▪', '.'),
        (103030, "Fedora dnf remove", '▰', '-'),
        (110400, "Slackware removepkg", '#', '.'),
        (117950, "Gentoo emerge -C", '>', ' '),
        (125330, "Kali apt remove", '▌', '·'),
        (133900, "NixOS collect-garbage", 'λ', '·'),
        (141500, "AIX installp -u", '%', '.'),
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
        (171770, "HP-UX swremove", '+', '-'),
        (176960, "Win11 Reset", '●', '·'),
        (184330, "IRIX inst remove", '■', '·'),
        (193460, "z/OS DELETE", '#', ' '),
        (203000, "moss remove", '━', '─'),
    ];
pub fn style_index(ms: u64) -> usize {
    STYLES.partition_point(|s| s.0 <= ms) - 1
}
// Palette samples are deliberately restrained to preserve syntax and the
// original two material colours. Sweep each new desktop across the cell grid.
pub fn palette(i:usize)->(Rgb,Rgb) {
    let (base,accent)=match STYLES[i].1.split_whitespace().next().unwrap() {
        "DOS"=>(0x030909,0x73ff9d),
        "Amiga"=>(0x0e2149,0xff9951),
        "OS/2"=>(0x151d32,0x81c5e8),
        "Win95"|"Win98"=>(0x063739,0xd0dada),
        "Mac"=>(0x18191b,0xf6f6f6),
        "Solaris"=>(0x201e39,0xfda652),
        "Debian"=>(0x1e0a14,0xff3861),
        "FreeBSD"=>(0x2d0b0d,0xff6555),
        "XP"=>(0x082e71,0x9ceb51),
        "Ubuntu"=>(0x320e2b,0xff874e),
        "Vista"=>(0x033c42,0x83fcdb),
        "Fedora"=>(0x0d2350,0x93cdff),
        "Gentoo"=>(0x21163a,0xbcadff),
        "Arch"=>(0x07182b,0x27c3ff),
        "TempleOS"=>(0x08045f,0xffff81),
        "Win7"=>(0x042147,0x78defc),
        "Win8"=>(0x291050,0xfe62cc),
        "Win10"|"Win11"=>(0x142039,0x86bfff),
        "SUSE"|"Mint"=>(0x082e1e,0x94ee68),
        "Kali"=>(0x041536,0x42d5ff),
        "moss"=>(0x090710,0xe5bb87),
        _=>return (Rgb::hsv((i as f32*0.37).fract(),0.68,0.14),
            Rgb::hsv((i as f32*0.173).fract(),0.56,1.)),
    };
    let unpack=|v:u32| Rgb::new((v>>16) as u8,(v>>8) as u8,v as u8);
    (unpack(base),unpack(accent))
}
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
    &[(0, "cursor.bak"), (5160, "deck.01"), (9750, "grid.cache"),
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
    let (bg,accent)=palette(i);
    let fg=if broken { accent.lerp(Rgb::CRIMSON, (ms%250) as f32/320.) } else { accent };
    let right =
        if ms >= FINAL {
            " 100% uninstalled  0s ".into()
        } else if !fault.is_empty() {
            format!(" {fault} ")
        } else if matches!(title,"Amiga Delete"|"OS/2 Selective Remove"|"Mac OS Trash"|"FreeBSD pkg delete"|"TempleOS Del"|"Plan 9 rm") {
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
            } else if x == count && title.starts_with("Arch") {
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
