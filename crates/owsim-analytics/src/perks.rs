use web_time::Instant;

use owsim_domain::{
    HeroPerkSelection, OfficialDataset, Perk, Role, TeamRoster, TelemetryBucketKey,
};
use owsim_sim::{CompiledEngine, MatchupConfig, simulate_matchup};
#[cfg(feature = "parallel")]
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::error::AnalyticsError;

/// Represents one `[Minor, Major]` build evaluation for a single hero.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerkBuildScore {
    pub selection: HeroPerkSelection,
    pub minor_name: String,
    pub major_name: String,
    pub win_rate_a: f32,
    pub delta_vs_current: f32,
    pub is_meta_default: bool,
}

/// Reports optimal Level 2 Minor and Level 3 Major perks for one hero in the live matchup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroPerkOptimization {
    pub slot: usize,
    pub hero_id: String,
    pub hero_name: String,
    pub current: HeroPerkSelection,
    pub optimal: HeroPerkSelection,
    pub optimal_minor_name: String,
    pub optimal_major_name: String,
    pub minor_delta_wr: f32,
    pub major_delta_wr: f32,
    pub is_counter_build: bool,
    pub unlock_timing_note: String,
    pub justification_bullets: Vec<String>,
    pub switch_triggers: Vec<String>,
    pub ranked_builds: Vec<PerkBuildScore>,
}

/// Contains the complete 20-build CRN team perk optimization report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamPerkOptimizationResult {
    pub current_win_rate: f32,
    pub optimal_win_rate: f32,
    pub total_perk_swing: f32,
    pub deviations_from_meta: usize,
    pub elapsed_ms: f64,
    pub optimal_perks: [HeroPerkSelection; 5],
    pub heroes: Vec<HeroPerkOptimization>,
}

/// Filters queries against the 55-hero / 220-perk reference compendium.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PerkHandbookFilter {
    pub role: Option<Role>,
    pub query: String,
}

/// Presents one hero and its matching perks in the 220-perk handbook.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerkHandbookEntry {
    pub hero_id: String,
    pub hero_name: String,
    pub role: Role,
    pub subrole: String,
    pub portrait_url: String,
    pub hero_page_url: String,
    pub playstyle_tags: Vec<String>,
    pub perks: Vec<Perk>,
}

