use std::collections::BTreeMap;

use owsim_domain::{HeroPerkSelection, OfficialDataset, Role, TelemetryBucketKey};
#[cfg(feature = "parallel")]
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::compiled::{CompiledEngine, CompiledTeam};
use crate::engine::{MatchupConfig, simulate_matchup};
use crate::rng::WyRand;

/// Stores calibrated residual power offsets for one telemetry bucket.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BucketCalibration {
    pub bucket: String,
    pub mae: f32,
    pub offsets: BTreeMap<String, f32>,
}

/// Stores calibrated residual power offsets across all Mode x Region x Tier buckets.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalibrationBundle {
    pub dataset_fingerprint: String,
    pub buckets: BTreeMap<String, BucketCalibration>,
    /// Fast flat lookup compiled after deserialization or calibration.
    #[serde(skip)]
    flat_offsets: BTreeMap<String, Vec<f32>>,
}

impl CalibrationBundle {
    /// Builds fast flat index arrays from the serialized hero-ID offset maps.
    pub fn compile_flat(&mut self, hero_ids: &[String]) {
        self.flat_offsets.clear();
        for (bucket_key, cal) in &self.buckets {
            let mut vec = vec![0.0f32; hero_ids.len()];
            for (idx, hid) in hero_ids.iter().enumerate() {
                if let Some(&offset) = cal.offsets.get(hid) {
                    vec[idx] = offset;
                }
            }
            self.flat_offsets.insert(bucket_key.clone(), vec);
        }
    }

    /// Returns the flat calibrated residual offset for one hero in a bucket.
    #[inline]
    pub fn offset_for(&self, bucket: TelemetryBucketKey, hero_idx: usize) -> f32 {
        let key =
            TelemetryBucketKey::normalized(bucket.queue, bucket.region, bucket.tier).key_string();
        if let Some(vec) = self.flat_offsets.get(&key) {
            return vec.get(hero_idx).copied().unwrap_or(0.0);
        }
        0.0
    }

    /// Returns the recorded calibration MAE in percentage points for a bucket.
    #[inline]
    pub fn mae_for(&self, bucket: TelemetryBucketKey) -> f32 {
        let key =
            TelemetryBucketKey::normalized(bucket.queue, bucket.region, bucket.tier).key_string();
        self.buckets.get(&key).map(|b| b.mae).unwrap_or(0.0)
    }
}

/// Solves pick-rate-weighted equilibrium power offsets across every bucket in `dataset`.
pub fn calibrate_all_buckets(
    dataset: &OfficialDataset,
    dataset_fingerprint: String,
) -> CalibrationBundle {
    let tables: Vec<_> = dataset.telemetry.values().collect();
    #[cfg(feature = "parallel")]
    let calibrated: Vec<(String, BucketCalibration)> = tables
        .into_par_iter()
        .map(|table| {
            let cal = calibrate_bucket(dataset, table.bucket);
            (table.bucket.key_string(), cal)
        })
        .collect();
    #[cfg(not(feature = "parallel"))]
    let calibrated: Vec<(String, BucketCalibration)> = tables
        .into_iter()
        .map(|table| {
            let cal = calibrate_bucket(dataset, table.bucket);
            (table.bucket.key_string(), cal)
        })
        .collect();

    let mut buckets = BTreeMap::new();
    for (key, cal) in calibrated {
        buckets.insert(key, cal);
    }

    let hero_ids: Vec<String> = dataset.heroes.iter().map(|h| h.id.clone()).collect();
    let mut bundle = CalibrationBundle {
        dataset_fingerprint,
        buckets,
        flat_offsets: BTreeMap::new(),
    };
    bundle.compile_flat(&hero_ids);
    bundle
}

