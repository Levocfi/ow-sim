export type Role = "Tank" | "Damage" | "Support";
export type Queue = "Competitive" | "QuickPlay";
export type Region = "Americas" | "Europe" | "Asia";
export type RankTier =
  | "All"
  | "Bronze"
  | "Silver"
  | "Gold"
  | "Platinum"
  | "Emerald"
  | "Diamond"
  | "Master"
  | "Grandmaster";

export type GameMode =
  | "Hybrid"
  | "Escort"
  | "Control"
  | "Push"
  | "Flashpoint"
  | "Clash";

export type PerkTier = "Minor" | "Major";
export type MatchupVerdict = "Favored" | "Even" | "Countered";

export interface TelemetryBucketKey {
  queue: Queue;
  region: Region;
  tier: RankTier;
}

export interface HeroStats {
  base_hp: number;
  armor: number;
  shields: number;
  dps: [number, number, number];
  burst: number;
  hps: number;
  mitigation: number;
  mobility: number;
  eff_hp: number;
  key_cd_sec: number;
  ult_cost: number;
  ult_impact: number;
  base_power: number;
  rank_scaling: number;
  archetype: [number, number, number];
}

export interface PerkDelta {
  dps: [number, number, number];
  burst: number;
  hps: number;
  mitigation: number;
  eff_hp: number;
  mobility: number;
  cd_reduction: number;
  ult_impact: number;
  skill_scaling: number;
}

export interface PerkGuide {
  best_against: string[];
  best_with: string[];
  best_maps: string[];
  avoid_when: string[];
  decision_rule: string;
}

export interface Perk {
  hero_id: string;
  tier: PerkTier;
  slot: number;
  name: string;
  icon_url: string;
  description: string;
  is_meta: boolean;
  archetype: string;
  delta: PerkDelta;
  granted_flags: number;
  guide: PerkGuide;
}

export interface Hero {
  id: string;
  name: string;
  role: Role;
  subrole: string;
  portrait_url: string;
  hero_page_url: string;
  color: string;
  playstyle_tags: string[];
  stats: HeroStats;
  flags: number;
  perks: [Perk, Perk, Perk, Perk];
}

export interface MapInfo {
  id: string;
  name: string;
  mode: GameMode;
  archetype_favor: [number, number, number];
  hero_winrates: Record<string, number>;
}

export interface HeroRateEntry {
  winrate: number;
  pickrate: number;
  banrate: number;
}

export interface TelemetryTable {
  bucket: TelemetryBucketKey;
  entries: Record<string, HeroRateEntry>;
}

export interface PatchNoteEntry {
  title: string;
  date: string;
  url: string;
}

export interface OfficialDataset {
  synced_at_utc: string;
  patch_version: string;
  patch_notes: PatchNoteEntry[];
  heroes: Hero[];
  maps: MapInfo[];
  telemetry: Record<string, TelemetryTable>;
}

export interface HeroPerkSelection {
  minor: number;
  major: number;
}

export interface TeamRoster {
  heroes: [string, string, string, string, string];
  perks: [
    HeroPerkSelection,
    HeroPerkSelection,
    HeroPerkSelection,
    HeroPerkSelection,
    HeroPerkSelection,
  ];
}

export interface HeroOverride {
  base_hp?: number | null;
  base_armor?: number | null;
  damage_mult?: number | null;
  healing_mult?: number | null;
  ult_cost_mult?: number | null;
  base_power?: number | null;
}

export interface OverrideSet {
  heroes: Record<string, HeroOverride>;
}

export interface MetaComp {
  id: string;
  name: string;
  archetype: string;
  description: string;
  heroes: [string, string, string, string, string];
}

export interface WorkspaceState {
  queue: Queue;
  region: Region;
  tier: RankTier;
  map_id: string;
  trials: number;
  team_a: TeamRoster;
  team_b: TeamRoster;
  locked_slots: [boolean, boolean, boolean, boolean, boolean];
  banned_heroes: string[];
  auto_ban_top_4: boolean;
  overrides: OverrideSet;
  theme: "dark" | "light";
  battle_pass?: BattlePassPlan;
}

export type MatchModePreset = "QuickPlay" | "Competitive" | "Arcade" | "Custom";
export type PaceStatus =
  | "Complete"
  | "GuaranteedByChallenges"
  | "OnPace"
  | "Tight"
  | "Behind";

