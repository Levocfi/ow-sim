use web_time::Instant;

use owsim_domain::{MechanicFlags, Queue, TelemetryBucketKey};
#[cfg(feature = "parallel")]
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::compiled::{CompiledEngine, CompiledHero, CompiledMap, CompiledTeam};
use crate::error::SimError;
use crate::rng::WyRand;

/// Configures one 5v5 Monte Carlo matchup evaluation.
#[derive(Debug, Clone, Copy)]
pub struct MatchupConfig {
    pub map_idx: usize,
    pub bucket: TelemetryBucketKey,
    pub trials: u32,
    pub base_seed: u64,
}

/// Captures complete per-match simulation telemetry and confidence bounds.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SimulationTelemetry {
    pub win_rate_a: f32,
    pub ci_low: f32,
    pub ci_high: f32,
    pub fight_win_rate_a: f32,
    pub poke_win_rate_a: f32,
    pub attrition_win_rate_a: f32,
    pub first_pick_rate_a: f32,
    pub first_pick_rate_b: f32,
    pub avg_ults_a: f32,
    pub avg_ults_b: f32,
    pub calibration_mae: f32,
    pub trials: u32,
    pub elapsed_ms: f64,
    pub matches_per_sec: f64,
}

/// Reports the 8 signed analytical attribution factors from Team A's perspective.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AttributionBreakdown {
    pub hero_counters: f32,
    pub team_synergy: f32,
    pub map_fit: f32,
    pub archetype_rps: f32,
    pub perk_advantage: f32,
    pub sustain_utility: f32,
    pub cooldown_cycling: f32,
    pub range_dps_burst: f32,
}

/// Describes a team's detected archetype composition and aggregate combat output.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamOutputProfile {
    pub label: String,
    pub dive_pct: f32,
    pub brawl_pct: f32,
    pub poke_pct: f32,
    pub total_mid_dps: f32,
    pub total_hps: f32,
    pub total_mitigation: f32,
}

/// Reports results of the built-in multi-threaded throughput benchmark.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub trials: u32,
    pub elapsed_ms: f64,
    pub matches_per_sec: f64,
    pub threads: usize,
    pub sample_win_rate: f32,
}

#[derive(Debug, Clone, Copy)]
struct RankModifiers {
    aim_scale: f32,
    skill_ceiling_weight: f32,
    coordination: f32,
    utility_followup: f32,
    fight_sigma: f32,
}

impl RankModifiers {
    #[inline]
    fn for_bucket(bucket: TelemetryBucketKey) -> Self {
        let s = match bucket.queue {
            Queue::QuickPlay => 0.34,
            Queue::Competitive => bucket.tier.skill_index(),
        };
        Self {
            aim_scale: 0.78 + 0.36 * s,
            skill_ceiling_weight: -0.055 + 0.145 * s,
            coordination: 0.70 + 0.50 * s,
            utility_followup: 0.65 + 0.55 * s,
            fight_sigma: 0.94 - 0.22 * s,
        }
    }
}

/// Stack-allocated aggregate combat stats for one team at a specific perk level (L1, L2, or L3).
#[derive(Debug, Clone, Copy)]
struct TeamLevelState {
    close_dps: f32,
    mid_dps: f32,
    long_dps: f32,
    burst: f32,
    hps: f32,
    mitigation: f32,
    eff_hp: f32,
    mobility: f32,
    cd_tempo: f32,
    ult_charge_rate: f32,
    ult_impact: f32,
    power_offset: f32,
    archetype: [f32; 3],
    anti_heal_count: f32,
    cleanse_count: f32,
    immortality_count: f32,
    speed_count: f32,
    cc_count: f32,
    sniper_count: f32,
    aerial_count: f32,
    hitscan_count: f32,
    dive_count: f32,
}