/// Solves per-hero equilibrium power offsets for one telemetry bucket against a pick-rate-weighted field.
pub fn calibrate_bucket(
    dataset: &OfficialDataset,
    bucket: TelemetryBucketKey,
) -> BucketCalibration {
    let key = TelemetryBucketKey::normalized(bucket.queue, bucket.region, bucket.tier);
    let Some(table) = dataset.telemetry_for(key) else {
        return BucketCalibration {
            bucket: key.key_string(),
            mae: 0.0,
            offsets: BTreeMap::new(),
        };
    };

    let Ok(mut engine) =
        CompiledEngine::compile(dataset, &Default::default(), CalibrationBundle::default())
    else {
        return BucketCalibration {
            bucket: key.key_string(),
            mae: 0.0,
            offsets: BTreeMap::new(),
        };
    };

    let hero_count = engine.hero_count;
    let map_idx = 0usize;

    // Partition heroes by role with pick-rate weights to draw realistic 5v5 fields.
    let mut tanks = Vec::new();
    let mut damages = Vec::new();
    let mut supports = Vec::new();
    let mut targets = vec![0.50f32; hero_count];

    for (idx, hero) in dataset.heroes.iter().enumerate() {
        let rate = table.entries.get(&hero.id).copied();
        let wr = rate
            .map(|r| (r.winrate / 100.0).clamp(0.35, 0.65))
            .unwrap_or(0.50);
        let pr = rate.map(|r| r.pickrate.max(0.5)).unwrap_or(2.0);
        targets[idx] = wr;
        match hero.role {
            Role::Tank => tanks.push((idx, pr)),
            Role::Damage => damages.push((idx, pr)),
            Role::Support => supports.push((idx, pr)),
        }
    }

    if tanks.is_empty() || damages.len() < 2 || supports.len() < 2 {
        return BucketCalibration {
            bucket: key.key_string(),
            mae: 0.0,
            offsets: BTreeMap::new(),
        };
    }

    let default_perks: Vec<HeroPerkSelection> = dataset
        .heroes
        .iter()
        .map(|h| h.default_meta_perks())
        .collect();

    // Sample deterministic pick-rate-weighted opponent and ally rosters once per bucket.
    let sample_matchups = 24usize;
    let mut rng = WyRand::new(hash_key(&key.key_string()));
    let mut hero_contexts: Vec<Vec<(CompiledTeam, CompiledTeam)>> = Vec::with_capacity(hero_count);

    for (hero_idx, compiled_hero) in engine.heroes.iter().enumerate() {
        let mut pairs = Vec::with_capacity(sample_matchups);
        for _ in 0..sample_matchups {
            let team_a = sample_team_with_hero(
                hero_idx,
                compiled_hero.role,
                &tanks,
                &damages,
                &supports,
                &default_perks,
                &mut rng,
            );
            let team_b = sample_random_team(&tanks, &damages, &supports, &default_perks, &mut rng);
            pairs.push((team_a, team_b));
        }
        hero_contexts.push(pairs);
    }

    let mut offsets = vec![0.0f32; hero_count];
    let mut last_mae = 0.0f32;

    // Damped Newton-style updates (dWR/doffset ~ 1.8, so step 0.45 -> 0.22 is strictly contractive).
    for iter in 0..8usize {
        engine
            .calibration
            .flat_offsets
            .insert(key.key_string(), offsets.clone());

        let step = 0.46 - (iter as f32) * 0.032;
        let trials_per_pair: u32 = if iter < 5 { 140 } else { 260 };
        let mut abs_err_sum = 0.0f32;
        let mut next_offsets = offsets.clone();

        for (hero_idx, pairs) in hero_contexts.iter().enumerate() {
            let mut sim_wr_sum = 0.0f32;
            for (pair_idx, &(team_a, team_b)) in pairs.iter().enumerate() {
                let res = simulate_matchup(
                    &engine,
                    team_a,
                    team_b,
                    MatchupConfig {
                        map_idx,
                        bucket: key,
                        trials: trials_per_pair,
                        base_seed: 0x1000_0000 + (hero_idx as u64) * 97 + (pair_idx as u64) * 13,
                    },
                );
                if let Ok(tel) = res {
                    sim_wr_sum += tel.win_rate_a;
                }
            }
            let sim_wr = sim_wr_sum / (pairs.len() as f32);
            let err = targets[hero_idx] - sim_wr;
            abs_err_sum += err.abs() * 100.0;
            next_offsets[hero_idx] = (offsets[hero_idx] + err * step).clamp(-1.25, 1.25);
        }

        // Zero-center offsets so global win rate stays anchored around 50%.
        let mean_off = next_offsets.iter().sum::<f32>() / (hero_count as f32);
        for off in &mut next_offsets {
            *off -= mean_off;
        }
        offsets = next_offsets;
        last_mae = abs_err_sum / (hero_count as f32);
    }

    let mut offset_map = BTreeMap::new();
    for (idx, hero) in dataset.heroes.iter().enumerate() {
        offset_map.insert(hero.id.clone(), offsets[idx]);
    }

    BucketCalibration {
        bucket: key.key_string(),
        mae: last_mae,
        offsets: offset_map,
    }
}

