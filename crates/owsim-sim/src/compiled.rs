use std::collections::HashMap;

use owsim_domain::{
    DomainError, HeroOverride, HeroPerkSelection, HeroStats, MechanicFlags, OfficialDataset,
    OverrideSet, PerkDelta, Role, TeamRoster, TelemetryBucketKey,
};

use crate::calibration::CalibrationBundle;
use crate::error::SimError;

/// Compact cache-friendly perk representation for hot-loop simulation.
#[derive(Debug, Clone, Copy)]
pub struct CompiledPerk {
    pub delta: PerkDelta,
    pub granted_flags: MechanicFlags,
}

/// Compact cache-friendly hero representation stored in a contiguous array.
#[derive(Debug, Clone, Copy)]
pub struct CompiledHero {
    pub role: Role,
    pub stats: HeroStats,
    pub flags: MechanicFlags,
    pub perks: [CompiledPerk; 4],
}

/// Compact map lookup entry with flat hero win rate table.
#[derive(Debug, Clone)]
pub struct CompiledMap {
    pub id: String,
    pub archetype_favor: [f32; 3],
    /// Indexed by compiled hero index; stores win rate delta centered at 0.0 (from 50%).
    pub hero_wr_delta: Vec<f32>,
}

/// Stack-allocated 5-hero team handle using integer hero indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompiledTeam {
    pub heroes: [usize; 5],
    pub perks: [HeroPerkSelection; 5],
}

/// Holds flat zero-allocation lookup tables compiled from an `OfficialDataset`.
#[derive(Debug, Clone)]
pub struct CompiledEngine {
    pub hero_count: usize,
    pub hero_ids: Vec<String>,
    hero_index: HashMap<String, usize>,
    pub heroes: Vec<CompiledHero>,
    /// Row-major `hero_count * hero_count` directional counter score matrix.
    pub counter_matrix: Vec<f32>,
    /// Row-major `hero_count * hero_count` symmetric synergy score matrix.
    pub synergy_matrix: Vec<f32>,
    pub maps: Vec<CompiledMap>,
    map_index: HashMap<String, usize>,
    pub calibration: CalibrationBundle,
}

impl CompiledEngine {
    /// Compiles an `OfficialDataset` with optional overrides and calibration into flat arrays.
    pub fn compile(
        dataset: &OfficialDataset,
        overrides: &OverrideSet,
        calibration: CalibrationBundle,
    ) -> Result<Self, SimError> {
        if dataset.heroes.is_empty() {
            return Err(SimError::EmptyDataset);
        }
        overrides.validate()?;

        let hero_count = dataset.heroes.len();
        let mut hero_ids = Vec::with_capacity(hero_count);
        let mut hero_index = HashMap::with_capacity(hero_count);
        let mut heroes = Vec::with_capacity(hero_count);

        for (idx, hero) in dataset.heroes.iter().enumerate() {
            hero_ids.push(hero.id.clone());
            hero_index.insert(hero.id.clone(), idx);
            let stats = apply_override(hero.stats, overrides.heroes.get(&hero.id));
            let perks = [
                CompiledPerk {
                    delta: hero.perks[0].delta,
                    granted_flags: hero.perks[0].granted_flags,
                },
                CompiledPerk {
                    delta: hero.perks[1].delta,
                    granted_flags: hero.perks[1].granted_flags,
                },
                CompiledPerk {
                    delta: hero.perks[2].delta,
                    granted_flags: hero.perks[2].granted_flags,
                },
                CompiledPerk {
                    delta: hero.perks[3].delta,
                    granted_flags: hero.perks[3].granted_flags,
                },
            ];
            heroes.push(CompiledHero {
                role: hero.role,
                stats,
                flags: hero.flags,
                perks,
            });
        }

        let mut counter_matrix = vec![0.0f32; hero_count * hero_count];
        for rel in &dataset.counters {
            if let (Some(&src), Some(&dst)) = (
                hero_index.get(&rel.source_id),
                hero_index.get(&rel.target_id),
            ) {
                counter_matrix[src * hero_count + dst] = rel.score;
            }
        }

        let mut synergy_matrix = vec![0.0f32; hero_count * hero_count];
        for rel in &dataset.synergies {
            if let (Some(&src), Some(&dst)) = (
                hero_index.get(&rel.source_id),
                hero_index.get(&rel.target_id),
            ) {
                synergy_matrix[src * hero_count + dst] = rel.score;
                synergy_matrix[dst * hero_count + src] = rel.score;
            }
        }

        let mut maps = Vec::with_capacity(dataset.maps.len());
        let mut map_index = HashMap::with_capacity(dataset.maps.len());
        for (idx, map) in dataset.maps.iter().enumerate() {
            let mut hero_wr_delta = vec![0.0f32; hero_count];
            for (hid, wr) in &map.hero_winrates {
                if let Some(&h_idx) = hero_index.get(hid) {
                    hero_wr_delta[h_idx] = (wr - 50.0) * 0.01;
                }
            }
            map_index.insert(map.id.clone(), idx);
            maps.push(CompiledMap {
                id: map.id.clone(),
                archetype_favor: map.archetype_favor,
                hero_wr_delta,
            });
        }

        Ok(Self {
            hero_count,
            hero_ids,
            hero_index,
            heroes,
            counter_matrix,
            synergy_matrix,
            maps,
            map_index,
            calibration,
        })
    }