/// Precomputed per-level fight phase expectations for zero-allocation hot-loop execution.
#[derive(Debug, Clone, Copy)]
struct PrecomputedFightModel {
    poke_mu: [f32; 3],
    engage_mu: [f32; 3],
    attrition_mu: [f32; 3],
    first_pick_base_a: [f32; 3],
    first_pick_base_b: [f32; 3],
    ult_gain_a: [f32; 3],
    ult_gain_b: [f32; 3],
    ult_power_a: [f32; 3],
    ult_power_b: [f32; 3],
    sigma: f32,
}

#[derive(Debug, Default, Clone, Copy)]
struct ChunkAccum {
    wins_a: u64,
    fights_total: u64,
    fights_won_a: u64,
    poke_won_a: u64,
    attrition_won_a: u64,
    first_picks_a: u64,
    first_picks_b: u64,
    ults_a: u64,
    ults_b: u64,
}

impl ChunkAccum {
    #[inline]
    fn merge(self, other: Self) -> Self {
        Self {
            wins_a: self.wins_a + other.wins_a,
            fights_total: self.fights_total + other.fights_total,
            fights_won_a: self.fights_won_a + other.fights_won_a,
            poke_won_a: self.poke_won_a + other.poke_won_a,
            attrition_won_a: self.attrition_won_a + other.attrition_won_a,
            first_picks_a: self.first_picks_a + other.first_picks_a,
            first_picks_b: self.first_picks_b + other.first_picks_b,
            ults_a: self.ults_a + other.ults_a,
            ults_b: self.ults_b + other.ults_b,
        }
    }
}

/// Computes exact 95% Wilson score confidence interval bounds in `[0.0, 1.0]`.
pub fn wilson_ci_95(wins: u64, trials: u64) -> (f32, f32) {
    if trials == 0 {
        return (0.0, 1.0);
    }
    let n = trials as f64;
    let p = (wins as f64) / n;
    let z = 1.959_963_984_540_054_f64;
    let z2 = z * z;
    let denom = 1.0 + z2 / n;
    let center = (p + z2 / (2.0 * n)) / denom;
    let margin = (z / denom) * ((p * (1.0 - p) / n) + (z2 / (4.0 * n * n))).sqrt();
    (
        (center - margin).clamp(0.0, 1.0) as f32,
        (center + margin).clamp(0.0, 1.0) as f32,
    )
}

/// Executes a lock-free multi-threaded 5v5 Monte Carlo matchup simulation.
pub fn simulate_matchup(
    engine: &CompiledEngine,
    team_a: CompiledTeam,
    team_b: CompiledTeam,
    cfg: MatchupConfig,
) -> Result<SimulationTelemetry, SimError> {
    if cfg.trials == 0 {
        return Err(SimError::ZeroTrials);
    }
    let started = Instant::now();
    let model = build_fight_model(engine, team_a, team_b, cfg.map_idx, cfg.bucket);

    // Split trials into deterministic chunks so CRN paired evaluations share identical RNG paths.
    let chunk_size: u32 = if cfg.trials >= 200_000 { 16_384 } else { 4_096 };
    let num_chunks = cfg.trials.div_ceil(chunk_size);

    let run_single_chunk = |chunk_idx: u32| {
        let start = chunk_idx * chunk_size;
        let count = (cfg.trials - start).min(chunk_size);
        let chunk_seed = cfg
            .base_seed
            .wrapping_add((chunk_idx as u64).wrapping_mul(0x517c_c1b7_2722_0a95));
        run_chunk(&model, count, chunk_seed)
    };

    #[cfg(feature = "parallel")]
    let totals = (0..num_chunks)
        .into_par_iter()
        .map(run_single_chunk)
        .reduce(ChunkAccum::default, ChunkAccum::merge);

    #[cfg(not(feature = "parallel"))]
    let totals = (0..num_chunks)
        .map(run_single_chunk)
        .fold(ChunkAccum::default(), ChunkAccum::merge);

    let elapsed_s = started.elapsed().as_secs_f64().max(1e-9);
    let trials_f = f64::from(cfg.trials);
    let fights_f = (totals.fights_total.max(1)) as f64;
    let (ci_low, ci_high) = wilson_ci_95(totals.wins_a, u64::from(cfg.trials));

    Ok(SimulationTelemetry {
        win_rate_a: (totals.wins_a as f64 / trials_f) as f32,
        ci_low,
        ci_high,
        fight_win_rate_a: (totals.fights_won_a as f64 / fights_f) as f32,
        poke_win_rate_a: (totals.poke_won_a as f64 / fights_f) as f32,
        attrition_win_rate_a: (totals.attrition_won_a as f64 / fights_f) as f32,
        first_pick_rate_a: (totals.first_picks_a as f64 / fights_f) as f32,
        first_pick_rate_b: (totals.first_picks_b as f64 / fights_f) as f32,
        avg_ults_a: (totals.ults_a as f64 / trials_f) as f32,
        avg_ults_b: (totals.ults_b as f64 / trials_f) as f32,
        calibration_mae: engine.calibration_mae(cfg.bucket),
        trials: cfg.trials,
        elapsed_ms: elapsed_s * 1000.0,
        matches_per_sec: trials_f / elapsed_s,
    })
}

