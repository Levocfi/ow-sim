use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const XP_PER_TIER: u32 = 10_000;
pub const MAX_PRESTIGE_TIER: u32 = 200;
pub const DAILY_CHALLENGE_XP: u32 = 3_000;
pub const MAX_DAILIES_PER_DAY: u32 = 3;
pub const WEEKLY_CHALLENGE_XP: u32 = 5_000;
pub const WEEKLY_MILESTONE_XP: u32 = 20_000;
pub const WEEKLIES_PER_MILESTONE: u32 = 3;
pub const FIRST_WIN_OF_DAY_XP: u32 = 500;
pub const WIN_BONUS_XP: f32 = 150.0;
pub const CONSECUTIVE_MATCH_XP: f32 = 100.0;

/// Represents validation failures on battle pass planner inputs.
#[derive(Debug, Error)]
pub enum BattlePassError {
    #[error("current tier must be between 1 and {MAX_PRESTIGE_TIER}, got {0}")]
    InvalidCurrentTier(u32),
    #[error("target tier must be between 1 and {MAX_PRESTIGE_TIER}, got {0}")]
    InvalidTargetTier(u32),
    #[error("current tier XP must be under {XP_PER_TIER}, got {0}")]
    InvalidTierXp(u32),
    #[error("days remaining must be at least 1, got {0}")]
    ZeroDaysRemaining(u32),
    #[error("base match XP must be positive, got {0}")]
    InvalidBaseMatchXp(u32),
    #[error("average match minutes must be between 1.0 and 60.0, got {0}")]
    InvalidMatchMinutes(f32),
    #[error("win rate percentage must be between 0.0 and 100.0, got {0}")]
    InvalidWinRate(f32),
}

/// Identifies the match queue used to estimate base match XP and duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum MatchModePreset {
    QuickPlay,
    Competitive,
    Arcade,
    Custom,
}

impl MatchModePreset {
    /// Returns typical base completion XP before win and percentage modifiers.
    pub const fn default_base_xp(self) -> u32 {
        match self {
            Self::QuickPlay => 1_150,
            Self::Competitive => 1_650,
            Self::Arcade => 950,
            Self::Custom => 1_200,
        }
    }

    /// Returns typical match length in minutes including queue and setup.
    pub const fn default_minutes(self) -> f32 {
        match self {
            Self::QuickPlay => 9.0,
            Self::Competitive => 15.0,
            Self::Arcade => 8.0,
            Self::Custom => 10.0,
        }
    }
}

/// Summarizes whether the player's current schedule meets the target tier on time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum PaceStatus {
    Complete,
    GuaranteedByChallenges,
    OnPace,
    Tight,
    Behind,
}

/// Stores all user-editable Battle Pass progress, challenge, and match-XP parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BattlePassPlan {
    pub current_tier: u32,
    pub current_tier_xp: u32,
    pub target_tier: u32,
    pub days_remaining: u32,
    pub tier_skips: u32,

    // Daily challenges (3 x 3,000 XP per day).
    pub dailies_completed_today: u32,
    pub planned_dailies_per_day: u32,
    pub include_first_win_daily: bool,

    // Weekly challenges (5,000 XP each + 20,000 XP per 3 completed).
    pub weeklies_available_this_week: u32,
    pub weeklies_completed_this_week: u32,
    pub weeklies_planned_left_this_week: u32,
    pub weekly_milestone_progress: u32,
    pub future_weekly_resets: u32,
    pub planned_weeklies_per_future_week: u32,

    // Flat reward XP from seasonal, event, hero mastery, or endorsement rewards.
    pub seasonal_challenges_xp: u32,
    pub event_rewards_xp: u32,
    pub other_bonus_xp: u32,

    // Match XP settings and stackable modifiers.
    pub mode_preset: MatchModePreset,
    pub base_match_xp: u32,
    pub avg_match_minutes: f32,
    pub win_rate_pct: f32,
    pub premium_bp_bonus: bool,
    pub group_bonus: bool,
    pub game_pass_bonus: bool,
    pub consecutive_match_bonus: bool,
    pub double_xp_share_pct: f32,

    // Optional daily pace check to project final tier.
    pub planned_games_per_day: f32,
}

