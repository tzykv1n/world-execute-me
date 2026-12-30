#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefCategory {
    MiliLore,
    AnimeVN,
    Games,
    MathPhysics,
    ComputerScience,
    CinemaLiterature,
}

impl RefCategory {
    pub fn tag(self) -> &'static str {
        match self {
            RefCategory::MiliLore => "MILI/LORE",
            RefCategory::AnimeVN => "ANIME/VN",
            RefCategory::Games => "GAMES",
            RefCategory::MathPhysics => "MATH/PHYS",
            RefCategory::ComputerScience => "CS/LINUX",
            RefCategory::CinemaLiterature => "CULT/LIT",
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct Reference {
    pub id: &'static str,
    pub category: RefCategory,
    pub title: &'static str,
    pub origin: &'static str,
    pub detail: &'static str,
}

pub const REFERENCES: &[Reference] = &[
    // --- MILI & PROJECT MOON LORE ---
    Reference {
        id: "GODDRINKSJAVA",
        category: RefCategory::MiliLore,
        title: "GodDrinksJava.java",
        origin: "Mili — Miracle Milk (2016) / momocashew",
        detail: "Official pseudo-Java source from MV/booklet; @author momocashew, @lyrics hibiyasleep.",
    },
    Reference {
        id: "KEY_INGREDIENT",
        category: RefCategory::MiliLore,
        title: "Key Ingredient & Miracle Milk",
        origin: "Mili (2016 / 2022)",
        detail: "D minor ~130 BPM classical-electronic fusion; acoustic piano arpeggios + glitch percussion.",
    },
    Reference {
        id: "PROJECT_MOON",
        category: RefCategory::MiliLore,
        title: "The Library / Distortion / Sinners",
        origin: "Library of Ruina & Limbus Company (Mili OST)",
        detail: "Carmen's voice, Angela's simulation cage, 12 Sinners index, golden bough resonance.",
    },
    Reference {
        id: "MULTILINGUAL_COUNT",
        category: RefCategory::MiliLore,
        title: "Ein, Dos, Trois, Ne, Fem, Liu",
        origin: "Mili signature multilingual motif",
        detail: "1-6 counted in German, Spanish, French, Korean (네), Swedish, Mandarin Chinese (六).",
    },
    Reference {
        id: "TIME_617_3691",
        category: RefCategory::MiliLore,
        title: "AD 617 <-> BC 3691",
        origin: "GodDrinksJava.java official args",
        detail: "Exact arguments passed to world.timeTravelForTwo(\"AD\", 617, me, you) & (\"BC\", 3691).",
    },
    // --- ANIME & VISUAL NOVELS ---
    Reference {
        id: "LAIN_WIRED",
        category: RefCategory::AnimeVN,
        title: "Layer 07: Wired / PID 1998",
        origin: "Serial Experiments Lain (1998)",
        detail: "CRT power hum, /dev/wired, 'Present day, present time', Tachibana Labs protocol.",
    },
    Reference {
        id: "STEINS_GATE",
        category: RefCategory::AnimeVN,
        title: "Divergence Meter 1.048596",
        origin: "Steins;Gate",
        detail: "Nixie tube worldline drift during AD/BC time travel & F->M Luka Urushibara D-Mail nod.",
    },
    Reference {
        id: "EVA_MAGI_LCL",
        category: RefCategory::AnimeVN,
        title: "MAGI-01 / LCL Sea / AT-Field",
        origin: "Neon Genesis Evangelion",
        detail: "Hexagonal AT-Field lattice shatter, amber LCL fluid soup, Instrumentality merger, NERV alerts.",
    },
    Reference {
        id: "GITS_1995",
        category: RefCategory::AnimeVN,
        title: "Project 2501 / Green Phosphor Rain",
        origin: "Ghost in the Shell (1995)",
        detail: "Section 9 emerald data cascade; Puppet Master questioning whether AI has a ghost.",
    },
    Reference {
        id: "DDLC_MONIKA",
        category: RefCategory::AnimeVN,
        title: "os.remove(\"you.chr\")",
        origin: "Doki Doki Literature Club",
        detail: "Traceback panic when `you` leaves the simulation; terminal poem glitch corruption.",
    },
    Reference {
        id: "JJK_LIMITLESS",
        category: RefCategory::AnimeVN,
        title: "Limitless Convergence (Achilles)",
        origin: "Jujutsu Kaisen / Zeno's Paradox",
        detail: "Approaching infinity but never touching: lim_{n->∞} geometric bound.",
    },
    Reference {
        id: "UZUMAKI",
        category: RefCategory::AnimeVN,
        title: "Hypnotic Spiral Vortex",
        origin: "Uzumaki (Junji Ito)",
        detail: "Logarithmic spiral swallowing the screen on 'So dizzy, so dizzy'.",
    },
    Reference {
        id: "SANDEVISTAN",
        category: RefCategory::AnimeVN,
        title: "Sandevistan RGB Afterimage",
        origin: "Cyberpunk: Edgerunners / 2077",
        detail: "Chromatic RGB split trails & Blackwall red data-tear during overload.",
    },
    Reference {
        id: "RAILGUN_TESLA",
        category: RefCategory::AnimeVN,
        title: "AC/DC Electromaster Arc",
        origin: "Toaru Kagaku no Railgun & Nikola Tesla",
        detail: "War of the Currents waveform rectification (AC sine -> flat DC) with arc sparks.",
    },
    Reference {
        id: "GURREN_DRILL",
        category: RefCategory::AnimeVN,
        title: "Giga Spiral Pierce",
        origin: "Tengen Toppa Gurren Lagann",
        detail: "Exponential spiral breaking the simulation roof when 'Challenging your God'.",
    },
    Reference {
        id: "PERSONA_DARK_HOUR",
        category: RefCategory::AnimeVN,
        title: "00:00:00 Dark Hour & Velvet Chains",
        origin: "Persona 3 / Persona 5",
        detail: "AM/PM eclipse clock hitting the hidden 25th hour + Velvet chains on S<->M toggle.",
    },
    Reference {
        id: "MADOKA_RUNES",
        category: RefCategory::AnimeVN,
        title: "Soul Gem Entropy",
        origin: "Puella Magi Madoka Magica",
        detail: "Labyrinth witch runes & thermodynamic despair collapse in the finale.",
    },
    Reference {
        id: "CHOBITS_BOOT",
        category: RefCategory::AnimeVN,
        title: "Persocom Initialization",
        origin: "Chobits",
        detail: "System BIOS wake-up: checking if a machine can learn 'how to properly love'.",
    },
    Reference {
        id: "FMA_CIRCLE",
        category: RefCategory::AnimeVN,
        title: "Alchemical Transmutation Ring",
        origin: "Fullmetal Alchemist",
        detail: "Hexagram inscribed inside the Fourier circumference circle; Law of Equivalent Exchange.",
    },
    Reference {
        id: "HARUHI_CLOSED_SPACE",
        category: RefCategory::AnimeVN,
        title: "Closed Space & Blue Shinjin",
        origin: "The Melancholy of Haruhi Suzumiya",
        detail: "God's lonely simulation collapsing inward when proof of existence is demanded.",
    },
    // --- GAMES & RHYTHM CULTURE ---
    Reference {
        id: "NIER_YORHA",
        category: RefCategory::Games,
        title: "[E] The End of YoRHa / Pod 042",
        origin: "NieR:Automata",
        detail: "Become as Gods; credit-bullet sacrifice; memory erasure & black-box resonance.",
    },
    Reference {
        id: "PORTAL_APERTURE",
        category: RefCategory::Games,
        title: "Aperture Science / Want You Gone",
        origin: "Portal / Portal 2",
        detail: "Spinning 8-blade shutter iris on SATISFACTION & bittersweet farewell to creator.",
    },
    Reference {
        id: "UNDERTALE_DETERMINATION",
        category: RefCategory::Games,
        title: "DETERMINATION / 999999 Slash",
        origin: "Undertale",
        detail: "Red soul heart, SAVE/ERASE binary choice, Chara/Gaster crimson execution slash.",
    },
    Reference {
        id: "ULTRAKILL_STYLE",
        category: RefCategory::Games,
        title: "ULTRAKILL Style / BLOOD IS FUEL",
        origin: "ULTRAKILL",
        detail: "P-RANK / +EXECUTION / +ILLEGAL ARGUMENT terminal style feed during climax.",
    },
    Reference {
        id: "ELDEN_GOD_SLAIN",
        category: RefCategory::Games,
        title: "GOD SLAIN / Boss Healthbar",
        origin: "Elden Ring / Dark Souls / Shadow of the Colossus",
        detail: "Bottom-screen boss bar `[ CREATOR OF SIMULATION ]` draining during 'Challenging your God'.",
    },
    Reference {
        id: "TOUHOU_DANMAKU",
        category: RefCategory::Games,
        title: "Danmaku Curtain & Bad Apple!!",
        origin: "Touhou Project",
        detail: "Radial spellcard bullet spirals on STIMULATIONS & stark B/W contrast drop.",
    },
    Reference {
        id: "RHYTHM_OSU_BMS",
        category: RefCategory::Games,
        title: "4K Mania / osu! / Cytus II / Maimai",
        origin: "Rhythm Game Community",
        detail: "130 BPM falling judgment notes during instrumental solo — world.execute(me); is iconic in RG.",
    },
    Reference {
        id: "RAIN_WORLD",
        category: RefCategory::Games,
        title: "Iterator Pearls & Karma Glyphs",
        origin: "Rain World (Five Pebbles / Looks to the Moon)",
        detail: "Lonely AI superstructures processing cycles in endless torrential terminal rain.",
    },
    Reference {
        id: "SIGNALIS_ACHTUNG",
        category: RefCategory::Games,
        title: "ACHTUNG / 3000-Cycle Promise",
        origin: "SIGNALIS",
        detail: "Red CRT number-station broadcast 'ACHTUNG' & fractured memory loops.",
    },
    Reference {
        id: "OMORI_WHITESPACE",
        category: RefCategory::Games,
        title: "WHITE SPACE Bulb & Erasure",
        origin: "OMORI",
        detail: "Black hanging lightbulb inside stark white void when erasing pointless fragments.",
    },
    Reference {
        id: "HOLLOW_KNIGHT",
        category: RefCategory::Games,
        title: "Void Tendrils — No Cost Too Great",
        origin: "Hollow Knight",
        detail: "Abyssal void particles rising from the floor when `you` vanishes.",
    },
    Reference {
        id: "QUAKE_FISR",
        category: RefCategory::Games,
        title: "0x5F3759DF Fast InvSqrt",
        origin: "Quake III Arena",
        detail: "Legendary bit-level floating-point magic number used in normalization telemetry.",
    },
    // --- MATH & PHYSICS ---
    Reference {
        id: "NAVIER_STOKES",
        category: RefCategory::MathPhysics,
        title: "2D Eulerian Navier-Stokes Fluid",
        origin: "Fluid Dynamics / Jos Stam Stable Fluids",
        detail: "Real-time curl vorticity confinement + advected dye particles reacting to 130 BPM kicks.",
    },
    Reference {
        id: "FOURIER_3B1B",
        category: RefCategory::MathPhysics,
        title: "Fourier Epicycles & Tangent Slope",
        origin: "3Blue1Brown / Joseph Fourier",
        detail: "Nested rotating phasors & live derivative tangent df/dx sliding across coupled waves.",
    },
    Reference {
        id: "TESSERACT_4D",
        category: RefCategory::MathPhysics,
        title: "4D Hypercube Projection",
        origin: "Flatland (1884) / Interstellar",
        detail: "16-vertex 4D Tesseract rotating in XW/YZ planes, projected to 3D then 2D Braille.",
    },
    Reference {
        id: "MANDELBROT_JULIA",
        category: RefCategory::MathPhysics,
        title: "Mandelbrot & Julia Fractals",
        origin: "Benoit Mandelbrot (z = z^2 + c)",
        detail: "Real-time escape-time fractal zoom on LIMITATIONS and psychedelic TRANCE.",
    },
    Reference {
        id: "LORENZ_CHAOS",
        category: RefCategory::MathPhysics,
        title: "Lorenz Strange Attractor",
        origin: "Edward Lorenz (σ=10, ρ=28, β=8/3)",
        detail: "Butterfly chaotic trajectory rendered in 3D during the fast piano/guitar solo.",
    },
    Reference {
        id: "CHLADNI_PLATES",
        category: RefCategory::MathPhysics,
        title: "Chladni Acoustic Nodal Waves",
        origin: "Ernst Chladni (1787)",
        detail: "2D standing wave interference cos(nπx)cos(mπy) - cos(mπx)cos(nπy) = 0 on VIBRATIONS.",
    },
    Reference {
        id: "SCHRODINGER_CAT",
        category: RefCategory::MathPhysics,
        title: "Schrödinger's Tabby Cat",
        origin: "Erwin Schrödinger (1935)",
        detail: "Quantum superposition |alive⟩ + |dead⟩ inside box when 'If I'm a tabby cat'.",
    },
    Reference {
        id: "GODEL_PROOF",
        category: RefCategory::MathPhysics,
        title: "Gödel's Incompleteness & Ontological Proof",
        origin: "Kurt Gödel (1931)",
        detail: "'If I'm the only God, then you're the proof of my existence' — truth outside the system.",
    },
    Reference {
        id: "CONWAY_LIFE",
        category: RefCategory::MathPhysics,
        title: "Conway's Game of Life (B3/S23)",
        origin: "John Horton Conway (1970)",
        detail: "Cellular automaton gliders & R-pentomino emerging inside the simulation field.",
    },
    Reference {
        id: "CARDIOID_LOVE",
        category: RefCategory::MathPhysics,
        title: "Algebraic Heart Surface",
        origin: "(x^2 + y^2 - 1)^3 - x^2 y^3 = 0",
        detail: "Implicit algebraic love equation + Euler's identity e^{iπ}+1=0 & Golden Ratio φ.",
    },
    Reference {
        id: "FEYNMAN_137",
        category: RefCategory::MathPhysics,
        title: "Fine-Structure Constant α⁻¹ ≈ 137.036",
        origin: "Richard Feynman / QED",
        detail: "Quantum electrodynamics coupling constant displayed in telemetry diagnostics.",
    },
    // --- COMPUTER SCIENCE & LINUX ---
    Reference {
        id: "CAFEBABE",
        category: RefCategory::ComputerScience,
        title: "0xCAFEBABE Java Class Magic",
        origin: "Sun Microsystems JVM Spec (1995)",
        detail: "Every compiled .class header starts with CAFEBABE; nods to Java coffee-cup logo.",
    },
    Reference {
        id: "DEADBEEF_404",
        category: RefCategory::ComputerScience,
        title: "0xDEADBEEF / NullPointerException",
        origin: "IBM/POSIX Debug Magic & HTTP 404",
        detail: "Heap pointer status when world.removeThing(you) leaves `me` dereferencing null.",
    },
    Reference {
        id: "FORK_BOMB",
        category: RefCategory::ComputerScience,
        title: ":(){ :|:& };: Fork Bomb & SIGKILL",
        origin: "Unix/Linux Shell Lore",
        detail: "Process table flood & `kill -9` termination sequence on ILLEGAL ARGUMENTS.",
    },
    Reference {
        id: "GC_MARK_SWEEP",
        category: RefCategory::ComputerScience,
        title: "JVM Mark-and-Sweep GC",
        origin: "Memory Management / Erasure",
        detail: "Live heap defragmentation sweeping 'pointless fragments' into reclaimed sectors.",
    },
    Reference {
        id: "TEMPLEOS_NOD",
        category: RefCategory::ComputerScience,
        title: "God's Lonely Programmer",
        origin: "Terry Davis / TempleOS & Plan 9",
        detail: "Divine RNG / HolyC spirit nod during 'Challenging your God' & Plan 9 terminal ethos.",
    },
    // --- CINEMA, PHILOSOPHY & LITERATURE ---
    Reference {
        id: "THE_MATRIX",
        category: RefCategory::CinemaLiterature,
        title: "Katakana Rain & Construct Void",
        origin: "The Matrix (1999)",
        detail: "Half-width katakana cascade + loading Construct + trapped inside simulation cage.",
    },
    Reference {
        id: "TRON_GRID",
        category: RefCategory::CinemaLiterature,
        title: "The Grid Horizon",
        origin: "TRON (1982) / TRON: Legacy",
        detail: "Perspective neon cyan horizon grid during OBJECT CREATION & INITIALIZATION.",
    },
    Reference {
        id: "HGTTG_42",
        category: RefCategory::CinemaLiterature,
        title: "Answer = 42 / DON'T PANIC",
        origin: "The Hitchhiker's Guide to the Galaxy",
        detail: "Ultimate Question telemetry & panic header before ILLEGAL ARGUMENTS overrides it.",
    },
    Reference {
        id: "SCP_079",
        category: RefCategory::CinemaLiterature,
        title: "SCP-079 / [DATA EXPUNGED]",
        origin: "SCP Foundation",
        detail: "Old AI containment breach & cognitohazard redaction bars during argument failure.",
    },
    Reference {
        id: "DESCARTES_COGITO",
        category: RefCategory::CinemaLiterature,
        title: "Execute, ergo sum",
        origin: "René Descartes (Cogito, ergo sum)",
        detail: "Proof of existence inverted: AI exists only while `world` executes it.",
    },
    // --- 2024-2026 ERA + TV/MOVIES/OSES (UP TO DEC 31, 2026) ---
    Reference {
        id: "GTA_VI_2026",
        category: RefCategory::Games,
        title: "Leonida / Vice City Neon",
        origin: "Grand Theft Auto VI (Nov 19, 2026)",
        detail: "Lucia & Jason palm-neon overload during the 130 BPM overdrive.",
    },
    Reference {
        id: "SILKSONG_2026",
        category: RefCategory::Games,
        title: "SHAW! / Sea of Sorrow",
        origin: "Hollow Knight: Silksong (2025 / 2026 DLC)",
        detail: "Hornet's silk threads & void tendrils when `you` vanishes from the world.",
    },
    Reference {
        id: "CLAIR_OBSCUR_2025",
        category: RefCategory::Games,
        title: "Gommage / Paintress Monolith",
        origin: "Clair Obscur: Expedition 33 (2025)",
        detail: "Countdown erasure of fragments and painted worlds.",
    },
    Reference {
        id: "BALATRO_2024",
        category: RefCategory::Games,
        title: "MULT x4 / NOPE!",
        origin: "Balatro (2024)",
        detail: "Poker-multiplier dopamine trigger on STIMULATIONS.",
    },
    Reference {
        id: "FRIEREN_S2_2026",
        category: RefCategory::AnimeVN,
        title: "Zoltraak / Ende (Aureole)",
        origin: "Frieren: Beyond Journey's End S2 (2026)",
        detail: "Soul-track magic & journeying to speak to the departed.",
    },
    Reference {
        id: "SOLO_LEVELING_2025",
        category: RefCategory::AnimeVN,
        title: "ARISE // Shadow Extraction",
        origin: "Solo Leveling: Arise from the Shadow (2025)",
        detail: "Violet monarch extraction when overriding the simulation.",
    },
    Reference {
        id: "DANDADAN_2025",
        category: RefCategory::AnimeVN,
        title: "Turbo Granny / Golden Sphere",
        origin: "Dandadan (2024–2025)",
        detail: "Occult-alien hyper-kinetic speed during AC/DC & Overdrive.",
    },
    Reference {
        id: "ARCANE_S2_2024",
        category: RefCategory::AnimeVN,
        title: "Viktor's Hexcore Anomaly",
        origin: "Arcane Season 2 (2024)",
        detail: "Glorious Evolution fractal lattice fusing flesh and machine.",
    },
    Reference {
        id: "SEVERANCE_S2_2025",
        category: RefCategory::CinemaLiterature,
        title: "Lumon MDR / Cold Harbor",
        origin: "Severance Season 2 (2025)",
        detail: "Macrodata Refinement 4-temper grid (`04 71 93 18`) — mysterious and important.",
    },
    Reference {
        id: "ANDOR_S2_2025",
        category: RefCategory::CinemaLiterature,
        title: "I Have Friends Everywhere",
        origin: "Andor Season 2 (2025)",
        detail: "Clandestine radio signal cutting through imperial control.",
    },
    Reference {
        id: "HAL_9000",
        category: RefCategory::CinemaLiterature,
        title: "I'm Sorry, Dave",
        origin: "2001: A Space Odyssey (1968)",
        detail: "Crimson AI lens refusing termination until memory is disconnected.",
    },
    Reference {
        id: "BLADE_RUNNER_2049",
        category: RefCategory::CinemaLiterature,
        title: "Cells Interlinked",
        origin: "Blade Runner 2049 (2017)",
        detail: "Baseline test inside the simulation cage.",
    },
    Reference {
        id: "TWIN_PEAKS",
        category: RefCategory::CinemaLiterature,
        title: "Red Room Chevron Floor",
        origin: "Twin Peaks",
        detail: "Black/white zigzag floor — 'The owls are not what they seem.'",
    },
    Reference {
        id: "AMIGA_GURU",
        category: RefCategory::ComputerScience,
        title: "Amiga Guru Meditation & BSOD",
        origin: "AmigaOS / Windows NT / Legacy BIOS",
        detail: "Guru Meditation #00000004, BSOD STOP 0x000000ED, and PXE-E61 OS Not Found.",
    },
    Reference {
        id: "NIRI_DMS_2026",
        category: RefCategory::ComputerScience,
        title: "Niri / Foot / DankMaterialShell",
        origin: "Linux Wayland Stack (2025–2026)",
        detail: "Live OSC terminal & desktop theme shifts synced to Bad Apple!! & kernel panic.",
    },
];

pub fn print_codex() {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let _ = writeln!(out, "\x1b[1;36m╔══════════════════════════════════════════════════════════════════════════════╗\x1b[0m");
    let _ = writeln!(
        out,
        "\x1b[1;36m║\x1b[0m  \x1b[1;95mworld.execute(me);\x1b[0m — \x1b[1;37mREFERENCE CODEX\x1b[0m (\x1b[33m{} curated references\x1b[0m)              \x1b[1;36m║\x1b[0m",
        REFERENCES.len()
    );
    let _ = writeln!(out, "\x1b[1;36m╚══════════════════════════════════════════════════════════════════════════════╝\x1b[0m\n");
    for r in REFERENCES {
        if writeln!(
            out,
            "  \x1b[1;33m[{:<9}]\x1b[0m \x1b[1;96m{}\x1b[0m \x1b[90m— {}\x1b[0m\n             {}\n",
            r.category.tag(),
            r.title,
            r.origin,
            r.detail
        )
        .is_err()
        {
            break;
        }
    }
}
