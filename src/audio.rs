use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::lyrics::{cue_at, SceneId, BPM};

const SAMPLE_RATE: u32 = 44_100;

pub struct AudioController {
    pub clock_ms: Arc<AtomicU64>,
    pub stop_flag: Arc<AtomicBool>,
    #[cfg(feature = "audio-native")]
    _stream: Option<rodio::OutputStream>,
    #[cfg(feature = "audio-native")]
    sink: Option<rodio::Sink>,
    ext_child: Option<Child>,
    synth_thread: Option<thread::JoinHandle<()>>,
}

impl AudioController {
    pub fn init(audio_path: Option<&Path>, start_muted: bool) -> Self {
        let muted = Arc::new(AtomicBool::new(start_muted));
        let paused = Arc::new(AtomicBool::new(false));
        let clock_ms = Arc::new(AtomicU64::new(0));
        let stop_flag = Arc::new(AtomicBool::new(false));

        // 1. If user supplied an audio file, try rodio first, then ffplay
        if let Some(path) = audio_path {
            #[cfg(feature = "audio-native")]
            if let Ok((stream, handle)) = rodio::OutputStream::try_default() {
                if let Ok(sink) = rodio::Sink::try_new(&handle) {
                    if let Ok(file) = std::fs::File::open(path) {
                        let buf = std::io::BufReader::new(file);
                        if let Ok(dec) = rodio::Decoder::new(buf) {
                            sink.append(dec);
                            if start_muted {
                                sink.set_volume(0.0);
                            }
                            return Self {
                                clock_ms,
                                stop_flag,
                                _stream: Some(stream),
                                sink: Some(sink),
                                ext_child: None,
                                synth_thread: None,
                            };
                        }
                    }
                }
            }
            // Fallback to ffplay for external audio files
            if let Ok(child) = Command::new("ffplay")
                .args(["-nodisp", "-autoexit", "-loglevel", "quiet"])
                .arg(path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                return Self {
                    clock_ms,
                    stop_flag,
                    #[cfg(feature = "audio-native")]
                    _stream: None,
                    #[cfg(feature = "audio-native")]
                    sink: None,
                    ext_child: Some(child),
                    synth_thread: None,
                };
            }
        }

        // 2. Built-in 130 BPM D-minor stereo synth:
        // Prefer direct PipeWire/PulseAudio/ALSA pipe (pw-play -> paplay -> aplay) for rock-solid Linux sound,
        // falling back to rodio if none of those CLI players exist.
        if let Some(handle) = spawn_pcm_pipe_synth(
            Arc::clone(&clock_ms),
            Arc::clone(&muted),
            Arc::clone(&paused),
            Arc::clone(&stop_flag),
        ) {
            return Self {
                clock_ms,
                stop_flag,
                #[cfg(feature = "audio-native")]
                _stream: None,
                #[cfg(feature = "audio-native")]
                sink: None,
                ext_child: None,
                synth_thread: Some(handle),
            };
        }

        #[cfg(feature = "audio-native")]
        if let Ok((stream, handle)) = rodio::OutputStream::try_default() {
            if let Ok(sink) = rodio::Sink::try_new(&handle) {
                sink.append(RodioSynthSource::new(
                    Arc::clone(&clock_ms),
                    Arc::clone(&muted),
                    Arc::clone(&paused),
                ));
                return Self {
                    clock_ms,
                    stop_flag,
                    _stream: Some(stream),
                    sink: Some(sink),
                    ext_child: None,
                    synth_thread: None,
                };
            }
        }

        Self {
            clock_ms,
            stop_flag,
            #[cfg(feature = "audio-native")]
            _stream: None,
            #[cfg(feature = "audio-native")]
            sink: None,
            ext_child: None,
            synth_thread: None,
        }
    }

    pub fn sync_clock(&self, ms: u64) {
        self.clock_ms.store(ms, Ordering::Relaxed);
    }
}

