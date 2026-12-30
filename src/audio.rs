use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
#[cfg(feature = "audio-native")]
use std::time::Duration;

use crate::lyrics::{cue_at, SceneId, BPM};
use crate::vocaloid::{cue_phoneme_plan, Phoneme, TimedPhoneme};
use crate::vocoder::load_vocoder_samples;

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
    dec_child: Option<Child>,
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

        // 1. User-supplied audio file (prefer ffmpeg -> pw-play/paplay on PipeWire for universal format & PipeWire support, then rodio, then ffplay)
        if let Some(path) = audio_path {
            if !start_muted {
                if let Some((dec_child, play_child)) = spawn_ffmpeg_pipe_player(path, start_ms) {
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
                        ext_child: Some(play_child),
                        dec_child: Some(dec_child),
                        synth_thread: None,
                    };
                }
            }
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
                                dec_child: None,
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
                    dec_child: None,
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
                dec_child: None,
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
                    dec_child: None,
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
            dec_child: None,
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
        if let Some(ref mut c) = self.dec_child {
            let _ = c.kill();
            let _ = c.wait();
        }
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

fn spawn_ffmpeg_pipe_player(path: &Path, start_ms: u64) -> Option<(Child, Child)> {
    let candidates: &[(&str, &[&str])] = &[
        ("pw-play", &["--raw", "--rate=44100", "--channels=2", "--format=s16", "-"]),
        ("paplay", &["--raw", "--rate=44100", "--channels=2", "--format=s16le", "-"]),
        ("aplay", &["-q", "-t", "raw", "-f", "S16_LE", "-r", "44100", "-c", "2", "-"]),
    ];
    let mut chosen = None;
    for &(bin, args) in candidates {
        if Command::new("sh")
            .args(["-c", &format!("command -v {} >/dev/null 2>&1", bin)])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            chosen = Some((bin, args));
            break;
        }
    }
    let (bin, args) = chosen?;

    let start_sec = format!("{:.3}", start_ms as f64 / 1000.0);
    let mut dec = Command::new("ffmpeg")
        .args(["-v", "quiet", "-ss", &start_sec, "-i"])
        .arg(path)
        .args(["-f", "s16le", "-ac", "2", "-ar", "44100", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let dec_out = dec.stdout.take()?;

    if let Ok(play) = Command::new(bin)
        .args(args)
        .stdin(dec_out)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        return Some((dec, play));
    }
    let _ = dec.kill();
    let _ = dec.wait();
    None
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
    let vocoder_track = load_vocoder_samples();

    let handle = thread::spawn(move || {
        let mut engine = SynthDsp::new(start_ms as f64 / 1000.0, vocoder_track);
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

/// Phase-continuous stereo 130 BPM D-minor Phoneme-Singing Vocaloid + FM Piano + Sub-Bass + Drum Synthesizer
struct SynthDsp {
    song_t: f64,
    phase_mod: f64,
    phase_arp: f64,
    phase_bass: f64,
    phase_kick: f64,
    phase_vox: f64,
    phase_vox_detune: f64,
    vox_freq_smooth: f64,
    cur_f1: f32,
    cur_f2: f32,
    cur_f3: f32,
    cached_cue_start: u64,
    phonemes: Vec<TimedPhoneme>,
    fricative_lp1: f32,
    fricative_lp2: f32,
    vocoder_track: Option<Vec<f32>>,
    reverb_buf: Vec<f32>,
    reverb_idx: usize,
    rng: u32,
}

impl SynthDsp {
    fn new(start_t: f64, vocoder_track: Option<Vec<f32>>) -> Self {
        Self {
            song_t: start_t,
            phase_mod: 0.0,
            phase_arp: 0.0,
            phase_bass: 0.0,
            phase_kick: 0.0,
            phase_vox: 0.0,
            phase_vox_detune: 0.0,
            vox_freq_smooth: 587.33,
            cur_f1: 560.0,
            cur_f2: 1220.0,
            cur_f3: 2450.0,
            cached_cue_start: u64::MAX,
            phonemes: Vec::new(),
            fricative_lp1: 0.0,
            fricative_lp2: 0.0,
            vocoder_track,
            reverb_buf: vec![0.0; 3528], // 80ms plate echo
            reverb_idx: 0,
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
    fn formant_voice(&mut self, f0: f32, f1: f32, f2: f32, f3: f32) -> f32 {
        // Smooth formant transitions so syllables glide naturally like UTAU/Vocaloid!
        self.cur_f1 += (f1 - self.cur_f1) * 0.025;
        self.cur_f2 += (f2 - self.cur_f2) * 0.025;
        self.cur_f3 += (f3 - self.cur_f3) * 0.025;

        let p1 = (self.phase_vox as f32) * std::f32::consts::TAU;
        let p2 = (self.phase_vox_detune as f32) * std::f32::consts::TAU;
        let mut sum = p1.sin() * 0.50 + p2.sin() * 0.16;
        let mut norm = 0.66f32;
        for k in 2..=14 {
            let kf = f0 * k as f32;
            if kf > 6500.0 {
                break;
            }
            let d1 = (kf - self.cur_f1) / 140.0;
            let d2 = (kf - self.cur_f2) / 210.0;
            let d3 = (kf - self.cur_f3) / 320.0;
            let w = (-d1 * d1).exp() * 1.15
                + (-d2 * d2).exp() * 0.90
                + (-d3 * d3).exp() * 0.35
                + 0.03 / (k as f32);
            sum += (p1 * k as f32).sin() * w;
            norm += w;
        }
        sum / norm.max(1.0)
    }

    #[inline]
    fn render_phoneme_vocal(&mut self, t: f64, dt: f64) -> f32 {
        // Locate active phoneme in compiled cue plan
        let mut active: Option<(Phoneme, f32, f32)> = None;
        for tp in &self.phonemes {
            if t >= tp.start_s && t < tp.end_s {
                let frac = ((t - tp.start_s) / (tp.end_s - tp.start_s).max(1e-4)) as f32;
                active = Some((tp.phoneme, frac, tp.freq_hz));
                break;
            }
        }
        let Some((ph, frac, target_hz)) = active else {
            return 0.0;
        };
        if ph == Phoneme::Sil {
            return 0.0;
        }

        // Smooth portamento + natural 5.2 Hz vibrato
        self.vox_freq_smooth += (target_hz as f64 - self.vox_freq_smooth) * 0.015;
        let vibrato = 1.0 + (t * std::f64::consts::TAU * 5.2).sin() * 0.0055;
        let f0 = (self.vox_freq_smooth * vibrato) as f32;
        self.phase_vox = (self.phase_vox + f0 as f64 * dt) % 1.0;
        self.phase_vox_detune = (self.phase_vox_detune + (f0 as f64 * 1.003) * dt) % 1.0;

        let n = self.noise();
        self.fricative_lp1 += (n - self.fricative_lp1) * 0.35;
        self.fricative_lp2 += (n - self.fricative_lp2) * 0.12;
        let high_sibilant = n - self.fricative_lp1;
        let mid_fricative = self.fricative_lp1 - self.fricative_lp2;

        // Continuous voicing envelope (stays full across connected voiced phonemes — no choppy dips!)
        let env = 1.0f32;

        match ph {
            // Soft, non-harsh sibilants & fricatives
            Phoneme::S => high_sibilant * 0.14 * env,
            Phoneme::SH | Phoneme::CH => mid_fricative * 0.16 * env,
            Phoneme::F | Phoneme::TH => (high_sibilant * 0.4 + mid_fricative * 0.6) * 0.10 * env,
            Phoneme::H => (self.fricative_lp1 * 0.15 + self.formant_voice(f0, 560.0, 1500.0, 2500.0) * 0.35) * env,
            Phoneme::Z => (high_sibilant * 0.08 + self.formant_voice(f0, 320.0, 1650.0, 2550.0) * 0.55) * env,
            Phoneme::V => (mid_fricative * 0.08 + self.formant_voice(f0, 320.0, 1100.0, 2250.0) * 0.65) * env,
            Phoneme::P | Phoneme::T | Phoneme::K => {
                if frac < 0.45 {
                    0.0
                } else {
                    let burst = (-((frac - 0.45) * 16.0)).exp();
                    let tone = match ph {
                        Phoneme::T => high_sibilant,
                        Phoneme::K => mid_fricative,
                        _ => self.fricative_lp2,
                    };
                    tone * burst * 0.18
                }
            }
            Phoneme::B | Phoneme::D | Phoneme::G => {
                if frac < 0.35 {
                    self.formant_voice(f0 * 0.5, 240.0, 900.0, 2200.0) * 0.18
                } else {
                    let burst = (-((frac - 0.35) * 14.0)).exp();
                    (mid_fricative * burst * 0.12)
                        + self.formant_voice(f0, 380.0, 1400.0, 2400.0) * 0.55
                }
            }
            _ => {
                let ((f1a, f2a, f3a), (f1b, f2b, f3b)) = ph.formants();
                let glide = ((frac - 0.2) / 0.65).clamp(0.0, 1.0);
                let f1 = f1a + (f1b - f1a) * glide;
                let f2 = f2a + (f2b - f2a) * glide;
                let f3 = f3a + (f3b - f3a) * glide;
                let gain = if ph.is_vowel() { 0.88 } else { 0.58 };
                self.formant_voice(f0, f1, f2, f3) * gain * env
            }
        }
    }

    fn next_stereo(&mut self) -> (f32, f32) {
        let dt = 1.0 / SAMPLE_RATE as f64;
        let t = self.song_t;
        self.song_t += dt;

        let ms = (t * 1000.0) as u64;
        let cue = cue_at(ms);
        if self.cached_cue_start != cue.start_ms {
            self.cached_cue_start = cue.start_ms;
            self.phonemes = cue_phoneme_plan(cue);
        }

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

        // D natural minor / harmonic minor progression: Dm -> Bb -> C -> A7
        const ARP: [[f64; 8]; 4] = [
            [293.66, 349.23, 440.00, 587.33, 523.25, 440.00, 349.23, 329.63],
            [233.08, 293.66, 349.23, 466.16, 440.00, 349.23, 293.66, 261.63],
            [261.63, 329.63, 392.00, 523.25, 493.88, 392.00, 329.63, 293.66],
            [220.00, 277.18, 329.63, 440.00, 392.00, 329.63, 277.18, 246.94],
        ];
        const BASS: [f64; 4] = [73.42, 58.27, 65.41, 55.00];

        let bar = (beat / 4.0).floor() as usize % 4;
        let arp_freq = ARP[bar][step16 % 8];
        let bass_freq = BASS[bar];

        self.phase_arp = (self.phase_arp + arp_freq * dt) % 1.0;
        self.phase_mod = (self.phase_mod + arp_freq * 2.0 * dt) % 1.0;
        self.phase_bass = (self.phase_bass + bass_freq * dt) % 1.0;

        // 1. Singing Lead: prefer pre-vocoded Piper Neural Female Vocals if cached, else phoneme Vocaloid
        let (vox_l, vox_r) = if let Some(ref track) = self.vocoder_track {
            let idx = (t * SAMPLE_RATE as f64) as usize;
            let dry = if idx < track.len() { track[idx] } else { 0.0 };
            let r_len = self.reverb_buf.len();
            let delayed = self.reverb_buf[self.reverb_idx];
            let chor_idx = (self.reverb_idx + r_len - 520) % r_len; // ~11.8ms stereo chorus
            let chor = self.reverb_buf[chor_idx];
            self.reverb_buf[self.reverb_idx] = dry + delayed * 0.28;
            self.reverb_idx = (self.reverb_idx + 1) % r_len;
            (
                (dry * 0.72 + delayed * 0.16),
                (dry * 0.68 + chor * 0.22 + delayed * 0.14),
            )
        } else {
            let v = self.render_phoneme_vocal(t, dt) * 0.56;
            (v, v)
        };

        // 2. Supporting FM piano arpeggio
        let env_arp = (-step16_phase * 5.2).exp();
        let fm = (self.phase_mod * std::f64::consts::TAU).sin() as f32 * 1.15 * env_arp;
        let arp_sig = ((self.phase_arp * std::f64::consts::TAU) as f32 + fm).sin() * env_arp * 0.11;

        // 3. Supporting 8th-note sub-bass
        let env_bass = (-eighth_phase * 3.0).exp();
        let bass_sig = if ms >= 5_490 {
            let b_raw = (self.phase_bass * std::f64::consts::TAU).sin() as f32
                + (self.phase_bass * 2.0 * std::f64::consts::TAU).sin() as f32 * 0.25;
            b_raw * env_bass * 0.14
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
                * 0.21
                * cue.energy;

            let hat_env = (-eighth_phase * 28.0).exp();
            let n = self.noise();
            perc += n * hat_env * 0.04 * cue.energy;

            if (beat.floor() as usize) % 2 == 1 {
                let sn_env = (-beat_phase * 15.0).exp();
                perc += n * sn_env * 0.10 * cue.energy;
            }
        }

        // 5. Glitch stabs
        let mut glitch = 0.0f32;
        if matches!(cue.scene, SceneId::ChallengeIllegal | SceneId::ExecutionCount) && beat_phase < 0.14 {
            glitch = ((t * std::f64::consts::TAU * 440.0).sin().signum() as f32) * 0.05;
        }

        let pan = ((t * 1.4).sin() as f32) * 0.18;
        let left = (vox_l + arp_sig * (1.0 - pan) + bass_sig + kick + perc + glitch)
            .clamp(-0.92, 0.92);
        let right = (vox_r + arp_sig * (1.0 + pan) + bass_sig + kick + perc - glitch)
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
            dsp: SynthDsp::new(start_ms as f64 / 1000.0, load_vocoder_samples()),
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
        let mut dsp = SynthDsp::new(20.0, None);
        let mut energy = 0.0f64;
        for _ in 0..4410 {
            let (l, r) = dsp.next_stereo();
            assert!(l.is_finite() && r.is_finite());
            energy += (l * l + r * r) as f64;
        }
        let rms = (energy / 8820.0).sqrt();
        assert!(rms > 0.05, "synth RMS too quiet: {}", rms);

        // Verify phoneme-articulated Vocaloid singing lead produces strong, intelligible output
        let mut vox_dsp = SynthDsp::new(0.1, None);
        let cue0 = cue_at(100);
        vox_dsp.phonemes = cue_phoneme_plan(cue0);
        assert!(!vox_dsp.phonemes.is_empty());
        let mut vox_energy = 0.0f64;
        let dt = 1.0 / SAMPLE_RATE as f64;
        for i in 0..22_050 {
            let v = vox_dsp.render_phoneme_vocal(0.1 + i as f64 * dt, dt);
            assert!(v.is_finite());
            vox_energy += (v * v) as f64;
        }
        let vox_rms = (vox_energy / 22_050.0).sqrt();
        assert!(vox_rms > 0.12, "vocaloid RMS too quiet: {}", vox_rms);
    }
}
