use std::collections::{BTreeMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::DomainError;

pub const ALL_REGIONS: [Region; 3] = [Region::Americas, Region::Europe, Region::Asia];

pub const ALL_TIERS: [RankTier; 9] = [
    RankTier::All,
    RankTier::Bronze,
    RankTier::Silver,
    RankTier::Gold,
    RankTier::Platinum,
    RankTier::Emerald,
    RankTier::Diamond,
    RankTier::Master,
    RankTier::Grandmaster,
];

pub const COMPETITIVE_RANKS: [RankTier; 8] = [
    RankTier::Bronze,
    RankTier::Silver,
    RankTier::Gold,
    RankTier::Platinum,
    RankTier::Emerald,
    RankTier::Diamond,
    RankTier::Master,
    RankTier::Grandmaster,
];

/// Represents one of the three role-locked hero classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum Role {
    Tank,
    Damage,
    Support,
}

impl Role {
    /// Parses a Blizzard role label case-insensitively.
    pub fn from_blizzard_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_uppercase().as_str() {
            "TANK" => Some(Self::Tank),
            "DAMAGE" => Some(Self::Damage),
            "SUPPORT" => Some(Self::Support),
            _ => None,
        }
    }

    /// Returns the expected role for a 5v5 slot index.
    pub const fn for_slot(slot: usize) -> Option<Self> {
        match slot {
            0 => Some(Self::Tank),
            1 | 2 => Some(Self::Damage),
            3 | 4 => Some(Self::Support),
            _ => None,
        }
    }
}

/// Represents Competitive or Quick Play role-queue buckets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum Queue {
    Competitive,
    QuickPlay,
}

impl Queue {
    /// Returns the Blizzard rates API query parameter value.
    pub const fn rq_param(self) -> &'static str {
        match self {
            Self::Competitive => "1",
            Self::QuickPlay => "0",
        }
    }

    /// Returns the canonical string identifier for cache keys.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Competitive => "Competitive",
            Self::QuickPlay => "QuickPlay",
        }
    }
}

/// Represents a Blizzard regional telemetry shard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum Region {
    Americas,
    Europe,
    Asia,
}

impl Region {
    /// Returns the Blizzard rates API region query parameter.
    pub const fn api_param(self) -> &'static str {
        match self {
            Self::Americas => "Americas",
            Self::Europe => "Europe",
            Self::Asia => "Asia",
        }
    }
}

/// Represents competitive skill tiers plus the aggregate All bucket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum RankTier {
    All,
    Bronze,
    Silver,
    Gold,
    Platinum,
    Emerald,
    Diamond,
    Master,
    Grandmaster,
}

impl RankTier {
    /// Returns the Blizzard rates API tier query parameter.
    pub const fn api_param(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Bronze => "Bronze",
            Self::Silver => "Silver",
            Self::Gold => "Gold",
            Self::Platinum => "Platinum",
            Self::Emerald => "Emerald",
            Self::Diamond => "Diamond",
            Self::Master => "Master",
            Self::Grandmaster => "Grandmaster",
        }
    }

    /// Returns a normalized skill factor from 0.0 (Bronze) to 1.0 (Grandmaster).
    pub const fn skill_index(self) -> f32 {
        match self {
            Self::Bronze => 0.0,
            Self::Silver => 0.14,
            Self::Gold => 0.28,
            Self::Platinum => 0.43,
            Self::All => 0.48,
            Self::Emerald => 0.57,
            Self::Diamond => 0.71,
            Self::Master => 0.86,
            Self::Grandmaster => 1.0,
        }
    }
}

/// Identifies a unique queue, region, and tier telemetry bucket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TelemetryBucketKey {
    pub queue: Queue,
    pub region: Region,
    pub tier: RankTier,
}

impl TelemetryBucketKey {
    /// Creates a normalized bucket key where Quick Play always maps to All.
    pub const fn normalized(queue: Queue, region: Region, tier: RankTier) -> Self {
        let effective_tier = match queue {
            Queue::Competitive => tier,
            Queue::QuickPlay => RankTier::All,
        };
        Self {
            queue,
            region,
            tier: effective_tier,
        }
    }

    /// Formats a deterministic map key for serialization.
    pub fn key_string(self) -> String {
        format!(
            "{}:{}:{}",
            self.queue.as_str(),
            self.region.api_param(),
            self.tier.api_param()
        )
    }

    /// Enumerates every official telemetry bucket to fetch and calibrate.
    pub fn all_official_buckets() -> Vec<Self> {
        let mut buckets = Vec::with_capacity(30);
        for region in ALL_REGIONS {
            for tier in ALL_TIERS {
                buckets.push(Self::normalized(Queue::Competitive, region, tier));
            }
            buckets.push(Self::normalized(Queue::QuickPlay, region, RankTier::All));
        }
        buckets
    }
}

