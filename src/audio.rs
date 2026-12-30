use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
#[cfg(feature = "audio-native")]
use std::time::Duration;

use crate::lyrics::{cue_at, SceneId, BPM};

const SAMPLE_RATE: u32 = 44_100;

pub struct AudioController {
    pub clock_ms: Arc<AtomicU64>,
    pub dsp_ms: Arc<AtomicU64>,
    pub seek_req_ms: Arc<AtomicU64>,
    pub has_seek: Arc<AtomicBool>,
    pub stop_flag: Arc<AtomicBool>,
    pub using_pipe_synth: bool,
    #[cfg(feature = "audio-native")]
    _stream: Option<rodio::OutputStream>,
    #[cfg(feature = "audio-native")]
    sink: Option<rodio::Sink>,
    ext_child: Option<Child>,
    synth_thread: Option<thread::JoinHandle<()>>,
}

impl AudioController {
    pub fn init(audio_path: Option<&Path>, start_muted: bool, start_ms: u64) -> Self {
        let muted = Arc::new(AtomicBool::new(start_muted));
        let paused = Arc::new(AtomicBool::new(false));
        let clock_ms = Arc::new(AtomicU64::new(start_ms));
        let dsp_ms = Arc::new(AtomicU64::new(start_ms));
        let seek_req_ms = Arc::new(AtomicU64::new(start_ms));
        let has_seek = Arc::new(AtomicBool::new(start_ms > 0));
        let stop_flag = Arc::new(AtomicBool::new(false));

        // 1. User-supplied audio file (rodio -> ffplay fallback)
        if let Some(path) = audio_path {
            #[cfg(feature = "audio-native")]
            if let Ok((stream, handle)) = rodio::OutputStream::try_default() {
                if let Ok(sink) = rodio::Sink::try_new(&handle) {
                    if let Ok(file) = std::fs::File::open(path) {
                        let buf = std::io::BufReader::new(file);
                        if let Ok(dec) = rodio::Decoder::new(buf) {
                            if start_ms > 0 {
                                let _ = sink.try_seek(Duration::from_millis(start_ms));
                            }
                            sink.append(dec);
                            if start_muted {
                                sink.set_volume(0.0);
                            }
                            return Self {
                                clock_ms,
                                dsp_ms,
                                seek_req_ms,
                                has_seek,
                                stop_flag,
                                using_pipe_synth: false,
                                _stream: Some(stream),
                                sink: Some(sink),
                                ext_child: None,
                                synth_thread: None,
                            };
                        }
                    }
                }
            }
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
                    dsp_ms,
                    seek_req_ms,
                    has_seek,
                    stop_flag,
                    using_pipe_synth: false,
                    #[cfg(feature = "audio-native")]
                    _stream: None,
                    #[cfg(feature = "audio-native")]
                    sink: None,
                    ext_child: Some(child),
                    synth_thread: None,
                };
            }
        }

        // 2. Built-in Vocaloid-Formant + FM Piano + 130 BPM Synth via PipeWire/Pulse/ALSA pipe
        if let Some(handle) = spawn_pcm_pipe_synth(
            Arc::clone(&dsp_ms),
            Arc::clone(&seek_req_ms),
            Arc::clone(&has_seek),
            Arc::clone(&muted),
            Arc::clone(&paused),
            Arc::clone(&stop_flag),
            start_ms,
        ) {
            return Self {
                clock_ms,
                dsp_ms,
                seek_req_ms,
                has_seek,
                stop_flag,
                using_pipe_synth: true,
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
                    Arc::clone(&dsp_ms),
                    Arc::clone(&muted),
                    start_ms,
                ));
                return Self {
                    clock_ms,
                    dsp_ms,
                    seek_req_ms,
                    has_seek,
                    stop_flag,
                    using_pipe_synth: true,
                    _stream: Some(stream),
                    sink: Some(sink),
                    ext_child: None,
                    synth_thread: None,
                };
            }
        }

        Self {
            clock_ms,
            dsp_ms,
            seek_req_ms,
            has_seek,
            stop_flag,
            using_pipe_synth: false,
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

    pub fn jump_to(&self, ms: u64) {
        self.seek_req_ms.store(ms, Ordering::Relaxed);
        self.has_seek.store(true, Ordering::Relaxed);
        self.dsp_ms.store(ms, Ordering::Relaxed);
    }

    /// Return the continuous audio clock when our synth is driving playback (zero jitter!)
    pub fn audio_time_ms(&self) -> Option<u64> {
        if self.using_pipe_synth {
            Some(self.dsp_ms.load(Ordering::Relaxed))
        } else {
            None
        }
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
    dsp_ms: Arc<AtomicU64>,
    seek_req_ms: Arc<AtomicU64>,
    has_seek: Arc<AtomicBool>,
    muted: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    stop_flag: Arc<AtomicBool>,
    start_ms: u64,
) -> Option<thread::JoinHandle<()>> {
    let mut child = spawn_pcm_player()?;
    let mut stdin = child.stdin.take()?;

    let handle = thread::spawn(move || {
        let mut engine = SynthDsp::new(start_ms as f64 / 1000.0);
        const FRAMES_PER_CHUNK: usize = 1024;
        let mut pcm_bytes = vec![0u8; FRAMES_PER_CHUNK * 4];

        while !stop_flag.load(Ordering::Relaxed) {
            if has_seek.swap(false, Ordering::Relaxed) {
                engine.song_t = seek_req_ms.load(Ordering::Relaxed) as f64 / 1000.0;
            }
            let is_muted = muted.load(Ordering::Relaxed) || paused.load(Ordering::Relaxed);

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

            dsp_ms.store((engine.song_t * 1000.0) as u64, Ordering::Relaxed);

            // Blocking pipe write paces naturally to audio hardware rate with zero sleep-induced starvation!
            if stdin.write_all(&pcm_bytes).is_err() {
                break;
            }
        }

        drop(stdin);
        let _ = child.kill();
        let _ = child.wait();
    });

    Some(handle)
}

/// Additive Gaussian-Formant Vocaloid Synthesizer (guaranteed loud, bright, vowel-articulated singing!)
fn vowel_formants(v: u8) -> (f32, f32, f32) {
    match v % 5 {
        0 => (730.0, 1090.0, 2440.0), // /a/
        1 => (530.0, 1840.0, 2480.0), // /e/
        2 => (310.0, 2250.0, 2950.0), // /i/
        3 => (570.0, 860.0, 2410.0),  // /o/
        _ => (340.0, 920.0, 2240.0),  // /u/
    }
}

fn lyric_vowel_at(text: &str, step: usize) -> u8 {
    let mut vowels = [0u8; 32];
    let mut count = 0usize;
    for b in text.bytes() {
        let v = match b.to_ascii_lowercase() {
            b'a' => Some(0),
            b'e' => Some(1),
            b'i' | b'y' => Some(2),
            b'o' => Some(3),
            b'u' => Some(4),
            _ => None,
        };
        if let Some(code) = v {
            if count < vowels.len() {
                vowels[count] = code;
                count += 1;
            }
        }
    }
    if count == 0 {
        0
    } else {
        vowels[step % count]
    }
}

/// Phase-continuous stereo 130 BPM D-minor Vocaloid-Formant + FM Piano + Sub-Bass + Drum Synthesizer
struct SynthDsp {
    song_t: f64,
    phase_mod: f64,
    phase_arp: f64,
    phase_bass: f64,
    phase_kick: f64,
    phase_vox: f64,
    vox_freq_smooth: f64,
    rng: u32,
}

impl SynthDsp {
    fn new(start_t: f64) -> Self {
        Self {
            song_t: start_t,
            phase_mod: 0.0,
            phase_arp: 0.0,
            phase_bass: 0.0,
            phase_kick: 0.0,
            phase_vox: 0.0,
            vox_freq_smooth: 587.33,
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

    #[inline]
    fn vocaloid_sample(&mut self, f0: f32, vowel: u8, syll_phase: f32) -> f32 {
        let (f1, f2, f3) = vowel_formants(vowel);
        let p = (self.phase_vox as f32) * std::f32::consts::TAU;
        let mut sum = p.sin() * 0.65;
        let mut norm = 0.65f32;
        for k in 2..=9 {
            let kf = f0 * k as f32;
            if kf > 9000.0 {
                break;
            }
            let d1 = (kf - f1) / 220.0;
            let d2 = (kf - f2) / 300.0;
            let d3 = (kf - f3) / 420.0;
            let w = (-d1 * d1).exp() * 0.85
                + (-d2 * d2).exp() * 0.70
                + (-d3 * d3).exp() * 0.35
                + 0.08 / (k as f32);
            sum += (p * k as f32).sin() * w;
            norm += w;
        }
        // Soft consonant breath attack on syllable onset
        let breath = if syll_phase < 0.06 {
            self.noise() * (1.0 - syll_phase / 0.06) * 0.16
        } else {
            0.0
        };
        let env = (1.0 - (-syll_phase * 28.0).exp()) * (0.45 + 0.55 * (-syll_phase * 1.4).exp());
        ((sum / norm.max(1.0)) + breath) * env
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
        let step8 = (beat * 2.0).floor() as usize;
        let step16 = (beat * 4.0).floor() as usize;
        let step16_phase = (beat * 4.0).fract() as f32;

        // D natural minor / harmonic minor progression: Dm -> Bb -> C -> A7
        const ARP: [[f64; 8]; 4] = [
            [293.66, 349.23, 440.00, 587.33, 523.25, 440.00, 349.23, 329.63],
            [233.08, 293.66, 349.23, 466.16, 440.00, 349.23, 293.66, 261.63],
            [261.63, 329.63, 392.00, 523.25, 493.88, 392.00, 329.63, 293.66],
            [220.00, 277.18, 329.63, 440.00, 392.00, 329.63, 277.18, 246.94],
        ];
        // Soprano Vocaloid melody line (32-step 8th-note phrasing)
        const VOX_MELODY: [f64; 32] = [
            587.33, 587.33, 659.25, 698.46, 659.25, 587.33, 523.25, 440.00,
            466.16, 466.16, 523.25, 587.33, 523.25, 466.16, 440.00, 392.00,
            523.25, 523.25, 587.33, 659.25, 698.46, 659.25, 587.33, 523.25,
            554.37, 587.33, 659.25, 880.00, 783.99, 698.46, 659.25, 587.33,
        ];
        const BASS: [f64; 4] = [73.42, 58.27, 65.41, 55.00];

        let bar = (beat / 4.0).floor() as usize % 4;
        let arp_freq = ARP[bar][step16 % 8];
        let vox_target = if cue.scene == SceneId::ExecutionCount {
            880.0
        } else {
            VOX_MELODY[step8 % 32]
        };
        let bass_freq = BASS[bar];

        // Smooth portamento glide for singing voice + 5.5 Hz vibrato
        self.vox_freq_smooth += (vox_target - self.vox_freq_smooth) * 0.012;
        let vibrato = 1.0 + (t * std::f64::consts::TAU * 5.5).sin() * 0.007;
        let vox_freq = self.vox_freq_smooth * vibrato;

        self.phase_arp = (self.phase_arp + arp_freq * dt) % 1.0;
        self.phase_mod = (self.phase_mod + arp_freq * 2.0 * dt) % 1.0;
        self.phase_bass = (self.phase_bass + bass_freq * dt) % 1.0;
        self.phase_vox = (self.phase_vox + vox_freq * dt) % 1.0;

        // 1. Bright, front-and-center Vocaloid Singing Lead
        let vox_sig = if cue.scene != SceneId::SoloRhythmShred {
            let vowel = lyric_vowel_at(cue.text, step8);
            self.vocaloid_sample(vox_freq as f32, vowel, eighth_phase) * 0.44
        } else {
            0.0
        };

        // 2. Supporting FM piano arpeggio (tucked cleanly behind vocals)
        let env_arp = (-step16_phase * 5.2).exp();
        let fm = (self.phase_mod * std::f64::consts::TAU).sin() as f32 * 1.15 * env_arp;
        let arp_sig = ((self.phase_arp * std::f64::consts::TAU) as f32 + fm).sin() * env_arp * 0.13;

        // 3. Supporting 8th-note sub-bass
        let env_bass = (-eighth_phase * 3.0).exp();
        let bass_sig = if ms >= 5_490 {
            let b_raw = (self.phase_bass * std::f64::consts::TAU).sin() as f32
                + (self.phase_bass * 2.0 * std::f64::consts::TAU).sin() as f32 * 0.25;
            b_raw * env_bass * 0.17
        } else {
            0.0
        };

        // 4. 130 BPM Drums
        let mut kick = 0.0f32;
        let mut perc = 0.0f32;
        if ms >= 16_000 && cue.scene != SceneId::YouHaveLeft {
            let k_freq = 46.0 + 140.0 * (-beat_phase as f64 * 26.0).exp();
            self.phase_kick = (self.phase_kick + k_freq * dt) % 1.0;
            kick = (self.phase_kick * std::f64::consts::TAU).sin() as f32
                * (-beat_phase * 9.5).exp()
                * 0.26
                * cue.energy;

            let hat_env = (-eighth_phase * 28.0).exp();
            let n = self.noise();
            perc += n * hat_env * 0.05 * cue.energy;

            if (beat.floor() as usize) % 2 == 1 {
                let sn_env = (-beat_phase * 15.0).exp();
                perc += n * sn_env * 0.12 * cue.energy;
            }
        }

        // 5. Glitch stabs
        let mut glitch = 0.0f32;
        if matches!(cue.scene, SceneId::ChallengeIllegal | SceneId::ExecutionCount) && beat_phase < 0.14 {
            glitch = ((t * std::f64::consts::TAU * 440.0).sin().signum() as f32) * 0.06;
        }

        let pan = ((t * 1.4).sin() as f32) * 0.18;
        let left = (vox_sig + arp_sig * (1.0 - pan) + bass_sig + kick + perc + glitch)
            .clamp(-0.92, 0.92);
        let right = (vox_sig + arp_sig * (1.0 + pan) + bass_sig + kick + perc - glitch)
            .clamp(-0.92, 0.92);
        (left, right)
    }
}

#[cfg(feature = "audio-native")]
struct RodioSynthSource {
    dsp: SynthDsp,
    dsp_ms: Arc<AtomicU64>,
    muted: Arc<AtomicBool>,
    toggle: bool,
    pending_r: f32,
    counter: u32,
}

#[cfg(feature = "audio-native")]
impl RodioSynthSource {
    fn new(dsp_ms: Arc<AtomicU64>, muted: Arc<AtomicBool>, start_ms: u64) -> Self {
        Self {
            dsp: SynthDsp::new(start_ms as f64 / 1000.0),
            dsp_ms,
            muted,
            toggle: false,
            pending_r: 0.0,
            counter: 0,
        }
    }
}

#[cfg(feature = "audio-native")]
impl Iterator for RodioSynthSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.toggle = !self.toggle;
        if self.toggle {
            self.counter = self.counter.wrapping_add(1);
            if self.counter % 512 == 0 {
                self.dsp_ms
                    .store((self.dsp.song_t * 1000.0) as u64, Ordering::Relaxed);
            }
            if self.muted.load(Ordering::Relaxed) {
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
        let mut dsp = SynthDsp::new(20.0);
        let mut energy = 0.0f64;
        for _ in 0..4410 {
            let (l, r) = dsp.next_stereo();
            assert!(l.is_finite() && r.is_finite());
            energy += (l * l + r * r) as f64;
        }
        let rms = (energy / 8820.0).sqrt();
        assert!(rms > 0.05, "synth RMS too quiet: {}", rms);

        // Verify Vocaloid singing lead alone is strong & clear
        let mut vox_energy = 0.0f64;
        for i in 0..2205 {
            dsp.phase_vox = (dsp.phase_vox + 587.33 / SAMPLE_RATE as f64) % 1.0;
            let v = dsp.vocaloid_sample(587.33, 0, (i as f32) / 4410.0);
            vox_energy += (v * v) as f64;
        }
        let vox_rms = (vox_energy / 2205.0).sqrt();
        assert!(vox_rms > 0.15, "vocaloid RMS too quiet: {}", vox_rms);
    }
}
