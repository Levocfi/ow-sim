use crate::types::{GameMode, Hero, HeroStats, MechanicFlags, MetaComp, PairwiseRelation, Role};

/// Defines static official map metadata paired with live per-hero win rates.
#[derive(Debug, Clone, Copy)]
pub struct OfficialMapSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub mode: GameMode,
    /// Archetype favorability vector `[dive, brawl, poke]`.
    pub archetype_favor: [f32; 3],
}

/// Defines canonical baseline stats, flags, and tags for a hero.
#[derive(Debug, Clone)]
pub struct HeroProfile {
    pub stats: HeroStats,
    pub flags: MechanicFlags,
    pub playstyle_tags: Vec<String>,
}

/// Returns the 16 curated official Blizzard maps supported in simulation.
pub fn official_map_catalog() -> &'static [OfficialMapSpec] {
    &[
        OfficialMapSpec {
            id: "kings-row",
            name: "King's Row",
            mode: GameMode::Hybrid,
            archetype_favor: [0.22, 0.56, 0.22],
        },
        OfficialMapSpec {
            id: "eichenwalde",
            name: "Eichenwalde",
            mode: GameMode::Hybrid,
            archetype_favor: [0.34, 0.36, 0.30],
        },
        OfficialMapSpec {
            id: "numbani",
            name: "Numbani",
            mode: GameMode::Hybrid,
            archetype_favor: [0.54, 0.16, 0.30],
        },
        OfficialMapSpec {
            id: "hollywood",
            name: "Hollywood",
            mode: GameMode::Hybrid,
            archetype_favor: [0.36, 0.30, 0.34],
        },
        OfficialMapSpec {
            id: "dorado",
            name: "Dorado",
            mode: GameMode::Escort,
            archetype_favor: [0.52, 0.18, 0.30],
        },
        OfficialMapSpec {
            id: "watchpoint-gibraltar",
            name: "Watchpoint: Gibraltar",
            mode: GameMode::Escort,
            archetype_favor: [0.60, 0.14, 0.26],
        },
        OfficialMapSpec {
            id: "circuit-royal",
            name: "Circuit Royal",
            mode: GameMode::Escort,
            archetype_favor: [0.14, 0.18, 0.68],
        },
        OfficialMapSpec {
            id: "route-66",
            name: "Route 66",
            mode: GameMode::Escort,
            archetype_favor: [0.38, 0.22, 0.40],
        },
        OfficialMapSpec {
            id: "ilios",
            name: "Ilios",
            mode: GameMode::Control,
            archetype_favor: [0.40, 0.34, 0.26],
        },
        OfficialMapSpec {
            id: "lijiang-tower",
            name: "Lijiang Tower",
            mode: GameMode::Control,
            archetype_favor: [0.24, 0.58, 0.18],
        },
        OfficialMapSpec {
            id: "nepal",
            name: "Nepal",
            mode: GameMode::Control,
            archetype_favor: [0.28, 0.52, 0.20],
        },
        OfficialMapSpec {
            id: "colosseo",
            name: "Colosseo",
            mode: GameMode::Push,
            archetype_favor: [0.36, 0.34, 0.30],
        },
        OfficialMapSpec {
            id: "esperanca",
            name: "Esperança",
            mode: GameMode::Push,
            archetype_favor: [0.42, 0.34, 0.24],
        },
        OfficialMapSpec {
            id: "new-junk-city",
            name: "New Junk City",
            mode: GameMode::Flashpoint,
            archetype_favor: [0.26, 0.56, 0.18],
        },
        OfficialMapSpec {
            id: "suravasa",
            name: "Suravasa",
            mode: GameMode::Flashpoint,
            archetype_favor: [0.44, 0.36, 0.20],
        },
        OfficialMapSpec {
            id: "aatlis",
            name: "Aatlis",
            mode: GameMode::Clash,
            archetype_favor: [0.34, 0.46, 0.20],
        },
    ]
}

/// Returns the 12 curated meta compositions for presets and round-robin tournaments.
pub fn curated_meta_comps() -> Vec<MetaComp> {
    vec![
        MetaComp {
            id: "classic-rush".to_string(),
            name: "Classic Brawl Rush".to_string(),
            archetype: "Rush/Brawl".to_string(),
            description: "Speed-amplified frontline cleave built around barrier tempo and close-range burst.".to_string(),
            heroes: [
                "reinhardt".to_string(),
                "mei".to_string(),
                "cassidy".to_string(),
                "lucio".to_string(),
                "baptiste".to_string(),
            ],
        },
        MetaComp {
            id: "queen-tempo-brawl".to_string(),
            name: "Queen Shout Brawl".to_string(),
            archetype: "Rush/Brawl".to_string(),
            description: "Hyper-aggressive shout engage stacking speed, sustain, and cleansing saves.".to_string(),
            heroes: [
                "junker-queen".to_string(),
                "sojourn".to_string(),
                "genji".to_string(),
                "juno".to_string(),
                "kiriko".to_string(),
            ],
        },
        MetaComp {
            id: "winston-classic-dive".to_string(),
            name: "Winston Tracer Dive".to_string(),
            archetype: "Dive".to_string(),
            description: "Coordinated high-ground dive collapsing on isolated backline targets with anti-heal.".to_string(),
            heroes: [
                "winston".to_string(),
                "tracer".to_string(),
                "genji".to_string(),
                "ana".to_string(),
                "brigitte".to_string(),
            ],
        },
        MetaComp {
            id: "dva-hyper-dive".to_string(),
            name: "D.Va Matrix Dive".to_string(),
            archetype: "Dive".to_string(),
            description: "Mobile peel and flank pressure with Defense Matrix denial and fast vertical rotations.".to_string(),
            heroes: [
                "dva".to_string(),
                "tracer".to_string(),
                "echo".to_string(),
                "kiriko".to_string(),
                "lucio".to_string(),
            ],
        },
        MetaComp {
            id: "ball-chaos-dive".to_string(),
            name: "Ball Disruption Dive".to_string(),
            archetype: "Dive".to_string(),
            description: "Split-angle displacement dive forcing cooldowns before flankers finish low targets.".to_string(),
            heroes: [
                "wrecking-ball".to_string(),
                "tracer".to_string(),
                "venture".to_string(),
                "zenyatta".to_string(),
                "kiriko".to_string(),
            ],
        },
        MetaComp {
            id: "sigma-poke".to_string(),
            name: "Sigma Long-Range Poke".to_string(),
            archetype: "Poke".to_string(),
            description: "Layered shield and sightline attrition with double long-range damage and lamp insurance.".to_string(),
            heroes: [
                "sigma".to_string(),
                "ashe".to_string(),
                "sojourn".to_string(),
                "baptiste".to_string(),
                "illari".to_string(),
            ],
        },
        MetaComp {
            id: "double-sniper".to_string(),
            name: "Double Sniper Pick".to_string(),
            archetype: "Sniper".to_string(),
            description: "Opening-pick pressure along extended sightlines backed by Mercy damage amplification.".to_string(),
            heroes: [
                "sigma".to_string(),
                "widowmaker".to_string(),
                "hanzo".to_string(),
                "mercy".to_string(),
                "zenyatta".to_string(),
            ],
        },
        MetaComp {
            id: "pharah-aerial".to_string(),
            name: "Aerial Sky Control".to_string(),
            archetype: "Aerial".to_string(),
            description: "Vertical off-angle bombardment taxing enemy hitscan attention and healing resources.".to_string(),
            heroes: [
                "dva".to_string(),
                "pharah".to_string(),
                "echo".to_string(),
                "mercy".to_string(),
                "ana".to_string(),
            ],
        },
        MetaComp {
            id: "mauga-sustain".to_string(),
            name: "Mauga Cardiac Sustain".to_string(),
            archetype: "Sustain".to_string(),
            description: "Relentless frontline attrition leveraging heavy HPS, life-steal, and cleansing utility.".to_string(),
            heroes: [
                "mauga".to_string(),
                "reaper".to_string(),
                "bastion".to_string(),
                "kiriko".to_string(),
                "baptiste".to_string(),
            ],
        },
        MetaComp {
            id: "ramattra-tempo".to_string(),
            name: "Ramattra Hybrid Tempo".to_string(),
            archetype: "Sustain".to_string(),
            description: "Flexible poke-to-brawl transitions cycling shield uptime with Nemesis cleave.".to_string(),
            heroes: [
                "ramattra".to_string(),
                "sojourn".to_string(),
                "mei".to_string(),
                "ana".to_string(),
                "juno".to_string(),
            ],
        },
        MetaComp {
            id: "orisa-antidive-bunker".to_string(),
            name: "Orisa Anti-Dive Bunker".to_string(),
            archetype: "Anti-Dive Bunker".to_string(),
            description: "CC-heavy peel core punishing dive engages with Fortify, Turret crossfire, and Whip Shot.".to_string(),
            heroes: [
                "orisa".to_string(),
                "cassidy".to_string(),
                "torbjorn".to_string(),
                "brigitte".to_string(),
                "baptiste".to_string(),
            ],
        },
        MetaComp {
            id: "zarya-beam-cleave".to_string(),
            name: "Zarya Beam Brawl".to_string(),
            archetype: "Rush/Brawl".to_string(),
            description: "High-energy beam melting that bypasses projectile absorption and punishes spam.".to_string(),
            heroes: [
                "zarya".to_string(),
                "symmetra".to_string(),
                "reaper".to_string(),
                "lucio".to_string(),
                "moira".to_string(),
            ],
        },
    ]
}

