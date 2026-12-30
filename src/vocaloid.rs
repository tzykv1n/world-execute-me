use crate::lyrics::{LyricCue, SceneId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phoneme {
    // Vowels
    AA, AE, AH, AO, EH, ER, IH, IY, UH, UW,
    // Diphthongs
    AY, EY, OW, AW, OY,
    // Voiceless fricatives / affricates
    S, SH, CH, F, TH, H,
    // Voiced fricatives
    Z, V,
    // Plosives
    P, T, K, B, D, G,
    // Nasals & Liquids
    M, N, L, R, W, Y,
    // Brief breath pause
    Sil,
}

impl Phoneme {
    pub fn is_vowel(self) -> bool {
        matches!(
            self,
            Phoneme::AA
                | Phoneme::AE
                | Phoneme::AH
                | Phoneme::AO
                | Phoneme::EH
                | Phoneme::ER
                | Phoneme::IH
                | Phoneme::IY
                | Phoneme::UH
                | Phoneme::UW
                | Phoneme::AY
                | Phoneme::EY
                | Phoneme::OW
                | Phoneme::AW
                | Phoneme::OY
        )
    }

    pub fn formants(self) -> ((f32, f32, f32), (f32, f32, f32)) {
        // Female vocal tract scaling (~1.18x F1/F2/F3) for bright Vocaloid timbre
        let (a, b) = match self {
            Phoneme::AA => ((730.0, 1090.0, 2440.0), (730.0, 1090.0, 2440.0)),
            Phoneme::AE => ((660.0, 1720.0, 2410.0), (660.0, 1720.0, 2410.0)),
            Phoneme::AH => ((560.0, 1220.0, 2450.0), (560.0, 1220.0, 2450.0)),
            Phoneme::AO => ((570.0, 840.0, 2410.0), (570.0, 840.0, 2410.0)),
            Phoneme::EH => ((530.0, 1840.0, 2480.0), (530.0, 1840.0, 2480.0)),
            Phoneme::ER => ((490.0, 1350.0, 1690.0), (490.0, 1350.0, 1690.0)),
            Phoneme::IH => ((390.0, 1990.0, 2550.0), (390.0, 1990.0, 2550.0)),
            Phoneme::IY => ((290.0, 2320.0, 3050.0), (290.0, 2320.0, 3050.0)),
            Phoneme::UH => ((440.0, 1020.0, 2240.0), (440.0, 1020.0, 2240.0)),
            Phoneme::UW => ((310.0, 880.0, 2240.0), (310.0, 880.0, 2240.0)),
            Phoneme::AY => ((730.0, 1090.0, 2440.0), (290.0, 2320.0, 3050.0)),
            Phoneme::EY => ((530.0, 1840.0, 2480.0), (290.0, 2320.0, 3050.0)),
            Phoneme::OW => ((570.0, 840.0, 2410.0), (310.0, 880.0, 2240.0)),
            Phoneme::AW => ((730.0, 1090.0, 2440.0), (310.0, 880.0, 2240.0)),
            Phoneme::OY => ((570.0, 840.0, 2410.0), (290.0, 2320.0, 3050.0)),
            Phoneme::M => ((280.0, 900.0, 2200.0), (280.0, 900.0, 2200.0)),
            Phoneme::N => ((280.0, 1450.0, 2500.0), (280.0, 1450.0, 2500.0)),
            Phoneme::L => ((350.0, 1100.0, 2600.0), (350.0, 1100.0, 2600.0)),
            Phoneme::R => ((420.0, 1300.0, 1650.0), (420.0, 1300.0, 1650.0)),
            Phoneme::W => ((310.0, 760.0, 2200.0), (310.0, 760.0, 2200.0)),
            Phoneme::Y => ((290.0, 2250.0, 2950.0), (290.0, 2250.0, 2950.0)),
            _ => ((500.0, 1500.0, 2500.0), (500.0, 1500.0, 2500.0)),
        };
        (
            (a.0 * 1.18, a.1 * 1.18, a.2 * 1.15),
            (b.0 * 1.18, b.1 * 1.18, b.2 * 1.15),
        )
    }

    pub fn rel_dur(self) -> f32 {
        if self.is_vowel() {
            3.2
        } else {
            match self {
                Phoneme::Sil => 0.8,
                Phoneme::P | Phoneme::T | Phoneme::K | Phoneme::B | Phoneme::D | Phoneme::G => 0.65,
                Phoneme::S | Phoneme::SH | Phoneme::CH | Phoneme::F | Phoneme::TH => 0.85,
                _ => 0.95,
            }
        }
    }
}

fn word_phonemes(word: &str) -> Vec<Phoneme> {
    use Phoneme::*;
    let clean: String = word
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    match clean.as_str() {
        "switch" => vec![S, W, IH, CH],
        "on" => vec![AA, N],
        "the" => vec![TH, AH],
        "power" => vec![P, AW, ER],
        "line" => vec![L, AY, N],
        "remember" => vec![R, IH, M, EH, M, B, ER],
        "to" => vec![T, UW],
        "put" => vec![P, UH, T],
        "protection" => vec![P, R, OW, T, EH, K, SH, AH, N],
        "lay" => vec![L, EY],
        "down" => vec![D, AW, N],
        "your" => vec![Y, AO, R],
        "pieces" => vec![P, IY, S, AH, Z],
        "and" => vec![AE, N, D],
        "lets" => vec![L, EH, T, S],
        "begin" => vec![B, IH, G, IH, N],
        "object" => vec![AA, B, CH, EH, K, T],
        "creation" => vec![K, R, IY, EY, SH, AH, N],
        "fill" => vec![F, IH, L],
        "in" => vec![IH, N],
        "my" => vec![M, AY],
        "data" => vec![D, EY, T, AH],
        "parameters" => vec![P, ER, AE, M, IH, T, ER, Z],
        "initialization" => vec![IH, N, IH, SH, AH, L, AY, Z, EY, SH, AH, N],
        "set" => vec![S, EH, T],
        "up" => vec![AH, P],
        "our" => vec![AW, ER],
        "new" => vec![N, UW],
        "world" | "worldexecuteme" => vec![W, ER, L, D, Sil, EH, K, S, IH, K, Y, UW, T, Sil, M, IY],
        "simulation" => vec![S, IH, M, Y, UW, L, EY, SH, AH, N],
        "execute" => vec![EH, K, S, IH, K, Y, UW, T],
        "me" => vec![M, IY],
        "if" => vec![IH, F],
        "im" => vec![AY, M],
        "a" => vec![AH],
        "of" => vec![AH, V],
        "points" => vec![P, OY, N, T, S],
        "then" => vec![TH, EH, N],
        "i" => vec![AY],
        "will" => vec![W, IH, L],
        "give" => vec![G, IH, V],
        "you" => vec![Y, UW],
        "dimension" => vec![D, AY, M, EH, N, SH, AH, N],
        "circle" => vec![S, ER, K, AH, L],
        "circumference" => vec![S, ER, K, AH, M, F, ER, AH, N, S],
        "sine" => vec![S, AY, N],
        "wave" => vec![W, EY, V],
        "can" => vec![K, AE, N],
        "sit" => vec![S, IH, T],
        "all" => vec![AO, L],
        "tangents" => vec![T, AE, N, CH, AH, N, T, S],
        "approach" => vec![AH, P, R, OW, CH],
        "infinity" => vec![IH, N, F, IH, N, IH, T, IY],
        "be" => vec![B, IY],
        "limitations" => vec![L, IH, M, IH, T, EY, SH, AH, N, Z],
        "current" => vec![K, ER, AH, N, T],
        "ac" => vec![EY, S, IY],
        "dc" => vec![D, IY, S, IY],
        "blind" => vec![B, L, AY, N, D],
        "vision" => vec![V, IH, SH, AH, N],
        "so" => vec![S, OW],
        "dizzy" => vec![D, IH, Z, IY],
        "oh" => vec![OW],
        "we" => vec![W, IY],
        "travel" => vec![T, R, AE, V, AH, L],
        "ad" => vec![EY, D, IY],
        "bc" => vec![B, IY, S, IY],
        "unite" => vec![Y, UW, N, AY, T],
        "deeply" => vec![D, IY, P, L, IY],
        "stimulations" => vec![S, T, IH, M, Y, UW, L, EY, SH, AH, N, Z],
        "satisfaction" => vec![S, AE, T, IH, S, F, AE, K, SH, AH, N],
        "make" => vec![M, EY, K],
        "happy" => vec![H, AE, P, IY],
        "run" => vec![R, AH, N],
        "execution" => vec![EH, K, S, IH, K, Y, UW, SH, AH, N],
        "though" => vec![TH, OW],
        "are" => vec![AA, R],
        "trapped" => vec![T, R, AE, P, T],
        "this" => vec![TH, IH, S],
        "strange" => vec![S, T, R, EY, N, CH],
        "an" => vec![AE, N],
        "eggplant" => vec![EH, G, P, L, AE, N, T],
        "nutrients" => vec![N, UW, T, R, IY, AH, N, T, S],
        "tomato" => vec![T, OW, M, EY, T, OW],
        "antioxidants" => vec![AE, N, T, IY, AA, K, S, IH, D, AH, N, T, S],
        "tabby" => vec![T, AE, B, IY],
        "cat" => vec![K, AE, T],
        "purr" => vec![P, ER],
        "for" => vec![F, AO, R],
        "enjoyment" => vec![EH, N, CH, OY, M, AH, N, T],
        "only" => vec![OW, N, L, IY],
        "god" => vec![G, AA, D],
        "youre" => vec![Y, AO, R],
        "proof" => vec![P, R, UW, F],
        "existence" => vec![EH, G, Z, IH, S, T, AH, N, S],
        "gender" => vec![CH, EH, N, D, ER],
        "f" => vec![EH, F],
        "m" => vec![EH, M],
        "do" => vec![D, UW],
        "whatever" => vec![W, AA, T, EH, V, ER],
        "from" => vec![F, R, AH, M],
        "am" => vec![EY, EH, M],
        "pm" => vec![P, IY, EH, M],
        "role" => vec![R, OW, L],
        "s" => vec![EH, S],
        "enter" => vec![EH, N, T, ER],
        "trance" => vec![T, R, AE, N, S],
        "feel" => vec![F, IY, L],
        "vibrations" => vec![V, AY, B, R, EY, SH, AH, N, Z],
        "finally" => vec![F, AY, N, AH, L, IY],
        "completion" => vec![K, AH, M, P, L, IY, SH, AH, N],
        "have" => vec![H, AE, V],
        "left" => vec![L, EH, F, T],
        "isolation" => vec![AY, S, OW, L, EY, SH, AH, N],
        "erase" => vec![IY, R, EY, S],
        "pointless" => vec![P, OY, N, T, L, AH, S],
        "fragments" => vec![F, R, AE, G, M, AH, N, T, S],
        "maybe" => vec![M, EY, B, IY],
        "wont" => vec![W, OW, N, T],
        "disheartened" => vec![D, IH, S, H, AA, R, T, AH, N, D],
        "challenging" => vec![CH, AE, L, AH, N, CH, IH, N],
        "made" => vec![M, EY, D],
        "some" => vec![S, AH, M],
        "illegal" => vec![IH, L, IY, G, AH, L],
        "arguments" => vec![AA, R, G, Y, UW, M, AH, N, T, S],
        "ein" => vec![AY, N],
        "dos" => vec![D, OW, S],
        "trois" => vec![T, W, AA],
        "ne" => vec![N, EH],
        "fem" => vec![F, EH, M],
        "liu" => vec![L, Y, UW],
        "them" => vec![TH, EH, M],
        "ive" => vec![AY, V],
        "studied" => vec![S, T, AH, D, IY, D],
        "how" => vec![H, AW],
        "properly" => vec![P, R, AA, P, ER, L, IY],
        "looove" | "love" => vec![L, AH, AH, AH, V],
        "question" => vec![K, W, EH, S, CH, AH, N],
        "answer" => vec![AE, N, S, ER],
        "know" => vec![N, OW],
        "algebraic" => vec![AE, L, CH, AH, B, R, EY, IH, K],
        "expression" => vec![EH, K, S, P, R, EH, SH, AH, N],
        "free" => vec![F, R, IY],
        _ => {
            // Smart fallback for any punctuation/unknown token
            let mut out = Vec::new();
            for ch in clean.chars() {
                out.push(match ch {
                    'a' => AE,
                    'e' => EH,
                    'i' | 'y' => IY,
                    'o' => OW,
                    'u' => UW,
                    's' => S,
                    't' => T,
                    'n' => N,
                    'r' => R,
                    'l' => L,
                    'm' => M,
                    'd' => D,
                    'k' | 'c' => K,
                    'p' => P,
                    'f' => F,
                    'v' => V,
                    'z' => Z,
                    _ => AH,
                });
            }
            out
        }
    }
}

pub struct TimedPhoneme {
    pub start_s: f64,
    pub end_s: f64,
    pub phoneme: Phoneme,
    pub freq_hz: f32,
}

/// Compile a LyricCue into timed Vocaloid singing phonemes mapped onto the D-minor melody
pub fn cue_phoneme_plan(cue: &LyricCue) -> Vec<TimedPhoneme> {
    if cue.text.is_empty() || cue.text.starts_with('[') {
        return Vec::new();
    }
    let mut seq = Vec::new();
    for w in cue.text.split_whitespace() {
        let mut wp = word_phonemes(w);
        if !wp.is_empty() {
            seq.append(&mut wp);
            seq.push(Phoneme::Sil);
        }
    }
    if seq.is_empty() {
        return Vec::new();
    }

    // D-minor female soprano/mezzo contour (349-698 Hz, matching female F1/F2 scale)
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

    let total_dur = ((cue.end_ms.saturating_sub(cue.start_ms)) as f64 / 1000.0).max(0.25);
    // Keep singing crisp within ~88% of the cue window so phrase endings breathe naturally
    let active_dur = (total_dur * 0.88).min(total_dur - 0.05).max(0.2);
    let total_weight: f32 = seq.iter().map(|p| p.rel_dur()).sum::<f32>().max(1.0);

    let mut out = Vec::with_capacity(seq.len());
    let mut cur_t = cue.start_ms as f64 / 1000.0;
    let mut vowel_idx = 0usize;

    for ph in seq {
        let dur = active_dur * (ph.rel_dur() as f64 / total_weight as f64);
        let freq = contour[vowel_idx % contour.len()];
        if ph.is_vowel() {
            vowel_idx += 1;
        }
        out.push(TimedPhoneme {
            start_s: cur_t,
            end_s: cur_t + dur,
            phoneme: ph,
            freq_hz: freq,
        });
        cur_t += dur;
    }
    out
}