impl Default for BattlePassPlan {
    fn default() -> Self {
        Self {
            current_tier: 1,
            current_tier_xp: 0,
            target_tier: 80,
            days_remaining: 42,
            tier_skips: 0,
            dailies_completed_today: 0,
            planned_dailies_per_day: 3,
            include_first_win_daily: true,
            weeklies_available_this_week: 11,
            weeklies_completed_this_week: 0,
            weeklies_planned_left_this_week: 6,
            weekly_milestone_progress: 0,
            future_weekly_resets: 5,
            planned_weeklies_per_future_week: 6,
            seasonal_challenges_xp: 15_000,
            event_rewards_xp: 10_000,
            other_bonus_xp: 0,
            mode_preset: MatchModePreset::QuickPlay,
            base_match_xp: MatchModePreset::QuickPlay.default_base_xp(),
            avg_match_minutes: MatchModePreset::QuickPlay.default_minutes(),
            win_rate_pct: 50.0,
            premium_bp_bonus: true,
            group_bonus: false,
            game_pass_bonus: false,
            consecutive_match_bonus: true,
            double_xp_share_pct: 0.0,
            planned_games_per_day: 3.0,
        }
    }
}

impl BattlePassPlan {
    /// Validates numeric invariants before calculation.
    pub fn validate(&self) -> Result<(), BattlePassError> {
        if self.current_tier == 0 || self.current_tier > MAX_PRESTIGE_TIER {
            return Err(BattlePassError::InvalidCurrentTier(self.current_tier));
        }
        if self.target_tier == 0 || self.target_tier > MAX_PRESTIGE_TIER {
            return Err(BattlePassError::InvalidTargetTier(self.target_tier));
        }
        if self.current_tier_xp >= XP_PER_TIER {
            return Err(BattlePassError::InvalidTierXp(self.current_tier_xp));
        }
        if self.days_remaining == 0 {
            return Err(BattlePassError::ZeroDaysRemaining(self.days_remaining));
        }
        if self.base_match_xp == 0 {
            return Err(BattlePassError::InvalidBaseMatchXp(self.base_match_xp));
        }
        if !(1.0..=60.0).contains(&self.avg_match_minutes) || !self.avg_match_minutes.is_finite() {
            return Err(BattlePassError::InvalidMatchMinutes(self.avg_match_minutes));
        }
        if !(0.0..=100.0).contains(&self.win_rate_pct) || !self.win_rate_pct.is_finite() {
            return Err(BattlePassError::InvalidWinRate(self.win_rate_pct));
        }
        Ok(())
    }
}

/// Breaks down all guaranteed XP sources before match grinding.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct XpSourceBreakdown {
    pub total_xp_needed: u64,
    pub tier_skip_xp: u64,
    pub today_daily_xp: u64,
    pub future_daily_xp: u64,
    pub first_win_xp: u64,
    pub this_week_challenge_xp: u64,
    pub future_week_challenge_xp: u64,
    pub weekly_milestones_triggered: u32,
    pub weekly_milestone_xp: u64,
    pub seasonal_and_event_xp: u64,
    pub total_guaranteed_xp: u64,
    pub match_xp_needed: u64,
    pub surplus_xp: u64,
}

/// Describes one upcoming tier checkpoint on the roadmap.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierMilestoneProjection {
    pub tier: u32,
    pub label: String,
    pub xp_needed_from_now: u64,
    pub match_xp_needed: u64,
    pub games_needed: u32,
    pub estimated_hours: f32,
}

/// Compares an alternative strategy against the current plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfScenario {
    pub id: String,
    pub label: String,
    pub games_needed: u32,
    pub games_saved: i32,
    pub hours_needed: f32,
    pub hours_saved: f32,
    pub effective_xp_per_match: f32,
}

/// Contains the full Battle Pass calculation output.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BattlePassReport {
    pub pace_status: PaceStatus,
    pub xp: XpSourceBreakdown,
    pub match_xp_multiplier: f32,
    pub effective_xp_per_match: f32,
    pub games_needed_total: u32,
    pub games_per_day: f32,
    pub games_per_week: f32,
    pub estimated_hours_total: f32,
    pub estimated_minutes_per_day: f32,
    pub projected_final_tier: u32,
    pub projected_final_tier_xp: u32,
    pub milestones: Vec<TierMilestoneProjection>,
    pub scenarios: Vec<WhatIfScenario>,
}