fn sample_team_with_hero(
    fixed_hero: usize,
    fixed_role: Role,
    tanks: &[(usize, f32)],
    damages: &[(usize, f32)],
    supports: &[(usize, f32)],
    default_perks: &[HeroPerkSelection],
    rng: &mut WyRand,
) -> CompiledTeam {
    let tank = match fixed_role {
        Role::Tank => fixed_hero,
        _ => pick_weighted(tanks, None, rng),
    };
    let (dps1, dps2) = match fixed_role {
        Role::Damage => (fixed_hero, pick_weighted(damages, Some(fixed_hero), rng)),
        _ => {
            let d1 = pick_weighted(damages, None, rng);
            let d2 = pick_weighted(damages, Some(d1), rng);
            (d1, d2)
        }
    };
    let (sup1, sup2) = match fixed_role {
        Role::Support => (fixed_hero, pick_weighted(supports, Some(fixed_hero), rng)),
        _ => {
            let s1 = pick_weighted(supports, None, rng);
            let s2 = pick_weighted(supports, Some(s1), rng);
            (s1, s2)
        }
    };
    let heroes = [tank, dps1, dps2, sup1, sup2];
    let perks = [
        default_perks[tank],
        default_perks[dps1],
        default_perks[dps2],
        default_perks[sup1],
        default_perks[sup2],
    ];
    CompiledTeam { heroes, perks }
}

fn sample_random_team(
    tanks: &[(usize, f32)],
    damages: &[(usize, f32)],
    supports: &[(usize, f32)],
    default_perks: &[HeroPerkSelection],
    rng: &mut WyRand,
) -> CompiledTeam {
    let tank = pick_weighted(tanks, None, rng);
    let dps1 = pick_weighted(damages, None, rng);
    let dps2 = pick_weighted(damages, Some(dps1), rng);
    let sup1 = pick_weighted(supports, None, rng);
    let sup2 = pick_weighted(supports, Some(sup1), rng);
    let heroes = [tank, dps1, dps2, sup1, sup2];
    let perks = [
        default_perks[tank],
        default_perks[dps1],
        default_perks[dps2],
        default_perks[sup1],
        default_perks[sup2],
    ];
    CompiledTeam { heroes, perks }
}

fn pick_weighted(pool: &[(usize, f32)], exclude: Option<usize>, rng: &mut WyRand) -> usize {
    let total: f32 = pool
        .iter()
        .filter(|(idx, _)| Some(*idx) != exclude)
        .map(|(_, w)| *w)
        .sum();
    let mut draw = rng.next_f32() * total.max(0.001);
    for &(idx, w) in pool {
        if Some(idx) == exclude {
            continue;
        }
        draw -= w;
        if draw <= 0.0 {
            return idx;
        }
    }
    pool.iter()
        .find(|(idx, _)| Some(*idx) != exclude)
        .map(|(idx, _)| *idx)
        .unwrap_or(pool[0].0)
}