export interface BattlePassPlan {
  current_tier: number;
  current_tier_xp: number;
  target_tier: number;
  days_remaining: number;
  tier_skips: number;
  dailies_completed_today: number;
  planned_dailies_per_day: number;
  include_first_win_daily: boolean;
  weeklies_available_this_week: number;
  weeklies_completed_this_week: number;
  weeklies_planned_left_this_week: number;
  weekly_milestone_progress: number;
  future_weekly_resets: number;
  planned_weeklies_per_future_week: number;
  seasonal_challenges_xp: number;
  event_rewards_xp: number;
  other_bonus_xp: number;
  mode_preset: MatchModePreset;
  base_match_xp: number;
  avg_match_minutes: number;
  win_rate_pct: number;
  premium_bp_bonus: boolean;
  group_bonus: boolean;
  game_pass_bonus: boolean;
  consecutive_match_bonus: boolean;
  double_xp_share_pct: number;
  planned_games_per_day: number;
}

export interface XpSourceBreakdown {
  total_xp_needed: number;
  tier_skip_xp: number;
  today_daily_xp: number;
  future_daily_xp: number;
  first_win_xp: number;
  this_week_challenge_xp: number;
  future_week_challenge_xp: number;
  weekly_milestones_triggered: number;
  weekly_milestone_xp: number;
  seasonal_and_event_xp: number;
  total_guaranteed_xp: number;
  match_xp_needed: number;
  surplus_xp: number;
}

export interface TierMilestoneProjection {
  tier: number;
  label: string;
  xp_needed_from_now: number;
  match_xp_needed: number;
  games_needed: number;
  estimated_hours: number;
}

export interface WhatIfScenario {
  id: string;
  label: string;
  games_needed: number;
  games_saved: number;
  hours_needed: number;
  hours_saved: number;
  effective_xp_per_match: number;
}

export interface BattlePassReport {
  pace_status: PaceStatus;
  xp: XpSourceBreakdown;
  match_xp_multiplier: number;
  effective_xp_per_match: number;
  games_needed_total: number;
  games_per_day: number;
  games_per_week: number;
  estimated_hours_total: number;
  estimated_minutes_per_day: number;
  projected_final_tier: number;
  projected_final_tier_xp: number;
  milestones: TierMilestoneProjection[];
  scenarios: WhatIfScenario[];
}

export const DEFAULT_BATTLE_PASS_PLAN: BattlePassPlan = {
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
  seasonal_challenges_xp: 15000,
  event_rewards_xp: 10000,
  other_bonus_xp: 0,
  mode_preset: "QuickPlay",
  base_match_xp: 1150,
  avg_match_minutes: 9,
  win_rate_pct: 50,
  premium_bp_bonus: true,
  group_bonus: false,
  game_pass_bonus: false,
  consecutive_match_bonus: true,
  double_xp_share_pct: 0,
  planned_games_per_day: 3,
};

export interface BootstrapState {
  synced: boolean;
  cache_path: string;
  dataset_fingerprint: string | null;
  dataset: OfficialDataset | null;
  calibration_bucket_count: number;
  calibration_avg_mae: number;
  cached_tournament_count: number;
  meta_comps: MetaComp[];
  workspace: WorkspaceState;
}

export interface SyncProgress {
  stage: string;
  completed: number;
  total: number;
  message: string;
}

export interface SimulationTelemetry {
  win_rate_a: number;
  ci_low: number;
  ci_high: number;
  fight_win_rate_a: number;
  poke_win_rate_a: number;
  attrition_win_rate_a: number;
  first_pick_rate_a: number;
  first_pick_rate_b: number;
  avg_ults_a: number;
  avg_ults_b: number;
  calibration_mae: number;
  trials: number;
  elapsed_ms: number;
  matches_per_sec: number;
}

export interface AttributionBreakdown {
  hero_counters: number;
  team_synergy: number;
  map_fit: number;
  archetype_rps: number;
  perk_advantage: number;
  sustain_utility: number;
  cooldown_cycling: number;
  range_dps_burst: number;
}

export interface TeamOutputProfile {
  label: string;
  dive_pct: number;
  brawl_pct: number;
  poke_pct: number;
  total_mid_dps: number;
  total_hps: number;
  total_mitigation: number;
}

export interface HeroImpactScore {
  hero_id: string;
  hero_name: string;
  slot: number;
  net_score: number;
  counter_notes: string[];
  synergy_notes: string[];
}

export interface CrossRankPoint {
  tier: RankTier;
  win_rate_a: number;
  ci_low: number;
  ci_high: number;
}

export interface MatchupAnalysisResult {
  telemetry: SimulationTelemetry;
  verdict: MatchupVerdict;
  attribution: AttributionBreakdown;
  profile_a: TeamOutputProfile;
  profile_b: TeamOutputProfile;
  impact_a: HeroImpactScore[];
  impact_b: HeroImpactScore[];
  cross_rank_curve: CrossRankPoint[];
}

