use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::lyrics::{cue_at, LyricCue, SceneId, CUES, TRACK_DURATION_MS};

const SAMPLE_RATE: f32 = 44_100.0;
const N_BANDS: usize = 24;

#[derive(Clone, Copy)]
struct BiquadBp {
    b0: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BiquadBp {
    fn new(freq_hz: f32, q: f32) -> Self {
        let w0 = std::f32::consts::TAU * freq_hz / SAMPLE_RATE;
        let alpha = w0.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self {
            b0: alpha / a0,
            b2: -alpha / a0,
            a1: (-2.0 * w0.cos()) / a0,
            a2: (1.0 - alpha) / a0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

pub fn piper_dir() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(home).join(".local/share/world-execute-me/piper"))
}

pub fn cache_path() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(home).join(".local/share/world-execute-me/vocoder_sung_v1.s16"))
}

pub fn piper_ready() -> bool {
    let Some(dir) = piper_dir() else {
        return false;
    };
    dir.join("piper").exists() && dir.join("en_US-kristin-medium.onnx").exists()
}

/// Download Piper Linux binary & female neural voice model into ~/.local/share/world-execute-me/piper/
pub fn setup_piper_voice() -> Result<(), String> {
    let dir = piper_dir().ok_or("HOME not set")?;
    fs::create_dir_all(&dir).map_err(|e| format!("mkdir failed: {}", e))?;

    let piper_bin = dir.join("piper");
    if !piper_bin.exists() {
        eprintln!("[world.execute(me);] Downloading Piper TTS runtime...");
        let tgz = dir.join("piper.tar.gz");
        let st = Command::new("curl")
            .args([
                "-fsSL",
                "-o",
                tgz.to_str().unwrap_or("piper.tar.gz"),
                "https://github.com/rhasspy/piper/releases/download/2023.11.14-2/piper_linux_x86_64.tar.gz",
            ])
            .status()
            .map_err(|e| format!("curl failed: {}", e))?;
        if !st.success() {
            return Err("Failed to download piper_linux_x86_64.tar.gz".to_string());
        }
        let st2 = Command::new("tar")
            .args(["-xzf", "piper.tar.gz", "--strip-components=1"])
            .current_dir(&dir)
            .status()
            .map_err(|e| format!("tar failed: {}", e))?;
        let _ = fs::remove_file(&tgz);
        if !st2.success() {
            return Err("Failed to extract Piper tarball".to_string());
        }
    }

    let onnx = dir.join("en_US-kristin-medium.onnx");
    if !onnx.exists() {
        eprintln!("[world.execute(me);] Downloading female neural voice (en_US-kristin-medium)...");
        for suffix in ["", ".json"] {
            let url = format!(
                "https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/kristin/medium/en_US-kristin-medium.onnx{}",
                suffix
            );
            let out = dir.join(format!("en_US-kristin-medium.onnx{}", suffix));
            let st = Command::new("curl")
                .args(["-fsSL", "-o", out.to_str().unwrap_or("model"), &url])
                .status()
                .map_err(|e| format!("curl failed: {}", e))?;
            if !st.success() {
                return Err(format!("Failed to download {}", url));
            }
        }
    }
    Ok(())
}

fn clean_lyric_for_tts(text: &str) -> String {
    text.replace("LO-O-OVE", "loooove")
        .replace("A.D.", "A D")
        .replace("B.C.", "B C")
        .replace("AC", "A C")
        .replace("DC", "D C")
        .replace("EIN · DOS · TROIS · NE · FEM · LIU", "ine, dos, twah, neh, fem, lyoo")
        .replace("world.execute(me);", "world execute me")
        .replace('—', ",")
        .replace('·', ",")
}

fn read_wav_mono_f32(path: &Path) -> Option<(u32, Vec<f32>)> {
    let data = fs::read(path).ok()?;
    if data.len() < 44 || &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12usize;
    let mut sr = 22_050u32;
    let mut pcm_bytes: &[u8] = &[];
    while pos + 8 <= data.len() {
        let id = &data[pos..pos + 4];
        let sz = u32::from_le_bytes(data[pos + 4..pos + 8].try_into().ok()?) as usize;
        let body_start = pos + 8;
        let body_end = (body_start + sz).min(data.len());
        if id == b"fmt " && sz >= 16 {
            sr = u32::from_le_bytes(data[body_start + 4..body_start + 8].try_into().ok()?);
        } else if id == b"data" {
            pcm_bytes = &data[body_start..body_end];
            break;
        }
        pos = body_end + (sz & 1);
    }
    let mut samples = Vec::with_capacity(pcm_bytes.len() / 2);
    for chunk in pcm_bytes.chunks_exact(2) {
        let s = i16::from_le_bytes([chunk[0], chunk[1]]);
        samples.push(s as f32 / 32768.0);
    }
    Some((sr, samples))
}