/// Runs the hot-loop 3-phase multi-fight simulation for one deterministic chunk without heap allocations.
#[inline]
fn run_chunk(model: &PrecomputedFightModel, count: u32, seed: u64) -> ChunkAccum {
    let mut rng = WyRand::new(seed);
    let mut acc = ChunkAccum::default();
    let sigma = model.sigma;

    for _ in 0..count {
        let mut score_a = 0u8;
        let mut score_b = 0u8;
        let mut ult_bank_a = 0.0f32;
        let mut ult_bank_b = 0.0f32;

        // Up to 9 fights (first to 5 wins): Fights 1-2 = L1, Fights 3-4 = L2, Fights 5-9 = L3.
        for fight in 0..9usize {
            let level = if fight < 2 {
                0
            } else if fight < 4 {
                1
            } else {
                2
            };

            // Phase 1: Poke Phase (0-6s) and opening pick check.
            let poke_noise = rng.next_normal() * (sigma * 0.65);
            let poke_score = model.poke_mu[level] + poke_noise;
            if poke_score >= 0.0 {
                acc.poke_won_a += 1;
            }
            let pick_roll = rng.next_f32();
            let pick_a = model.first_pick_base_a[level];
            let pick_b = model.first_pick_base_b[level];
            let first_pick_bonus = if pick_roll < pick_a {
                acc.first_picks_a += 1;
                0.38
            } else if pick_roll < pick_a + pick_b {
                acc.first_picks_b += 1;
                -0.38
            } else {
                0.0
            };

            // Phase 2: Engage & Ultimate Phase (6-14s).
            ult_bank_a += model.ult_gain_a[level];
            ult_bank_b += model.ult_gain_b[level];

            let mut ult_swing = 0.0f32;
            if ult_bank_a >= 1.0 {
                let spend = ult_bank_a.floor().min(2.0);
                ult_bank_a -= spend;
                acc.ults_a += spend as u64;
                ult_swing += spend * model.ult_power_a[level];
            }
            if ult_bank_b >= 1.0 {
                let spend = ult_bank_b.floor().min(2.0);
                ult_bank_b -= spend;
                acc.ults_b += spend as u64;
                ult_swing -= spend * model.ult_power_b[level];
            }

            let engage_score = model.engage_mu[level]
                + first_pick_bonus
                + ult_swing
                + rng.next_normal() * (sigma * 0.80);

            // Phase 3: Extended Brawl / Attrition Phase (14-24s).
            let attrition_score = model.attrition_mu[level] + rng.next_normal() * (sigma * 0.72);
            if attrition_score >= 0.0 {
                acc.attrition_won_a += 1;
            }

            let fight_total = 0.24 * poke_score + 0.46 * engage_score + 0.30 * attrition_score;
            acc.fights_total += 1;
            if fight_total >= 0.0 {
                acc.fights_won_a += 1;
                score_a += 1;
                ult_bank_b += 0.14;
            } else {
                score_b += 1;
                ult_bank_a += 0.14;
            }

            if score_a == 5 || score_b == 5 {
                break;
            }
        }

        if score_a > score_b {
            acc.wins_a += 1;
        }
    }

    acc
}