export interface CounterSwapRecommendation {
  slot: number;
  role: Role;
  from_hero_id: string;
  from_hero_name: string;
  to_hero_id: string;
  to_hero_name: string;
  projected_win_rate: number;
  delta_win_rate: number;
  live_win_rate: number;
  live_pick_rate: number;
  live_ban_rate: number;
  ban_warning: string | null;
  primary_reason: string;
  secondary_reason: string;
  default_perks: HeroPerkSelection;
}

export interface CompCandidateResult {
  roster: TeamRoster;
  win_rate_a: number;
  delta_vs_current: number;
  archetype_label: string;
  highlights: string[];
}

export interface FullCompOptimizationResult {
  baseline_win_rate: number;
  effective_bans: string[];
  best_counter: CompCandidateResult;
  worst_trap: CompCandidateResult;
}

export interface PerkBuildScore {
  selection: HeroPerkSelection;
  minor_name: string;
  major_name: string;
  win_rate_a: number;
  delta_vs_current: number;
  is_meta_default: boolean;
}

export interface HeroPerkOptimization {
  slot: number;
  hero_id: string;
  hero_name: string;
  current: HeroPerkSelection;
  optimal: HeroPerkSelection;
  optimal_minor_name: string;
  optimal_major_name: string;
  minor_delta_wr: number;
  major_delta_wr: number;
  is_counter_build: boolean;
  unlock_timing_note: string;
  justification_bullets: string[];
  switch_triggers: string[];
  ranked_builds: PerkBuildScore[];
}

export interface TeamPerkOptimizationResult {
  current_win_rate: number;
  optimal_win_rate: number;
  total_perk_swing: number;
  deviations_from_meta: number;
  elapsed_ms: number;
  optimal_perks: [
    HeroPerkSelection,
    HeroPerkSelection,
    HeroPerkSelection,
    HeroPerkSelection,
    HeroPerkSelection,
  ];
  heroes: HeroPerkOptimization[];
}

export interface PerkHandbookEntry {
  hero_id: string;
  hero_name: string;
  role: Role;
  subrole: string;
  portrait_url: string;
  hero_page_url: string;
  playstyle_tags: string[];
  perks: Perk[];
}

export interface TournamentStanding {
  rank: number;
  comp: MetaComp;
  avg_win_rate: number;
  best_matchup_name: string;
  best_matchup_wr: number;
  worst_matchup_name: string;
  worst_matchup_wr: number;
}

export interface MetaTournamentResult {
  cache_key: string;
  total_matches_simulated: number;
  elapsed_ms: number;
  standings: TournamentStanding[];
  matrix: number[][];
}

export interface BenchmarkResult {
  trials: number;
  elapsed_ms: number;
  matches_per_sec: number;
  threads: number;
  sample_win_rate: number;
}

export const ALL_TIERS: RankTier[] = [
  "All",
  "Bronze",
  "Silver",
  "Gold",
  "Platinum",
  "Emerald",
  "Diamond",
  "Master",
  "Grandmaster",
];

export const ALL_REGIONS: Region[] = ["Americas", "Europe", "Asia"];
export const SLOT_ROLES: Role[] = ["Tank", "Damage", "Damage", "Support", "Support"];

export function decodeFlagLabels(bits: number): string[] {
  const map: [number, string][] = [
    [1 << 0, "Anti-Heal"],
    [1 << 1, "Cleanse"],
    [1 << 2, "Immortality"],
    [1 << 3, "Speed Boost"],
    [1 << 4, "Shield Break"],
    [1 << 5, "Hitscan"],
    [1 << 6, "Aerial"],
    [1 << 7, "Flank/Dive"],
    [1 << 8, "CC/Stun"],
    [1 << 9, "Sustain"],
    [1 << 10, "Barrier"],
    [1 << 11, "Sniper"],
    [1 << 12, "Displacement"],
    [1 << 13, "Beam"],
    [1 << 14, "Vertical Mobility"],
    [1 << 15, "Resurrect"],
  ];
  return map.filter(([bit]) => (bits & bit) === bit).map(([, label]) => label);
}

export function defaultMetaPerks(hero: Hero): HeroPerkSelection {
  const minor = hero.perks[1].is_meta && !hero.perks[0].is_meta ? 1 : 0;
  const major = hero.perks[3].is_meta && !hero.perks[2].is_meta ? 1 : 0;
  return { minor, major };
}

export function fmtPct(ratio: number, digits = 2): string {
  return `${(ratio * 100).toFixed(digits)}%`;
}

export function fmtDelta(ratio: number, digits = 2): string {
  const pct = ratio * 100;
  return `${pct >= 0 ? "+" : ""}${pct.toFixed(digits)}%`;
}
