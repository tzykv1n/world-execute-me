// ffplay reports its audio master position at about 30 Hz. Interpolate only
// between adjacent reports. Renderer stalls never accumulate on this clock.
use std::{
    io::{self, BufRead, BufReader},
    path::Path, process::{Command, Child, Stdio},
    sync::{Arc, Mutex},
    time::Instant,
};
pub struct AudioController {
    player: Option<Child>,
    sample: Arc<Mutex<Option<(u64, Instant)>>>,
    start: Instant,
    offset: u64,
    last: u64,
}
fn parse(line: &[u8]) -> Option<u64> {
    let line = std::str::from_utf8(line).ok()?;
    let mut words = line.split_whitespace();
    let sec = words.next()?.parse::<f64>().ok()?;
    (sec.is_finite() &&
                matches!(words.next()?,
                    "M-A:"|"A-V:")).then(|| (sec * 1000.).round() as u64)
}
pub fn duration(path: &Path) -> io::Result<u64> {
    let file = path.canonicalize()?;
    let out =
        Command::new("ffprobe").args(["-v", "error", "-protocol_whitelist",
                                "file", "-show_entries", "format=duration", "-of",
                                "csv=p=0"]).arg(file).output()?;
    let sec =
        String::from_utf8_lossy(&out.stdout).trim().parse::<f64>().unwrap_or(0.);
    if !out.status.success() || !(206.85..=240.).contains(&sec) {
        return Err(io::Error::other("expected the complete local track (about 212 s)"))
    }
    Ok((sec * 1000.).round() as u64)
}
impl AudioController {
    pub fn init(path: Option<&Path>, mute: bool, offset: u64)
        -> io::Result<Self> {
        let sample = Arc::new(Mutex::new(None));
        let mut player = None;
        if !mute {
            let file =
                path.ok_or_else(||
                                    io::Error::other("Supply the local song with --audio, or use --mute"))?.canonicalize()?;
            let mut child =
                Command::new("ffplay").args(["-hide_banner", "-nodisp", "-vn",
                                                    "-autoexit", "-sync", "audio", "-stats", "-ss",
                                                    &format!("{:.3}",offset as
                                                            f64/1000.)]).arg(file).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()?;
            let reader = BufReader::new(child.stderr.take().unwrap());
            let slot = sample.clone();
            std::thread::spawn(move ||
                    {
                        for buf in reader.split(b'\r').map_while(Result::ok) {
                            if let Some(ms) =
                                    buf.rsplit(|&ch| ch == b'\n').find_map(parse) {
                                *slot.lock().unwrap() = Some((ms, Instant::now()))
                            }
                        }
                    });
            player = Some(child)
        }
        Ok(Self {
                player,
                sample,
                start: Instant::now(),
                offset,
                last: offset,
            })
    }
    pub fn position(&mut self, end: u64) -> io::Result<u64> {
        let elapsed = self.start.elapsed().as_millis() as u64;
        let Some(child) =
            self.player.as_mut() else { return Ok(self.offset + elapsed) };
        let sample = *self.sample.lock().unwrap();
        if let Some(status) = child.try_wait()? {
            if status.success() && self.last + 500 >= end { return Ok(end) }
            return Err(io::Error::other("ffplay exited early. Check local audio and audio device."))
        }
        if let Some((pos, t)) = sample {
            let age = t.elapsed().as_millis() as u64;
            if age > 3000 {
                return Err(io::Error::other("audio clock stalled"))
            }
            self.last = self.last.max(pos + age.min(55));
        } else if elapsed > 5000 {
            return Err(io::Error::other("no audio master clock"))
        }
        Ok(self.last)
    }
}
impl Drop for AudioController {
    fn drop(&mut self) {
        if let Some(mut p) = self.player.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
}
#[test]
fn master_clock() {
    assert_eq!(parse(b"  90.04 M-A:  0.000"),Some(90040));
    assert_eq!(parse(b"nan M-A: 0"),None)
}