impl Drop for AudioController {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(ref mut c) = self.ext_child {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Some(h) = self.synth_thread.take() {
            let _ = h.join();
        }
        #[cfg(feature = "audio-native")]
        if let Some(ref s) = self.sink {
            s.stop();
        }
    }
}

fn spawn_pcm_player() -> Option<Child> {
    let candidates: &[(&str, &[&str])] = &[
        ("pw-play", &["--raw", "--rate=44100", "--channels=2", "--format=s16", "-"]),
        ("paplay", &["--raw", "--rate=44100", "--channels=2", "--format=s16le", "-"]),
        ("aplay", &["-q", "-t", "raw", "-f", "S16_LE", "-r", "44100", "-c", "2", "-"]),
    ];
    for &(bin, args) in candidates {
        if let Ok(child) = Command::new(bin)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            return Some(child);
        }
    }
    None
}

fn spawn_pcm_pipe_synth(
    clock_ms: Arc<AtomicU64>,
    muted: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    stop_flag: Arc<AtomicBool>,
) -> Option<thread::JoinHandle<()>> {
    let mut child = spawn_pcm_player()?;
    let mut stdin = child.stdin.take()?;

    let handle = thread::spawn(move || {
        let mut engine = SynthDsp::new();
        const FRAMES_PER_CHUNK: usize = 512;
        let mut pcm_bytes = vec![0u8; FRAMES_PER_CHUNK * 4]; // stereo s16le

        while !stop_flag.load(Ordering::Relaxed) {
            let is_muted = muted.load(Ordering::Relaxed) || paused.load(Ordering::Relaxed);
            let ms = clock_ms.load(Ordering::Relaxed);
            // Gently resync DSP time if drift > 150ms (keeps phase continuous!)
            let target_t = ms as f64 / 1000.0;
            if (engine.song_t - target_t).abs() > 0.15 {
                engine.song_t = target_t;
            }

            for i in 0..FRAMES_PER_CHUNK {
                let (l, r) = if is_muted {
                    engine.advance_silent();
                    (0.0, 0.0)
                } else {
                    engine.next_stereo()
                };
                let il = (l.clamp(-0.98, 0.98) * 32767.0) as i16;
                let ir = (r.clamp(-0.98, 0.98) * 32767.0) as i16;
                let b = i * 4;
                pcm_bytes[b..b + 2].copy_from_slice(&il.to_le_bytes());
                pcm_bytes[b + 2..b + 4].copy_from_slice(&ir.to_le_bytes());
            }

            if stdin.write_all(&pcm_bytes).is_err() {
                break;
            }
            // Prevent writing way ahead of real-time playback if pipe buffer is large
            thread::sleep(Duration::from_millis(2));
        }

        drop(stdin);
        let _ = child.kill();
        let _ = child.wait();
    });

    Some(handle)
}

/// Phase-continuous stereo 130 BPM D-minor FM + Piano + Sub-Bass + Drum Synthesizer
struct SynthDsp {
    song_t: f64,
    phase_lead: f64,
    phase_mod: f64,
    phase_arp: f64,
    phase_bass: f64,
    phase_kick: f64,
    rng: u32,
}

impl SynthDsp {
    fn new() -> Self {
        Self {
            song_t: 0.0,
            phase_lead: 0.0,
            phase_mod: 0.0,
            phase_arp: 0.0,
            phase_bass: 0.0,
            phase_kick: 0.0,
            rng: 0xCAFE_BABE,
        }
    }