#[allow(clippy::too_many_arguments)]
fn stats(
    hp: f32,
    armor: f32,
    shields: f32,
    dps: [f32; 3],
    burst: f32,
    hps: f32,
    mit: f32,
    mob: f32,
    cd: f32,
    ult_cost: f32,
    ult_impact: f32,
    rank_scaling: f32,
    archetype: [f32; 3],
) -> HeroStats {
    let eff_hp = hp + armor * 1.28 + shields * 1.08 + mit * 1.15;
    HeroStats {
        base_hp: hp,
        armor,
        shields,
        dps,
        burst,
        hps,
        mitigation: mit,
        mobility: mob,
        eff_hp,
        key_cd_sec: cd,
        ult_cost,
        ult_impact,
        base_power: 1.0,
        rank_scaling,
        archetype,
    }
}

fn flags(list: &[MechanicFlags]) -> MechanicFlags {
    list.iter()
        .copied()
        .fold(MechanicFlags::NONE, MechanicFlags::union)
}

fn tags(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

/// Returns the canonical combat profile for any Blizzard hero ID with subrole fallback.
pub fn default_hero_profile(id: &str, role: Role, subrole: &str) -> HeroProfile {
    use MechanicFlags as F;
    match id {
        // Tanks
        "dva" => HeroProfile {
            stats: stats(
                375.0,
                325.0,
                0.0,
                [132.0, 72.0, 24.0],
                165.0,
                0.0,
                280.0,
                0.86,
                4.0,
                1540.0,
                0.72,
                0.72,
                [0.76, 0.16, 0.08],
            ),
            flags: flags(&[F::FLANK_DIVE, F::VERTICAL_MOBILITY, F::AERIAL]),
            playstyle_tags: tags(&["Dive", "Peel", "Matrix", "High Ground"]),
        },
        "dmon" => HeroProfile {
            stats: stats(
                350.0,
                300.0,
                0.0,
                [122.0, 86.0, 42.0],
                140.0,
                0.0,
                310.0,
                0.56,
                7.0,
                1850.0,
                0.78,
                0.62,
                [0.24, 0.52, 0.24],
            ),
            flags: flags(&[F::BARRIER, F::CC_STUN, F::SUSTAIN]),
            playstyle_tags: tags(&["Stalwart", "Anchor", "Brawl"]),
        },
        "domina" => HeroProfile {
            stats: stats(
                350.0,
                275.0,
                50.0,
                [118.0, 92.0, 48.0],
                135.0,
                0.0,
                290.0,
                0.50,
                7.5,
                1900.0,
                0.80,
                0.64,
                [0.20, 0.50, 0.30],
            ),
            flags: flags(&[F::BARRIER, F::SUSTAIN, F::SHIELD_BREAK]),
            playstyle_tags: tags(&["Stalwart", "Control", "Frontline"]),
        },
        "doomfist" => HeroProfile {
            stats: stats(
                525.0,
                0.0,
                0.0,
                [128.0, 62.0, 18.0],
                185.0,
                0.0,
                210.0,
                0.94,
                4.0,
                1680.0,
                0.68,
                0.95,
                [0.84, 0.14, 0.02],
            ),
            flags: flags(&[
                F::FLANK_DIVE,
                F::CC_STUN,
                F::DISPLACEMENT,
                F::VERTICAL_MOBILITY,
            ]),
            playstyle_tags: tags(&["Dive", "Disruptor", "High Skill"]),
        },
        "hazard" => HeroProfile {
            stats: stats(
                375.0,
                275.0,
                0.0,
                [134.0, 74.0, 26.0],
                170.0,
                0.0,
                235.0,
                0.82,
                5.0,
                1850.0,
                0.78,
                0.74,
                [0.64, 0.32, 0.04],
            ),
            flags: flags(&[F::FLANK_DIVE, F::VERTICAL_MOBILITY, F::CC_STUN, F::SUSTAIN]),
            playstyle_tags: tags(&["Dive", "Brawl", "Wall Control"]),
        },
        "junker-queen" => HeroProfile {
            stats: stats(
                525.0,
                0.0,
                0.0,
                [142.0, 82.0, 24.0],
                175.0,
                32.0,
                195.0,
                0.64,
                8.0,
                2200.0,
                0.86,
                0.68,
                [0.18, 0.76, 0.06],
            ),
            flags: flags(&[F::SPEED_BOOST, F::ANTI_HEAL, F::SUSTAIN, F::DISPLACEMENT]),
            playstyle_tags: tags(&["Rush", "Brawl", "Self-Sustain"]),
        },
        "mauga" => HeroProfile {
            stats: stats(
                575.0,
                150.0,
                0.0,
                [162.0, 128.0, 62.0],
                150.0,
                42.0,
                225.0,
                0.44,
                6.0,
                2500.0,
                0.84,
                0.46,
                [0.10, 0.74, 0.16],
            ),
            flags: flags(&[F::SHIELD_BREAK, F::SUSTAIN, F::HITSCAN, F::CC_STUN]),
            playstyle_tags: tags(&["Brawl", "Sustain", "Tank Buster"]),
        },
        "orisa" => HeroProfile {
            stats: stats(
                350.0,
                325.0,
                0.0,
                [126.0, 112.0, 74.0],
                130.0,
                0.0,
                290.0,
                0.40,
                6.0,
                2100.0,
                0.70,
                0.45,
                [0.06, 0.62, 0.32],
            ),
            flags: flags(&[F::CC_STUN, F::DISPLACEMENT, F::SUSTAIN, F::SHIELD_BREAK]),
            playstyle_tags: tags(&["Anti-Dive", "Bunker", "Brawl"]),
        },
        "ramattra" => HeroProfile {
            stats: stats(
                400.0,
                100.0,
                0.0,
                [130.0, 102.0, 64.0],
                135.0,
                0.0,
                275.0,
                0.46,
                7.0,
                2000.0,
                0.82,
                0.62,
                [0.10, 0.58, 0.32],
            ),
            flags: flags(&[F::BARRIER, F::SUSTAIN, F::SHIELD_BREAK]),
            playstyle_tags: tags(&["Hybrid", "Brawl", "Tempo"]),
        },
        "reinhardt" => HeroProfile {
            stats: stats(
                400.0,
                300.0,
                0.0,
                [145.0, 48.0, 18.0],
                185.0,
                0.0,
                330.0,
                0.42,
                7.0,
                1650.0,
                0.84,
                0.42,
                [0.06, 0.86, 0.08],
            ),
            flags: flags(&[F::BARRIER, F::CC_STUN, F::DISPLACEMENT]),
            playstyle_tags: tags(&["Rush", "Brawl", "Barrier"]),
        },
        "roadhog" => HeroProfile {
            stats: stats(
                750.0,
                0.0,
                0.0,
                [148.0, 78.0, 22.0],
                210.0,
                48.0,
                190.0,
                0.30,
                6.0,
                2350.0,
                0.72,
                0.44,
                [0.08, 0.72, 0.20],
            ),
            flags: flags(&[F::CC_STUN, F::DISPLACEMENT, F::SHIELD_BREAK, F::SUSTAIN]),
            playstyle_tags: tags(&["Pick", "Sustain", "Brawl"]),
        },
        "sigma" => HeroProfile {
            stats: stats(
                350.0,
                0.0,
                275.0,
                [98.0, 118.0, 92.0],
                145.0,
                0.0,
                315.0,
                0.28,
                10.0,
                2300.0,
                0.86,
                0.66,
                [0.04, 0.22, 0.74],
            ),
            flags: flags(&[F::BARRIER, F::CC_STUN, F::SUSTAIN]),
            playstyle_tags: tags(&["Poke", "Sightline", "Barrier"]),
        },
        "winston" => HeroProfile {
            stats: stats(
                425.0,
                200.0,
                0.0,
                [110.0, 42.0, 12.0],
                125.0,
                0.0,
                265.0,
                0.88,
                5.0,
                1850.0,
                0.78,
                0.82,
                [0.88, 0.10, 0.02],
            ),
            flags: flags(&[F::FLANK_DIVE, F::BARRIER, F::BEAM, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Dive", "Bubble", "Cleave"]),
        },
        "wrecking-ball" => HeroProfile {
            stats: stats(
                450.0,
                175.0,
                150.0,
                [104.0, 74.0, 34.0],
                145.0,
                0.0,
                260.0,
                0.98,
                5.0,
                1680.0,
                0.74,
                0.94,
                [0.90, 0.08, 0.02],
            ),
            flags: flags(&[
                F::FLANK_DIVE,
                F::DISPLACEMENT,
                F::VERTICAL_MOBILITY,
                F::SUSTAIN,
            ]),
            playstyle_tags: tags(&["Dive", "Disruption", "High Skill"]),
        },
        "zarya" => HeroProfile {
            stats: stats(
                325.0,
                0.0,
                225.0,
                [154.0, 118.0, 38.0],
                130.0,
                0.0,
                275.0,
                0.34,
                10.0,
                2250.0,
                0.90,
                0.64,
                [0.08, 0.78, 0.14],
            ),
            flags: flags(&[F::CLEANSE, F::BEAM, F::CC_STUN, F::SUSTAIN]),
            playstyle_tags: tags(&["Brawl", "Beam", "Cleanse"]),
        },
        // Damage
        "anran" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [152.0, 104.0, 42.0],
                195.0,
                0.0,
                45.0,
                0.86,
                6.0,
                1850.0,
                0.80,
                0.82,
                [0.74, 0.20, 0.06],
            ),
            flags: flags(&[F::FLANK_DIVE, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Flanker", "Dive", "Burst"]),
        },
        "ashe" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [104.0, 148.0, 146.0],
                195.0,
                0.0,
                15.0,
                0.50,
                10.0,
                2240.0,
                0.82,
                0.76,
                [0.10, 0.18, 0.72],
            ),
            flags: flags(&[F::HITSCAN, F::SNIPER, F::DISPLACEMENT]),
            playstyle_tags: tags(&["Poke", "Hitscan", "Dynamite"]),
        },
        "bastion" => HeroProfile {
            stats: stats(
                250.0,
                100.0,
                0.0,
                [188.0, 174.0, 96.0],
                180.0,
                0.0,
                60.0,
                0.24,
                12.0,
                2310.0,
                0.62,
                0.34,
                [0.04, 0.54, 0.42],
            ),
            flags: flags(&[F::SHIELD_BREAK, F::HITSCAN]),
            playstyle_tags: tags(&["Shield Break", "Bunker", "Tank Buster"]),
        },
        "cassidy" => HeroProfile {
            stats: stats(
                275.0,
                0.0,
                0.0,
                [148.0, 144.0, 82.0],
                190.0,
                0.0,
                35.0,
                0.44,
                6.0,
                1850.0,
                0.64,
                0.72,
                [0.10, 0.58, 0.32],
            ),
            flags: flags(&[F::HITSCAN, F::CC_STUN]),
            playstyle_tags: tags(&["Anti-Dive", "Hitscan", "Brawl"]),
        },
        "echo" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [144.0, 134.0, 96.0],
                215.0,
                0.0,
                20.0,
                0.86,
                6.0,
                1960.0,
                0.86,
                0.86,
                [0.64, 0.12, 0.24],
            ),
            flags: flags(&[F::AERIAL, F::FLANK_DIVE, F::BEAM, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Aerial", "Dive", "Assassin"]),
        },
        "emre" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [126.0, 138.0, 96.0],
                165.0,
                0.0,
                30.0,
                0.54,
                7.0,
                1950.0,
                0.76,
                0.66,
                [0.22, 0.40, 0.38],
            ),
            flags: flags(&[F::HITSCAN, F::SHIELD_BREAK]),
            playstyle_tags: tags(&["Specialist", "Mid-Range", "Flex"]),
        },
        "freja" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [118.0, 142.0, 138.0],
                205.0,
                0.0,
                20.0,
                0.80,
                6.0,
                1900.0,
                0.78,
                0.84,
                [0.46, 0.14, 0.40],
            ),
            flags: flags(&[F::AERIAL, F::VERTICAL_MOBILITY, F::SNIPER]),
            playstyle_tags: tags(&["Recon", "Aerial", "Burst"]),
        },
        "genji" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [142.0, 92.0, 44.0],
                205.0,
                0.0,
                75.0,
                0.90,
                8.0,
                1930.0,
                0.82,
                0.90,
                [0.80, 0.16, 0.04],
            ),
            flags: flags(&[F::FLANK_DIVE, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Dive", "Flanker", "Reset"]),
        },
        "hanzo" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [116.0, 144.0, 148.0],
                240.0,
                0.0,
                15.0,
                0.52,
                8.0,
                1680.0,
                0.70,
                0.80,
                [0.12, 0.22, 0.66],
            ),
            flags: flags(&[F::SNIPER, F::SHIELD_BREAK, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Sniper", "Poke", "Burst"]),
        },
        "hudson" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [132.0, 136.0, 94.0],
                170.0,
                0.0,
                30.0,
                0.52,
                7.5,
                1950.0,
                0.75,
                0.64,
                [0.18, 0.46, 0.36],
            ),
            flags: flags(&[F::HITSCAN, F::SHIELD_BREAK]),
            playstyle_tags: tags(&["Specialist", "Brawl", "Pressure"]),
        },
        "junkrat" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [156.0, 126.0, 62.0],
                215.0,
                0.0,
                15.0,
                0.54,
                8.0,
                1925.0,
                0.74,
                0.40,
                [0.12, 0.58, 0.30],
            ),
            flags: flags(&[F::SHIELD_BREAK, F::CC_STUN, F::DISPLACEMENT]),
            playstyle_tags: tags(&["Spam", "Shield Break", "Choke"]),
        },
        "mei" => HeroProfile {
            stats: stats(
                300.0,
                0.0,
                0.0,
                [126.0, 108.0, 74.0],
                140.0,
                28.0,
                110.0,
                0.30,
                12.0,
                1750.0,
                0.82,
                0.60,
                [0.06, 0.76, 0.18],
            ),
            flags: flags(&[F::CC_STUN, F::SUSTAIN, F::BEAM]),
            playstyle_tags: tags(&["Brawl", "Wall", "Anti-Dive"]),
        },
        "pharah" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [122.0, 138.0, 126.0],
                190.0,
                0.0,
                15.0,
                0.84,
                8.0,
                2100.0,
                0.74,
                0.64,
                [0.46, 0.12, 0.42],
            ),
            flags: flags(&[
                F::AERIAL,
                F::DISPLACEMENT,
                F::SHIELD_BREAK,
                F::VERTICAL_MOBILITY,
            ]),
            playstyle_tags: tags(&["Aerial", "Spam", "Off-Angle"]),
        },
        "reaper" => HeroProfile {
            stats: stats(
                300.0,
                0.0,
                0.0,
                [176.0, 74.0, 18.0],
                195.0,
                34.0,
                70.0,
                0.60,
                8.0,
                1930.0,
                0.74,
                0.42,
                [0.22, 0.74, 0.04],
            ),
            flags: flags(&[F::SHIELD_BREAK, F::SUSTAIN, F::FLANK_DIVE]),
            playstyle_tags: tags(&["Brawl", "Tank Buster", "Flanker"]),
        },
        "shion" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [148.0, 102.0, 44.0],
                190.0,
                0.0,
                40.0,
                0.86,
                6.5,
                1880.0,
                0.78,
                0.82,
                [0.74, 0.20, 0.06],
            ),
            flags: flags(&[F::FLANK_DIVE, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Flanker", "Dive", "Skirmisher"]),
        },
        "sierra" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [114.0, 140.0, 132.0],
                185.0,
                0.0,
                20.0,
                0.76,
                7.0,
                1920.0,
                0.76,
                0.78,
                [0.44, 0.16, 0.40],
            ),
            flags: flags(&[F::AERIAL, F::HITSCAN, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Recon", "Poke", "Mobile"]),
        },
        "sojourn" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [136.0, 152.0, 128.0],
                220.0,
                0.0,
                20.0,
                0.72,
                6.0,
                2100.0,
                0.86,
                0.88,
                [0.30, 0.30, 0.40],
            ),
            flags: flags(&[F::HITSCAN, F::SNIPER, F::SHIELD_BREAK, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Flex", "Burst", "Railgun"]),
        },
        "soldier-76" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [132.0, 148.0, 114.0],
                160.0,
                24.0,
                20.0,
                0.66,
                6.0,
                2310.0,
                0.70,
                0.56,
                [0.18, 0.30, 0.52],
            ),
            flags: flags(&[F::HITSCAN, F::SUSTAIN]),
            playstyle_tags: tags(&["Hitscan", "Poke", "Off-Angle"]),
        },
        "symmetra" => HeroProfile {
            stats: stats(
                125.0,
                0.0,
                150.0,
                [164.0, 118.0, 62.0],
                140.0,
                0.0,
                65.0,
                0.56,
                10.0,
                1680.0,
                0.80,
                0.52,
                [0.12, 0.72, 0.16],
            ),
            flags: flags(&[F::BEAM, F::SHIELD_BREAK, F::BARRIER]),
            playstyle_tags: tags(&["Brawl", "Teleport", "Beam"]),
        },
        "torbjorn" => HeroProfile {
            stats: stats(
                225.0,
                75.0,
                0.0,
                [144.0, 134.0, 88.0],
                155.0,
                0.0,
                55.0,
                0.36,
                10.0,
                2142.0,
                0.74,
                0.38,
                [0.06, 0.54, 0.40],
            ),
            flags: flags(&[F::SHIELD_BREAK, F::SUSTAIN]),
            playstyle_tags: tags(&["Anti-Dive", "Bunker", "Turret"]),
        },
        "tracer" => HeroProfile {
            stats: stats(
                175.0,
                0.0,
                0.0,
                [168.0, 84.0, 20.0],
                185.0,
                0.0,
                45.0,
                0.98,
                3.0,
                1260.0,
                0.78,
                0.98,
                [0.88, 0.10, 0.02],
            ),
            flags: flags(&[F::FLANK_DIVE, F::HITSCAN]),
            playstyle_tags: tags(&["Dive", "Flanker", "High Skill"]),
        },
        "vendetta" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [154.0, 96.0, 36.0],
                200.0,
                0.0,
                45.0,
                0.84,
                6.0,
                1880.0,
                0.80,
                0.80,
                [0.70, 0.24, 0.06],
            ),
            flags: flags(&[F::FLANK_DIVE, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Flanker", "Dive", "Duellist"]),
        },
        "venture" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [156.0, 78.0, 18.0],
                205.0,
                0.0,
                85.0,
                0.82,
                7.0,
                1925.0,
                0.76,
                0.68,
                [0.58, 0.40, 0.02],
            ),
            flags: flags(&[F::FLANK_DIVE, F::CC_STUN, F::DISPLACEMENT, F::SUSTAIN]),
            playstyle_tags: tags(&["Dive", "Brawl", "Burrow"]),
        },
        "widowmaker" => HeroProfile {
            stats: stats(
                200.0,
                0.0,
                0.0,
                [68.0, 126.0, 178.0],
                265.0,
                0.0,
                10.0,
                0.48,
                12.0,
                1540.0,
                0.66,
                0.94,
                [0.06, 0.06, 0.88],
            ),
            flags: flags(&[F::HITSCAN, F::SNIPER, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Sniper", "Poke", "One-Shot"]),
        },
        // Support
        "ana" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [64.0, 84.0, 84.0],
                110.0,
                96.0,
                20.0,
                0.22,
                12.0,
                2100.0,
                0.90,
                0.84,
                [0.36, 0.30, 0.34],
            ),
            flags: flags(&[F::ANTI_HEAL, F::CC_STUN, F::HITSCAN, F::SUSTAIN]),
            playstyle_tags: tags(&["Anti-Heal", "Nano", "Playmaker"]),
        },
        "baptiste" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [88.0, 104.0, 74.0],
                125.0,
                92.0,
                95.0,
                0.56,
                15.0,
                2310.0,
                0.86,
                0.78,
                [0.08, 0.46, 0.46],
            ),
            flags: flags(&[F::IMMORTALITY, F::HITSCAN, F::SUSTAIN, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Immortality", "Brawl", "Poke"]),
        },
        "brigitte" => HeroProfile {
            stats: stats(
                200.0,
                50.0,
                0.0,
                [82.0, 32.0, 10.0],
                95.0,
                68.0,
                130.0,
                0.52,
                4.0,
                2550.0,
                0.82,
                0.68,
                [0.38, 0.44, 0.18],
            ),
            flags: flags(&[F::BARRIER, F::CC_STUN, F::DISPLACEMENT, F::SUSTAIN]),
            playstyle_tags: tags(&["Anti-Dive", "Bodyguard", "Peel"]),
        },
        "doctrine" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [74.0, 82.0, 58.0],
                98.0,
                84.0,
                55.0,
                0.58,
                9.0,
                2150.0,
                0.82,
                0.68,
                [0.28, 0.42, 0.30],
            ),
            flags: flags(&[F::SUSTAIN, F::CLEANSE]),
            playstyle_tags: tags(&["Survivor", "Utility", "Sustain"]),
        },
        "illari" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [84.0, 108.0, 96.0],
                135.0,
                82.0,
                25.0,
                0.58,
                7.0,
                2100.0,
                0.80,
                0.74,
                [0.10, 0.24, 0.66],
            ),
            flags: flags(&[F::HITSCAN, F::DISPLACEMENT, F::SUSTAIN]),
            playstyle_tags: tags(&["Poke", "Hitscan", "Pylon"]),
        },
        "jetpack-cat" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [74.0, 80.0, 54.0],
                105.0,
                78.0,
                35.0,
                0.88,
                7.0,
                2000.0,
                0.80,
                0.76,
                [0.64, 0.18, 0.18],
            ),
            flags: flags(&[F::AERIAL, F::SPEED_BOOST, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Tactician", "Aerial", "Dive"]),
        },
        "juno" => HeroProfile {
            stats: stats(
                100.0,
                0.0,
                125.0,
                [76.0, 86.0, 62.0],
                105.0,
                88.0,
                35.0,
                0.86,
                8.0,
                2400.0,
                0.90,
                0.74,
                [0.40, 0.44, 0.16],
            ),
            flags: flags(&[F::SPEED_BOOST, F::AERIAL, F::SUSTAIN, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Speed", "Tempo", "Mobile"]),
        },
        "kiriko" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [78.0, 86.0, 72.0],
                125.0,
                86.0,
                90.0,
                0.88,
                7.0,
                2310.0,
                0.94,
                0.86,
                [0.44, 0.36, 0.20],
            ),
            flags: flags(&[F::CLEANSE, F::IMMORTALITY, F::VERTICAL_MOBILITY, F::SUSTAIN]),
            playstyle_tags: tags(&["Cleanse", "Flex", "Kitsune"]),
        },
        "lifeweaver" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                50.0,
                [78.0, 68.0, 38.0],
                85.0,
                94.0,
                95.0,
                0.62,
                12.0,
                2200.0,
                0.78,
                0.48,
                [0.18, 0.36, 0.46],
            ),
            flags: flags(&[F::IMMORTALITY, F::SUSTAIN, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Save", "Sustain", "High Ground"]),
        },
        "lucio" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [78.0, 68.0, 42.0],
                100.0,
                52.0,
                110.0,
                0.94,
                4.0,
                2600.0,
                0.90,
                0.82,
                [0.42, 0.52, 0.06],
            ),
            flags: flags(&[F::SPEED_BOOST, F::DISPLACEMENT, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Speed", "Rush", "Beat"]),
        },
        "mercy" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [48.0, 36.0, 20.0],
                55.0,
                74.0,
                40.0,
                0.88,
                2.0,
                1820.0,
                0.74,
                0.44,
                [0.22, 0.14, 0.64],
            ),
            flags: flags(&[F::AERIAL, F::RESURRECT, F::SUSTAIN, F::VERTICAL_MOBILITY]),
            playstyle_tags: tags(&["Pocket", "Damage Boost", "Resurrect"]),
        },
        "mizuki" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                25.0,
                [74.0, 80.0, 58.0],
                102.0,
                84.0,
                50.0,
                0.70,
                8.0,
                2100.0,
                0.80,
                0.70,
                [0.38, 0.34, 0.28],
            ),
            flags: flags(&[F::SUSTAIN, F::SPEED_BOOST]),
            playstyle_tags: tags(&["Survivor", "Utility", "Flex"]),
        },
        "moira" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [86.0, 72.0, 18.0],
                92.0,
                112.0,
                45.0,
                0.76,
                6.0,
                2660.0,
                0.72,
                0.34,
                [0.16, 0.74, 0.10],
            ),
            flags: flags(&[F::BEAM, F::SUSTAIN]),
            playstyle_tags: tags(&["Raw Healing", "Brawl", "Survivable"]),
        },
        "sombra" => HeroProfile {
            stats: stats(
                225.0,
                0.0,
                0.0,
                [106.0, 82.0, 32.0],
                125.0,
                62.0,
                40.0,
                0.90,
                6.0,
                1950.0,
                0.88,
                0.82,
                [0.76, 0.16, 0.08],
            ),
            flags: flags(&[F::FLANK_DIVE, F::CC_STUN, F::ANTI_HEAL, F::HITSCAN]),
            playstyle_tags: tags(&["Tactician", "Hack", "Dive"]),
        },
        "wuyang" => HeroProfile {
            stats: stats(
                250.0,
                0.0,
                0.0,
                [76.0, 84.0, 62.0],
                100.0,
                88.0,
                55.0,
                0.64,
                8.0,
                2150.0,
                0.82,
                0.68,
                [0.28, 0.44, 0.28],
            ),
            flags: flags(&[F::SUSTAIN, F::DISPLACEMENT]),
            playstyle_tags: tags(&["Survivor", "Sustain", "Tempo"]),
        },
        "zenyatta" => HeroProfile {
            stats: stats(
                75.0,
                0.0,
                175.0,
                [98.0, 118.0, 112.0],
                170.0,
                56.0,
                65.0,
                0.20,
                4.0,
                2310.0,
                0.86,
                0.82,
                [0.26, 0.14, 0.60],
            ),
            flags: flags(&[F::SHIELD_BREAK, F::IMMORTALITY]),
            playstyle_tags: tags(&["Discord", "Poke", "Glass Cannon"]),
        },
        _ => fallback_profile(role, subrole),
    }
}

