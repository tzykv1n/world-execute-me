use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

#[cfg(feature = "audio-native")]
use crate::lyrics::{cue_at, SceneId, BPM};

pub struct AudioController {
    pub label: String,
    pub muted: Arc<AtomicBool>,
    pub paused: Arc<AtomicBool>,
    pub clock_ms: Arc<AtomicU64>,
    #[cfg(feature = "audio-native")]
    _stream: Option<rodio::OutputStream>,
    #[cfg(feature = "audio-native")]
    sink: Option<rodio::Sink>,
}

impl AudioController {
    pub fn init(audio_path: Option<&Path>, start_muted: bool) -> Self {
        let muted = Arc::new(AtomicBool::new(start_muted));
        let paused = Arc::new(AtomicBool::new(false));
        let clock_ms = Arc::new(AtomicU64::new(0));

        #[cfg(feature = "audio-native")]
        {
            if let Ok((stream, handle)) = rodio::OutputStream::try_default() {
                if let Ok(sink) = rodio::Sink::try_new(&handle) {
                    if let Some(path) = audio_path {
                        if let Ok(file) = std::fs::File::open(path) {
                            let buf = std::io::BufReader::new(file);
                            if let Ok(dec) = rodio::Decoder::new(buf) {
                                sink.append(dec);
                                if start_muted {
                                    sink.set_volume(0.0);
                                }
                                return Self {
                                    label: "FILE".to_string(),
                                    muted,
                                    paused,
                                    clock_ms,
                                    _stream: Some(stream),
                                    sink: Some(sink),
                                };
                            }
                        }
                    }

                    // Fall back to pure-Rust 130 BPM D-minor procedural synth
                    let synth = ProceduralSynth::new(
                        Arc::clone(&clock_ms),
                        Arc::clone(&muted),
                        Arc::clone(&paused),
                    );
                    sink.append(synth);
                    return Self {
                        label: if start_muted { "MUTED".to_string() } else { "SYNTH".to_string() },
                        muted,
                        paused,
                        clock_ms,
                        _stream: Some(stream),
                        sink: Some(sink),
                    };
                }
            }
        }

        let _ = audio_path;
        Self {
            label: "SILENT".to_string(),
            muted,
            paused,
            clock_ms,
            #[cfg(feature = "audio-native")]
            _stream: None,
            #[cfg(feature = "audio-native")]
            sink: None,
        }
    }

    pub fn sync_clock(&self, ms: u64) {
        self.clock_ms.store(ms, Ordering::Relaxed);
    }