fn build_fight_model(
    engine: &CompiledEngine,
    team_a: CompiledTeam,
    team_b: CompiledTeam,
    map_idx: usize,
    bucket: TelemetryBucketKey,
) -> PrecomputedFightModel {
    let rank = RankModifiers::for_bucket(bucket);
    let map = &engine.maps[map_idx];

    let counter_edge = pairwise_counter_edge(engine, team_a, team_b);
    let synergy_edge =
        pairwise_synergy_edge(engine, team_a) - pairwise_synergy_edge(engine, team_b);
    let map_hero_edge = map_hero_wr_edge(map, team_a) - map_hero_wr_edge(map, team_b);

    let mut poke_mu = [0.0f32; 3];
    let mut engage_mu = [0.0f32; 3];
    let mut attrition_mu = [0.0f32; 3];
    let mut first_pick_base_a = [0.0f32; 3];
    let mut first_pick_base_b = [0.0f32; 3];
    let mut ult_gain_a = [0.0f32; 3];
    let mut ult_gain_b = [0.0f32; 3];
    let mut ult_power_a = [0.0f32; 3];
    let mut ult_power_b = [0.0f32; 3];

    for level in 0..3usize {
        let a = aggregate_team_level(engine, team_a, level, bucket, &rank);
        let b = aggregate_team_level(engine, team_b, level, bucket, &rank);

        let map_arch_edge = (dot3(a.archetype, map.archetype_favor)
            - dot3(b.archetype, map.archetype_favor))
            * 0.55;
        let rps_edge = archetype_rps_edge(a.archetype, b.archetype) * 0.42;

        // Phase 1: Poke (long/mid range pressure, sniper/aerial vs hitscan, barrier mitigation).
        let poke_a = (a.long_dps * 0.55 + a.mid_dps * 0.35 + a.burst * 0.16) * rank.aim_scale
            + a.mitigation * 0.12
            + a.sniper_count * 22.0 * rank.aim_scale
            + (a.aerial_count - b.hitscan_count).max(0.0) * 18.0;
        let poke_b = (b.long_dps * 0.55 + b.mid_dps * 0.35 + b.burst * 0.16) * rank.aim_scale
            + b.mitigation * 0.12
            + b.sniper_count * 22.0 * rank.aim_scale
            + (b.aerial_count - a.hitscan_count).max(0.0) * 18.0;
        poke_mu[level] = ((poke_a - poke_b) / 260.0)
            + map_arch_edge * 0.65
            + counter_edge * 0.28
            + (a.power_offset - b.power_offset) * 0.50;

        // Opening pick probabilities in Phase 1.
        let raw_pick_a = 0.20
            + (a.burst - b.mitigation * 0.45) / 2200.0
            + a.sniper_count * 0.03 * rank.aim_scale;
        let raw_pick_b = 0.20
            + (b.burst - a.mitigation * 0.45) / 2200.0
            + b.sniper_count * 0.03 * rank.aim_scale;
        first_pick_base_a[level] = raw_pick_a.clamp(0.10, 0.42);
        first_pick_base_b[level] = raw_pick_b.clamp(0.10, 0.42);

        // Phase 2: Engage & utility trading (anti-heal vs cleanse/immortality, dive vs CC, burst).
        let anti_value_a =
            (a.anti_heal_count - b.cleanse_count * 0.85).max(0.0) * 32.0 * rank.utility_followup;
        let anti_value_b =
            (b.anti_heal_count - a.cleanse_count * 0.85).max(0.0) * 32.0 * rank.utility_followup;
        let dive_value_a = (a.dive_count * 24.0 * rank.coordination) - (b.cc_count * 15.0);
        let dive_value_b = (b.dive_count * 24.0 * rank.coordination) - (a.cc_count * 15.0);

        let eng_a = a.burst * 0.36 * rank.aim_scale
            + a.close_dps * 0.25
            + a.speed_count * 18.0 * rank.coordination
            + a.immortality_count * 24.0
            + anti_value_a
            + dive_value_a
            + a.mobility * 26.0 * rank.coordination;
        let eng_b = b.burst * 0.36 * rank.aim_scale
            + b.close_dps * 0.25
            + b.speed_count * 18.0 * rank.coordination
            + b.immortality_count * 24.0
            + anti_value_b
            + dive_value_b
            + b.mobility * 26.0 * rank.coordination;

        engage_mu[level] = ((eng_a - eng_b) / 310.0)
            + counter_edge * 0.55
            + synergy_edge * 0.42 * rank.coordination
            + rps_edge
            + map_arch_edge
            + map_hero_edge * 1.15
            + (a.power_offset - b.power_offset);

        // Phase 3: Extended Brawl / Attrition (HPS, mitigation, eff HP, cooldown tempo).
        let att_a = a.hps * 1.15
            + a.mitigation * 0.24
            + a.eff_hp * 0.085
            + a.close_dps * 0.22
            + a.cd_tempo * 28.0
            - b.anti_heal_count * 18.0 * rank.utility_followup;
        let att_b = b.hps * 1.15
            + b.mitigation * 0.24
            + b.eff_hp * 0.085
            + b.close_dps * 0.22
            + b.cd_tempo * 28.0
            - a.anti_heal_count * 18.0 * rank.utility_followup;

        attrition_mu[level] = ((att_a - att_b) / 290.0)
            + counter_edge * 0.25
            + synergy_edge * 0.25
            + map_hero_edge * 0.65
            + (a.power_offset - b.power_offset) * 0.85;

        ult_gain_a[level] = a.ult_charge_rate.clamp(0.42, 0.95);
        ult_gain_b[level] = b.ult_charge_rate.clamp(0.42, 0.95);
        ult_power_a[level] = 0.20 + a.ult_impact * 0.14;
        ult_power_b[level] = 0.20 + b.ult_impact * 0.14;
    }

    PrecomputedFightModel {
        poke_mu,
        engage_mu,
        attrition_mu,
        first_pick_base_a,
        first_pick_base_b,
        ult_gain_a,
        ult_gain_b,
        ult_power_a,
        ult_power_b,
        sigma: rank.fight_sigma,
    }
}

