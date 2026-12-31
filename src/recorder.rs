use std::io::Write;use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub struct ScreenRecorder {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    wf_child: Option<Child>,
}

fn cmd_exists(bin: &str) -> bool {
    Command::new("sh").args(["-c",
                            &format!("command -v {} >/dev/null 2>&1",
                                    bin)]).status().map(|s| s.success()).unwrap_or(false)
}

pub fn default_record_path() -> PathBuf {
    let ts =
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d|
                    d.as_secs()).unwrap_or(0);
    let base =
        std::env::var("HOME").map(|h|
                    PathBuf::from(h).join("Videos")).unwrap_or_else(|_|
                PathBuf::from("/tmp"));
    let _ = std::fs::create_dir_all(&base);
    base.join(format!("world-execute-me-{}.mp4", ts))
}

impl ScreenRecorder {
    pub fn start(output_path: PathBuf, audio_path: Option<&Path>, offset: u64)
        -> Option<Self> {
        if output_path.try_exists().unwrap_or(true) { return None }
        // Prefer wf-recorder if installed on Wayland
        if cmd_exists("wf-recorder") {
            let mut cmd = Command::new("wf-recorder");
            cmd.args(["-a", "-f"]).arg(&output_path);
            if let Ok(child) =
                    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
                {
                return Some(Self {
                            stop: Arc::new(AtomicBool::new(false)),
                            worker: None,
                            wf_child: Some(child),
                        });
            }
        }

        // Reliable Fedora-compatible recorder: grim PPM frames piped into ffmpeg libopenh264 (CFR 12fps)
        if !cmd_exists("grim") || !cmd_exists("ffmpeg") { return None; }

        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let out_bg = output_path.clone();
        let audio_bg = audio_path.map(|p| p.to_path_buf());

        let worker =
            thread::spawn(


                // ~12 CFR


                move ||
                    {
                        let mut ff = Command::new("ffmpeg");
                        ff.args(["-n", "-loglevel", "error", "-f", "image2pipe",
                                    "-framerate", "12", "-c:v", "ppm", "-i", "-"]);
                        if let Some(ref ap) = audio_bg {
                            ff.arg("-ss").arg(format!("{:.3}",offset as
                                            f64/1000.)).arg("-i").arg(ap);
                            ff.args(["-map", "0:v:0", "-map", "1:a:0", "-c:a", "aac",
                                        "-b:a", "192k", "-shortest"]);
                        }
                        ff.args(["-c:v", "libopenh264", "-pix_fmt", "yuv420p",
                                    "-b:v", "5000k", "-movflags", "+faststart"]);
                        ff.arg(&out_bg);
                        let Ok(mut child) =
                            ff.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else {
                                return;
                            };
                        let Some(mut stdin) =
                            child.stdin.take() else {
                                let _ = child.kill();
                                let _ = child.wait();
                                return;
                            };
                        let frame_interval = Duration::from_millis(83);
                        let mut last_frame: Vec<u8> = Vec::new();
                        let mut next_tick = Instant::now();
                        while !stop_bg.load(Ordering::Relaxed) {
                            let cap =
                                Command::new("grim").args(["-t", "ppm",
                                                        "-"]).stdin(Stdio::null()).stderr(Stdio::null()).output();
                            if let Ok(o) = cap {
                                if o.status.success() && o.stdout.len() > 1000 {
                                    last_frame = o.stdout;
                                }
                            }
                            if !last_frame.is_empty() {
                                if stdin.write_all(&last_frame).is_err() { break; }
                            }
                            next_tick += frame_interval;
                            let now = Instant::now();
                            if next_tick > now {
                                thread::sleep(next_tick - now);
                            } else { next_tick = now; }
                        }
                        drop(stdin);
                        let _ = child.wait();
                    });

        Some(Self { stop, worker: Some(worker), wf_child: None })
    }
}

impl Drop for ScreenRecorder {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(mut c) = self.wf_child.take() {
            let pid = c.id();
            let _ =
                Command::new("kill").args(["-INT",
                                            &pid.to_string()]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
            let _ = c.wait();
        }
        if let Some(h) = self.worker.take() { let _ = h.join(); }
    }
}