impl fmt::Display for TelemetryBucketKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.key_string())
    }
}

/// Represents official Overwatch map game modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum GameMode {
    Hybrid,
    Escort,
    Control,
    Push,
    Flashpoint,
    Clash,
}

/// Stores compact tactical mechanic bitflags for zero-allocation simulation checks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MechanicFlags(pub u32);

impl MechanicFlags {
    pub const NONE: Self = Self(0);
    pub const ANTI_HEAL: Self = Self(1 << 0);
    pub const CLEANSE: Self = Self(1 << 1);
    pub const IMMORTALITY: Self = Self(1 << 2);
    pub const SPEED_BOOST: Self = Self(1 << 3);
    pub const SHIELD_BREAK: Self = Self(1 << 4);
    pub const HITSCAN: Self = Self(1 << 5);
    pub const AERIAL: Self = Self(1 << 6);
    pub const FLANK_DIVE: Self = Self(1 << 7);
    pub const CC_STUN: Self = Self(1 << 8);
    pub const SUSTAIN: Self = Self(1 << 9);
    pub const BARRIER: Self = Self(1 << 10);
    pub const SNIPER: Self = Self(1 << 11);
    pub const DISPLACEMENT: Self = Self(1 << 12);
    pub const BEAM: Self = Self(1 << 13);
    pub const VERTICAL_MOBILITY: Self = Self(1 << 14);
    pub const RESURRECT: Self = Self(1 << 15);

    /// Checks whether all bits in `flag` are set.
    #[inline]
    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }

    /// Combines two mechanic flag sets.
    #[inline]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns human-readable labels for every set flag.
    pub fn labels(self) -> Vec<&'static str> {
        let pairs = [
            (Self::ANTI_HEAL, "Anti-Heal"),
            (Self::CLEANSE, "Cleanse"),
            (Self::IMMORTALITY, "Immortality"),
            (Self::SPEED_BOOST, "Speed Boost"),
            (Self::SHIELD_BREAK, "Shield Break"),
            (Self::HITSCAN, "Hitscan"),
            (Self::AERIAL, "Aerial"),
            (Self::FLANK_DIVE, "Flank/Dive"),
            (Self::CC_STUN, "CC/Stun"),
            (Self::SUSTAIN, "Sustain"),
            (Self::BARRIER, "Barrier"),
            (Self::SNIPER, "Sniper"),
            (Self::DISPLACEMENT, "Displacement"),
            (Self::BEAM, "Beam"),
            (Self::VERTICAL_MOBILITY, "Vertical Mobility"),
            (Self::RESURRECT, "Resurrect"),
        ];
        pairs
            .into_iter()
            .filter_map(|(flag, label)| self.contains(flag).then_some(label))
            .collect()
    }
}

/// Holds numeric combat and scaling stats for a hero.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HeroStats {
    pub base_hp: f32,
    pub armor: f32,
    pub shields: f32,
    /// Damage per second across `[close, mid, long]` engagement bands.
    pub dps: [f32; 3],
    pub burst: f32,
    pub hps: f32,
    pub mitigation: f32,
    pub mobility: f32,
    pub eff_hp: f32,
    pub key_cd_sec: f32,
    pub ult_cost: f32,
    pub ult_impact: f32,
    pub base_power: f32,
    pub rank_scaling: f32,
    /// Archetype affinity vector across `[dive, brawl, poke]`.
    pub archetype: [f32; 3],
}

/// Distinguishes Level 2 minor perks from Level 3 major perks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum PerkTier {
    Minor,
    Major,
}

/// Stores numeric combat modifiers granted by a perk.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct PerkDelta {
    pub dps: [f32; 3],
    pub burst: f32,
    pub hps: f32,
    pub mitigation: f32,
    pub eff_hp: f32,
    pub mobility: f32,
    pub cd_reduction: f32,
    pub ult_impact: f32,
    pub skill_scaling: f32,
}

/// Stores structured tactical guidance for selecting a perk.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerkGuide {
    pub best_against: Vec<String>,
    pub best_with: Vec<String>,
    pub best_maps: Vec<String>,
    pub avoid_when: Vec<String>,
    pub decision_rule: String,
}

/// Represents one official hero perk unlocked at Level 2 or Level 3.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Perk {
    pub hero_id: String,
    pub tier: PerkTier,
    pub slot: u8,
    pub name: String,
    pub icon_url: String,
    pub description: String,
    pub is_meta: bool,
    pub archetype: String,
    pub delta: PerkDelta,
    pub granted_flags: MechanicFlags,
    pub guide: PerkGuide,
}

