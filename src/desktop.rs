// Only the terminal that owns this process may enter compositor fullscreen.
// Hide Noctalia, zero Hyprland gaps/borders/shadows and Kitty padding/opacity
// (when socket-only remote control is available), persist a recovery snapshot
// for SIGKILL, and restore every change on drop.
use crate::canvas::Rgb;
use std::{path::PathBuf, process::Command};

fn ctl(args: &[&str]) -> Option<String> {
    let r = Command::new("hyprctl").args(args).output().ok()?;
    if !r.status.success() { return None }
    String::from_utf8(r.stdout).ok()
}
fn noctalia(args: &[&str]) -> Option<String> {
    let r = Command::new("noctalia").args(args).output().ok()?;
    if !r.status.success() { return None }
    String::from_utf8(r.stdout).ok()
}
fn kitten_at(sock: &str, win_id: &str, args: &[&str]) -> bool {
    let mut cmd = Command::new("kitten");
    cmd.arg("@");
    if !sock.is_empty() { cmd.args(["--to", sock]); }
    cmd.arg(args[0]);
    if !win_id.is_empty() { cmd.args(["--match", &format!("id:{win_id}")]); }
    cmd.args(&args[1..]);
    cmd.output().is_ok_and(|r| r.status.success())
}
fn find_kitty_target() -> Option<(String, String)> {
    let win_id = std::env::var("KITTY_WINDOW_ID").ok()?;
    if win_id.is_empty() || !win_id.bytes().all(|b| b.is_ascii_digit()) { return None }
    if let Ok(sock) = std::env::var("KITTY_LISTEN_ON") && !sock.is_empty() {
        return Some((sock, win_id));
    }
    if let (Ok(run), Ok(pid)) = (std::env::var("XDG_RUNTIME_DIR"), std::env::var("KITTY_PID")) {
        let p = PathBuf::from(run).join(format!("kitty-{pid}"));
        if p.exists() {
            return Some((format!("unix:{}", p.display()), win_id));
        }
    }
    None
}
fn bar_visible(status_json: &str) -> bool {
    let compact: String = status_json.chars().filter(|c| !c.is_whitespace()).collect();
    compact.contains("\"barVisible\":true")
}
fn parse_border(out: &str) -> Option<String> {
    let data = out.lines().find_map(|l| l.trim().strip_prefix("gradient data:"))?.trim();
    let hex = data.split_whitespace().next()?;
    if hex.len() == 8 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        // Hyprland reports ARGB hex (`aarrggbb`); keyword expects `rgba(rrggbbaa)`.
        return Some(format!("rgba({}{})", &hex[2..8], &hex[0..2]));
    }
    None
}
fn parse_int(out: &str) -> Option<i32> {
    out.lines().find_map(|l| l.trim().strip_prefix("int:")).and_then(|v| v.trim().parse().ok())
}
fn parse_bool(out: &str) -> Option<bool> {
    match out.lines().find_map(|l| l.trim().strip_prefix("bool:"))?.trim() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}
