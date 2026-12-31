use owsim_domain::{HeroStats, MechanicFlags, Perk, PerkDelta, PerkGuide, PerkTier, Role};
use regex::Regex;
use std::sync::LazyLock;

/// Stores raw perk fields scraped directly from an official Blizzard hero page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawOfficialPerk {
    pub tier: PerkTier,
    pub slot: u8,
    pub name: String,
    pub icon_url: String,
    pub description: String,
}

static PERCENT_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(\d+(?:\.\d+)?)\s*%").ok());
static NUMBER_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\b(\d+(?:\.\d+)?)\b").ok());

/// Converts four official Blizzard perks into combat deltas, flags, meta defaults, and guides.
pub fn analyze_hero_perks(
    hero_id: &str,
    hero_name: &str,
    role: Role,
    base_stats: &HeroStats,
    raw: &[RawOfficialPerk; 4],
) -> [Perk; 4] {
    let mut analyzed: Vec<Perk> = raw
        .iter()
        .map(|entry| analyze_single_perk(hero_id, hero_name, role, base_stats, entry))
        .collect();

    assign_meta_winner(&mut analyzed[0..2]);
    assign_meta_winner(&mut analyzed[2..4]);

    let p3 = analyzed.pop();
    let p2 = analyzed.pop();
    let p1 = analyzed.pop();
    let p0 = analyzed.pop();

    // The slice length is fixed to 4 matching the input array.
    match (p0, p1, p2, p3) {
        (Some(a), Some(b), Some(c), Some(d)) => [a, b, c, d],
        _ => unreachable!("raw perk input always has 4 items"),
    }
}

fn assign_meta_winner(pair: &mut [Perk]) {
    if pair.len() != 2 {
        return;
    }
    let score0 = general_value_score(&pair[0]);
    let score1 = general_value_score(&pair[1]);
    if score1 > score0 {
        pair[0].is_meta = false;
        pair[1].is_meta = true;
        return;
    }
    pair[0].is_meta = true;
    pair[1].is_meta = false;
}

fn general_value_score(perk: &Perk) -> f32 {
    let d = perk.delta;
    let dps_avg = (d.dps[0] + d.dps[1] + d.dps[2]) / 3.0;
    dps_avg * 0.45
        + d.burst * 0.25
        + d.hps * 0.50
        + d.mitigation * 0.20
        + d.eff_hp * 0.18
        + d.mobility * 18.0
        + d.cd_reduction * 35.0
        + d.ult_impact * 25.0
}