/// Represents one official Blizzard hero and its four perks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hero {
    pub id: String,
    pub name: String,
    pub role: Role,
    pub subrole: String,
    pub portrait_url: String,
    pub hero_page_url: String,
    pub color: String,
    pub playstyle_tags: Vec<String>,
    pub stats: HeroStats,
    pub flags: MechanicFlags,
    /// Ordered as `[minor_0, minor_1, major_0, major_1]`.
    pub perks: [Perk; 4],
}

impl Hero {
    /// Returns the default meta `[minor, major]` perk indices for this hero.
    pub fn default_meta_perks(&self) -> HeroPerkSelection {
        let minor = if self.perks[1].is_meta && !self.perks[0].is_meta {
            1
        } else {
            0
        };
        let major = if self.perks[3].is_meta && !self.perks[2].is_meta {
            1
        } else {
            0
        };
        HeroPerkSelection { minor, major }
    }
}

/// Represents a directional hero counter or synergy relationship.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairwiseRelation {
    pub source_id: String,
    pub target_id: String,
    pub score: f32,
    pub reason: String,
}

/// Stores official map metadata and per-hero win rates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapInfo {
    pub id: String,
    pub name: String,
    pub mode: GameMode,
    /// Favorability vector across `[dive, brawl, poke]`.
    pub archetype_favor: [f32; 3],
    pub hero_winrates: BTreeMap<String, f32>,
}

/// Stores live Blizzard win, pick, and ban rates for one hero.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HeroRateEntry {
    pub winrate: f32,
    pub pickrate: f32,
    pub banrate: f32,
}

/// Stores live hero telemetry for one Mode x Region x Tier bucket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelemetryTable {
    pub bucket: TelemetryBucketKey,
    pub entries: BTreeMap<String, HeroRateEntry>,
}

/// Stores an official Blizzard patch note summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchNoteEntry {
    pub title: String,
    pub date: String,
    pub url: String,
}

/// Contains the complete synced Blizzard dataset used by the simulator.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OfficialDataset {
    pub synced_at_utc: String,
    pub patch_version: String,
    pub patch_notes: Vec<PatchNoteEntry>,
    pub heroes: Vec<Hero>,
    pub counters: Vec<PairwiseRelation>,
    pub synergies: Vec<PairwiseRelation>,
    pub maps: Vec<MapInfo>,
    pub telemetry: BTreeMap<String, TelemetryTable>,
}

impl OfficialDataset {
    /// Computes a deterministic SHA-256 fingerprint of the official dataset.
    pub fn fingerprint(&self) -> Result<String, DomainError> {
        let mut hasher = Sha256::new();
        hasher.update(self.patch_version.as_bytes());
        hasher.update(serde_json::to_vec(&self.heroes)?);
        hasher.update(serde_json::to_vec(&self.maps)?);
        hasher.update(serde_json::to_vec(&self.telemetry)?);
        let digest = hasher.finalize();
        let mut hex = String::with_capacity(64);
        for byte in digest {
            hex.push_str(&format!("{byte:02x}"));
        }
        Ok(hex)
    }

    /// Looks up a hero by ID.
    pub fn hero(&self, id: &str) -> Option<&Hero> {
        self.heroes.iter().find(|hero| hero.id == id)
    }

    /// Looks up a map by ID.
    pub fn map(&self, id: &str) -> Option<&MapInfo> {
        self.maps.iter().find(|map| map.id == id)
    }

    /// Looks up a telemetry table with fallback to All tier in the same queue and region.
    pub fn telemetry_for(&self, bucket: TelemetryBucketKey) -> Option<&TelemetryTable> {
        let normalized = TelemetryBucketKey::normalized(bucket.queue, bucket.region, bucket.tier);
        if let Some(table) = self.telemetry.get(&normalized.key_string()) {
            return Some(table);
        }
        let fallback = TelemetryBucketKey::normalized(bucket.queue, bucket.region, RankTier::All);
        self.telemetry.get(&fallback.key_string())
    }

    /// Validates a 5-hero team against role-lock, uniqueness, and perk bounds.
    pub fn validate_team(&self, roster: &TeamRoster) -> Result<(), DomainError> {
        let mut seen = HashSet::with_capacity(5);
        let mut tanks = 0usize;
        let mut damage = 0usize;
        let mut supports = 0usize;

        for (slot, hero_id) in roster.heroes.iter().enumerate() {
            let hero = self
                .hero(hero_id)
                .ok_or_else(|| DomainError::UnknownHero(hero_id.clone()))?;
            if !seen.insert(hero.id.as_str()) {
                return Err(DomainError::DuplicateHeroInTeam(hero.id.clone()));
            }
            match hero.role {
                Role::Tank => tanks += 1,
                Role::Damage => damage += 1,
                Role::Support => supports += 1,
            }
            let perks = roster.perks[slot];
            if perks.minor > 1 {
                return Err(DomainError::InvalidPerkSlot(perks.minor));
            }
            if perks.major > 1 {
                return Err(DomainError::InvalidPerkSlot(perks.major));
            }
        }

        if tanks != 1 || damage != 2 || supports != 2 {
            return Err(DomainError::InvalidRoleComposition);
        }
        Ok(())
    }
}