fn parse_gap(out: &str) -> Option<String> {
    let raw = out.lines().find_map(|l| l.trim().strip_prefix("css gap data:"))?.trim();
    let nums: Vec<&str> = raw.split_whitespace().collect();
    if nums.len() == 4 && nums.iter().all(|n| n.bytes().all(|b| b.is_ascii_digit())) {
        return Some(nums.join(" "));
    }
    if nums.len() == 1 && nums[0].bytes().all(|b| b.is_ascii_digit()) {
        return Some(nums[0].to_string());
    }
    None
}
fn state_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
    Some(base.join("world-execute-me").join("desktop.bak"))
}
fn active() -> Option<(String,u32,u8,u8)> {
    let s = ctl(&["activewindow"])?;
    let id = s.strip_prefix("Window ")?.split_whitespace().next()?.trim_start_matches("0x");
    if id.is_empty() || !id.bytes().all(|x| x.is_ascii_hexdigit()) { return None }
    let field = |k:&str| s.lines().find_map(|l|l.trim().strip_prefix(k)).map(str::trim);
    Some((format!("address:0x{id}"),field("pid:")?.parse().ok()?,
        field("fullscreen:")?.parse().ok()?,field("fullscreenClient:")?.parse().ok()?))
}
fn owns(pid:u32) -> bool {
    let mut p=std::process::id();
    while p>1 {
        if p==pid { return true }
        let Ok(stat)=std::fs::read_to_string(format!("/proc/{p}/status")) else {break};
        p=stat.lines().find_map(|l|l.strip_prefix("PPid:")?.trim().parse().ok()).unwrap_or(0);
    }
    false
}
#[derive(Default)]
struct Saved {
    window: Option<(String,u32,u8,u8)>,
    hid_bar: bool,
    bar_name: String,
    border: Option<String>,
    border_size: Option<i32>,
    gaps_in: Option<String>,
    gaps_out: Option<String>,
    rounding: Option<i32>,
    shadow: Option<bool>,
    kitty_sock: Option<String>,
    kitty_win: Option<String>,
    kitty_spacing: bool,
    kitty_opacity: bool,
}
impl Saved {
    fn has_any(&self) -> bool {
        self.window.is_some() || self.hid_bar || self.border.is_some()
            || self.gaps_in.is_some() || self.gaps_out.is_some()
            || self.border_size.is_some() || self.rounding.is_some()
            || self.shadow.is_some() || self.kitty_spacing || self.kitty_opacity
    }
    fn serialize(&self) -> String {
        let mut s = String::new();
        if let Some((id,pid,a,b)) = &self.window {
            s.push_str(&format!("window={id} {pid} {a} {b}\n"));
        }
        if self.hid_bar { s.push_str(&format!("bar={}\n", self.bar_name)); }
        if let Some(v) = &self.border { s.push_str(&format!("border={v}\n")); }
        if let Some(v) = self.border_size { s.push_str(&format!("border_size={v}\n")); }
        if let Some(v) = &self.gaps_in { s.push_str(&format!("gaps_in={v}\n")); }
        if let Some(v) = &self.gaps_out { s.push_str(&format!("gaps_out={v}\n")); }
        if let Some(v) = self.rounding { s.push_str(&format!("rounding={v}\n")); }
        if let Some(v) = self.shadow { s.push_str(&format!("shadow={v}\n")); }
        if let Some(v) = &self.kitty_sock { s.push_str(&format!("kitty_sock={v}\n")); }
        if let Some(v) = &self.kitty_win { s.push_str(&format!("kitty_win={v}\n")); }
        if self.kitty_spacing { s.push_str("kitty_spacing=1\n"); }
        if self.kitty_opacity { s.push_str("kitty_opacity=1\n"); }
        s
    }
    fn parse(raw: &str) -> Self {
        let mut out = Self::default();
        for line in raw.lines() {
            let Some((k,v)) = line.split_once('=') else { continue };
            match k {
                "window" => {
                    let parts: Vec<&str> = v.split_whitespace().collect();
                    if parts.len() == 4 && let (Ok(pid),Ok(a),Ok(b)) =
                        (parts[1].parse(), parts[2].parse(), parts[3].parse()) {
                        out.window = Some((parts[0].into(), pid, a, b));
                    }
                }
                "bar" => { out.hid_bar = true; out.bar_name = v.into(); }
                "border" => out.border = Some(v.into()),
                "border_size" => out.border_size = v.parse().ok(),
                "gaps_in" => out.gaps_in = Some(v.into()),
                "gaps_out" => out.gaps_out = Some(v.into()),
                "rounding" => out.rounding = v.parse().ok(),
                "shadow" => out.shadow = v.parse().ok(),
                "kitty_sock" => out.kitty_sock = Some(v.into()),
                "kitty_win" => out.kitty_win = Some(v.into()),
                "kitty_spacing" => out.kitty_spacing = v == "1",
                "kitty_opacity" => out.kitty_opacity = v == "1",
                _ => {}
            }
        }
        out
    }
    fn save(&self) {
        let Some(p) = state_path() else { return };
        if let Some(dir) = p.parent() { let _ = std::fs::create_dir_all(dir); }
        let _ = std::fs::write(p, self.serialize());
    }
    fn load() -> Option<Self> {
        let raw = std::fs::read_to_string(state_path()?).ok()?;
        Some(Self::parse(&raw))
    }
    fn restore(&self, check_owner: bool) {
        if let (Some(sock), Some(win)) = (&self.kitty_sock, &self.kitty_win) {
            if self.kitty_spacing {
                kitten_at(sock, win, &["set-spacing", "padding=default", "margin=default"]);
            }
            if self.kitty_opacity {
                kitten_at(sock, win, &["set-background-opacity", "default"]);
            }
        }
        let mut cmds = Vec::new();
        if let Some(v) = &self.gaps_in { cmds.push(format!("keyword general:gaps_in {v}")); }
        if let Some(v) = &self.gaps_out { cmds.push(format!("keyword general:gaps_out {v}")); }
        if let Some(v) = self.border_size { cmds.push(format!("keyword general:border_size {v}")); }
        if let Some(v) = self.rounding { cmds.push(format!("keyword decoration:rounding {v}")); }
        if let Some(v) = self.shadow { cmds.push(format!("keyword decoration:shadow:enabled {v}")); }
        if let Some(v) = &self.border { cmds.push(format!("keyword general:col.active_border {v}")); }
        if !cmds.is_empty() {
            let _ = ctl(&["--batch", &cmds.join(" ; ")]);
        }
        if self.hid_bar {
            if self.bar_name.is_empty() {
                let _ = noctalia(&["msg","bar-show"]);
            } else {
                let _ = noctalia(&["msg","bar-show",&self.bar_name]);
            }
        }
        if let Some((id,pid,a,b)) = &self.window {
            let previous = active();
            let switched = previous.as_ref().is_none_or(|p| p.0 != *id);
            if switched { ctl(&["dispatch","focuswindow",id]); }
            let ok = active().is_some_and(|p| p.0 == *id && (!check_owner || p.1 == *pid) && p.2 == 2);
            if ok {
                ctl(&["dispatch","fullscreenstate",&format!("{a} {b} set")]);
            }
            if switched && let Some(p) = previous { ctl(&["dispatch","focuswindow",&p.0]); }
        }
        if let Some(p) = state_path() { let _ = std::fs::remove_file(p); }
    }
}
pub struct Desktop(Saved);
impl Desktop {
    pub fn enter(enabled:bool)->Self {
        if !(enabled && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()) {
            return Self(Saved::default());
        }
        let mut saved = Saved::default();
        // Capture original Hyprland state before touching anything.
        saved.gaps_in = ctl(&["getoption","general:gaps_in"]).and_then(|s| parse_gap(&s));
        saved.gaps_out = ctl(&["getoption","general:gaps_out"]).and_then(|s| parse_gap(&s));
        saved.border_size = ctl(&["getoption","general:border_size"]).and_then(|s| parse_int(&s));
        saved.rounding = ctl(&["getoption","decoration:rounding"]).and_then(|s| parse_int(&s));
        saved.shadow = ctl(&["getoption","decoration:shadow:enabled"]).and_then(|s| parse_bool(&s));
        saved.border = ctl(&["getoption","general:col.active_border"]).and_then(|s| parse_border(&s));

        // 1. Hide Noctalia first so its 30px exclusive zone releases before fullscreen sizing.
        if noctalia(&["msg","status"]).is_some_and(|s| bar_visible(&s)) {
            if noctalia(&["msg","bar-hide","default"]).is_some() {
                saved.hid_bar = true;
                saved.bar_name = "default".into();
            } else if noctalia(&["msg","bar-hide"]).is_some() {
                saved.hid_bar = true;
            }
        }
        // 2. Apply zero gaps/border/rounding/shadow in one batch (no repeated resize jumps).
        let mut cmds = Vec::new();
        if saved.gaps_in.is_some() { cmds.push("keyword general:gaps_in 0"); }
        if saved.gaps_out.is_some() { cmds.push("keyword general:gaps_out 0"); }
        if saved.border_size.is_some() { cmds.push("keyword general:border_size 0"); }
        if saved.rounding.is_some() { cmds.push("keyword decoration:rounding 0"); }
        if saved.shadow.is_some() { cmds.push("keyword decoration:shadow:enabled false"); }
        if !cmds.is_empty() {
            let _ = ctl(&["--batch", &cmds.join(" ; ")]);
        }
        // 3. Request fullscreen on the owning terminal window only.
        let owned = active().filter(|old| owns(old.1));
        saved.window = owned.clone().and_then(|old| {
            if old.2!=2 &&
                ctl(&["dispatch","fullscreenstate","2 2 set"]).is_some_and(|s|s.trim()=="ok") {
                Some(old)
            } else { None }
        });
        // 4. Zero Kitty padding/margin and force opaque background when socket-only RC is live.
        if owned.is_some() && let Some((sock, win)) = find_kitty_target() {
            let spacing = kitten_at(&sock, &win, &["set-spacing", "padding=0", "margin=0"]);
            let opacity = kitten_at(&sock, &win, &["set-background-opacity", "1"]);
            if spacing || opacity {
                saved.kitty_sock = Some(sock);
                saved.kitty_win = Some(win);
                saved.kitty_spacing = spacing;
                saved.kitty_opacity = opacity;
            }
        }
        saved.save();
        Self(saved)
    }
    pub fn recover() {
        if let Some(saved) = Saved::load() {
            saved.restore(false);
        }
    }
    pub fn theme_border(&self, accent: Rgb) {
        // Keep border_size = 0 during full edge-to-edge takeover; border tinting is skipped
        // when border_size was zeroed so no bezel is reintroduced.
        if self.0.border.is_none() || self.0.border_size.is_some() { return }
        let color = format!("rgba({:02x}{:02x}{:02x}ee)", accent.r, accent.g, accent.b);
        let _ = ctl(&["keyword","general:col.active_border",&color]);
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        if self.0.has_any() {
            self.0.restore(true);
        }
    }
}

