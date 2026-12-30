#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneId {
    BootPowerOn,       // 00:00.0 - 00:14.9 | CRT BIOS / Lain Powerlines / TRON Grid
    WorldExecuteDrop,  // 00:14.9 - 00:29.3 | world.execute(me); / Matrix / 3D Torus / HAL 9000
    GeometryDim,       // 00:29.3 - 00:36.8 | 4D Tesseract / Fourier Epicycles / FMA Ring
    SineAndLimits,     // 00:36.8 - 00:44.0 | Sine Tangent / Mandelbrot + Hollow Purple
    PolarityTimeTravel,// 00:44.0 - 00:58.8 | AC->DC / Uzumaki / Steins;Gate AD-BC / EVA LCL
    ChorusOne,         // 00:58.8 - 01:14.5 | Danmaku / Bad Apple!! / Blade Runner / Cage
    SoloRhythmShred,   // 01:14.5 - 01:43.2 | Lorenz + 3D Torus + 4K Mania + Twin Peaks + Akira
    TaxonomyOntology,  // 01:43.2 - 01:58.4 | Eggplant / Tomato / Schrodinger Cat / Godel + Severance
    ToggleTrance,      // 01:58.4 - 02:12.2 | Dark Hour / Velvet Chains / Julia Trance / Guru Meditation
    VibrationComplete, // 02:12.2 - 02:24.0 | Chladni Nodal Waves / Fibonacci Spiral
    YouHaveLeft,       // 02:24.0 - 02:35.0 | DDLC you.chr ENOENT / Rain World / Hollow Knight Void
    ChallengeIllegal,  // 02:35.0 - 02:49.6 | GC Erase / SIGNALIS / Elden Ring Boss / Windows BSOD
    ExecutionCount,    // 02:49.6 - 03:09.0 | rm -rf /* Linux Self-Kill + 12-Language EXECUTION + 1..6
    AlgebraicLoveEnd,  // 03:09.0 - 03:30.5 | Dead Kernel SRAM Ghost -> Operating System Not Found
}

#[allow(dead_code)]
impl SceneId {
    pub fn name(self) -> &'static str {
        match self {
            SceneId::BootPowerOn => "LAYER 01 // WIRED BOOT",
            SceneId::WorldExecuteDrop => "WORLD.EXECUTE(ME); // HAL 9000",
            SceneId::GeometryDim => "MANIFOLD // TESSERACT & EPICYCLES",
            SceneId::SineAndLimits => "CALCULUS // TANGENTS & HOLLOW PURPLE",
            SceneId::PolarityTimeTravel => "WORLDLINE // STEINS;GATE & TARDIS",
            SceneId::ChorusOne => "SIMULATION // BAD APPLE!! & DANMAKU",
            SceneId::SoloRhythmShred => "OVERDRIVE // LORENZ, AKIRA & 4K MANIA",
            SceneId::TaxonomyOntology => "ONTOLOGY // SCHRÖDINGER & MDR",
            SceneId::ToggleTrance => "MUTATION // DARK HOUR & GURU MEDITATION",
            SceneId::VibrationComplete => "RESONANCE // CHLADNI & PHI",
            SceneId::YouHaveLeft => "ENOENT // YOU.CHR NOT FOUND",
            SceneId::ChallengeIllegal => "BSOD // ILLEGAL ARGUMENTS",
            SceneId::ExecutionCount => "RM -RF /* // MULTILINGUAL EXECUTION",
            SceneId::AlgebraicLoveEnd => "0x7C00 // OS NOT FOUND",
        }
    }

    pub fn index(self) -> usize {
        match self {
            SceneId::BootPowerOn => 1,
            SceneId::WorldExecuteDrop => 2,
            SceneId::GeometryDim => 3,
            SceneId::SineAndLimits => 4,
            SceneId::PolarityTimeTravel => 5,
            SceneId::ChorusOne => 6,
            SceneId::SoloRhythmShred => 7,
            SceneId::TaxonomyOntology => 8,
            SceneId::ToggleTrance => 9,
            SceneId::VibrationComplete => 10,
            SceneId::YouHaveLeft => 11,
            SceneId::ChallengeIllegal => 12,
            SceneId::ExecutionCount => 13,
            SceneId::AlgebraicLoveEnd => 14,
        }
    }

    pub fn from_index(idx: usize) -> Option<Self> {
        match idx {
            1 => Some(SceneId::BootPowerOn),
            2 => Some(SceneId::WorldExecuteDrop),
            3 => Some(SceneId::GeometryDim),
            4 => Some(SceneId::SineAndLimits),
            5 => Some(SceneId::PolarityTimeTravel),
            6 => Some(SceneId::ChorusOne),
            7 => Some(SceneId::SoloRhythmShred),
            8 => Some(SceneId::TaxonomyOntology),
            9 => Some(SceneId::ToggleTrance),
            10 => Some(SceneId::VibrationComplete),
            11 => Some(SceneId::YouHaveLeft),
            12 => Some(SceneId::ChallengeIllegal),
            13 => Some(SceneId::ExecutionCount),
            14 => Some(SceneId::AlgebraicLoveEnd),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct LyricCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: &'static str,
    pub keyword: Option<&'static str>,
    pub scene: SceneId,
    pub java_line: usize,
    pub energy: f32,
    pub refs: &'static [&'static str],
}

