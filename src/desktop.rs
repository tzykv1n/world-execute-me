// Only the terminal that owns this process may enter compositor fullscreen.
// Hide Noctalia's bar temporarily when running live and restore every change on drop.
use crate::canvas::Rgb;
use std::process::Command;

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
pub struct Desktop {
    window: Option<(String,u32,u8,u8)>,
    hid_bar: bool,
    bar_name: &'static str,
    old_border: Option<String>,
}
impl Desktop {
    pub fn enter(enabled:bool)->Self {
        if !(enabled && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()) {
            return Self { window: None, hid_bar: false, bar_name: "default", old_border: None };
        }
        let window = active().and_then(|old| {
            if old.2!=2 && owns(old.1) &&
                ctl(&["dispatch","fullscreenstate","2 2 set"]).is_some_and(|s|s.trim()=="ok") {
                Some(old)
            } else { None }
        });
        let mut hid_bar = false;
        let mut bar_name = "default";
        if noctalia(&["msg","status"]).is_some_and(|s| bar_visible(&s)) {
            if noctalia(&["msg","bar-hide","default"]).is_some() {
                hid_bar = true;
            } else if noctalia(&["msg","bar-hide"]).is_some() {
                hid_bar = true;
                bar_name = "";
            }
        }
        let old_border = ctl(&["getoption","general:col.active_border"]).and_then(|s| parse_border(&s));
        Self { window, hid_bar, bar_name, old_border }
    }
    pub fn theme_border(&self, accent: Rgb) {
        if self.old_border.is_none() { return }
        let color = format!("rgba({:02x}{:02x}{:02x}ee)", accent.r, accent.g, accent.b);
        let _ = ctl(&["keyword","general:col.active_border",&color]);
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        if let Some(border) = &self.old_border {
            let _ = ctl(&["keyword","general:col.active_border",border]);
        }
        if self.hid_bar {
            if self.bar_name.is_empty() {
                let _ = noctalia(&["msg","bar-show"]);
            } else {
                let _ = noctalia(&["msg","bar-show",self.bar_name]);
            }
        }
        let Some((id,pid,a,b))=&self.window else {return};
        let previous=active();
        let switched=previous.as_ref().is_none_or(|p|p.0!=*id);
        if switched { ctl(&["dispatch","focuswindow",id]); }
        if active().is_some_and(|p|p.0==*id && p.1==*pid && p.2==2) {
            ctl(&["dispatch","fullscreenstate",&format!("{a} {b} set")]);
        }
        if switched && let Some(p)=previous { ctl(&["dispatch","focuswindow",&p.0]); }
    }
}

#[test]
fn parses_noctalia_and_hypr_border() {
    assert!(bar_visible("{\n  \"barVisible\": true,\n  \"panelOpen\": false\n}"));
    assert!(bar_visible("{\"barVisible\":true}"));
    assert!(!bar_visible("{\"barVisible\": false}"));
    assert_eq!(parse_border("gradient data: ee818cf8 0deg\nset: true"), Some("rgba(818cf8ee)".into()));
    assert_eq!(parse_border("invalid"), None);
}
