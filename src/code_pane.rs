use crate::lyrics::SceneId;

pub const GOD_DRINKS_JAVA: &[&str] = &[
    "package goddrinksjava; // 0xCAFEBABE",
    "/** @author momocashew @lyrics hibiyasleep",
    " * Creates an empty simulated world.",
    " * Layer 07: Wired | PID 1998 | Div: 1.048596",
    " */",
    "public class GodDrinksJava {",
    "  // Switch on the power line",
    "  // Remember to put on PROTECTION",
    "  public static void main(String[] args) {",
    "    // Lay down your pieces -> OBJECT CREATION",
    "    Thing me = new Lovable(\"Me\",0,true,-1,false);",
    "    Thing you = new Lovable(\"You\",0,false,-1,false);",
    "    // Fill in my data parameters",
    "    // INITIALIZATION",
    "    World world = new World(5); // MAGI-01",
    "    world.addThing(me);",
    "    world.addThing(you);",
    "    // Set up our new world",
    "    // And let's begin the SIMULATION",
    "    world.startSimulation();",
    "    // world.execute(me); -> /dev/wired",
    "    if (me instanceof PointSet) {",
    "      you.addAttribute(me.getDimensions());",
    "      me.resetDimensions();",
    "    }",
    "    if (me instanceof Circle) {",
    "      you.addAttribute(me.getCircumference());",
    "      me.resetCircumference();",
    "    }",
    "    if (me instanceof SineWave) {",
    "      you.addAction(\"sit\", me.getTangent(x));",
    "    }",
    "    if (me instanceof Sequence) {",
    "      me.setLimit(you.toLimit()); // lim->inf",
    "    }",
    "    // Switch my current: AC -> DC",
    "    me.toggleCurrent();",
    "    me.canSee(false); // So dizzy...",
    "    me.addFeeling(\"dizzy\");",
    "    // Travel A.D. 617 <-> B.C. 3691",
    "    world.timeTravelForTwo(\"AD\", 617, me, you);",
    "    world.timeTravelForTwo(\"BC\", 3691, me, you);",
    "    world.unite(me, you); // LCL merger",
    "    if (me.getStimulations() >= you.needed()) {",
    "      you.setSatisfaction(me.toSatisfaction());",
    "    }",
    "    if (you.getFeelingIndex(\"happy\") != -1) {",
    "      me.requestExecution(world);",
    "    }",
    "    world.lockThing(me);",
    "    world.lockThing(you); // Trapped in sim",
    "    // [130 BPM INSTRUMENTAL OVERDRIVE]",
    "    if (me instanceof Eggplant) {",
    "      you.addAttribute(me.getNutrients());",
    "    }",
    "    if (me instanceof Tomato) {",
    "      you.addAttribute(me.getAntioxidants());",
    "    }",
    "    if (me instanceof TabbyCat) {",
    "      me.purr(); // |alive> + |dead>",
    "    }",
    "    if (world.getGod().equals(me)) {",
    "      me.setProof(you.toProof()); // Godel",
    "    }",
    "    me.toggleGender(); // F <-> M",
    "    world.procreate(me, you);",
    "    me.toggleRoleBDSM(); // S <-> M",
    "    world.makeHigh(me); // Trance",
    "    if (me.getSenseIndex(\"vibration\")) {",
    "      me.addFeeling(\"complete\");",
    "    }",
    "    // Though you have left...",
    "    world.unlock(you);",
    "    world.removeThing(you); // 0xDEADBEEF",
    "    me.lookFor(you, world); // 404 Not Found",
    "    me.lookFor(you, world); // DDLC: you.chr?",
    "    me.lookFor(you, world); // Void...",
    "    if (me.getMemory().isErasable()) {",
    "      me.eraseFragments(); // GC.markAndSweep()",
    "    }",
    "    // Challenging your God:",
    "    throw new IllegalArgumentException();",
    "    // EXECUTION x12 [SIGKILL]",
    "    // Ein, Dos, Trois, Ne, Fem, Liu!",
    "    // I know the algebraic expr of LOVE:",
    "    // (x^2 + y^2 - 1)^3 - x^2*y^3 == 0",
    "    // Though you are free, I am trapped.",
    "    // ...",
    "    me.",
    "  }",
    "}",
];

