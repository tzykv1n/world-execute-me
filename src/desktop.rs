// Only the terminal that owns this process may enter compositor fullscreen.
// Never toggle Waybar or reload the user's configuration.
use std::process::Command;

fn ctl(args: &[&str]) -> Option<String> {
    let r = Command::new("hyprctl").args(args).output().ok()?;
    if !r.status.success() { return None }
    String::from_utf8(r.stdout).ok()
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
pub struct Desktop(Option<(String,u32,u8,u8)>);
impl Desktop {
    pub fn enter(enabled:bool)->Self {
        if enabled && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
            if let Some(old)=active() {
                if old.2!=2 && owns(old.1) &&
                    ctl(&["dispatch","fullscreenstate","2 2 set"]).is_some_and(|s|s.trim()=="ok") {
                    return Self(Some(old))
                }
            }
        }
        Self(None)
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        let Some((id,pid,a,b))=&self.0 else {return};
        let previous=active();
        let switched=previous.as_ref().is_none_or(|p|p.0!=*id);
        if switched { ctl(&["dispatch","focuswindow",id]); }
        if active().is_some_and(|p|p.0==*id && p.1==*pid && p.2==2) {
            ctl(&["dispatch","fullscreenstate",&format!("{a} {b} set")]);
        }
        if switched && let Some(p)=previous { ctl(&["dispatch","focuswindow",&p.0]); }
    }
}