fn fallback_profile(role: Role, subrole: &str) -> HeroProfile {
    use MechanicFlags as F;
    let sub = subrole.to_ascii_lowercase();
    match role {
        Role::Tank => match sub.as_str() {
            "initiator" => HeroProfile {
                stats: stats(
                    400.0,
                    200.0,
                    0.0,
                    [124.0, 70.0, 24.0],
                    155.0,
                    0.0,
                    250.0,
                    0.86,
                    5.5,
                    1850.0,
                    0.78,
                    0.78,
                    [0.78, 0.18, 0.04],
                ),
                flags: flags(&[F::FLANK_DIVE, F::VERTICAL_MOBILITY]),
                playstyle_tags: tags(&["Initiator", "Dive"]),
            },
            "bruiser" => HeroProfile {
                stats: stats(
                    450.0,
                    225.0,
                    0.0,
                    [144.0, 108.0, 46.0],
                    155.0,
                    20.0,
                    245.0,
                    0.42,
                    7.0,
                    2150.0,
                    0.80,
                    0.56,
                    [0.10, 0.72, 0.18],
                ),
                flags: flags(&[F::SUSTAIN, F::SHIELD_BREAK]),
                playstyle_tags: tags(&["Bruiser", "Brawl"]),
            },
            _ => HeroProfile {
                stats: stats(
                    375.0,
                    250.0,
                    0.0,
                    [126.0, 92.0, 48.0],
                    145.0,
                    0.0,
                    295.0,
                    0.44,
                    7.5,
                    1950.0,
                    0.82,
                    0.60,
                    [0.14, 0.58, 0.28],
                ),
                flags: flags(&[F::BARRIER, F::SUSTAIN]),
                playstyle_tags: tags(&["Stalwart", "Anchor"]),
            },
        },
        Role::Damage => match sub.as_str() {
            "flanker" => HeroProfile {
                stats: stats(
                    250.0,
                    0.0,
                    0.0,
                    [152.0, 96.0, 36.0],
                    195.0,
                    0.0,
                    45.0,
                    0.86,
                    6.0,
                    1880.0,
                    0.78,
                    0.82,
                    [0.74, 0.20, 0.06],
                ),
                flags: flags(&[F::FLANK_DIVE, F::VERTICAL_MOBILITY]),
                playstyle_tags: tags(&["Flanker", "Dive"]),
            },
            "sharpshooter" => HeroProfile {
                stats: stats(
                    250.0,
                    0.0,
                    0.0,
                    [108.0, 144.0, 142.0],
                    210.0,
                    0.0,
                    18.0,
                    0.52,
                    9.0,
                    2000.0,
                    0.76,
                    0.80,
                    [0.10, 0.22, 0.68],
                ),
                flags: flags(&[F::HITSCAN, F::SNIPER]),
                playstyle_tags: tags(&["Sharpshooter", "Poke"]),
            },
            "recon" => HeroProfile {
                stats: stats(
                    225.0,
                    0.0,
                    0.0,
                    [120.0, 138.0, 122.0],
                    190.0,
                    0.0,
                    20.0,
                    0.80,
                    7.0,
                    1950.0,
                    0.78,
                    0.78,
                    [0.48, 0.14, 0.38],
                ),
                flags: flags(&[F::AERIAL, F::VERTICAL_MOBILITY]),
                playstyle_tags: tags(&["Recon", "Aerial"]),
            },
            _ => HeroProfile {
                stats: stats(
                    250.0,
                    0.0,
                    0.0,
                    [138.0, 132.0, 88.0],
                    168.0,
                    0.0,
                    35.0,
                    0.50,
                    8.0,
                    1950.0,
                    0.74,
                    0.58,
                    [0.16, 0.48, 0.36],
                ),
                flags: flags(&[F::SHIELD_BREAK]),
                playstyle_tags: tags(&["Specialist", "Flex"]),
            },
        },
        Role::Support => match sub.as_str() {
            "medic" => HeroProfile {
                stats: stats(
                    225.0,
                    0.0,
                    0.0,
                    [74.0, 76.0, 52.0],
                    98.0,
                    94.0,
                    60.0,
                    0.74,
                    7.0,
                    2200.0,
                    0.82,
                    0.62,
                    [0.28, 0.42, 0.30],
                ),
                flags: flags(&[F::SUSTAIN, F::CLEANSE]),
                playstyle_tags: tags(&["Medic", "Sustain"]),
            },
            "tactician" => HeroProfile {
                stats: stats(
                    225.0,
                    0.0,
                    0.0,
                    [80.0, 88.0, 68.0],
                    112.0,
                    78.0,
                    55.0,
                    0.66,
                    8.0,
                    2200.0,
                    0.86,
                    0.78,
                    [0.38, 0.34, 0.28],
                ),
                flags: flags(&[F::SPEED_BOOST, F::SUSTAIN]),
                playstyle_tags: tags(&["Tactician", "Utility"]),
            },
            _ => HeroProfile {
                stats: stats(
                    250.0,
                    0.0,
                    0.0,
                    [76.0, 82.0, 58.0],
                    102.0,
                    84.0,
                    60.0,
                    0.64,
                    8.0,
                    2150.0,
                    0.80,
                    0.68,
                    [0.30, 0.40, 0.30],
                ),
                flags: flags(&[F::SUSTAIN]),
                playstyle_tags: tags(&["Survivor", "Utility"]),
            },
        },
    }
}