fn aggregate_team_level(
    engine: &CompiledEngine,
    team: CompiledTeam,
    level: usize,
    bucket: TelemetryBucketKey,
    rank: &RankModifiers,
) -> TeamLevelState {
    use MechanicFlags as F;

    let mut close_dps = 0.0f32;
    let mut mid_dps = 0.0f32;
    let mut long_dps = 0.0f32;
    let mut burst = 0.0f32;
    let mut hps = 0.0f32;
    let mut mitigation = 0.0f32;
    let mut eff_hp = 0.0f32;
    let mut mobility = 0.0f32;
    let mut cd_tempo = 0.0f32;
    let mut ult_charge_sum = 0.0f32;
    let mut ult_impact = 0.0f32;
    let mut power_offset = 0.0f32;
    let mut archetype = [0.0f32; 3];

    let mut anti_heal_count = 0.0f32;
    let mut cleanse_count = 0.0f32;
    let mut immortality_count = 0.0f32;
    let mut speed_count = 0.0f32;
    let mut cc_count = 0.0f32;
    let mut sniper_count = 0.0f32;
    let mut aerial_count = 0.0f32;
    let mut hitscan_count = 0.0f32;
    let mut dive_count = 0.0f32;

    for slot in 0..5usize {
        let hero_idx = team.heroes[slot];
        let hero: &CompiledHero = &engine.heroes[hero_idx];
        let mut s = hero.stats;
        let mut flags = hero.flags;
        let mut cd_reduction = 0.0f32;
        let mut extra_skill = 0.0f32;

        // Level 2 (fights 3-4) unlocks Minor Perk; Level 3 (fights 5-9) adds Major Perk.
        if level >= 1 {
            let minor = hero.perks[usize::from(team.perks[slot].minor.min(1))];
            s.dps[0] += minor.delta.dps[0];
            s.dps[1] += minor.delta.dps[1];
            s.dps[2] += minor.delta.dps[2];
            s.burst += minor.delta.burst;
            s.hps += minor.delta.hps;
            s.mitigation += minor.delta.mitigation;
            s.eff_hp += minor.delta.eff_hp;
            s.mobility += minor.delta.mobility;
            cd_reduction += minor.delta.cd_reduction;
            s.ult_impact += minor.delta.ult_impact;
            extra_skill += minor.delta.skill_scaling;
            flags = flags.union(minor.granted_flags);
        }
        if level >= 2 {
            let major = hero.perks[2 + usize::from(team.perks[slot].major.min(1))];
            s.dps[0] += major.delta.dps[0];
            s.dps[1] += major.delta.dps[1];
            s.dps[2] += major.delta.dps[2];
            s.burst += major.delta.burst;
            s.hps += major.delta.hps;
            s.mitigation += major.delta.mitigation;
            s.eff_hp += major.delta.eff_hp;
            s.mobility += major.delta.mobility;
            cd_reduction += major.delta.cd_reduction;
            s.ult_impact += major.delta.ult_impact;
            extra_skill += major.delta.skill_scaling;
            flags = flags.union(major.granted_flags);
        }

        let skill_delta = (s.rank_scaling + extra_skill - 0.65) * rank.skill_ceiling_weight;
        let power_mult = (s.base_power + skill_delta).clamp(0.75, 1.35);

        close_dps += s.dps[0] * power_mult;
        mid_dps += s.dps[1] * power_mult;
        long_dps += s.dps[2] * power_mult;
        burst += s.burst * power_mult;
        hps += s.hps * power_mult;
        mitigation += s.mitigation;
        eff_hp += s.eff_hp;
        mobility += s.mobility;
        let eff_cd = (s.key_cd_sec * (1.0 - cd_reduction.clamp(0.0, 0.35))).max(1.5);
        cd_tempo += 10.0 / eff_cd;

        let hero_ult_rate = ((s.dps[1] + s.hps * 1.15) * 2.55) / s.ult_cost.max(1000.0);
        ult_charge_sum += hero_ult_rate;
        ult_impact += s.ult_impact;
        power_offset += (s.base_power - 1.0) * 1.15
            + engine.calibration_offset(bucket, hero_idx)
            + skill_delta * 1.25;

        archetype[0] += s.archetype[0] * 0.2;
        archetype[1] += s.archetype[1] * 0.2;
        archetype[2] += s.archetype[2] * 0.2;

        if flags.contains(F::ANTI_HEAL) {
            anti_heal_count += 1.0;
        }
        if flags.contains(F::CLEANSE) {
            cleanse_count += 1.0;
        }
        if flags.contains(F::IMMORTALITY) {
            immortality_count += 1.0;
        }
        if flags.contains(F::SPEED_BOOST) {
            speed_count += 1.0;
        }
        if flags.contains(F::CC_STUN) {
            cc_count += 1.0;
        }
        if flags.contains(F::SNIPER) {
            sniper_count += 1.0;
        }
        if flags.contains(F::AERIAL) {
            aerial_count += 1.0;
        }
        if flags.contains(F::HITSCAN) {
            hitscan_count += 1.0;
        }
        if flags.contains(F::FLANK_DIVE) {
            dive_count += 1.0;
        }
    }

    TeamLevelState {
        close_dps,
        mid_dps,
        long_dps,
        burst,
        hps,
        mitigation,
        eff_hp,
        mobility,
        cd_tempo,
        ult_charge_rate: ult_charge_sum * 0.45,
        ult_impact: ult_impact * 0.2,
        power_offset,
        archetype,
        anti_heal_count,
        cleanse_count,
        immortality_count,
        speed_count,
        cc_count,
        sniper_count,
        aerial_count,
        hitscan_count,
        dive_count,
    }
}

