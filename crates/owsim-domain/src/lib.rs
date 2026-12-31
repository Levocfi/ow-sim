pub mod error;
pub mod profiles;
pub mod types;

pub use error::DomainError;
pub use profiles::{
    OfficialMapSpec, curated_meta_comps, default_hero_profile, official_map_catalog,
    synthesize_counter_matrix, synthesize_synergy_matrix,
};
pub use types::{
    ALL_REGIONS, ALL_TIERS, COMPETITIVE_RANKS, GameMode, Hero, HeroOverride, HeroPerkSelection,
    HeroRateEntry, HeroStats, MapInfo, MechanicFlags, MetaComp, OfficialDataset, OverrideSet,
    PairwiseRelation, PatchNoteEntry, Perk, PerkDelta, PerkGuide, PerkTier, Queue, RankTier,
    Region, Role, TeamRoster, TelemetryBucketKey, TelemetryTable,
};