/// Identifies the equipped Level 2 minor and Level 3 major perk slots for one hero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HeroPerkSelection {
    pub minor: u8,
    pub major: u8,
}

/// Represents a role-locked 5-hero lineup and equipped perks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamRoster {
    /// Ordered as `[Tank, Damage 1, Damage 2, Support 1, Support 2]`.
    pub heroes: [String; 5],
    pub perks: [HeroPerkSelection; 5],
}

/// Holds non-destructive in-memory what-if balance overrides for one hero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct HeroOverride {
    pub base_hp: Option<f32>,
    pub base_armor: Option<f32>,
    pub damage_mult: Option<f32>,
    pub healing_mult: Option<f32>,
    pub ult_cost_mult: Option<f32>,
    pub base_power: Option<f32>,
}

impl HeroOverride {
    /// Validates that every configured override falls within allowed simulator bounds.
    pub fn validate(&self) -> Result<(), DomainError> {
        check_range("base_hp", self.base_hp, 150.0, 800.0)?;
        check_range("base_armor", self.base_armor, 0.0, 450.0)?;
        check_range("damage_mult", self.damage_mult, 0.60, 1.50)?;
        check_range("healing_mult", self.healing_mult, 0.60, 1.50)?;
        check_range("ult_cost_mult", self.ult_cost_mult, 0.70, 1.40)?;
        check_range("base_power", self.base_power, 0.80, 1.25)?;
        Ok(())
    }

    /// Reports whether all override fields are unset.
    pub fn is_empty(&self) -> bool {
        self.base_hp.is_none()
            && self.base_armor.is_none()
            && self.damage_mult.is_none()
            && self.healing_mult.is_none()
            && self.ult_cost_mult.is_none()
            && self.base_power.is_none()
    }
}

fn check_range(
    field: &'static str,
    value: Option<f32>,
    min: f32,
    max: f32,
) -> Result<(), DomainError> {
    let Some(actual) = value else {
        return Ok(());
    };
    if !(min..=max).contains(&actual) || !actual.is_finite() {
        return Err(DomainError::OverrideOutOfRange {
            field,
            min,
            max,
            value: actual,
        });
    }
    Ok(())
}

/// Maps hero IDs to active what-if balance overrides.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OverrideSet {
    pub heroes: BTreeMap<String, HeroOverride>,
}

impl OverrideSet {
    /// Validates every hero override in the set.
    pub fn validate(&self) -> Result<(), DomainError> {
        for override_cfg in self.heroes.values() {
            override_cfg.validate()?;
        }
        Ok(())
    }

    /// Produces a deterministic hash string for tournament cache keying.
    pub fn cache_key(&self) -> String {
        if self.heroes.is_empty() {
            return "none".to_string();
        }
        let mut hasher = Sha256::new();
        for (hero_id, cfg) in &self.heroes {
            hasher.update(hero_id.as_bytes());
            for opt in [
                cfg.base_hp,
                cfg.base_armor,
                cfg.damage_mult,
                cfg.healing_mult,
                cfg.ult_cost_mult,
                cfg.base_power,
            ] {
                match opt {
                    Some(v) => {
                        hasher.update([1u8]);
                        hasher.update(v.to_bits().to_le_bytes());
                    }
                    None => hasher.update([0u8]),
                }
            }
        }
        let digest = hasher.finalize();
        let mut hex = String::with_capacity(16);
        for byte in &digest[..8] {
            hex.push_str(&format!("{byte:02x}"));
        }
        hex
    }
}

/// Represents one curated meta composition preset and tournament entrant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetaComp {
    pub id: String,
    pub name: String,
    pub archetype: String,
    pub description: String,
    pub heroes: [String; 5],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_play_bucket_normalizes_tier_to_all() {
        let key = TelemetryBucketKey::normalized(Queue::QuickPlay, Region::Asia, RankTier::Master);
        assert_eq!(key.tier, RankTier::All);
        assert_eq!(key.key_string(), "QuickPlay:Asia:All");
    }

    #[test]
    fn official_bucket_enumeration_covers_all_thirty_shards() {
        let buckets = TelemetryBucketKey::all_official_buckets();
        assert_eq!(buckets.len(), 30);
    }

    #[test]
    fn override_validation_rejects_out_of_bounds_values() {
        let bad = HeroOverride {
            base_hp: Some(950.0),
            ..Default::default()
        };
        assert!(bad.validate().is_err());

        let good = HeroOverride {
            base_hp: Some(250.0),
            damage_mult: Some(1.15),
            ult_cost_mult: Some(0.90),
            ..Default::default()
        };
        assert!(good.validate().is_ok());
    }
}