fn pairwise_counter_edge(engine: &CompiledEngine, a: CompiledTeam, b: CompiledTeam) -> f32 {
    let mut sum = 0.0f32;
    for &ha in &a.heroes {
        for &hb in &b.heroes {
            sum += engine.counter_score(ha, hb);
            sum -= engine.counter_score(hb, ha);
        }
    }
    sum * 0.095
}

fn pairwise_synergy_edge(engine: &CompiledEngine, team: CompiledTeam) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..5usize {
        for j in (i + 1)..5usize {
            sum += engine.synergy_score(team.heroes[i], team.heroes[j]);
        }
    }
    sum * 0.085
}

fn map_hero_wr_edge(map: &CompiledMap, team: CompiledTeam) -> f32 {
    let mut sum = 0.0f32;
    for &h in &team.heroes {
        sum += map.hero_wr_delta[h];
    }
    sum * 0.25
}

#[inline]
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Evaluates classic Dive > Poke > Brawl > Dive archetype rock-paper-scissors edge.
#[inline]
fn archetype_rps_edge(a: [f32; 3], b: [f32; 3]) -> f32 {
    let adv_a = a[0] * b[2] + a[2] * b[1] + a[1] * b[0];
    let adv_b = b[0] * a[2] + b[2] * a[1] + b[1] * a[0];
    adv_a - adv_b
}