    #[inline]
    fn noise(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        ((self.rng as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }

    #[inline]
    fn advance_silent(&mut self) {
        self.song_t += 1.0 / SAMPLE_RATE as f64;
    }

    fn next_stereo(&mut self) -> (f32, f32) {
        let dt = 1.0 / SAMPLE_RATE as f64;
        let t = self.song_t;
        self.song_t += dt;

        let ms = (t * 1000.0) as u64;
        let cue = cue_at(ms);

        // Final 2.5s fade to lonely terminal silence
        if ms >= 210_500 {
            let fade = ((213_000u64.saturating_sub(ms)) as f32 / 2500.0).clamp(0.0, 1.0);
            let hum = (self.song_t * std::f64::consts::TAU * 146.83).sin() as f32 * 0.08 * fade;
            return (hum, hum);
        }

        let beat = t * (BPM as f64 / 60.0);
        let beat_phase = beat.fract() as f32;
        let eighth_phase = (beat * 2.0).fract() as f32;
        let step16 = (beat * 4.0).floor() as usize;
        let step16_phase = (beat * 4.0).fract() as f32;

        // D natural minor / harmonic minor progression: Dm -> Bb -> C -> Am (or A7)
        const ARP: [[f64; 8]; 4] = [
            [293.66, 349.23, 440.00, 587.33, 523.25, 440.00, 349.23, 329.63], // Dm9
            [233.08, 293.66, 349.23, 466.16, 440.00, 349.23, 293.66, 261.63], // Bbmaj7
            [261.63, 329.63, 392.00, 523.25, 493.88, 392.00, 329.63, 293.66], // C6
            [220.00, 277.18, 329.63, 440.00, 392.00, 329.63, 277.18, 246.94], // A7
        ];
        // Expressive D-minor melody line
        const MELODY: [f64; 16] = [
            587.33, 587.33, 659.25, 698.46, // D5 D5 E5 F5
            659.25, 587.33, 523.25, 440.00, // E5 D5 C5 A4
            466.16, 523.25, 587.33, 698.46, // Bb4 C5 D5 F5
            659.25, 587.33, 554.37, 440.00, // E5 D5 C#5 A4
        ];
        const BASS: [f64; 4] = [73.42, 58.27, 65.41, 55.00]; // D2, Bb1, C2, A1

        let bar = (beat / 4.0).floor() as usize % 4;
        let arp_freq = ARP[bar][step16 % 8];
        let lead_freq = MELODY[(beat.floor() as usize) % 16];
        let bass_freq = BASS[bar];

        // Phase increments (continuous!)
        self.phase_arp = (self.phase_arp + arp_freq * dt) % 1.0;
        self.phase_mod = (self.phase_mod + arp_freq * 2.0 * dt) % 1.0;
        self.phase_lead = (self.phase_lead + lead_freq * dt) % 1.0;
        self.phase_bass = (self.phase_bass + bass_freq * dt) % 1.0;

        // 1. Classical-electronic FM bell / piano arpeggio
        let env_arp = (-step16_phase * 5.0).exp();
        let fm = (self.phase_mod * std::f64::consts::TAU).sin() as f32 * 1.35 * env_arp;
        let arp_sig = ((self.phase_arp * std::f64::consts::TAU) as f32 + fm).sin() * env_arp * 0.24;

        // 2. Melodic bell/vocal-cue lead (active in verses/choruses)
        let env_lead = (-beat_phase * 3.2).exp();
        let lead_sig = if cue.energy >= 0.35 && cue.scene != SceneId::YouHaveLeft {
            let s1 = (self.phase_lead * std::f64::consts::TAU).sin() as f32;
            let s2 = (self.phase_lead * 2.0 * std::f64::consts::TAU).sin() as f32 * 0.35;
            (s1 + s2) * env_lead * 0.16 * cue.energy
        } else {
            0.0
        };

        // 3. Driving offbeat / 8th-note sub-bass
        let env_bass = (-eighth_phase * 3.0).exp();
        let bass_sig = if ms >= 5_490 {
            let b_raw = (self.phase_bass * std::f64::consts::TAU).sin() as f32
                + (self.phase_bass * 2.0 * std::f64::consts::TAU).sin() as f32 * 0.3;
            b_raw * env_bass * 0.26
        } else {
            0.0
        };

        // 4. 130 BPM Drums (kick in hard after "world.execute(me);" at 16s!)
        let mut kick = 0.0f32;
        let mut perc = 0.0f32;
        if ms >= 16_000 && cue.scene != SceneId::YouHaveLeft {
            let k_freq = 46.0 + 140.0 * (-beat_phase as f64 * 26.0).exp();
            self.phase_kick = (self.phase_kick + k_freq * dt) % 1.0;
            kick = (self.phase_kick * std::f64::consts::TAU).sin() as f32
                * (-beat_phase * 9.5).exp()
                * 0.42
                * cue.energy;

            // Crisp hi-hat
            let hat_env = (-eighth_phase * 28.0).exp();
            let n = self.noise();
            perc += n * hat_env * 0.09 * cue.energy;

            // Snare on beats 2 & 4
            if (beat.floor() as usize) % 2 == 1 {
                let sn_env = (-beat_phase * 15.0).exp();
                perc += n * sn_env * 0.20 * cue.energy;
            }
        }

        // 5. Glitch / Execution stabs
        let mut glitch = 0.0f32;
        if matches!(cue.scene, SceneId::ChallengeIllegal | SceneId::ExecutionCount) && beat_phase < 0.14 {
            glitch = ((t * std::f64::consts::TAU * 440.0).sin().signum() as f32) * 0.09;
        }

        // Stereo widening on arp & lead
        let pan = ((t * 1.3).sin() as f32) * 0.22;
        let left = (arp_sig * (1.0 - pan) + lead_sig * (1.0 + pan) + bass_sig + kick + perc + glitch)
            .clamp(-0.92, 0.92);
        let right = (arp_sig * (1.0 + pan) + lead_sig * (1.0 - pan) + bass_sig + kick + perc - glitch)
            .clamp(-0.92, 0.92);
        (left, right)
    }
}

#[cfg(feature = "audio-native")]
struct RodioSynthSource {
    dsp: SynthDsp,
    clock_ms: Arc<AtomicU64>,
    muted: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    toggle: bool,
    pending_r: f32,
}

#[cfg(feature = "audio-native")]
impl RodioSynthSource {
    fn new(clock_ms: Arc<AtomicU64>, muted: Arc<AtomicBool>, paused: Arc<AtomicBool>) -> Self {
        Self {
            dsp: SynthDsp::new(),
            clock_ms,
            muted,
            paused,
            toggle: false,
            pending_r: 0.0,
        }
    }
}

#[cfg(feature = "audio-native")]
impl Iterator for RodioSynthSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.toggle = !self.toggle;
        if self.toggle {
            let is_muted = self.muted.load(Ordering::Relaxed) || self.paused.load(Ordering::Relaxed);
            let target_t = self.clock_ms.load(Ordering::Relaxed) as f64 / 1000.0;
            if (self.dsp.song_t - target_t).abs() > 0.15 {
                self.dsp.song_t = target_t;
            }
            if is_muted {
                self.dsp.advance_silent();
                self.pending_r = 0.0;
                Some(0.0)
            } else {
                let (l, r) = self.dsp.next_stereo();
                self.pending_r = r;
                Some(l)
            }
        } else {
            Some(self.pending_r)
        }
    }
}

#[cfg(feature = "audio-native")]
impl rodio::Source for RodioSynthSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        2
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synth_produces_audible_stereo_signal() {
        let mut dsp = SynthDsp::new();
        dsp.song_t = 20.0; // during world.execute(me); drop
        let mut energy = 0.0f64;
        for _ in 0..4410 {
            let (l, r) = dsp.next_stereo();
            assert!(l.is_finite() && r.is_finite());
            energy += (l * l + r * r) as f64;
        }
        let rms = (energy / 8820.0).sqrt();
        assert!(rms > 0.05, "synth RMS too quiet: {}", rms);
    }
}