/// Resample mono audio cleanly to 44.1 kHz
fn resample_linear(src: &[f32], src_sr: u32, dst_sr: u32) -> Vec<f32> {
    if src.is_empty() || src_sr == 0 {
        return Vec::new();
    }
    if src_sr == dst_sr {
        return src.to_vec();
    }
    let ratio = src_sr as f64 / dst_sr as f64;
    let out_len = ((src.len() as f64) / ratio).ceil() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let p = i as f64 * ratio;
        let i0 = (p.floor() as usize).min(src.len() - 1);
        let i1 = (i0 + 1).min(src.len() - 1);
        let frac = (p - i0 as f64) as f32;
        out.push(src[i0] + (src[i1] - src[i0]) * frac);
    }
    out
}

/// Hann-windowed OLA time-stretch (fits speech phrase into target musical length without changing formants!)
fn time_stretch_ola(src: &[f32], target_len: usize) -> Vec<f32> {
    if src.is_empty() || target_len == 0 {
        return vec![0.0; target_len];
    }
    if src.len() <= target_len {
        let mut out = vec![0.0; target_len];
        out[..src.len()].copy_from_slice(src);
        return out;
    }
    let win = 1400usize; // ~31ms grain at 44.1kHz
    let hop_out = win / 2;
    let speed = src.len() as f64 / target_len as f64;
    let hop_in = (hop_out as f64 * speed).max(1.0);
    let mut out = vec![0.0f32; target_len + win];
    let mut norm = vec![0.0f32; target_len + win];

    let mut pos_out = 0usize;
    let mut pos_in = 0.0f64;
    while pos_out < target_len && (pos_in as usize) < src.len() {
        let in_i = pos_in as usize;
        for k in 0..win {
            if in_i + k >= src.len() || pos_out + k >= out.len() {
                break;
            }
            let h = 0.5 * (1.0 - (std::f32::consts::TAU * k as f32 / win as f32).cos());
            out[pos_out + k] += src[in_i + k] * h;
            norm[pos_out + k] += h;
        }
        pos_out += hop_out;
        pos_in += hop_in;
    }
    out.truncate(target_len);
    for i in 0..target_len {
        if norm[i] > 1e-4 {
            out[i] /= norm[i];
        }
    }
    out
}

/// Trim leading & trailing silence from Piper WAV so lyric hits right on the beat
fn trim_silence(src: &[f32]) -> &[f32] {
    let thresh = 0.012f32;
    let start = src.iter().position(|&x| x.abs() > thresh).unwrap_or(0);
    let end = src.iter().rposition(|&x| x.abs() > thresh).map(|i| i + 1).unwrap_or(src.len());
    if start < end {
        &src[start..end]
    } else {
        src
    }
}

fn melody_hz_for_cue(cue: &LyricCue, progress: f32) -> f32 {
    // Authentic D-minor female soprano melody contours per section (349-698 Hz)
    let contour: &[f32] = match cue.scene {
        SceneId::BootPowerOn => &[392.00, 440.00, 466.16, 523.25, 466.16, 440.00, 392.00, 440.00],
        SceneId::WorldExecuteDrop => &[440.00, 523.25, 466.16, 440.00, 392.00, 349.23],
        SceneId::GeometryDim | SceneId::SineAndLimits => {
            &[440.00, 440.00, 466.16, 523.25, 466.16, 440.00, 392.00, 440.00]
        }
        SceneId::PolarityTimeTravel => &[392.00, 440.00, 523.25, 466.16, 440.00, 392.00, 349.23, 329.63],
        SceneId::ChorusOne => &[440.00, 523.25, 587.33, 659.25, 587.33, 523.25, 466.16, 440.00],
        SceneId::TaxonomyOntology => &[392.00, 440.00, 466.16, 440.00, 392.00, 349.23, 329.63],
        SceneId::SoloRhythmShred => &[440.00, 466.16, 587.33, 523.25, 466.16, 440.00],
        SceneId::VibrationComplete => &[440.00, 523.25, 659.25, 587.33, 523.25, 440.00],
        SceneId::YouHaveLeft => &[349.23, 329.63, 293.66, 261.63],
        SceneId::ChallengeIllegal => &[466.16, 523.25, 587.33, 659.25, 587.33, 523.25],
        SceneId::ExecutionCount => &[659.25, 587.33, 659.25, 698.46, 659.25, 523.25, 440.00],
        SceneId::AlgebraicLoveEnd => &[440.00, 466.16, 523.25, 466.16, 440.00, 392.00, 349.23],
        SceneId::ToggleTrance => &[440.00],
    };
    let idx = ((progress * contour.len() as f32).floor() as usize).min(contour.len() - 1);
    contour[idx]
}

