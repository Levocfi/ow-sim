use thiserror::Error;

/// Represents domain validation and lookup failures.
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("unknown hero id '{0}'")]
    UnknownHero(String),
    #[error("unknown map id '{0}'")]
    UnknownMap(String),
    #[error("team must contain exactly 1 tank, 2 damage, and 2 support heroes")]
    InvalidRoleComposition,
    #[error("duplicate hero '{0}' in the same team")]
    DuplicateHeroInTeam(String),
    #[error("perk slot must be 0 or 1, got {0}")]
    InvalidPerkSlot(u8),
    #[error("override value for {field} is out of range ({min}..={max}), got {value}")]
    OverrideOutOfRange {
        field: &'static str,
        min: f32,
        max: f32,
        value: f32,
    },
    #[error("dataset serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
}