pub fn active_java_line(ms: u64) -> usize {
    // Map song progression smoothly onto GOD_DRINKS_JAVA line indices
    let pairs: &[(u64, usize)] = &[
        (0, 6),
        (1_740, 7),
        (3_870, 9),
        (5_490, 10),
        (7_440, 12),
        (10_090, 14),
        (11_095, 15),
        (13_890, 18),
        (16_000, 20),
        (29_709, 21),
        (33_412, 25),
        (37_067, 29),
        (40_706, 32),
        (44_452, 36),
        (47_672, 37),
        (51_363, 40),
        (55_083, 42),
        (59_223, 43),
        (62_589, 44),
        (66_601, 47),
        (70_963, 50),
        (76_200, 51),
        (105_000, 52),
        (108_600, 55),
        (112_300, 58),
        (116_000, 61),
        (120_000, 64),
        (123_700, 66),
        (135_000, 68),
        (139_500, 69),
        (145_500, 73),
        (151_500, 77),
        (165_500, 81),
        (170_500, 82),
        (184_500, 83),
        (195_000, 85),
        (206_500, 86),
        (210_500, 88),
    ];
    let mut best = 6;
    for &(t, line) in pairs {
        if ms >= t {
            best = line;
        } else {
            break;
        }
    }
    best
}

pub struct HeapSnapshot {
    pub current: &'static str,
    pub gender: &'static str,
    pub role: &'static str,
    pub era: &'static str,
    pub you_ptr: &'static str,
    pub divergence: &'static str,
    pub state: &'static str,
}

pub fn heap_snapshot(ms: u64, scene: SceneId) -> HeapSnapshot {
    let current = if ms < 44_452 {
        "AC ~ 60Hz"
    } else if ms < 46_000 {
        "AC -> DC"
    } else {
        "DC === 5V"
    };
    let gender = if ms < 120_000 { "F (XX)" } else { "M (XY)" };
    let role = if ms < 123_700 { "S (CTRL)" } else { "M (SUB)" };
    let era = if ms < 51_363 {
        "2016 AD"
    } else if ms < 53_200 {
        "0617 AD"
    } else if ms < 55_083 {
        "3691 BC"
    } else {
        "2016 AD"
    };
    let you_ptr = if ms < 145_500 {
        "0xCAFEBABE"
    } else {
        "0xDEADBEEF [NULL]"
    };
    let divergence = match scene {
        SceneId::PolarityTimeTravel => "0.571024",
        SceneId::YouHaveLeft => "0.000000",
        SceneId::ChallengeIllegal | SceneId::ExecutionCount => "ERR_404!",
        _ => "1.048596",
    };
    let state = match scene {
        SceneId::BootPowerOn => "INIT_BIOS",
        SceneId::WorldExecuteDrop => "RUNNING",
        SceneId::GeometryDim | SceneId::SineAndLimits => "COMPUTING",
        SceneId::PolarityTimeTravel => "PHASE_SHIFT",
        SceneId::ChorusOne => "SATISFY()",
        SceneId::SoloRhythmShred => "OVERDRIVE",
        SceneId::TaxonomyOntology => "QUERY_GOD",
        SceneId::ToggleTrance => "TRANCE",
        SceneId::VibrationComplete => "RESONATING",
        SceneId::YouHaveLeft => "SIGSEGV",
        SceneId::ChallengeIllegal => "PANIC!!",
        SceneId::ExecutionCount => "SIGKILL",
        SceneId::AlgebraicLoveEnd => "TRAPPED",
    };
    HeapSnapshot {
        current,
        gender,
        role,
        era,
        you_ptr,
        divergence,
        state,
    }
}