/// Build the full 213s 24-band ERB-scale Singing Vocoder vocal track from Piper neural TTS
pub fn build_vocoder_cache_if_needed() -> Option<PathBuf> {
    let out_path = cache_path()?;
    if out_path.exists() {
        return Some(out_path);
    }
    if !piper_ready() {
        return None;
    }
    let dir = piper_dir()?;
    let tmp_dir = std::env::temp_dir().join(format!("wem_piper_{}", std::process::id()));
    fs::create_dir_all(&tmp_dir).ok()?;

    // 1. Batch-generate all lyric line WAVs via one `piper --json-input` process
    let mut json_lines = String::new();
    let mut wav_paths: Vec<(usize, PathBuf)> = Vec::new();
    for (idx, cue) in CUES.iter().enumerate() {
        if cue.text.is_empty() || cue.text.starts_with('[') {
            continue;
        }
        let wav = tmp_dir.join(format!("cue_{:02}.wav", idx));
        let clean = clean_lyric_for_tts(cue.text).replace('"', "");
        if clean.trim().is_empty() {
            continue;
        }
        json_lines.push_str(&format!(
            "{{\"text\":\"{}\",\"output_file\":\"{}\"}}\n",
            clean,
            wav.display()
        ));
        wav_paths.push((idx, wav));
    }

    let mut child = Command::new(dir.join("piper"))
        .args([
            "--model",
            dir.join("en_US-kristin-medium.onnx").to_str()?,
            "--json-input",
            "--length_scale",
            "0.85",
        ])
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(json_lines.as_bytes());
    }
    let status = child.wait().ok()?;
    if !status.success() {
        let _ = fs::remove_dir_all(&tmp_dir);
        return None;
    }

    // 2. Place time-aligned neural female speech onto the full 213s timeline
    let total_samples = ((TRACK_DURATION_MS as f64 / 1000.0) * SAMPLE_RATE as f64) as usize;
    let mut speech_track = vec![0.0f32; total_samples];
    for (idx, wav_path) in wav_paths {
        let cue = &CUES[idx];
        let Some((sr, raw)) = read_wav_mono_f32(&wav_path) else {
            continue;
        };
        let trimmed = trim_silence(&raw);
        let resampled = resample_linear(trimmed, sr, SAMPLE_RATE as u32);
        let start_s = ((cue.start_ms as f64 / 1000.0) * SAMPLE_RATE as f64) as usize;
        let max_s = (((cue.end_ms.saturating_sub(cue.start_ms)) as f64 / 1000.0) * SAMPLE_RATE as f64) as usize;
        let max_s = max_s.min(total_samples.saturating_sub(start_s));
        if max_s < 1000 {
            continue;
        }
        let mut aligned = time_stretch_ola(&resampled, max_s);
        let fade_len = aligned.len().min(440);
        for k in 0..fade_len {
            let g = k as f32 / fade_len as f32;
            aligned[k] *= g;
            let tail = aligned.len() - 1 - k;
            aligned[tail] *= g;
        }
        for (i, &v) in aligned.iter().enumerate() {
            speech_track[start_s + i] = v;
        }
    }
    let _ = fs::remove_dir_all(&tmp_dir);

    // 3. 24-Band ERB-Scale Singing Channel Vocoder + Consonant Bypass + Female Presence Blend!
    let mut ana_filters = Vec::with_capacity(N_BANDS);
    let mut syn_filters = Vec::with_capacity(N_BANDS);
    for b in 0..N_BANDS {
        let frac = b as f32 / (N_BANDS - 1) as f32;
        let f = 140.0 * (7600.0f32 / 140.0).powf(frac);
        ana_filters.push(BiquadBp::new(f, 6.5));
        syn_filters.push(BiquadBp::new(f, 6.5));
    }
    let mut envs = [0.0f32; N_BANDS];
    let attack = 0.012f32;  // ~2ms
    let release = 0.0018f32; // ~13ms

    let mut phase_c = 0.0f64;
    let mut smooth_hz = 440.0f32;
    let mut hp_prev_in = 0.0f32;
    let mut hp_prev_out = 0.0f32;
    let mut rng = 0xCAFE_BABEu32;

    let mut sung = vec![0.0f32; total_samples];
    for i in 0..total_samples {
        let s = speech_track[i];
        let t = i as f64 / SAMPLE_RATE as f64;
        let ms = (t * 1000.0) as u64;
        let cue = cue_at(ms);
        let dur = cue.end_ms.saturating_sub(cue.start_ms).max(1) as f32;
        let prog = (ms.saturating_sub(cue.start_ms) as f32 / dur).clamp(0.0, 1.0);
        let target_hz = melody_hz_for_cue(cue, prog);

        smooth_hz += (target_hz - smooth_hz) * 0.0015;
        let vib = 1.0 + (t * std::f64::consts::TAU * 5.2).sin() as f32 * 0.006;
        let f0 = smooth_hz * vib;
        phase_c = (phase_c + f0 as f64 / SAMPLE_RATE as f64) % 1.0;

        // Bright harmonic Vocaloid carrier (sawtooth + octave harmonic + subtle airy breath)
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        let breath = ((rng as f32) / (u32::MAX as f32)) * 2.0 - 1.0;
        let p = phase_c as f32;
        let carrier = (p * 2.0 - 1.0) * 0.65
            + (p * std::f32::consts::TAU * 2.0).sin() * 0.25
            + breath * 0.08;

        let mut voc_sum = 0.0f32;
        let mut low_e = 0.0f32;
        let mut high_e = 0.0f32;
        for b in 0..N_BANDS {
            let ab = ana_filters[b].process(s).abs();
            let c_coef = if ab > envs[b] { attack } else { release };
            envs[b] += (ab - envs[b]) * c_coef;
            let sb = syn_filters[b].process(carrier);
            voc_sum += sb * envs[b];
            if b < 8 {
                low_e += envs[b];
            } else if b >= 16 {
                high_e += envs[b];
            }
        }

        // High-pass Kristin's crisp consonants & upper formants (> ~1.8 kHz) — strips spoken pitch while keeping crisp English diction!
        let hp = 0.78 * (hp_prev_out + s - hp_prev_in);
        hp_prev_in = s;
        hp_prev_out = hp;
        let unvoiced_boost = if high_e > low_e * 0.65 { 0.95 } else { 0.42 };

        // Pure melodic singing vocoder body + crisp high-passed consonant/formant articulation
        sung[i] = voc_sum * 4.0 + hp * unvoiced_boost;
    }

    // Soft limiter & normalize peak to 0.88, write as raw s16le cache file
    let peak = sung.iter().fold(0.01f32, |m, &x| m.max(x.abs()));
    let norm = (0.88 / peak).min(3.5);

    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let f = File::create(&out_path).ok()?;
    let mut w = BufWriter::new(f);
    for &x in &sung {
        let q = (x * norm).clamp(-0.98, 0.98);
        let s16 = (q * 32767.0) as i16;
        let _ = w.write_all(&s16.to_le_bytes());
    }
    let _ = w.flush();
    Some(out_path)
}

pub fn load_vocoder_samples() -> Option<Vec<f32>> {
    let path = build_vocoder_cache_if_needed()?;
    let f = File::open(path).ok()?;
    let mut r = BufReader::new(f);
    let mut bytes = Vec::new();
    r.read_to_end(&mut bytes).ok()?;
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for ch in bytes.chunks_exact(2) {
        let s = i16::from_le_bytes([ch[0], ch[1]]);
        out.push(s as f32 / 32768.0);
    }
    Some(out)
}