fn analyze_single_perk(
    hero_id: &str,
    hero_name: &str,
    role: Role,
    base: &HeroStats,
    raw: &RawOfficialPerk,
) -> Perk {
    let text = raw.description.to_ascii_lowercase();
    let tier_scale = match raw.tier {
        PerkTier::Minor => 1.0f32,
        PerkTier::Major => 1.48f32,
    };

    let pct_hint = extract_first_percent(&text)
        .unwrap_or(18.0)
        .clamp(5.0, 50.0)
        / 100.0;
    let num_hint = extract_first_number(&text)
        .unwrap_or(30.0)
        .clamp(5.0, 150.0);

    let mut delta = PerkDelta::default();
    let mut granted = MechanicFlags::NONE;

    let has_damage = contains_any(
        &text,
        &[
            "damage",
            "explode",
            "burn",
            "bleed",
            "crit",
            "headshot",
            "beam",
            "pierce",
            "fire rate",
            "attack speed",
            "ammo",
            "reload",
        ],
    );
    let has_burst = contains_any(
        &text,
        &[
            "explode",
            "crit",
            "headshot",
            "burst",
            "instant",
            "direct hit",
            "bonus damage",
            "detonate",
            "reset",
        ],
    );
    let has_heal = contains_any(
        &text,
        &[
            "heal",
            "overhealth",
            "lifesteal",
            "life steal",
            "regenerate",
            "restore health",
            "vitality",
        ],
    );
    let has_mit = contains_any(
        &text,
        &[
            "barrier",
            "shield",
            "armor",
            "damage reduction",
            "block",
            "matrix",
            "mitigat",
            "overhealth",
            "absorb",
        ],
    );
    let has_mob = contains_any(
        &text,
        &[
            "movement speed",
            "move speed",
            "speed",
            "dash",
            "jump",
            "leap",
            "flight",
            "fly",
            "blink",
            "teleport",
            "lunge",
            "glide",
            "distance",
        ],
    );
    let has_cd = contains_any(
        &text,
        &[
            "cooldown", "charge", "refund", "reduce", "reset", "faster", "duration",
        ],
    );
    let has_ult = contains_any(
        &text,
        &[
            "ultimate",
            "nano",
            "kitsune",
            "shatter",
            "blade",
            "vis",
            "rampage",
            "cage",
            "grav",
            "emp",
            "beat",
            "rally",
            "coalescence",
        ],
    );
    let has_cc = contains_any(
        &text,
        &[
            "slow",
            "stun",
            "hinder",
            "knockback",
            "knock",
            "boop",
            "pull",
            "root",
            "freeze",
            "interrupt",
            "sleep",
        ],
    );
    let has_anti = contains_any(
        &text,
        &[
            "anti-heal",
            "prevent healing",
            "reduce healing",
            "biotic grenade",
        ],
    );
    let has_cleanse = contains_any(
        &text,
        &[
            "cleanse",
            "invulnerab",
            "immortal",
            "unstoppable",
            "remove negative",
        ],
    );
    let has_range = contains_any(
        &text,
        &["range", "projectile speed", "long", "scoped", "falloff"],
    );
    let has_close = contains_any(
        &text,
        &[
            "melee", "close", "within", "cleave", "impact", "slam", "shotgun",
        ],
    );
    let has_skill = contains_any(
        &text,
        &[
            "headshot",
            "critical",
            "direct hit",
            "eliminat",
            "final blow",
            "precision",
            "scoped",
        ],
    );

    if has_damage {
        let base_gain = (base.dps[1].max(60.0) * (0.045 + pct_hint * 0.22) * tier_scale).min(28.0);
        if has_range {
            delta.dps[0] += base_gain * 0.55;
            delta.dps[1] += base_gain * 1.05;
            delta.dps[2] += base_gain * 1.35;
        } else if has_close {
            delta.dps[0] += base_gain * 1.35;
            delta.dps[1] += base_gain * 0.85;
            delta.dps[2] += base_gain * 0.35;
        } else {
            delta.dps[0] += base_gain * 0.95;
            delta.dps[1] += base_gain * 1.05;
            delta.dps[2] += base_gain * 0.85;
        }
    }

    if has_burst {
        delta.burst += (10.0 + num_hint * 0.16 * tier_scale).min(34.0);
    }

    if has_heal {
        let heal_base = match role {
            Role::Support => 9.0,
            Role::Tank => 7.0,
            Role::Damage => 5.5,
        };
        delta.hps += (heal_base * (0.7 + pct_hint * 1.8) * tier_scale).min(22.0);
        delta.eff_hp += (14.0 * tier_scale).min(30.0);
        granted = granted.union(MechanicFlags::SUSTAIN);
    }

    if has_mit {
        delta.mitigation += (22.0 * (0.8 + pct_hint * 1.4) * tier_scale).min(62.0);
        delta.eff_hp += (24.0 * tier_scale).min(55.0);
        if text.contains("barrier") {
            granted = granted.union(MechanicFlags::BARRIER);
        }
    }

    if has_mob {
        delta.mobility += (0.06 * (0.8 + pct_hint * 1.5) * tier_scale).min(0.18);
        if text.contains("speed") {
            granted = granted.union(MechanicFlags::SPEED_BOOST);
        }
        if contains_any(&text, &["fly", "flight", "jump", "leap", "airborne"]) {
            granted = granted.union(MechanicFlags::VERTICAL_MOBILITY);
        }
    }

    if has_cd {
        delta.cd_reduction += (0.07 * (0.8 + pct_hint) * tier_scale).min(0.20);
    }

    if has_ult {
        delta.ult_impact += (0.06 * tier_scale).min(0.14);
    }

    if has_cc {
        granted = granted.union(MechanicFlags::CC_STUN);
        delta.mitigation += 10.0 * tier_scale;
    }
    if has_anti {
        granted = granted.union(MechanicFlags::ANTI_HEAL);
        delta.burst += 8.0 * tier_scale;
    }
    if has_cleanse {
        granted = granted.union(MechanicFlags::CLEANSE);
        delta.mitigation += 18.0 * tier_scale;
    }
    if has_skill {
        delta.skill_scaling += 0.08 * tier_scale;
    }

    // Ensure every official perk has a meaningful non-zero gameplay impact even on unusual wording.
    if general_value_score_from_delta(delta) < 3.5 {
        match role {
            Role::Tank => {
                delta.eff_hp += 26.0 * tier_scale;
                delta.mitigation += 16.0 * tier_scale;
            }
            Role::Damage => {
                delta.dps[0] += 7.5 * tier_scale;
                delta.dps[1] += 8.5 * tier_scale;
                delta.dps[2] += 5.5 * tier_scale;
                delta.burst += 9.0 * tier_scale;
            }
            Role::Support => {
                delta.hps += 7.5 * tier_scale;
                delta.cd_reduction += 0.06 * tier_scale;
            }
        }
    }

    let archetype = classify_archetype(&delta, granted, has_ult, has_range, has_close);
    let guide = build_perk_guide(
        hero_name, &raw.name, &archetype, &delta, granted, has_range, has_close,
    );

    Perk {
        hero_id: hero_id.to_string(),
        tier: raw.tier,
        slot: raw.slot,
        name: raw.name.clone(),
        icon_url: raw.icon_url.clone(),
        description: raw.description.clone(),
        is_meta: raw.slot == 0,
        archetype,
        delta,
        granted_flags: granted,
        guide,
    }
}