fn hash_key(input: &str) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for byte in input.as_bytes() {
        h ^= u64::from(*byte);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use owsim_domain::{
        Hero, HeroRateEntry, MapInfo, Perk, PerkDelta, PerkGuide, PerkTier, Queue, RankTier,
        Region, TelemetryTable, default_hero_profile, official_map_catalog,
        synthesize_counter_matrix, synthesize_synergy_matrix,
    };

    fn sample_dataset() -> OfficialDataset {
        let roster = [
            ("reinhardt", "Reinhardt", Role::Tank, "stalwart", 51.4, 8.0),
            ("winston", "Winston", Role::Tank, "initiator", 49.8, 7.0),
            ("sigma", "Sigma", Role::Tank, "stalwart", 50.6, 6.5),
            ("tracer", "Tracer", Role::Damage, "flanker", 51.2, 9.0),
            (
                "cassidy",
                "Cassidy",
                Role::Damage,
                "sharpshooter",
                48.9,
                12.0,
            ),
            ("ashe", "Ashe", Role::Damage, "sharpshooter", 50.3, 8.5),
            ("mei", "Mei", Role::Damage, "specialist", 49.4, 5.0),
            ("ana", "Ana", Role::Support, "tactician", 49.2, 16.0),
            ("lucio", "Lúcio", Role::Support, "tactician", 51.0, 11.0),
            (
                "baptiste",
                "Baptiste",
                Role::Support,
                "tactician",
                49.5,
                7.5,
            ),
            ("kiriko", "Kiriko", Role::Support, "medic", 50.1, 14.0),
        ];

        let mut heroes = Vec::new();
        let mut entries = BTreeMap::new();
        for (id, name, role, subrole, wr, pr) in roster {
            let profile = default_hero_profile(id, role, subrole);
            let dummy_perk = |tier: PerkTier, slot: u8, label: &str| Perk {
                hero_id: id.to_string(),
                tier,
                slot,
                name: format!("{name} {label}"),
                icon_url: String::new(),
                description: format!("{label} upgrade"),
                is_meta: slot == 0,
                archetype: "Balanced".to_string(),
                delta: PerkDelta {
                    dps: [4.0, 4.0, 2.0],
                    ..Default::default()
                },
                granted_flags: Default::default(),
                guide: PerkGuide::default(),
            };
            heroes.push(Hero {
                id: id.to_string(),
                name: name.to_string(),
                role,
                subrole: subrole.to_string(),
                portrait_url: String::new(),
                hero_page_url: String::new(),
                color: String::new(),
                playstyle_tags: profile.playstyle_tags,
                stats: profile.stats,
                flags: profile.flags,
                perks: [
                    dummy_perk(PerkTier::Minor, 0, "Minor A"),
                    dummy_perk(PerkTier::Minor, 1, "Minor B"),
                    dummy_perk(PerkTier::Major, 0, "Major A"),
                    dummy_perk(PerkTier::Major, 1, "Major B"),
                ],
            });
            entries.insert(
                id.to_string(),
                HeroRateEntry {
                    winrate: wr,
                    pickrate: pr,
                    banrate: 2.0,
                },
            );
        }

        let counters = synthesize_counter_matrix(&heroes);
        let synergies = synthesize_synergy_matrix(&heroes);
        let spec = official_map_catalog()[0];
        let map = MapInfo {
            id: spec.id.to_string(),
            name: spec.name.to_string(),
            mode: spec.mode,
            archetype_favor: spec.archetype_favor,
            hero_winrates: BTreeMap::new(),
        };
        let bucket =
            TelemetryBucketKey::normalized(Queue::Competitive, Region::Americas, RankTier::All);
        let mut telemetry = BTreeMap::new();
        telemetry.insert(bucket.key_string(), TelemetryTable { bucket, entries });

        OfficialDataset {
            synced_at_utc: "2026-12-30T00:00:00Z".to_string(),
            patch_version: "Test Patch".to_string(),
            patch_notes: Vec::new(),
            heroes,
            counters,
            synergies,
            maps: vec![map],
            telemetry,
        }
    }

    #[test]
    fn calibration_converges_bucket_mae_below_two_percent() {
        let dataset = sample_dataset();
        let bucket =
            TelemetryBucketKey::normalized(Queue::Competitive, Region::Americas, RankTier::All);
        let cal = calibrate_bucket(&dataset, bucket);
        assert_eq!(cal.offsets.len(), dataset.heroes.len());
        assert!(cal.mae < 2.0, "calibration MAE was {}", cal.mae);
    }

    #[test]
    fn mirror_matchup_with_crn_converges_near_fifty_percent() {
        let dataset = sample_dataset();
        let Ok(engine) =
            CompiledEngine::compile(&dataset, &Default::default(), CalibrationBundle::default())
        else {
            panic!("engine compilation should succeed");
        };
        let team = CompiledTeam {
            heroes: [0, 3, 4, 7, 8],
            perks: [HeroPerkSelection::default(); 5],
        };
        let bucket =
            TelemetryBucketKey::normalized(Queue::Competitive, Region::Americas, RankTier::All);
        let Ok(sim) = simulate_matchup(
            &engine,
            team,
            team,
            MatchupConfig {
                map_idx: 0,
                bucket,
                trials: 50_000,
                base_seed: 12345,
            },
        ) else {
            panic!("simulation should succeed");
        };
        assert!(
            (sim.win_rate_a - 0.50).abs() < 0.015,
            "mirror WR was {}",
            sim.win_rate_a
        );
        assert!(sim.ci_low <= sim.win_rate_a && sim.win_rate_a <= sim.ci_high);
        assert!(sim.avg_ults_a > 0.0 && sim.avg_ults_b > 0.0);
    }
}