/// Calculates games needed, XP breakdown, milestones, and what-if comparisons for `plan`.
pub fn calculate_battle_pass(plan: &BattlePassPlan) -> Result<BattlePassReport, BattlePassError> {
    plan.validate()?;

    let xp = compute_xp_breakdown(plan, plan.target_tier);
    let (match_xp_multiplier, effective_xp_per_match) = compute_match_xp(plan);

    let games_needed_total = games_for_xp(xp.match_xp_needed, effective_xp_per_match);
    let days_f = plan.days_remaining as f32;
    let games_per_day = (games_needed_total as f32) / days_f;
    let games_per_week = games_per_day * 7.0;
    let estimated_hours_total = ((games_needed_total as f32) * plan.avg_match_minutes) / 60.0;
    let estimated_minutes_per_day = games_per_day * plan.avg_match_minutes;

    // Project final tier under the player's planned daily game count.
    let planned_total_games = (plan.planned_games_per_day.max(0.0) * days_f).round() as u64;
    let planned_match_xp =
        ((planned_total_games as f64) * f64::from(effective_xp_per_match)) as u64;
    let current_abs_xp = tier_to_abs_xp(plan.current_tier, plan.current_tier_xp);
    let projected_abs_xp = current_abs_xp
        .saturating_add(xp.total_guaranteed_xp)
        .saturating_add(planned_match_xp);
    let (projected_final_tier, projected_final_tier_xp) = abs_xp_to_tier(projected_abs_xp);

    let pace_status = if xp.total_xp_needed == 0 {
        PaceStatus::Complete
    } else if xp.match_xp_needed == 0 {
        PaceStatus::GuaranteedByChallenges
    } else if plan.planned_games_per_day >= games_per_day * 1.10 {
        PaceStatus::OnPace
    } else if plan.planned_games_per_day >= games_per_day * 0.90 {
        PaceStatus::Tight
    } else {
        PaceStatus::Behind
    };

    let milestones = build_milestones(plan, xp.total_guaranteed_xp, effective_xp_per_match);
    let scenarios = build_scenarios(plan, games_needed_total, estimated_hours_total);

    Ok(BattlePassReport {
        pace_status,
        xp,
        match_xp_multiplier,
        effective_xp_per_match,
        games_needed_total,
        games_per_day,
        games_per_week,
        estimated_hours_total,
        estimated_minutes_per_day,
        projected_final_tier,
        projected_final_tier_xp,
        milestones,
        scenarios,
    })
}

fn tier_to_abs_xp(tier: u32, tier_xp: u32) -> u64 {
    u64::from(tier.saturating_sub(1)) * u64::from(XP_PER_TIER) + u64::from(tier_xp)
}

fn abs_xp_to_tier(abs_xp: u64) -> (u32, u32) {
    let max_abs = u64::from(MAX_PRESTIGE_TIER) * u64::from(XP_PER_TIER);
    if abs_xp >= max_abs {
        return (MAX_PRESTIGE_TIER, 0);
    }
    let tier = (abs_xp / u64::from(XP_PER_TIER)) as u32 + 1;
    let rem = (abs_xp % u64::from(XP_PER_TIER)) as u32;
    (tier.min(MAX_PRESTIGE_TIER), rem)
}