    /// Resolves a hero ID to its flat array index.
    #[inline]
    pub fn hero_idx(&self, id: &str) -> Result<usize, SimError> {
        self.hero_index
            .get(id)
            .copied()
            .ok_or_else(|| SimError::Domain(DomainError::UnknownHero(id.to_string())))
    }

    /// Resolves a map ID to its flat array index.
    #[inline]
    pub fn map_idx(&self, id: &str) -> Result<usize, SimError> {
        self.map_index
            .get(id)
            .copied()
            .ok_or_else(|| SimError::Domain(DomainError::UnknownMap(id.to_string())))
    }

    /// Compiles and validates a 5-hero `TeamRoster` into a stack-allocated `CompiledTeam`.
    pub fn compile_team(&self, roster: &TeamRoster) -> Result<CompiledTeam, SimError> {
        let mut indices = [0usize; 5];
        let mut tanks = 0usize;
        let mut damage = 0usize;
        let mut supports = 0usize;

        for (slot, hero_id) in roster.heroes.iter().enumerate() {
            let idx = self.hero_idx(hero_id)?;
            for &prev in &indices[..slot] {
                if prev == idx {
                    return Err(SimError::Domain(DomainError::DuplicateHeroInTeam(
                        hero_id.clone(),
                    )));
                }
            }
            match self.heroes[idx].role {
                Role::Tank => tanks += 1,
                Role::Damage => damage += 1,
                Role::Support => supports += 1,
            }
            let p = roster.perks[slot];
            if p.minor > 1 {
                return Err(SimError::Domain(DomainError::InvalidPerkSlot(p.minor)));
            }
            if p.major > 1 {
                return Err(SimError::Domain(DomainError::InvalidPerkSlot(p.major)));
            }
            indices[slot] = idx;
        }

        if tanks != 1 || damage != 2 || supports != 2 {
            return Err(SimError::Domain(DomainError::InvalidRoleComposition));
        }

        Ok(CompiledTeam {
            heroes: indices,
            perks: roster.perks,
        })
    }

    /// Returns the flat directional counter score for `attacker` against `defender`.
    #[inline]
    pub fn counter_score(&self, attacker: usize, defender: usize) -> f32 {
        self.counter_matrix[attacker * self.hero_count + defender]
    }

    /// Returns the flat synergy score between two teammates.
    #[inline]
    pub fn synergy_score(&self, a: usize, b: usize) -> f32 {
        self.synergy_matrix[a * self.hero_count + b]
    }

    /// Returns the calibrated residual power offset for a hero in the active telemetry bucket.
    #[inline]
    pub fn calibration_offset(&self, bucket: TelemetryBucketKey, hero_idx: usize) -> f32 {
        self.calibration.offset_for(bucket, hero_idx)
    }

    /// Returns the calibration MAE (in percentage points) for the active telemetry bucket.
    #[inline]
    pub fn calibration_mae(&self, bucket: TelemetryBucketKey) -> f32 {
        self.calibration.mae_for(bucket)
    }
}

fn apply_override(mut stats: HeroStats, override_cfg: Option<&HeroOverride>) -> HeroStats {
    let Some(cfg) = override_cfg else {
        return stats;
    };
    if let Some(hp) = cfg.base_hp {
        stats.base_hp = hp;
    }
    if let Some(armor) = cfg.base_armor {
        stats.armor = armor;
    }
    if let Some(dmg) = cfg.damage_mult {
        stats.dps[0] *= dmg;
        stats.dps[1] *= dmg;
        stats.dps[2] *= dmg;
        stats.burst *= dmg;
    }
    if let Some(heal) = cfg.healing_mult {
        stats.hps *= heal;
    }
    if let Some(ult) = cfg.ult_cost_mult {
        stats.ult_cost *= ult;
    }
    if let Some(power) = cfg.base_power {
        stats.base_power = power;
    }
    stats.eff_hp =
        stats.base_hp + stats.armor * 1.28 + stats.shields * 1.08 + stats.mitigation * 1.15;
    stats
}
