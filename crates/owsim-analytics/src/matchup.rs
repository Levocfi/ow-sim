use owsim_domain::{COMPETITIVE_RANKS, OfficialDataset, RankTier, TeamRoster, TelemetryBucketKey};
use owsim_sim::{
    AttributionBreakdown, CompiledEngine, MatchupConfig, SimulationTelemetry, TeamOutputProfile,
    compute_attribution, detect_team_profile, simulate_matchup,
};
#[cfg(feature = "parallel")]
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::error::AnalyticsError;

/// Categorizes Team A's overall matchup standing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum MatchupVerdict {
    Favored,
    Even,
    Countered,
}

/// Configures a complete 5v5 live matchup analysis request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchupAnalysisRequest {
    pub team_a: TeamRoster,
    pub team_b: TeamRoster,
    pub map_id: String,
    pub bucket: TelemetryBucketKey,
    pub trials: u32,
}

/// Stores one rank point on the Bronze-to-Grandmaster cross-rank curve.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CrossRankPoint {
    pub tier: RankTier,
    pub win_rate_a: f32,
    pub ci_low: f32,
    pub ci_high: f32,
}

/// Reports per-hero pairwise net threat/impact score and top notes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroImpactScore {
    pub hero_id: String,
    pub hero_name: String,
    pub slot: usize,
    pub net_score: f32,
    pub counter_notes: Vec<String>,
    pub synergy_notes: Vec<String>,
}

/// Contains the complete output of a live 5v5 matchup analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchupAnalysisResult {
    pub telemetry: SimulationTelemetry,
    pub verdict: MatchupVerdict,
    pub attribution: AttributionBreakdown,
    pub profile_a: TeamOutputProfile,
    pub profile_b: TeamOutputProfile,
    pub impact_a: Vec<HeroImpactScore>,
    pub impact_b: Vec<HeroImpactScore>,
    pub cross_rank_curve: Vec<CrossRankPoint>,
}

/// Runs live 5v5 matchup simulation, attribution, threat scoring, and cross-rank evaluation.
pub fn analyze_matchup(
    dataset: &OfficialDataset,
    engine: &CompiledEngine,
    req: &MatchupAnalysisRequest,
) -> Result<MatchupAnalysisResult, AnalyticsError> {
    let team_a = engine.compile_team(&req.team_a)?;
    let team_b = engine.compile_team(&req.team_b)?;
    let map_idx = engine.map_idx(&req.map_id)?;
    let bucket =
        TelemetryBucketKey::normalized(req.bucket.queue, req.bucket.region, req.bucket.tier);
    let trials = req.trials.clamp(1_000, 2_000_000);

    let telemetry = simulate_matchup(
        engine,
        team_a,
        team_b,
        MatchupConfig {
            map_idx,
            bucket,
            trials,
            base_seed: 0x0001_0001_51a7_c0de,
        },
    )?;

    let verdict = if telemetry.win_rate_a >= 0.525 {
        MatchupVerdict::Favored
    } else if telemetry.win_rate_a <= 0.475 {
        MatchupVerdict::Countered
    } else {
        MatchupVerdict::Even
    };

    let attribution = compute_attribution(engine, team_a, team_b, map_idx, bucket);
    let profile_a = detect_team_profile(engine, team_a, bucket);
    let profile_b = detect_team_profile(engine, team_b, bucket);
    let impact_a = compute_hero_impacts(dataset, engine, &req.team_a.heroes, &req.team_b.heroes);
    let impact_b = compute_hero_impacts(dataset, engine, &req.team_b.heroes, &req.team_a.heroes);

    // Evaluate all 8 competitive tiers in parallel using CRN seeds for smooth cross-rank curves.
    let curve_trials = (trials / 4).clamp(10_000, 50_000);
    let eval_tier = |&tier: &RankTier| {
        let tier_bucket =
            TelemetryBucketKey::normalized(owsim_domain::Queue::Competitive, bucket.region, tier);
        let sim = simulate_matchup(
            engine,
            team_a,
            team_b,
            MatchupConfig {
                map_idx,
                bucket: tier_bucket,
                trials: curve_trials,
                base_seed: 0x0002_0002_51a7_c0de,
            },
        )
        .ok()?;
        Some(CrossRankPoint {
            tier,
            win_rate_a: sim.win_rate_a,
            ci_low: sim.ci_low,
            ci_high: sim.ci_high,
        })
    };

    #[cfg(feature = "parallel")]
    let cross_rank_curve: Vec<CrossRankPoint> =
        COMPETITIVE_RANKS.par_iter().filter_map(eval_tier).collect();
    #[cfg(not(feature = "parallel"))]
    let cross_rank_curve: Vec<CrossRankPoint> =
        COMPETITIVE_RANKS.iter().filter_map(eval_tier).collect();

    Ok(MatchupAnalysisResult {
        telemetry,
        verdict,
        attribution,
        profile_a,
        profile_b,
        impact_a,
        impact_b,
        cross_rank_curve,
    })
}