fn compute_xp_breakdown(plan: &BattlePassPlan, target_tier: u32) -> XpSourceBreakdown {
    let current_abs = tier_to_abs_xp(plan.current_tier, plan.current_tier_xp);
    let target_abs = tier_to_abs_xp(target_tier, 0);
    let total_xp_needed = target_abs.saturating_sub(current_abs);

    let tier_skip_xp = u64::from(plan.tier_skips) * u64::from(XP_PER_TIER);

    let dailies_left_today = MAX_DAILIES_PER_DAY
        .saturating_sub(plan.dailies_completed_today.min(MAX_DAILIES_PER_DAY))
        .min(plan.planned_dailies_per_day.min(MAX_DAILIES_PER_DAY));
    let today_daily_xp = u64::from(dailies_left_today) * u64::from(DAILY_CHALLENGE_XP);

    let future_days = plan.days_remaining.saturating_sub(1);
    let planned_daily = plan.planned_dailies_per_day.min(MAX_DAILIES_PER_DAY);
    let future_daily_xp =
        u64::from(future_days) * u64::from(planned_daily) * u64::from(DAILY_CHALLENGE_XP);

    let first_win_xp = if plan.include_first_win_daily {
        u64::from(plan.days_remaining) * u64::from(FIRST_WIN_OF_DAY_XP)
    } else {
        0
    };

    let available_left_this_week = plan
        .weeklies_available_this_week
        .saturating_sub(plan.weeklies_completed_this_week);
    let this_week_planned = plan
        .weeklies_planned_left_this_week
        .min(available_left_this_week);
    let this_week_challenge_xp = u64::from(this_week_planned) * u64::from(WEEKLY_CHALLENGE_XP);

    let per_future_week = plan
        .planned_weeklies_per_future_week
        .min(plan.weeklies_available_this_week.max(11));
    let future_weeklies_total = plan.future_weekly_resets.saturating_mul(per_future_week);
    let future_week_challenge_xp =
        u64::from(future_weeklies_total) * u64::from(WEEKLY_CHALLENGE_XP);

    // Every 3 weekly challenges completed triggers a 20,000 XP milestone bonus.
    let carry = plan.weekly_milestone_progress % WEEKLIES_PER_MILESTONE;
    let total_planned_weeklies = this_week_planned.saturating_add(future_weeklies_total);
    let weekly_milestones_triggered =
        (carry.saturating_add(total_planned_weeklies)) / WEEKLIES_PER_MILESTONE;
    let weekly_milestone_xp =
        u64::from(weekly_milestones_triggered) * u64::from(WEEKLY_MILESTONE_XP);

    let seasonal_and_event_xp = u64::from(plan.seasonal_challenges_xp)
        .saturating_add(u64::from(plan.event_rewards_xp))
        .saturating_add(u64::from(plan.other_bonus_xp));

    let total_guaranteed_xp = tier_skip_xp
        .saturating_add(today_daily_xp)
        .saturating_add(future_daily_xp)
        .saturating_add(first_win_xp)
        .saturating_add(this_week_challenge_xp)
        .saturating_add(future_week_challenge_xp)
        .saturating_add(weekly_milestone_xp)
        .saturating_add(seasonal_and_event_xp);

    let match_xp_needed = total_xp_needed.saturating_sub(total_guaranteed_xp);
    let surplus_xp = total_guaranteed_xp.saturating_sub(total_xp_needed);

    XpSourceBreakdown {
        total_xp_needed,
        tier_skip_xp,
        today_daily_xp,
        future_daily_xp,
        first_win_xp,
        this_week_challenge_xp,
        future_week_challenge_xp,
        weekly_milestones_triggered,
        weekly_milestone_xp,
        seasonal_and_event_xp,
        total_guaranteed_xp,
        match_xp_needed,
        surplus_xp,
    }
}

fn compute_match_xp(plan: &BattlePassPlan) -> (f32, f32) {
    let mut additive_bonus = 0.0f32;
    if plan.premium_bp_bonus {
        additive_bonus += 0.20;
    }
    if plan.group_bonus {
        additive_bonus += 0.20;
    }
    if plan.game_pass_bonus {
        additive_bonus += 0.10;
    }
    let double_share = (plan.double_xp_share_pct / 100.0).clamp(0.0, 1.0);
    // Double XP adds +100% of base match XP for the share of games played during the event.
    let mult = 1.0 + additive_bonus + double_share;

    let win_ev = (plan.win_rate_pct / 100.0) * WIN_BONUS_XP;
    let consec = if plan.consecutive_match_bonus {
        CONSECUTIVE_MATCH_XP
    } else {
        0.0
    };
    let raw_per_match = (plan.base_match_xp as f32) + win_ev + consec;
    (mult, (raw_per_match * mult).max(1.0))
}