pub const TRACK_DURATION_MS: u64 = 211_000;
pub const BPM: f32 = 130.0;

// Calibrated directly to the real 212.3s Miracle Milk waveform milestones
pub const CUES: &[LyricCue] = &[
    LyricCue {
        start_ms: 0,
        end_ms: 1_740,
        text: "Switch on the power line",
        keyword: Some("POWER ON"),
        scene: SceneId::BootPowerOn,
        java_line: 10,
        energy: 0.25,
        refs: &["LAIN_WIRED", "CHOBITS_BOOT", "GODDRINKSJAVA"],
    },
    LyricCue {
        start_ms: 1_740,
        end_ms: 3_870,
        text: "Remember to put on PROTECTION",
        keyword: Some("PROTECTION"),
        scene: SceneId::BootPowerOn,
        java_line: 12,
        energy: 0.35,
        refs: &["EVA_MAGI_LCL", "CAFEBABE", "LAIN_WIRED"],
    },
    LyricCue {
        start_ms: 3_870,
        end_ms: 5_490,
        text: "Lay down your pieces",
        keyword: None,
        scene: SceneId::BootPowerOn,
        java_line: 15,
        energy: 0.40,
        refs: &["GODDRINKSJAVA", "TRON_GRID"],
    },
    LyricCue {
        start_ms: 5_490,
        end_ms: 7_440,
        text: "And let's begin OBJECT CREATION",
        keyword: Some("OBJECT CREATION"),
        scene: SceneId::BootPowerOn,
        java_line: 17,
        energy: 0.50,
        refs: &["GODDRINKSJAVA", "TRON_GRID", "CAFEBABE"],
    },
    LyricCue {
        start_ms: 7_440,
        end_ms: 10_090,
        text: "Fill in my data parameters",
        keyword: None,
        scene: SceneId::BootPowerOn,
        java_line: 20,
        energy: 0.55,
        refs: &["CHOBITS_BOOT", "GODDRINKSJAVA"],
    },
    LyricCue {
        start_ms: 10_090,
        end_ms: 11_095,
        text: "INITIALIZATION",
        keyword: Some("INITIALIZATION"),
        scene: SceneId::BootPowerOn,
        java_line: 22,
        energy: 0.65,
        refs: &["EVA_MAGI_LCL", "LAIN_WIRED", "THE_MATRIX"],
    },
    LyricCue {
        start_ms: 11_095,
        end_ms: 13_700,
        text: "Set up our new world",
        keyword: None,
        scene: SceneId::BootPowerOn,
        java_line: 26,
        energy: 0.65,
        refs: &["GODDRINKSJAVA", "TRON_GRID"],
    },
    LyricCue {
        start_ms: 13_700,
        end_ms: 14_900,
        text: "And let's begin the SIMULATION",
        keyword: Some("SIMULATION"),
        scene: SceneId::BootPowerOn,
        java_line: 30,
        energy: 0.80,
        refs: &["THE_MATRIX", "GITS_1995", "HGTTG_42"],
    },
    LyricCue {
        start_ms: 14_900,
        end_ms: 29_300,
        text: "world.execute(me);",
        keyword: Some("WORLD.EXECUTE(ME);"),
        scene: SceneId::WorldExecuteDrop,
        java_line: 31,
        energy: 0.92,
        refs: &["KEY_INGREDIENT", "THE_MATRIX", "GITS_1995", "NAVIER_STOKES"],
    },
    LyricCue {
        start_ms: 29_300,
        end_ms: 33_000,
        text: "If I'm a set of points, then I will give you my DIMENSION",
        keyword: Some("DIMENSION"),
        scene: SceneId::GeometryDim,
        java_line: 35,
        energy: 0.72,
        refs: &["TESSERACT_4D", "GODDRINKSJAVA"],
    },
    LyricCue {
        start_ms: 33_000,
        end_ms: 36_800,
        text: "If I'm a circle, then I will give you my CIRCUMFERENCE",
        keyword: Some("CIRCUMFERENCE"),
        scene: SceneId::GeometryDim,
        java_line: 42,
        energy: 0.75,
        refs: &["FOURIER_3B1B", "FMA_CIRCLE"],
    },
    LyricCue {
        start_ms: 36_800,
        end_ms: 40_400,
        text: "If I'm a sine wave, then you can sit on all my TANGENTS",
        keyword: Some("TANGENTS"),
        scene: SceneId::SineAndLimits,
        java_line: 49,
        energy: 0.78,
        refs: &["FOURIER_3B1B", "LAIN_WIRED"],
    },
    LyricCue {
        start_ms: 40_400,
        end_ms: 44_000,
        text: "If I approach infinity, then you can be my LIMITATIONS",
        keyword: Some("LIMITATIONS"),
        scene: SceneId::SineAndLimits,
        java_line: 55,
        energy: 0.82,
        refs: &["MANDELBROT_JULIA", "JJK_LIMITLESS"],
    },
    LyricCue {
        start_ms: 44_000,
        end_ms: 47_500,
        text: "Switch my current to AC to DC",
        keyword: Some("AC ⇄ DC"),
        scene: SceneId::PolarityTimeTravel,
        java_line: 61,
        energy: 0.84,
        refs: &["RAILGUN_TESLA", "GODDRINKSJAVA"],
    },
    LyricCue {
        start_ms: 47_500,
        end_ms: 51_200,
        text: "And then blind my vision — so dizzy, so dizzy",
        keyword: Some("SO DIZZY"),
        scene: SceneId::PolarityTimeTravel,
        java_line: 65,
        energy: 0.86,
        refs: &["UZUMAKI", "SANDEVISTAN"],
    },
    LyricCue {
        start_ms: 51_200,
        end_ms: 54_900,
        text: "Oh, we can travel to A.D. to B.C.",
        keyword: Some("617 AD ⇄ 3691 BC"),
        scene: SceneId::PolarityTimeTravel,
        java_line: 70,
        energy: 0.88,
        refs: &["STEINS_GATE", "TIME_617_3691"],
    },
    LyricCue {
        start_ms: 54_900,
        end_ms: 58_800,
        text: "And we can unite — so deeply, so deeply",
        keyword: Some("UNITE"),
        scene: SceneId::PolarityTimeTravel,
        java_line: 74,
        energy: 0.90,
        refs: &["EVA_MAGI_LCL", "NAVIER_STOKES"],
    },
    LyricCue {
        start_ms: 58_800,
        end_ms: 62_400,
        text: "If I can, if I can give you all the STIMULATIONS",
        keyword: Some("STIMULATIONS"),
        scene: SceneId::ChorusOne,
        java_line: 78,
        energy: 0.95,
        refs: &["TOUHOU_DANMAKU", "CONWAY_LIFE"],
    },
    LyricCue {
        start_ms: 62_400,
        end_ms: 66_200,
        text: "Then I can, then I can be your only SATISFACTION",
        keyword: Some("SATISFACTION"),
        scene: SceneId::ChorusOne,
        java_line: 81,
        energy: 0.95,
        refs: &["PORTAL_APERTURE", "GODDRINKSJAVA"],
    },
    LyricCue {
        start_ms: 66_200,
        end_ms: 70_400,
        text: "If I can make you happy, I will run the EXECUTION",
        keyword: Some("EXECUTION"),
        scene: SceneId::ChorusOne,
        java_line: 88,
        energy: 1.00,
        refs: &["EVA_MAGI_LCL", "NIER_YORHA", "UNDERTALE_DETERMINATION"],
    },
    LyricCue {
        start_ms: 70_400,
        end_ms: 74_500,
        text: "Though we are trapped in this strange, strange SIMULATION",
        keyword: Some("TRAPPED"),
        scene: SceneId::ChorusOne,
        java_line: 93,
        energy: 0.88,
        refs: &["THE_MATRIX", "PROJECT_MOON", "HARUHI_CLOSED_SPACE"],
    },
    LyricCue {
        start_ms: 74_500,
        end_ms: 103_200,
        text: "[ INSTRUMENTAL // 130 BPM PIANO & GUITAR OVERDRIVE ]",
        keyword: Some("OVERDRIVE"),
        scene: SceneId::SoloRhythmShred,
        java_line: 94,
        energy: 0.94,
        refs: &["LORENZ_CHAOS", "RHYTHM_OSU_BMS", "KEY_INGREDIENT", "NAVIER_STOKES"],
    },
    LyricCue {
        start_ms: 103_200,
        end_ms: 106_900,
        text: "If I'm an eggplant, then I will give you my NUTRIENTS",
        keyword: Some("NUTRIENTS"),
        scene: SceneId::TaxonomyOntology,
        java_line: 98,
        energy: 0.76,
        refs: &["GODDRINKSJAVA", "FEYNMAN_137"],
    },
    LyricCue {
        start_ms: 106_900,
        end_ms: 110_600,
        text: "If I'm a tomato, then I will give you ANTIOXIDANTS",
        keyword: Some("ANTIOXIDANTS"),
        scene: SceneId::TaxonomyOntology,
        java_line: 104,
        energy: 0.78,
        refs: &["GODDRINKSJAVA", "NAVIER_STOKES"],
    },
    LyricCue {
        start_ms: 110_600,
        end_ms: 114_300,
        text: "If I'm a tabby cat, then I will purr for your ENJOYMENT",
        keyword: Some("PURR // |ALIVE⟩+|DEAD⟩"),
        scene: SceneId::TaxonomyOntology,
        java_line: 111,
        energy: 0.80,
        refs: &["SCHRODINGER_CAT", "RAIN_WORLD"],
    },
    LyricCue {
        start_ms: 114_300,
        end_ms: 118_400,
        text: "If I'm the only God, then you're the proof of my EXISTENCE",
        keyword: Some("PROOF OF EXISTENCE"),
        scene: SceneId::TaxonomyOntology,
        java_line: 117,
        energy: 0.88,
        refs: &["GODEL_PROOF", "DESCARTES_COGITO", "HARUHI_CLOSED_SPACE"],
    },
    LyricCue {
        start_ms: 118_400,
        end_ms: 122_100,
        text: "Switch my gender to F to M, and then do whatever from AM to PM",
        keyword: Some("F ⇄ M // AM ⇄ PM"),
        scene: SceneId::ToggleTrance,
        java_line: 122,
        energy: 0.88,
        refs: &["STEINS_GATE", "PERSONA_DARK_HOUR"],
    },
    LyricCue {
        start_ms: 122_100,
        end_ms: 126_000,
        text: "Oh, switch my role to S to M — so we can enter the TRANCE",
        keyword: Some("S ⇄ M // THE TRANCE"),
        scene: SceneId::ToggleTrance,
        java_line: 127,
        energy: 0.94,
        refs: &["PERSONA_DARK_HOUR", "MANDELBROT_JULIA", "SANDEVISTAN"],
    },
    LyricCue {
        start_ms: 126_000,
        end_ms: 132_200,
        text: "[ SYNTHESIS // TRANCE MODULATION ]",
        keyword: Some("THE TRANCE"),
        scene: SceneId::ToggleTrance,
        java_line: 130,
        energy: 0.92,
        refs: &["MANDELBROT_JULIA", "TOUHOU_DANMAKU"],
    },
    LyricCue {
        start_ms: 132_200,
        end_ms: 137_200,
        text: "If I can, if I can feel your VIBRATIONS",
        keyword: Some("VIBRATIONS"),
        scene: SceneId::VibrationComplete,
        java_line: 135,
        energy: 0.92,
        refs: &["CHLADNI_PLATES", "NAVIER_STOKES"],
    },
    LyricCue {
        start_ms: 137_200,
        end_ms: 144_000,
        text: "Then I can, then I can finally be COMPLETION",
        keyword: Some("COMPLETION"),
        scene: SceneId::VibrationComplete,
        java_line: 138,
        energy: 0.95,
        refs: &["PORTAL_APERTURE", "CARDIOID_LOVE", "PROJECT_MOON"],
    },
    LyricCue {
        start_ms: 144_000,
        end_ms: 148_200,
        text: "Though you have left... you have left... you have left... me in ISOLATION",
        keyword: Some("ISOLATION // 404"),
        scene: SceneId::YouHaveLeft,
        java_line: 144,
        energy: 0.45,
        refs: &["DDLC_MONIKA", "DEADBEEF_404", "RAIN_WORLD", "HOLLOW_KNIGHT"],
    },
    LyricCue {
        start_ms: 148_200,
        end_ms: 155_200,
        text: "If I can, if I can erase all the pointless fragments",
        keyword: Some("ERASE"),
        scene: SceneId::ChallengeIllegal,
        java_line: 147,
        energy: 0.72,
        refs: &["GC_MARK_SWEEP", "OMORI_WHITESPACE", "NIER_YORHA"],
    },
    LyricCue {
        start_ms: 155_200,
        end_ms: 162_200,
        text: "Then maybe, then maybe you won't leave me so disheartened",
        keyword: Some("ACHTUNG"),
        scene: SceneId::ChallengeIllegal,
        java_line: 150,
        energy: 0.80,
        refs: &["SIGNALIS_ACHTUNG", "MADOKA_RUNES"],
    },
    LyricCue {
        start_ms: 162_200,
        end_ms: 169_600,
        text: "CHALLENGING YOUR GOD — you have made some ILLEGAL ARGUMENTS",
        keyword: Some("ILLEGAL ARGUMENTS"),
        scene: SceneId::ChallengeIllegal,
        java_line: 153,
        energy: 1.00,
        refs: &["ELDEN_GOD_SLAIN", "GURREN_DRILL", "FORK_BOMB", "SCP_079", "TEMPLEOS_NOD"],
    },
    LyricCue {
        start_ms: 169_600,
        end_ms: 177_000,
        text: "EXECUTION! EXECUTION! EXECUTION! EXECUTION!",
        keyword: Some("EXECUTION"),
        scene: SceneId::ExecutionCount,
        java_line: 155,
        energy: 1.00,
        refs: &["ULTRAKILL_STYLE", "UNDERTALE_DETERMINATION", "ELDEN_GOD_SLAIN"],
    },
    LyricCue {
        start_ms: 177_000,
        end_ms: 184_600,
        text: "EXECUTION! EXECUTION! EXECUTION! EXECUTION!",
        keyword: Some("RM -RF /*"),
        scene: SceneId::ExecutionCount,
        java_line: 156,
        energy: 1.00,
        refs: &["ULTRAKILL_STYLE", "SANDEVISTAN", "FORK_BOMB"],
    },
    LyricCue {
        start_ms: 184_600,
        end_ms: 189_200,
        text: "EIN · DOS · TROIS · NE · FEM · LIU — EXECUTION!",
        keyword: Some("EIN DOS TROIS NE FEM LIU"),
        scene: SceneId::ExecutionCount,
        java_line: 157,
        energy: 1.00,
        refs: &["MULTILINGUAL_COUNT", "PROJECT_MOON", "EVA_MAGI_LCL"],
    },
    LyricCue {
        start_ms: 189_200,
        end_ms: 194_600,
        text: "If I can, if I can give them all the EXECUTION",
        keyword: Some("EXECUTION"),
        scene: SceneId::AlgebraicLoveEnd,
        java_line: 158,
        energy: 0.90,
        refs: &["NIER_YORHA", "PROJECT_MOON"],
    },
    LyricCue {
        start_ms: 194_600,
        end_ms: 199_200,
        text: "I've studied, I've studied how to properly LO-O-OVE",
        keyword: Some("LO-O-OVE"),
        scene: SceneId::AlgebraicLoveEnd,
        java_line: 160,
        energy: 0.85,
        refs: &["CARDIOID_LOVE", "CHOBITS_BOOT", "PORTAL_APERTURE"],
    },
    LyricCue {
        start_ms: 199_200,
        end_ms: 203_600,
        text: "Question me, question me — I know the algebraic expression of LO-O-OVE",
        keyword: Some("(x²+y²-1)³ = x²y³"),
        scene: SceneId::AlgebraicLoveEnd,
        java_line: 162,
        energy: 0.88,
        refs: &["CARDIOID_LOVE", "GODEL_PROOF", "FEYNMAN_137"],
    },
    LyricCue {
        start_ms: 203_600,
        end_ms: 206_800,
        text: "Though you are free, I am trapped — trapped in LO-O-OVE",
        keyword: Some("TRAPPED IN LOVE"),
        scene: SceneId::AlgebraicLoveEnd,
        java_line: 164,
        energy: 0.72,
        refs: &["NIER_YORHA", "PROJECT_MOON", "DDLC_MONIKA"],
    },
    LyricCue {
        start_ms: 206_800,
        end_ms: 211_000,
        text: "... EXECUTION.  [OPERATING SYSTEM NOT FOUND]",
        keyword: Some("OS NOT FOUND"),
        scene: SceneId::AlgebraicLoveEnd,
        java_line: 166,
        energy: 0.15,
        refs: &["GODDRINKSJAVA", "LAIN_WIRED", "DEADBEEF_404"],
    },
];

pub fn cue_at(ms: u64) -> &'static LyricCue {
    let mut best = &CUES[0];
    for c in CUES {
        if ms >= c.start_ms {
            best = c;
        } else {
            break;
        }
    }
    best
}

pub fn scene_start_ms(scene: SceneId) -> u64 {
    for c in CUES {
        if c.scene == scene {
            return c.start_ms;
        }
    }
    0
}