/// Compiles the directional hero-vs-hero counter matrix with tactical reasons.
pub fn synthesize_counter_matrix(heroes: &[Hero]) -> Vec<PairwiseRelation> {
    use MechanicFlags as F;
    let mut relations = Vec::new();

    // High-signal curated matchups take precedence and combine with systemic rules.
    let explicit: &[(&str, &str, f32, &str)] = &[
        (
            "ana",
            "roadhog",
            0.92,
            "Biotic Grenade anti-heal shuts down Take a Breather and Sleep Dart interrupts Hook.",
        ),
        (
            "ana",
            "mauga",
            0.90,
            "Anti-heal negates Cardiac Overdrive life-steal during frontline trades.",
        ),
        (
            "ana",
            "junker-queen",
            0.74,
            "Anti-heal cuts Adrenaline Rush bleed healing and Rampage sustain.",
        ),
        (
            "kiriko",
            "ana",
            0.86,
            "Protection Suzu cleanses Biotic Grenade anti-heal and Sleep Dart on demand.",
        ),
        (
            "kiriko",
            "junker-queen",
            0.84,
            "Protection Suzu removes Rampage anti-heal and bleed stacks.",
        ),
        (
            "zarya",
            "dva",
            0.84,
            "Particle Cannon beam bypasses Defense Matrix and punishes aggressive dives.",
        ),
        (
            "zarya",
            "orisa",
            0.62,
            "Bubbles absorb Javelin burst while beam pressure ignores Javelin Spin.",
        ),
        (
            "symmetra",
            "dva",
            0.78,
            "Primary beam ignores Defense Matrix and ramps charge quickly on tanks.",
        ),
        (
            "symmetra",
            "sigma",
            0.72,
            "Primary beam charges freely on Experimental Barrier and bypasses Kinetic Grasp.",
        ),
        (
            "reaper",
            "winston",
            0.84,
            "Close-range shotguns shred Winston barrier and punish jump engages.",
        ),
        (
            "reaper",
            "roadhog",
            0.78,
            "High pellet damage and self-heal win close-range attrition against Roadhog.",
        ),
        (
            "bastion",
            "winston",
            0.80,
            "Assault configuration melts Winston barrier and punishes leap commitments.",
        ),
        (
            "bastion",
            "reinhardt",
            0.82,
            "Heavy sustained DPS breaks Barrier Field rapidly.",
        ),
        (
            "dva",
            "pharah",
            0.76,
            "Boosters and Defense Matrix contest Pharah directly in the skybox.",
        ),
        (
            "dva",
            "bastion",
            0.74,
            "Defense Matrix absorbs Assault configuration windows completely.",
        ),
        (
            "cassidy",
            "tracer",
            0.74,
            "Flashbang hinder locks down Blink mobility and secures burst kills.",
        ),
        (
            "cassidy",
            "pharah",
            0.72,
            "Consistent mid-range hitscan pressures airborne trajectories.",
        ),
        (
            "widowmaker",
            "pharah",
            0.86,
            "Long-range hitscan picks exposed aerial targets before rockets land.",
        ),
        (
            "widowmaker",
            "echo",
            0.78,
            "Hitscan headshots punish predictable flight arcs across open sightlines.",
        ),
        (
            "ashe",
            "pharah",
            0.80,
            "Scoped hitscan and Dynamite pressure aerial heroes consistently.",
        ),
        (
            "winston",
            "widowmaker",
            0.88,
            "Jump Pack and Barrier Projector force Widowmaker off high ground immediately.",
        ),
        (
            "winston",
            "genji",
            0.72,
            "Tesla Cannon bypasses Deflect and tracks agile flankers.",
        ),
        (
            "tracer",
            "zenyatta",
            0.86,
            "High mobility and burst exploit Zenyatta's wide hitbox and lack of escape.",
        ),
        (
            "tracer",
            "widowmaker",
            0.80,
            "Flank routes bypass sniper sightlines and force constant repositions.",
        ),
        (
            "brigitte",
            "tracer",
            0.82,
            "Repair Pack, Whip Shot, and Shield Bash deny backline assassinations.",
        ),
        (
            "brigitte",
            "winston",
            0.78,
            "Whip Shot disrupts Jump Pack engages before Winston lands on supports.",
        ),
        (
            "brigitte",
            "wrecking-ball",
            0.76,
            "Whip Shot and Bash break grapple momentum and protect the backline.",
        ),
        (
            "sombra",
            "wrecking-ball",
            0.88,
            "Hack strips Wrecking Ball momentum and disables Adaptive Shield escapes.",
        ),
        (
            "sombra",
            "doomfist",
            0.86,
            "Hack interrupts Power Block and removes cooldown escape loops.",
        ),
        (
            "orisa",
            "doomfist",
            0.82,
            "Fortify and Energy Javelin shut down Rocket Punch engages.",
        ),
        (
            "orisa",
            "reinhardt",
            0.74,
            "Fortify resists Charge and Earthshatter while Javelin controls spacing.",
        ),
        (
            "zenyatta",
            "mauga",
            0.78,
            "Orb of Discord amplifies tank focus-fire and melts large hitboxes.",
        ),
        (
            "zenyatta",
            "roadhog",
            0.74,
            "Orb of Discord punishes Roadhog's lack of barrier mitigation.",
        ),
        (
            "pharah",
            "junkrat",
            0.84,
            "Sustained flight stays outside Junkrat's reliable grenade arc.",
        ),
        (
            "pharah",
            "reaper",
            0.86,
            "Vertical distance completely neutralizes Reaper's close-range shotguns.",
        ),
        (
            "mei",
            "wrecking-ball",
            0.72,
            "Primary slow and Ice Wall trap Ball during engage rotations.",
        ),
        (
            "mei",
            "dva",
            0.70,
            "Endothermic beam ignores Defense Matrix and isolates dives with Ice Wall.",
        ),
        (
            "baptiste",
            "junkrat",
            0.68,
            "Immortality Field denies RIP-Tire picks and Exo Boots hold high ground.",
        ),
        (
            "ramattra",
            "reinhardt",
            0.70,
            "Nemesis Pummel pierces Barrier Field directly in brawl trades.",
        ),
    ];

    for a in heroes {
        for b in heroes {
            if a.id == b.id {
                continue;
            }
            if let Some((_, _, score, reason)) = explicit
                .iter()
                .find(|(src, dst, _, _)| *src == a.id && *dst == b.id)
            {
                relations.push(PairwiseRelation {
                    source_id: a.id.clone(),
                    target_id: b.id.clone(),
                    score: *score,
                    reason: (*reason).to_string(),
                });
                continue;
            }

            let mut score = 0.0f32;
            let mut reason: Option<&'static str> = None;

            if a.flags.contains(F::HITSCAN) && b.flags.contains(F::AERIAL) {
                score += 0.42;
                reason = Some("Reliable hitscan pressure contests aerial positioning.");
            }
            if a.flags.contains(F::ANTI_HEAL)
                && b.flags.contains(F::SUSTAIN)
                && b.role == Role::Tank
            {
                score += 0.44;
                reason = Some("Anti-heal cuts tank self-sustain windows.");
            }
            if a.flags.contains(F::CLEANSE) && b.flags.contains(F::ANTI_HEAL) {
                score += 0.42;
                reason = Some("Cleanse neutralizes anti-heal and status effects.");
            }
            if a.flags.contains(F::FLANK_DIVE) && b.flags.contains(F::SNIPER) {
                score += 0.46;
                reason = Some("Dive mobility closes distance on immobile snipers.");
            }
            if a.flags.contains(F::CC_STUN) && b.flags.contains(F::FLANK_DIVE) {
                score += 0.36;
                reason = Some("Crowd control punishes deep dive commitments.");
            }
            if a.flags.contains(F::SHIELD_BREAK) && b.flags.contains(F::BARRIER) {
                score += 0.34;
                reason = Some("Sustained shield damage strips barrier uptime early.");
            }
            if a.flags.contains(F::AERIAL)
                && b.stats.dps[2] < 45.0
                && !b.flags.contains(F::HITSCAN)
                && !b.flags.contains(F::AERIAL)
            {
                score += 0.40;
                reason = Some("Vertical air control outranges close-quarters kits.");
            }
            if a.flags.contains(F::BEAM)
                && b.stats.mitigation > 220.0
                && b.flags.contains(F::FLANK_DIVE)
            {
                score += 0.28;
                if reason.is_none() {
                    reason = Some("Beam damage bypasses projectile absorption tools.");
                }
            }
            if a.flags.contains(F::IMMORTALITY) && b.stats.burst > 195.0 {
                score += 0.26;
                if reason.is_none() {
                    reason = Some("Immortality utility blunts opening burst spikes.");
                }
            }

            if score >= 0.28 {
                relations.push(PairwiseRelation {
                    source_id: a.id.clone(),
                    target_id: b.id.clone(),
                    score: score.min(0.85),
                    reason: reason
                        .unwrap_or("Favorable range and kit interaction.")
                        .to_string(),
                });
            }
        }
    }

    relations
}

