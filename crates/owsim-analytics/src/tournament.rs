use web_time::Instant;

use owsim_domain::{
    MetaComp, OfficialDataset, OverrideSet, TeamRoster, TelemetryBucketKey, curated_meta_comps,
};
use owsim_sim::{CompiledEngine, CompiledTeam, MatchupConfig, simulate_matchup};
#[cfg(feature = "parallel")]
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::error::AnalyticsError;

/// Identifies a cached meta tournament by map, queue, region, tier, and overrides.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TournamentCacheKey {
    pub map_id: String,
    pub bucket: String,
    pub overrides_hash: String,
}

impl TournamentCacheKey {
    /// Creates a deterministic string key for disk and memory caching.
    pub fn build(map_id: &str, bucket: TelemetryBucketKey, overrides: &OverrideSet) -> Self {
        let norm = TelemetryBucketKey::normalized(bucket.queue, bucket.region, bucket.tier);
        Self {
            map_id: map_id.to_string(),
            bucket: norm.key_string(),
            overrides_hash: overrides.cache_key(),
        }
    }

    /// Formats a flat map key string.
    pub fn key_string(&self) -> String {
        format!("{}|{}|{}", self.map_id, self.bucket, self.overrides_hash)
    }
}

/// Reports one ranked composition standing in the 12-comp meta tournament.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TournamentStanding {
    pub rank: usize,
    pub comp: MetaComp,
    pub avg_win_rate: f32,
    pub best_matchup_name: String,
    pub best_matchup_wr: f32,
    pub worst_matchup_name: String,
    pub worst_matchup_wr: f32,
}

/// Contains complete standings and the 12x12 head-to-head win-rate matrix.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaTournamentResult {
    pub cache_key: String,
    pub total_matches_simulated: u64,
    pub elapsed_ms: f64,
    pub standings: Vec<TournamentStanding>,
    /// Row-major `N x N` matrix ordered by `standings` rank (`matrix[i][j]` is comp `i` WR vs comp `j`).
    pub matrix: Vec<Vec<f32>>,
}

/// Runs a full 12x12 round-robin tournament (132 pairwise matchups) in parallel.
pub fn run_meta_tournament(
    dataset: &OfficialDataset,
    engine: &CompiledEngine,
    map_id: &str,
    bucket: TelemetryBucketKey,
    overrides: &OverrideSet,
    trials_per_pair: u32,
) -> Result<MetaTournamentResult, AnalyticsError> {
    let started = Instant::now();
    let map_idx = engine.map_idx(map_id)?;
    let norm_bucket = TelemetryBucketKey::normalized(bucket.queue, bucket.region, bucket.tier);
    let trials = trials_per_pair.clamp(1_000, 50_000);

    // Filter to curated comps whose 5 heroes exist in the synced dataset.
    let comps: Vec<MetaComp> = curated_meta_comps()
        .into_iter()
        .filter(|comp| comp.heroes.iter().all(|id| dataset.hero(id).is_some()))
        .collect();

    let compiled: Vec<CompiledTeam> = comps
        .iter()
        .map(|comp| {
            let perks = [
                dataset
                    .hero(&comp.heroes[0])
                    .map(|h| h.default_meta_perks())
                    .unwrap_or_default(),
                dataset
                    .hero(&comp.heroes[1])
                    .map(|h| h.default_meta_perks())
                    .unwrap_or_default(),
                dataset
                    .hero(&comp.heroes[2])
                    .map(|h| h.default_meta_perks())
                    .unwrap_or_default(),
                dataset
                    .hero(&comp.heroes[3])
                    .map(|h| h.default_meta_perks())
                    .unwrap_or_default(),
                dataset
                    .hero(&comp.heroes[4])
                    .map(|h| h.default_meta_perks())
                    .unwrap_or_default(),
            ];
            let roster = TeamRoster {
                heroes: comp.heroes.clone(),
                perks,
            };
            engine.compile_team(&roster)
        })
        .collect::<Result<Vec<_>, _>>()?;

    let n = compiled.len();
    let mut pairs = Vec::with_capacity(n * n.saturating_sub(1));
    for i in 0..n {
        for j in 0..n {
            if i != j {
                pairs.push((i, j));
            }
        }
    }

    let eval_pair = |(i, j): (usize, usize)| {
        let sim = simulate_matchup(
            engine,
            compiled[i],
            compiled[j],
            MatchupConfig {
                map_idx,
                bucket: norm_bucket,
                trials,
                base_seed: 0x0006_0000 + (i as u64) * 31 + (j as u64),
            },
        )
        .ok()?;
        Some((i, j, sim.win_rate_a))
    };

    #[cfg(feature = "parallel")]
    let results: Vec<(usize, usize, f32)> = pairs.into_par_iter().filter_map(eval_pair).collect();
    #[cfg(not(feature = "parallel"))]
    let results: Vec<(usize, usize, f32)> = pairs.into_iter().filter_map(eval_pair).collect();

    let mut raw_matrix = vec![vec![0.50f32; n]; n];
    for (i, j, wr) in results {
        raw_matrix[i][j] = wr;
    }

    // Rank comps by average win rate against the other N-1 comps.
    let mut order: Vec<(usize, f32)> = (0..n)
        .map(|i| {
            let sum: f32 = (0..n).filter(|&j| j != i).map(|j| raw_matrix[i][j]).sum();
            let avg = if n > 1 { sum / ((n - 1) as f32) } else { 0.50 };
            (i, avg)
        })
        .collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut standings = Vec::with_capacity(n);
    let mut sorted_matrix = vec![vec![0.50f32; n]; n];

    for (new_i, &(orig_i, avg_wr)) in order.iter().enumerate() {
        let mut best_wr = -1.0f32;
        let mut best_name = String::new();
        let mut worst_wr = 2.0f32;
        let mut worst_name = String::new();

        for (new_j, &(orig_j, _)) in order.iter().enumerate() {
            let wr = raw_matrix[orig_i][orig_j];
            sorted_matrix[new_i][new_j] = wr;
            if orig_i == orig_j {
                continue;
            }
            if wr > best_wr {
                best_wr = wr;
                best_name = comps[orig_j].name.clone();
            }
            if wr < worst_wr {
                worst_wr = wr;
                worst_name = comps[orig_j].name.clone();
            }
        }

        standings.push(TournamentStanding {
            rank: new_i + 1,
            comp: comps[orig_i].clone(),
            avg_win_rate: avg_wr,
            best_matchup_name: best_name,
            best_matchup_wr: best_wr.max(0.0),
            worst_matchup_name: worst_name,
            worst_matchup_wr: worst_wr.min(1.0),
        });
    }

    let total_pairs = (n * n.saturating_sub(1)) as u64;
    let cache_key = TournamentCacheKey::build(map_id, norm_bucket, overrides).key_string();

    Ok(MetaTournamentResult {
        cache_key,
        total_matches_simulated: total_pairs * u64::from(trials),
        elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
        standings,
        matrix: sorted_matrix,
    })
}
