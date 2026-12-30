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

/// Second-order bandpass resonator for Vocaloid-style vowel formant filtering
#[derive(Clone, Copy)]
struct FormantBandpass {
    a1: f32,
    a2: f32,
    b0: f32,
    z1: f32,
    z2: f32,
}

impl FormantBandpass {
    fn new() -> Self {
        Self {
            a1: 0.0,
            a2: 0.0,
            b0: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn tune(&mut self, freq_hz: f32, bw_hz: f32) {
        let r = (-std::f32::consts::PI * bw_hz / SAMPLE_RATE as f32).exp();
        let w = std::f32::consts::TAU * freq_hz / SAMPLE_RATE as f32;
        self.a1 = -2.0 * r * w.cos();
        self.a2 = r * r;
        self.b0 = (1.0 - r * r) * 0.5;
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x - self.a1 * self.z1 - self.a2 * self.z2;
        self.z2 = self.z1;
        self.z1 = y;
        y
    }
}

/// Phase-continuous stereo 130 BPM D-minor Vocaloid-Formant + FM Piano + Sub-Bass + Drum Synthesizer
struct SynthDsp {
    song_t: f64,
    phase_lead: f64,
    phase_mod: f64,
    phase_arp: f64,
    phase_bass: f64,
    phase_kick: f64,
    phase_vox: f64,
    vox_freq_smooth: f64,
    f1: FormantBandpass,
    f2: FormantBandpass,
    f3: FormantBandpass,
    last_vowel: u8,
    rng: u32,
}

impl SynthDsp {
    fn new(start_t: f64) -> Self {
        let mut s = Self {
            song_t: start_t,
            phase_lead: 0.0,
            phase_mod: 0.0,
            phase_arp: 0.0,
            phase_bass: 0.0,
            phase_kick: 0.0,
            phase_vox: 0.0,
            vox_freq_smooth: 587.33,
            f1: FormantBandpass::new(),
            f2: FormantBandpass::new(),
            f3: FormantBandpass::new(),
            last_vowel: 255,
            rng: 0xCAFE_BABE,
        };
        s.set_vowel(0);
        s
    }

    fn set_vowel(&mut self, v: u8) {
        if self.last_vowel == v {
            return;
        }
        self.last_vowel = v;
        let (f1, f2, f3) = match v % 5 {
            0 => (730.0, 1090.0, 2440.0), // /a/
            1 => (530.0, 1840.0, 2480.0), // /e/
            2 => (290.0, 2290.0, 3010.0), // /i/
            3 => (570.0, 840.0, 2410.0),  // /o/
            _ => (330.0, 920.0, 2240.0),  // /u/
        };
        self.f1.tune(f1, 75.0);
        self.f2.tune(f2, 100.0);
        self.f3.tune(f3, 140.0);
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
            880.0 // screaming high A5 during EXECUTION!
        } else {
            VOX_MELODY[step8 % 32]
        };
        let bass_freq = BASS[bar];

        // Smooth portamento glide for singing voice + 5.5 Hz vibrato
        self.vox_freq_smooth += (vox_target - self.vox_freq_smooth) * 0.008;
        let vibrato = 1.0 + (t * std::f64::consts::TAU * 5.5).sin() * 0.0065;
        let vox_freq = self.vox_freq_smooth * vibrato;

        self.phase_arp = (self.phase_arp + arp_freq * dt) % 1.0;
        self.phase_mod = (self.phase_mod + arp_freq * 2.0 * dt) % 1.0;
        self.phase_lead = (self.phase_lead + vox_target * dt) % 1.0;
        self.phase_bass = (self.phase_bass + bass_freq * dt) % 1.0;
        self.phase_vox = (self.phase_vox + vox_freq * dt) % 1.0;

        // 1. Singing Vocaloid Formant Voice (synchronized to lyric syllables!)
        let mut vox_sig = 0.0f32;
        if cue.scene != SceneId::SoloRhythmShred {
            // Cycle vowels smoothly with syllable rhythm
            let vowel_idx = ((step8 + (cue.text.len() % 5)) % 5) as u8;
            self.set_vowel(vowel_idx);

            // Sawtooth glottal excitation + subtle breath aspiration
            let saw = (self.phase_vox as f32 * 2.0 - 1.0) * 0.85 + self.noise() * 0.04;
            let formants = self.f1.process(saw) * 1.1
                + self.f2.process(saw) * 0.85
                + self.f3.process(saw) * 0.45;
            let syll_env = (1.0 - (-eighth_phase * 22.0).exp()) * (-eighth_phase * 1.8).exp();
            vox_sig = formants * syll_env * (0.28 + cue.energy * 0.12);
        }

        // 2. Classical-electronic FM bell / piano arpeggio
        let env_arp = (-step16_phase * 4.8).exp();
        let fm = (self.phase_mod * std::f64::consts::TAU).sin() as f32 * 1.25 * env_arp;
        let arp_sig = ((self.phase_arp * std::f64::consts::TAU) as f32 + fm).sin() * env_arp * 0.18;

        // 3. Driving 8th-note sub-bass
        let env_bass = (-eighth_phase * 2.8).exp();
        let bass_sig = if ms >= 5_490 {
            let b_raw = (self.phase_bass * std::f64::consts::TAU).sin() as f32
                + (self.phase_bass * 2.0 * std::f64::consts::TAU).sin() as f32 * 0.3;
            b_raw * env_bass * 0.24
        } else {
            0.0
        };

        // 4. 130 BPM Drums (kick in hard after 16s!)
        let mut kick = 0.0f32;
        let mut perc = 0.0f32;
        if ms >= 16_000 && cue.scene != SceneId::YouHaveLeft {
            let k_freq = 46.0 + 140.0 * (-beat_phase as f64 * 26.0).exp();
            self.phase_kick = (self.phase_kick + k_freq * dt) % 1.0;
            kick = (self.phase_kick * std::f64::consts::TAU).sin() as f32
                * (-beat_phase * 9.5).exp()
                * 0.36
                * cue.energy;

            let hat_env = (-eighth_phase * 28.0).exp();
            let n = self.noise();
            perc += n * hat_env * 0.07 * cue.energy;

            if (beat.floor() as usize) % 2 == 1 {
                let sn_env = (-beat_phase * 15.0).exp();
                perc += n * sn_env * 0.16 * cue.energy;
            }
        }

        // 5. Glitch / Execution stabs
        let mut glitch = 0.0f32;
        if matches!(cue.scene, SceneId::ChallengeIllegal | SceneId::ExecutionCount) && beat_phase < 0.14 {
            glitch = ((t * std::f64::consts::TAU * 440.0).sin().signum() as f32) * 0.08;
        }

        let pan = ((t * 1.4).sin() as f32) * 0.20;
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
    }
}