/// Computes the 8-factor signed attribution breakdown from Team A's perspective.
pub fn compute_attribution(
    engine: &CompiledEngine,
    team_a: CompiledTeam,
    team_b: CompiledTeam,
    map_idx: usize,
    bucket: TelemetryBucketKey,
) -> AttributionBreakdown {
    let rank = RankModifiers::for_bucket(bucket);
    let map = &engine.maps[map_idx];
    let a_l1 = aggregate_team_level(engine, team_a, 0, bucket, &rank);
    let b_l1 = aggregate_team_level(engine, team_b, 0, bucket, &rank);
    let a_l3 = aggregate_team_level(engine, team_a, 2, bucket, &rank);
    let b_l3 = aggregate_team_level(engine, team_b, 2, bucket, &rank);

    let hero_counters = pairwise_counter_edge(engine, team_a, team_b) * 14.0;
    let team_synergy =
        (pairwise_synergy_edge(engine, team_a) - pairwise_synergy_edge(engine, team_b)) * 12.0;
    let map_fit = ((dot3(a_l3.archetype, map.archetype_favor)
        - dot3(b_l3.archetype, map.archetype_favor))
        * 10.0)
        + (map_hero_wr_edge(map, team_a) - map_hero_wr_edge(map, team_b)) * 18.0;
    let archetype_rps = archetype_rps_edge(a_l3.archetype, b_l3.archetype) * 11.0;

    let perk_gain_a = ((a_l3.mid_dps - a_l1.mid_dps)
        + (a_l3.burst - a_l1.burst) * 0.5
        + (a_l3.hps - a_l1.hps) * 1.1
        + (a_l3.mitigation - a_l1.mitigation) * 0.35
        + (a_l3.eff_hp - a_l1.eff_hp) * 0.25)
        / 30.0;
    let perk_gain_b = ((b_l3.mid_dps - b_l1.mid_dps)
        + (b_l3.burst - b_l1.burst) * 0.5
        + (b_l3.hps - b_l1.hps) * 1.1
        + (b_l3.mitigation - b_l1.mitigation) * 0.35
        + (b_l3.eff_hp - b_l1.eff_hp) * 0.25)
        / 30.0;
    let perk_advantage = (perk_gain_a - perk_gain_b) * 2.2;

    let sustain_a = a_l3.hps * 1.1
        + a_l3.mitigation * 0.25
        + a_l3.cleanse_count * 25.0
        + a_l3.immortality_count * 25.0
        + a_l3.anti_heal_count * 24.0;
    let sustain_b = b_l3.hps * 1.1
        + b_l3.mitigation * 0.25
        + b_l3.cleanse_count * 25.0
        + b_l3.immortality_count * 25.0
        + b_l3.anti_heal_count * 24.0;
    let sustain_utility = (sustain_a - sustain_b) / 38.0;

    let cooldown_cycling = (a_l3.cd_tempo - b_l3.cd_tempo) * 1.4;
    let dps_a = (a_l3.close_dps + a_l3.mid_dps + a_l3.long_dps) / 3.0 + a_l3.burst * 0.45;
    let dps_b = (b_l3.close_dps + b_l3.mid_dps + b_l3.long_dps) / 3.0 + b_l3.burst * 0.45;
    let range_dps_burst = (dps_a - dps_b) / 42.0;

    AttributionBreakdown {
        hero_counters,
        team_synergy,
        map_fit,
        archetype_rps,
        perk_advantage,
        sustain_utility,
        cooldown_cycling,
        range_dps_burst,
    }
}