fn compute_hero_impacts(
    dataset: &OfficialDataset,
    engine: &CompiledEngine,
    allies: &[String; 5],
    enemies: &[String; 5],
) -> Vec<HeroImpactScore> {
    let mut results = Vec::with_capacity(5);
    for (slot, hero_id) in allies.iter().enumerate() {
        let Ok(h_idx) = engine.hero_idx(hero_id) else {
            continue;
        };
        let hero_name = dataset
            .hero(hero_id)
            .map(|h| h.name.clone())
            .unwrap_or_else(|| hero_id.clone());

        let mut net_score = 0.0f32;
        let mut counter_entries: Vec<(f32, String)> = Vec::new();
        let mut synergy_entries: Vec<(f32, String)> = Vec::new();

        for enemy_id in enemies {
            let Ok(e_idx) = engine.hero_idx(enemy_id) else {
                continue;
            };
            let enemy_name = dataset
                .hero(enemy_id)
                .map(|h| h.name.as_str())
                .unwrap_or(enemy_id.as_str());
            let adv = engine.counter_score(h_idx, e_idx);
            let disadv = engine.counter_score(e_idx, h_idx);
            net_score += adv - disadv;

            if adv >= 0.35 {
                let note = lookup_counter_reason(dataset, hero_id, enemy_id)
                    .map(|r| format!("Counters {enemy_name}: {r}"))
                    .unwrap_or_else(|| format!("Counters {enemy_name}"));
                counter_entries.push((adv, note));
            }
            if disadv >= 0.35 {
                let note = lookup_counter_reason(dataset, enemy_id, hero_id)
                    .map(|r| format!("Pressured by {enemy_name}: {r}"))
                    .unwrap_or_else(|| format!("Pressured by {enemy_name}"));
                counter_entries.push((disadv, note));
            }
        }

        for (other_slot, ally_id) in allies.iter().enumerate() {
            if other_slot == slot {
                continue;
            }
            let Ok(a_idx) = engine.hero_idx(ally_id) else {
                continue;
            };
            let syn = engine.synergy_score(h_idx, a_idx);
            net_score += syn * 0.45;
            if syn >= 0.40 {
                let ally_name = dataset
                    .hero(ally_id)
                    .map(|h| h.name.as_str())
                    .unwrap_or(ally_id.as_str());
                let note = lookup_synergy_reason(dataset, hero_id, ally_id)
                    .map(|r| format!("Synergy with {ally_name}: {r}"))
                    .unwrap_or_else(|| format!("Synergy with {ally_name}"));
                synergy_entries.push((syn, note));
            }
        }

        counter_entries.sort_by(|a, b| b.0.total_cmp(&a.0));
        synergy_entries.sort_by(|a, b| b.0.total_cmp(&a.0));

        results.push(HeroImpactScore {
            hero_id: hero_id.clone(),
            hero_name,
            slot,
            net_score,
            counter_notes: counter_entries
                .into_iter()
                .take(2)
                .map(|(_, n)| n)
                .collect(),
            synergy_notes: synergy_entries
                .into_iter()
                .take(2)
                .map(|(_, n)| n)
                .collect(),
        });
    }
    results
}

pub(crate) fn lookup_counter_reason<'a>(
    dataset: &'a OfficialDataset,
    src: &str,
    dst: &str,
) -> Option<&'a str> {
    dataset
        .counters
        .iter()
        .find(|r| r.source_id == src && r.target_id == dst)
        .map(|r| r.reason.as_str())
}

pub(crate) fn lookup_synergy_reason<'a>(
    dataset: &'a OfficialDataset,
    a: &str,
    b: &str,
) -> Option<&'a str> {
    dataset
        .synergies
        .iter()
        .find(|r| (r.source_id == a && r.target_id == b) || (r.source_id == b && r.target_id == a))
        .map(|r| r.reason.as_str())
}