fn general_value_score_from_delta(d: PerkDelta) -> f32 {
    (d.dps[0] + d.dps[1] + d.dps[2]) / 3.0
        + d.burst * 0.35
        + d.hps * 0.6
        + d.mitigation * 0.25
        + d.eff_hp * 0.2
        + d.mobility * 20.0
        + d.cd_reduction * 40.0
        + d.ult_impact * 30.0
}

fn classify_archetype(
    d: &PerkDelta,
    flags: MechanicFlags,
    has_ult: bool,
    has_range: bool,
    has_close: bool,
) -> String {
    if flags.contains(MechanicFlags::ANTI_HEAL) {
        return "Anti-Sustain Counter".to_string();
    }
    if flags.contains(MechanicFlags::CLEANSE) {
        return "Cleanse / Defensive Save".to_string();
    }
    if flags.contains(MechanicFlags::CC_STUN) && d.mitigation >= 12.0 {
        return "Anti-Dive Control".to_string();
    }
    if has_ult && d.ult_impact >= 0.06 {
        return "Ultimate Amplifier".to_string();
    }
    if d.mobility >= 0.07 {
        return "Mobility / Tempo".to_string();
    }
    if d.hps >= 9.0 && d.hps >= d.dps[1] {
        return "Sustained Healing".to_string();
    }
    if d.mitigation >= 24.0 || d.eff_hp >= 28.0 {
        return "Frontline Durability".to_string();
    }
    if d.cd_reduction >= 0.07 {
        return "Cooldown Cycling".to_string();
    }
    if has_range && d.dps[2] >= d.dps[0] {
        return "Long-Range Poke".to_string();
    }
    if has_close && d.dps[0] >= d.dps[2] {
        return "Close-Range Brawl".to_string();
    }
    if d.burst >= 14.0 {
        return "Burst Pick Pressure".to_string();
    }
    "All-Around Output".to_string()
}