/// Computes a team's detected archetype label, Dive/Brawl/Poke mix, and aggregate output.
pub fn detect_team_profile(
    engine: &CompiledEngine,
    team: CompiledTeam,
    bucket: TelemetryBucketKey,
) -> TeamOutputProfile {
    let rank = RankModifiers::for_bucket(bucket);
    let state = aggregate_team_level(engine, team, 2, bucket, &rank);
    let total_arch = (state.archetype[0] + state.archetype[1] + state.archetype[2]).max(0.001);
    let dive_pct = (state.archetype[0] / total_arch) * 100.0;
    let brawl_pct = (state.archetype[1] / total_arch) * 100.0;
    let poke_pct = (state.archetype[2] / total_arch) * 100.0;

    let label = if state.aerial_count >= 2.0 {
        "Aerial Control"
    } else if state.sniper_count >= 2.0 {
        "Double Sniper Pick"
    } else if dive_pct >= 46.0 {
        "Dive"
    } else if brawl_pct >= 46.0 && state.speed_count >= 1.0 {
        "Rush Brawl"
    } else if brawl_pct >= 46.0 {
        "Sustain Brawl"
    } else if poke_pct >= 46.0 {
        "Long-Range Poke"
    } else if state.cc_count >= 2.0 && state.mitigation >= 420.0 {
        "Anti-Dive Bunker"
    } else {
        "Hybrid Flex"
    };

    TeamOutputProfile {
        label: label.to_string(),
        dive_pct,
        brawl_pct,
        poke_pct,
        total_mid_dps: state.mid_dps,
        total_hps: state.hps,
        total_mitigation: state.mitigation,
    }
}

/// Runs the built-in multi-threaded CPU throughput benchmark (default 2,000,000 matches).
pub fn run_throughput_benchmark(
    engine: &CompiledEngine,
    team_a: CompiledTeam,
    team_b: CompiledTeam,
    map_idx: usize,
    bucket: TelemetryBucketKey,
    trials: u32,
) -> Result<BenchmarkResult, SimError> {
    let sim = simulate_matchup(
        engine,
        team_a,
        team_b,
        MatchupConfig {
            map_idx,
            bucket,
            trials,
            base_seed: 0x0050_5753_494d_2026,
        },
    )?;
    #[cfg(feature = "parallel")]
    let threads = rayon::current_num_threads();
    #[cfg(not(feature = "parallel"))]
    let threads = 1usize;

    Ok(BenchmarkResult {
        trials: sim.trials,
        elapsed_ms: sim.elapsed_ms,
        matches_per_sec: sim.matches_per_sec,
        threads,
        sample_win_rate: sim.win_rate_a,
    })
}