#[test]
fn parses_noctalia_and_hypr_options() {
    assert!(bar_visible("{\n  \"barVisible\": true,\n  \"panelOpen\": false\n}"));
    assert!(bar_visible("{\"barVisible\":true}"));
    assert!(!bar_visible("{\"barVisible\": false}"));
    assert_eq!(parse_border("gradient data: ee818cf8 0deg\nset: true"), Some("rgba(818cf8ee)".into()));
    assert_eq!(parse_border("invalid"), None);
    assert_eq!(parse_gap("css gap data: 3 3 3 3\nset: true"), Some("3 3 3 3".into()));
    assert_eq!(parse_gap("css gap data: 6\nset: true"), Some("6".into()));
    assert_eq!(parse_int("int: 1\nset: true"), Some(1));
    assert_eq!(parse_bool("bool: true\nset: true"), Some(true));
    assert_eq!(parse_bool("bool: false\nset: true"), Some(false));
    let mut s = Saved::default();
    s.kitty_sock = Some("unix:/run/user/1000/kitty-123".into());
    s.kitty_win = Some("1".into());
    s.kitty_spacing = true;
    s.kitty_opacity = true;
    let parsed = Saved::parse(&s.serialize());
    assert_eq!(parsed.kitty_sock, s.kitty_sock);
    assert_eq!(parsed.kitty_win, s.kitty_win);
    assert!(parsed.kitty_spacing && parsed.kitty_opacity && parsed.has_any());
}