fn games_for_xp(match_xp_needed: u64, xp_per_match: f32) -> u32 {
    if match_xp_needed == 0 {
        return 0;
    }
    ((match_xp_needed as f64) / f64::from(xp_per_match)).ceil() as u32
}

fn build_milestones(
    plan: &BattlePassPlan,
    guaranteed_xp: u64,
    xp_per_match: f32,
) -> Vec<TierMilestoneProjection> {
    let checkpoints: &[(u32, &str)] = &[
        (20, "Tier 20"),
        (40, "Tier 40"),
        (60, "Tier 60"),
        (80, "Tier 80 (Main Track Complete)"),
        (100, "Tier 100 (Prestige I)"),
        (125, "Tier 125 (Prestige II)"),
        (150, "Tier 150 (Prestige III)"),
        (175, "Tier 175 (Prestige IV)"),
        (200, "Tier 200 (Max Prestige)"),
    ];

    let mut targets: Vec<(u32, String)> = checkpoints
        .iter()
        .filter(|&&(tier, _)| tier > plan.current_tier)
        .map(|&(tier, label)| (tier, label.to_string()))
        .collect();

    if plan.target_tier > plan.current_tier && !targets.iter().any(|(t, _)| *t == plan.target_tier)
    {
        targets.push((
            plan.target_tier,
            format!("Tier {} (Target)", plan.target_tier),
        ));
        targets.sort_by_key(|(t, _)| *t);
    }

    let current_abs = tier_to_abs_xp(plan.current_tier, plan.current_tier_xp);
    targets
        .into_iter()
        .map(|(tier, label)| {
            let needed = tier_to_abs_xp(tier, 0).saturating_sub(current_abs);
            let match_xp = needed.saturating_sub(guaranteed_xp);
            let games = games_for_xp(match_xp, xp_per_match);
            let hours = ((games as f32) * plan.avg_match_minutes) / 60.0;
            TierMilestoneProjection {
                tier,
                label,
                xp_needed_from_now: needed,
                match_xp_needed: match_xp,
                games_needed: games,
                estimated_hours: hours,
            }
        })
        .collect()
}

fn build_scenarios(
    plan: &BattlePassPlan,
    baseline_games: u32,
    baseline_hours: f32,
) -> Vec<WhatIfScenario> {
    let mut list = Vec::with_capacity(5);

    let mut with_group = plan.clone();
    with_group.group_bonus = true;
    list.push(eval_scenario(
        "group",
        "Play in Group (+20% match XP)",
        &with_group,
        baseline_games,
        baseline_hours,
    ));

    let mut with_premium = plan.clone();
    with_premium.premium_bp_bonus = true;
    list.push(eval_scenario(
        "premium",
        "Premium Battle Pass (+20% match XP)",
        &with_premium,
        baseline_games,
        baseline_hours,
    ));

    let mut max_dailies = plan.clone();
    max_dailies.planned_dailies_per_day = MAX_DAILIES_PER_DAY;
    list.push(eval_scenario(
        "dailies",
        "Complete all 3/3 Dailies every day",
        &max_dailies,
        baseline_games,
        baseline_hours,
    ));

    let mut max_weeklies = plan.clone();
    let available_left = plan
        .weeklies_available_this_week
        .saturating_sub(plan.weeklies_completed_this_week);
    max_weeklies.weeklies_planned_left_this_week = available_left;
    max_weeklies.planned_weeklies_per_future_week = plan.weeklies_available_this_week.max(11);
    list.push(eval_scenario(
        "weeklies",
        "Complete all 11 Weeklies every week",
        &max_weeklies,
        baseline_games,
        baseline_hours,
    ));

    let mut double_xp = plan.clone();
    double_xp.double_xp_share_pct = 50.0;
    list.push(eval_scenario(
        "double_xp",
        "Play 50% of games during Double XP",
        &double_xp,
        baseline_games,
        baseline_hours,
    ));

    list
}