/// Compiles the hero-with-hero synergy matrix with tactical reasons.
pub fn synthesize_synergy_matrix(heroes: &[Hero]) -> Vec<PairwiseRelation> {
    use MechanicFlags as F;
    let mut relations = Vec::new();

    let explicit: &[(&str, &str, f32, &str)] = &[
        (
            "ana",
            "genji",
            0.90,
            "Nanoblade converts Dragonblade into a team-wiping burst window.",
        ),
        (
            "ana",
            "winston",
            0.84,
            "Nano Boost sustains primal dive engages and accelerates ultimate cycle.",
        ),
        (
            "ana",
            "reinhardt",
            0.78,
            "Nano Boost turns frontline hammer cleave into unstoppable space control.",
        ),
        (
            "mercy",
            "pharah",
            0.92,
            "Pharmercy pairs sustained aerial healing with permanent damage amplification.",
        ),
        (
            "mercy",
            "echo",
            0.86,
            "Aerial pocket empowers Echo burst combos and sticky-bomb breakpoints.",
        ),
        (
            "mercy",
            "ashe",
            0.82,
            "Damage boost lowers scoped headshot and Dynamite kill thresholds.",
        ),
        (
            "mercy",
            "sojourn",
            0.80,
            "Damage boost amplifies Railgun pick potential along mid-long sightlines.",
        ),
        (
            "lucio",
            "reinhardt",
            0.90,
            "Speed Boost closes brawl distance before shields crack.",
        ),
        (
            "lucio",
            "junker-queen",
            0.88,
            "Stacked speed windows overwhelm poke backlines on engage.",
        ),
        (
            "lucio",
            "ramattra",
            0.80,
            "Speed enables Nemesis cleave to reach retreating targets.",
        ),
        (
            "juno",
            "junker-queen",
            0.86,
            "Hyper Ring and Commanding Shout create relentless rush tempo.",
        ),
        (
            "juno",
            "reinhardt",
            0.82,
            "Hyper Ring propels frontline engages cleanly through chokes.",
        ),
        (
            "winston",
            "tracer",
            0.88,
            "Synchronized dive focus deletes isolated targets inside bubble.",
        ),
        (
            "winston",
            "genji",
            0.82,
            "Shared vertical jump timing converts dive cleave into dash resets.",
        ),
        (
            "kiriko",
            "mauga",
            0.84,
            "Protection Suzu cleanses anti-heal so Cardiac Overdrive stays online.",
        ),
        (
            "kiriko",
            "junker-queen",
            0.80,
            "Kitsune Rush accelerates bleed brawls and Suzu protects engages.",
        ),
        (
            "zarya",
            "reaper",
            0.78,
            "Projected Barrier empowers aggressive close-range engagements.",
        ),
        (
            "zarya",
            "genji",
            0.76,
            "Bubble protects Dragonblade and dive entries while building high energy.",
        ),
        (
            "sigma",
            "baptiste",
            0.82,
            "Barrier plus Immortality Field locks down extended poke sightlines.",
        ),
        (
            "sigma",
            "ashe",
            0.76,
            "Flexible barrier angles create clean sightlines for mid-long hitscan.",
        ),
        (
            "brigitte",
            "ana",
            0.84,
            "Bodyguard peel keeps immobile Ana alive against dive pressure.",
        ),
        (
            "brigitte",
            "zenyatta",
            0.78,
            "Peel and Repair Packs protect Discord uptime against flankers.",
        ),
        (
            "zenyatta",
            "tracer",
            0.82,
            "Harmony Orb and Discord Orb massively amplify flank duel lethality.",
        ),
        (
            "zenyatta",
            "wrecking-ball",
            0.80,
            "Discord turns Piledriver slams into instant focus-fire kills.",
        ),
        (
            "baptiste",
            "reinhardt",
            0.78,
            "AoE healing and Immortality Field sustain stacked brawl cores.",
        ),
        (
            "mei",
            "reinhardt",
            0.78,
            "Ice Wall isolates enemy tanks directly into hammer range.",
        ),
    ];

    for i in 0..heroes.len() {
        for j in (i + 1)..heroes.len() {
            let a = &heroes[i];
            let b = &heroes[j];
            if a.role == Role::Tank && b.role == Role::Tank {
                continue;
            }

            if let Some((_, _, score, reason)) = explicit
                .iter()
                .find(|(s, d, _, _)| (*s == a.id && *d == b.id) || (*s == b.id && *d == a.id))
            {
                relations.push(PairwiseRelation {
                    source_id: a.id.clone(),
                    target_id: b.id.clone(),
                    score: *score,
                    reason: (*reason).to_string(),
                });
                continue;
            }

            let dot = a.stats.archetype[0] * b.stats.archetype[0]
                + a.stats.archetype[1] * b.stats.archetype[1]
                + a.stats.archetype[2] * b.stats.archetype[2];

            let mut score = 0.0f32;
            let mut reason: Option<&'static str> = None;

            if a.flags.contains(F::SPEED_BOOST) && b.stats.archetype[1] > 0.62 {
                score += 0.44;
                reason = Some("Speed boost accelerates close-range brawl engages.");
            }
            if b.flags.contains(F::SPEED_BOOST) && a.stats.archetype[1] > 0.62 {
                score += 0.44;
                reason = Some("Speed boost accelerates close-range brawl engages.");
            }
            if a.flags.contains(F::FLANK_DIVE) && b.flags.contains(F::FLANK_DIVE) {
                score += 0.36;
                reason = Some("Shared dive timing amplifies target focus-fire.");
            }
            if dot > 0.56 {
                score += (dot - 0.40) * 0.65;
                if reason.is_none() {
                    reason = Some("Aligned composition tempo strengthens teamfight execution.");
                }
            }

            if score >= 0.30 {
                relations.push(PairwiseRelation {
                    source_id: a.id.clone(),
                    target_id: b.id.clone(),
                    score: score.min(0.75),
                    reason: reason.unwrap_or("Complementary kit tempo.").to_string(),
                });
            }
        }
    }

    relations
}