/// Evaluates all 4 `[Minor, Major]` builds per hero (20 total) using CRN Level 1->2->3 simulations.
pub fn optimize_team_perks(
    dataset: &OfficialDataset,
    engine: &CompiledEngine,
    team_a_roster: &TeamRoster,
    team_b_roster: &TeamRoster,
    map_id: &str,
    bucket: TelemetryBucketKey,
    trials: u32,
) -> Result<TeamPerkOptimizationResult, AnalyticsError> {
    let started = Instant::now();
    let team_a = engine.compile_team(team_a_roster)?;
    let team_b = engine.compile_team(team_b_roster)?;
    let map_idx = engine.map_idx(map_id)?;
    let norm_bucket = TelemetryBucketKey::normalized(bucket.queue, bucket.region, bucket.tier);
    let eval_trials = trials.clamp(12_000, 100_000);
    let seed = 0x0005_0005_51a7_c0de_u64;

    let current_sim = simulate_matchup(
        engine,
        team_a,
        team_b,
        MatchupConfig {
            map_idx,
            bucket: norm_bucket,
            trials: eval_trials,
            base_seed: seed,
        },
    )?;

    // Evaluate all 20 (5 heroes x 4 builds) configurations in parallel with identical CRN seed.
    let pairs: Vec<(usize, HeroPerkSelection)> = (0..5usize)
        .flat_map(|slot| {
            [
                HeroPerkSelection { minor: 0, major: 0 },
                HeroPerkSelection { minor: 0, major: 1 },
                HeroPerkSelection { minor: 1, major: 0 },
                HeroPerkSelection { minor: 1, major: 1 },
            ]
            .into_iter()
            .map(move |sel| (slot, sel))
        })
        .collect();

    let eval_pair = |(slot, sel): (usize, HeroPerkSelection)| {
        let mut candidate = team_a;
        candidate.perks[slot] = sel;
        let sim = simulate_matchup(
            engine,
            candidate,
            team_b,
            MatchupConfig {
                map_idx,
                bucket: norm_bucket,
                trials: eval_trials,
                base_seed: seed,
            },
        )
        .ok()?;
        Some((slot, sel, sim.win_rate_a))
    };

    #[cfg(feature = "parallel")]
    let evals: Vec<(usize, HeroPerkSelection, f32)> =
        pairs.into_par_iter().filter_map(eval_pair).collect();
    #[cfg(not(feature = "parallel"))]
    let evals: Vec<(usize, HeroPerkSelection, f32)> =
        pairs.into_iter().filter_map(eval_pair).collect();

    let mut hero_reports = Vec::with_capacity(5);
    let mut optimal_perks = team_a.perks;
    let mut deviations_from_meta = 0usize;

    for slot in 0..5usize {
        let hero_idx = team_a.heroes[slot];
        let hero = &dataset.heroes[hero_idx];
        let meta_default = hero.default_meta_perks();

        let mut scores = [0.0f32; 4];
        for &(s, sel, wr) in &evals {
            if s == slot {
                let code = usize::from(sel.minor) * 2 + usize::from(sel.major);
                scores[code] = wr;
            }
        }

        let mut builds = Vec::with_capacity(4);
        for minor in 0..=1u8 {
            for major in 0..=1u8 {
                let code = usize::from(minor) * 2 + usize::from(major);
                let sel = HeroPerkSelection { minor, major };
                builds.push(PerkBuildScore {
                    selection: sel,
                    minor_name: hero.perks[usize::from(minor)].name.clone(),
                    major_name: hero.perks[2 + usize::from(major)].name.clone(),
                    win_rate_a: scores[code],
                    delta_vs_current: scores[code] - current_sim.win_rate_a,
                    is_meta_default: sel == meta_default,
                });
            }
        }
        builds.sort_by(|a, b| b.win_rate_a.total_cmp(&a.win_rate_a));

        let best_sel = builds[0].selection;
        optimal_perks[slot] = best_sel;
        let is_counter_build = best_sel != meta_default;
        if is_counter_build {
            deviations_from_meta += 1;
        }

        let best_code = usize::from(best_sel.minor) * 2 + usize::from(best_sel.major);
        let alt_minor_code = usize::from(1 - best_sel.minor) * 2 + usize::from(best_sel.major);
        let alt_major_code = usize::from(best_sel.minor) * 2 + usize::from(1 - best_sel.major);
        let minor_delta_wr = scores[best_code] - scores[alt_minor_code];
        let major_delta_wr = scores[best_code] - scores[alt_major_code];

        let opt_minor = &hero.perks[usize::from(best_sel.minor)];
        let alt_minor = &hero.perks[usize::from(1 - best_sel.minor)];
        let opt_major = &hero.perks[2 + usize::from(best_sel.major)];
        let alt_major = &hero.perks[2 + usize::from(1 - best_sel.major)];

        let justification_bullets = vec![
            format!(
                "L2 Minor ({}) adds {} value: {}",
                opt_minor.name, opt_minor.archetype, opt_minor.guide.decision_rule
            ),
            format!(
                "L3 Major ({}) closes late fights with {}: {}",
                opt_major.name, opt_major.archetype, opt_major.guide.decision_rule
            ),
        ];

        let switch_triggers = vec![
            format!(
                "Swap L2 to {} if {}",
                alt_minor.name,
                alt_minor
                    .guide
                    .best_against
                    .first()
                    .map(String::as_str)
                    .unwrap_or("enemy shifts tempo")
            ),
            format!(
                "Swap L3 to {} if {}",
                alt_major.name,
                alt_major
                    .guide
                    .best_against
                    .first()
                    .map(String::as_str)
                    .unwrap_or("fights extend into attrition")
            ),
        ];

        hero_reports.push(HeroPerkOptimization {
            slot,
            hero_id: hero.id.clone(),
            hero_name: hero.name.clone(),
            current: team_a.perks[slot],
            optimal: best_sel,
            optimal_minor_name: opt_minor.name.clone(),
            optimal_major_name: opt_major.name.clone(),
            minor_delta_wr,
            major_delta_wr,
            is_counter_build,
            unlock_timing_note: "Fights 1-2: Base Kit | Fights 3-4: L2 Minor online | Fights 5-9: L3 Major power spike".to_string(),
            justification_bullets,
            switch_triggers,
            ranked_builds: builds,
        });
    }

    let mut optimal_team = team_a;
    optimal_team.perks = optimal_perks;
    let optimal_sim = simulate_matchup(
        engine,
        optimal_team,
        team_b,
        MatchupConfig {
            map_idx,
            bucket: norm_bucket,
            trials: eval_trials,
            base_seed: seed,
        },
    )?;

    Ok(TeamPerkOptimizationResult {
        current_win_rate: current_sim.win_rate_a,
        optimal_win_rate: optimal_sim.win_rate_a,
        total_perk_swing: optimal_sim.win_rate_a - current_sim.win_rate_a,
        deviations_from_meta,
        elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
        optimal_perks,
        heroes: hero_reports,
    })
}

/// Filters the complete 55-hero / 220-perk reference compendium by role and keyword search.
pub fn search_perk_handbook(
    dataset: &OfficialDataset,
    filter: &PerkHandbookFilter,
) -> Vec<PerkHandbookEntry> {
    let q = filter.query.trim().to_ascii_lowercase();
    let mut entries = Vec::new();

    for hero in &dataset.heroes {
        if let Some(role) = filter.role
            && hero.role != role
        {
            continue;
        }

        let hero_matches = q.is_empty()
            || hero.name.to_ascii_lowercase().contains(&q)
            || hero.id.to_ascii_lowercase().contains(&q)
            || hero.subrole.to_ascii_lowercase().contains(&q)
            || hero
                .playstyle_tags
                .iter()
                .any(|t| t.to_ascii_lowercase().contains(&q));

        let matching_perks: Vec<Perk> = if hero_matches {
            hero.perks.to_vec()
        } else {
            hero.perks
                .iter()
                .filter(|p| {
                    p.name.to_ascii_lowercase().contains(&q)
                        || p.description.to_ascii_lowercase().contains(&q)
                        || p.archetype.to_ascii_lowercase().contains(&q)
                        || p.guide.decision_rule.to_ascii_lowercase().contains(&q)
                })
                .cloned()
                .collect()
        };

        if matching_perks.is_empty() {
            continue;
        }

        entries.push(PerkHandbookEntry {
            hero_id: hero.id.clone(),
            hero_name: hero.name.clone(),
            role: hero.role,
            subrole: hero.subrole.clone(),
            portrait_url: hero.portrait_url.clone(),
            hero_page_url: hero.hero_page_url.clone(),
            playstyle_tags: hero.playstyle_tags.clone(),
            perks: matching_perks,
        });
    }

    entries
}