fn eval_scenario(
    id: &str,
    label: &str,
    variant: &BattlePassPlan,
    baseline_games: u32,
    baseline_hours: f32,
) -> WhatIfScenario {
    let xp = compute_xp_breakdown(variant, variant.target_tier);
    let (_, xp_per_match) = compute_match_xp(variant);
    let games = games_for_xp(xp.match_xp_needed, xp_per_match);
    let hours = ((games as f32) * variant.avg_match_minutes) / 60.0;
    WhatIfScenario {
        id: id.to_string(),
        label: label.to_string(),
        games_needed: games,
        games_saved: (baseline_games as i32) - (games as i32),
        hours_needed: hours,
        hours_saved: baseline_hours - hours,
        effective_xp_per_match: xp_per_match,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_exact_weekly_milestones_with_carryover() {
        let plan = BattlePassPlan {
            current_tier: 1,
            current_tier_xp: 0,
            target_tier: 80,
            days_remaining: 7,
            tier_skips: 0,
            dailies_completed_today: 3,
            planned_dailies_per_day: 0,
            include_first_win_daily: false,
            weeklies_available_this_week: 11,
            weeklies_completed_this_week: 2,
            weeklies_planned_left_this_week: 4,
            weekly_milestone_progress: 2,
            future_weekly_resets: 0,
            planned_weeklies_per_future_week: 0,
            seasonal_challenges_xp: 0,
            event_rewards_xp: 0,
            other_bonus_xp: 0,
            ..Default::default()
        };

        let Ok(report) = calculate_battle_pass(&plan) else {
            panic!("calculation should succeed");
        };
        // 2 carried + 4 planned = 6 weeklies -> 2 x 20,000 XP milestones + 4 x 5,000 XP = 60,000 XP.
        assert_eq!(report.xp.this_week_challenge_xp, 20_000);
        assert_eq!(report.xp.weekly_milestones_triggered, 2);
        assert_eq!(report.xp.weekly_milestone_xp, 40_000);
        assert_eq!(report.xp.total_guaranteed_xp, 60_000);
        assert_eq!(report.xp.total_xp_needed, 790_000);
        assert_eq!(report.xp.match_xp_needed, 730_000);
    }

    #[test]
    fn stacked_match_bonuses_reduce_games_needed() {
        let mut solo = BattlePassPlan {
            current_tier: 20,
            target_tier: 80,
            days_remaining: 14,
            planned_dailies_per_day: 0,
            include_first_win_daily: false,
            weeklies_planned_left_this_week: 0,
            future_weekly_resets: 0,
            seasonal_challenges_xp: 0,
            event_rewards_xp: 0,
            premium_bp_bonus: false,
            group_bonus: false,
            ..Default::default()
        };
        let Ok(solo_report) = calculate_battle_pass(&solo) else {
            panic!("solo calculation should succeed");
        };

        solo.premium_bp_bonus = true;
        solo.group_bonus = true;
        let Ok(boosted_report) = calculate_battle_pass(&solo) else {
            panic!("boosted calculation should succeed");
        };

        assert!((boosted_report.match_xp_multiplier - 1.40).abs() < 0.001);
        assert!(boosted_report.games_needed_total < solo_report.games_needed_total);
    }

    #[test]
    fn challenges_exceeding_target_yield_zero_grind_games_and_surplus() {
        let plan = BattlePassPlan {
            current_tier: 75,
            current_tier_xp: 5_000,
            target_tier: 80,
            days_remaining: 10,
            planned_dailies_per_day: 3,
            weeklies_planned_left_this_week: 6,
            future_weekly_resets: 1,
            planned_weeklies_per_future_week: 6,
            ..Default::default()
        };
        let Ok(report) = calculate_battle_pass(&plan) else {
            panic!("surplus calculation should succeed");
        };
        assert_eq!(report.xp.total_xp_needed, 45_000);
        assert_eq!(report.xp.match_xp_needed, 0);
        assert_eq!(report.games_needed_total, 0);
        assert!(report.xp.surplus_xp > 0);
        assert_eq!(report.pace_status, PaceStatus::GuaranteedByChallenges);
    }

    #[test]
    fn rejects_out_of_bounds_tiers_and_zero_days() {
        let bad_tier = BattlePassPlan {
            target_tier: 250,
            ..Default::default()
        };
        assert!(calculate_battle_pass(&bad_tier).is_err());

        let bad_days = BattlePassPlan {
            days_remaining: 0,
            ..Default::default()
        };
        assert!(calculate_battle_pass(&bad_days).is_err());
    }
}