    pub fn set_paused(&self, p: bool) {
        self.paused.store(p, Ordering::Relaxed);
        #[cfg(feature = "audio-native")]
        if let Some(ref sink) = self.sink {
            if p {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }

    pub fn toggle_mute(&mut self) -> bool {
        let next = !self.muted.load(Ordering::Relaxed);
        self.muted.store(next, Ordering::Relaxed);
        #[cfg(feature = "audio-native")]
        if let Some(ref sink) = self.sink {
            sink.set_volume(if next { 0.0 } else { 1.0 });
        }
        if self.label == "SYNTH" || self.label == "MUTED" {
            self.label = if next { "MUTED".to_string() } else { "SYNTH".to_string() };
        }
        next
    }

    pub fn seek(&self, ms: u64) {
        self.clock_ms.store(ms, Ordering::Relaxed);
        #[cfg(feature = "audio-native")]
        if let Some(ref sink) = self.sink {
            if self.label == "FILE" {
                let _ = sink.try_seek(std::time::Duration::from_millis(ms));
            }
        }
    }
}

#[cfg(feature = "audio-native")]
struct ProceduralSynth {
    sample_rate: u32,
    sample_idx: u64,
    clock_ms: Arc<AtomicU64>,
    muted: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    rng: u32,
}

#[cfg(feature = "audio-native")]
impl ProceduralSynth {
    fn new(clock_ms: Arc<AtomicU64>, muted: Arc<AtomicBool>, paused: Arc<AtomicBool>) -> Self {
        Self {
            sample_rate: 44_100,
            sample_idx: 0,
            clock_ms,
            muted,
            paused,
            rng: 0xDEAD_BEEF,
        }
    }

    #[inline]
    fn noise(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        ((self.rng as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }
}

#[cfg(feature = "audio-native")]
impl Iterator for ProceduralSynth {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.sample_idx = self.sample_idx.wrapping_add(1);
        if self.muted.load(Ordering::Relaxed) || self.paused.load(Ordering::Relaxed) {
            return Some(0.0);
        }

        let ms = self.clock_ms.load(Ordering::Relaxed);
        let cue = cue_at(ms);
        let sub_sec = (self.sample_idx % self.sample_rate as u64) as f32 / self.sample_rate as f32;
        let t = (ms as f32 / 1000.0) + (sub_sec * 0.015);
        let beat = t * (BPM / 60.0);
        let step16 = (beat * 4.0).floor() as usize;
        let step_phase = (beat * 4.0).fract();
        let beat_phase = beat.fract();

        // D minor progression (Dm - Bb - C - Am) frequencies
        const ARP_DM: [f32; 8] = [293.66, 349.23, 440.00, 587.33, 523.25, 440.00, 349.23, 329.63];
        const ARP_BB: [f32; 8] = [233.08, 293.66, 349.23, 466.16, 440.00, 349.23, 293.66, 261.63];
        const ARP_C:  [f32; 8] = [261.63, 329.63, 392.00, 523.25, 493.88, 392.00, 329.63, 293.66];
        const ARP_AM: [f32; 8] = [220.00, 261.63, 329.63, 440.00, 392.00, 329.63, 261.63, 246.94];
        const BASS: [f32; 4] = [73.42, 58.27, 65.41, 55.00];

        let bar = (beat / 4.0).floor() as usize % 4;
        let arp = match bar {
            0 => &ARP_DM,
            1 => &ARP_BB,
            2 => &ARP_C,
            _ => &ARP_AM,
        };
        let note_freq = arp[step16 % 8];
        let bass_freq = BASS[bar];

        // FM Electric Piano / Bell arpeggio
        let env_arp = (-step_phase * 5.5).exp();
        let fm_mod = (std::f32::consts::TAU * note_freq * 2.0 * t).sin() * 1.4 * env_arp;
        let lead = (std::f32::consts::TAU * note_freq * t + fm_mod).sin() * env_arp * 0.14;

        // Warm square/sine bass on 8th notes
        let bass_env = (-((beat * 2.0).fract()) * 3.5).exp();
        let bass = (std::f32::consts::TAU * bass_freq * t).sin() * bass_env * 0.16;

        // 130 BPM Kick + Snare + Hat (kick in after 0:15 Drop!)
        let mut drums = 0.0f32;
        if cue.energy > 0.50 && cue.scene != SceneId::YouHaveLeft {
            // 4-on-the-floor kick
            let k_freq = 48.0 + 110.0 * (-beat_phase * 28.0).exp();
            let kick = (std::f32::consts::TAU * k_freq * beat_phase * 0.45).sin() * (-beat_phase * 11.0).exp();
            drums += kick * 0.22 * cue.energy;

            // Offbeat hi-hat
            let hat_env = (-((beat * 2.0).fract()) * 32.0).exp();
            drums += self.noise() * hat_env * 0.05 * cue.energy;

            // Snare on beats 2 & 4
            if (beat.floor() as usize) % 2 == 1 {
                let sn_env = (-beat_phase * 18.0).exp();
                drums += self.noise() * sn_env * 0.11 * cue.energy;
            }
        }

        // Glitch SFX bursts on Illegal Arguments / Execution
        let mut glitch = 0.0f32;
        if matches!(cue.scene, SceneId::ChallengeIllegal | SceneId::ExecutionCount) && beat_phase < 0.15 {
            glitch = ((std::f32::consts::TAU * 880.0 * t).sin().signum()) * 0.06;
        }

        let mix = (lead + bass + drums + glitch).clamp(-0.65, 0.65);
        Some(mix)
    }
}

#[cfg(feature = "audio-native")]
impl rodio::Source for ProceduralSynth {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}