fn build_perk_guide(
    hero_name: &str,
    perk_name: &str,
    archetype: &str,
    d: &PerkDelta,
    flags: MechanicFlags,
    has_range: bool,
    has_close: bool,
) -> PerkGuide {
    let mut best_against = Vec::new();
    let mut best_with = Vec::new();
    let mut best_maps = Vec::new();
    let mut avoid_when = Vec::new();

    if flags.contains(MechanicFlags::CC_STUN) || d.eff_hp >= 25.0 || d.mitigation >= 22.0 {
        best_against.push("Dive tanks and flankers (Winston, Tracer, Genji)".to_string());
        best_with.push("Immobile backline supports needing peel".to_string());
        best_maps.push("Control & Flashpoint brawl arenas".to_string());
        avoid_when.push("Enemy runs pure long-range poke with zero backline pressure".to_string());
    }
    if flags.contains(MechanicFlags::ANTI_HEAL) || d.burst >= 14.0 {
        best_against.push("Heavy sustain cores (Mauga, Roadhog, Moira)".to_string());
        best_with.push("Coordinated dive or rush focus-fire".to_string());
        best_maps.push("Hybrid chokes and Escort contest points".to_string());
        avoid_when.push("Enemy cleanly negates burst with Suzu and Immortality Field".to_string());
    }
    if d.mobility >= 0.06 || flags.contains(MechanicFlags::SPEED_BOOST) {
        best_against.push("Slow bunker and immobile sniper setups".to_string());
        best_with.push("Rush brawl tanks and high-tempo engage comps".to_string());
        best_maps.push("Push and Flashpoint rotation maps".to_string());
        avoid_when.push("Fights stay static on narrow choke sightlines".to_string());
    }
    if d.hps >= 8.0 {
        best_against.push("Extended attrition and poke spam".to_string());
        best_with.push("Tank-centric sustain and frontline brawl cores".to_string());
        best_maps.push("King's Row, Lijiang Tower, and New Junk City".to_string());
        avoid_when.push("Enemy burst deletes targets before sustained healing ticks".to_string());
    }
    if has_range || d.dps[2] > d.dps[0] + 2.0 {
        best_against.push("Aerial threats and slow frontline tanks".to_string());
        best_with.push("Sigma poke and double-sniper sightline cores".to_string());
        best_maps.push("Circuit Royal, Havana, and Dorado".to_string());
        avoid_when.push("Tight indoor objectives force point-blank duels".to_string());
    }
    if has_close || d.dps[0] > d.dps[2] + 2.0 {
        best_against.push("Melee brawl cores and close-quarters shields".to_string());
        best_with.push("Speed-boost rush supports (Lúcio, Juno)".to_string());
        best_maps.push("Lijiang Tower, Nepal, and King's Row".to_string());
        avoid_when.push("Enemy holds uncontested long-range high ground".to_string());
    }

    if best_against.is_empty() {
        best_against.push("Balanced mid-range compositions".to_string());
    }
    if best_with.is_empty() {
        best_with.push("Flexible ladder compositions".to_string());
    }
    if best_maps.is_empty() {
        best_maps.push("Hybrid and Push maps".to_string());
    }
    if avoid_when.is_empty() {
        avoid_when.push("Alternative perk directly answers the enemy win condition".to_string());
    }

    let decision_rule = format!(
        "Pick {perk_name} on {hero_name} when leaning into {archetype} against {}.",
        best_against[0].to_ascii_lowercase()
    );

    PerkGuide {
        best_against,
        best_with,
        best_maps,
        avoid_when,
        decision_rule,
    }
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn extract_first_percent(text: &str) -> Option<f32> {
    let re = PERCENT_RE.as_ref()?;
    let caps = re.captures(text)?;
    caps.get(1)?.as_str().parse::<f32>().ok()
}

fn extract_first_number(text: &str) -> Option<f32> {
    let re = NUMBER_RE.as_ref()?;
    let caps = re.captures(text)?;
    caps.get(1)?.as_str().parse::<f32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use owsim_domain::default_hero_profile;

    #[test]
    fn analyzes_official_ana_perks_with_distinct_deltas_and_meta_flags() {
        let profile = default_hero_profile("ana", Role::Support, "tactician");
        let raw = [
            RawOfficialPerk {
                tier: PerkTier::Minor,
                slot: 0,
                name: "Local Anesthetic".to_string(),
                icon_url: "https://example.com/1.png".to_string(),
                description: "Sleep dart explodes on impact, slowing enemies and dealing 45 damage over 3 seconds.".to_string(),
            },
            RawOfficialPerk {
                tier: PerkTier::Minor,
                slot: 1,
                name: "Speed Serum".to_string(),
                icon_url: "https://example.com/2.png".to_string(),
                description: "Nano Boost grants a 25% movement speed boost to both Ana and her target.".to_string(),
            },
            RawOfficialPerk {
                tier: PerkTier::Major,
                slot: 0,
                name: "Biotic Bounce".to_string(),
                icon_url: "https://example.com/3.png".to_string(),
                description: "Biotic Grenade bounces once, dealing bonus damage and healing allies for 50 health.".to_string(),
            },
            RawOfficialPerk {
                tier: PerkTier::Major,
                slot: 1,
                name: "Headhunter".to_string(),
                icon_url: "https://example.com/4.png".to_string(),
                description: "Biotic Rifle can critically hit enemies for 50% bonus headshot damage.".to_string(),
            },
        ];

        let perks = analyze_hero_perks("ana", "Ana", Role::Support, &profile.stats, &raw);
        assert!(perks[0].granted_flags.contains(MechanicFlags::CC_STUN));
        assert!(perks[1].granted_flags.contains(MechanicFlags::SPEED_BOOST));
        assert!(perks[2].delta.hps > 0.0);
        assert!(perks[3].delta.skill_scaling > 0.0);
        assert_ne!(perks[0].is_meta, perks[1].is_meta);
        assert_ne!(perks[2].is_meta, perks[3].is_meta);
    }
}
