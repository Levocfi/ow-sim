import { useEffect, useState } from "react";
import { Badge, Button, Switch } from "@astryxdesign/core";
import { api } from "../api";
import type { BattlePassPlan, BattlePassReport, MatchModePreset, PaceStatus } from "../types";
import { DEFAULT_BATTLE_PASS_PLAN } from "../types";

interface BattlePassTabProps {
  plan: BattlePassPlan;
  onChangePlan: (next: BattlePassPlan) => void;
}

const MODE_DEFAULTS: Record<MatchModePreset, { baseXp: number; minutes: number }> = {
  QuickPlay: { baseXp: 1150, minutes: 9 },
  Competitive: { baseXp: 1650, minutes: 15 },
  Arcade: { baseXp: 950, minutes: 8 },
  Custom: { baseXp: 1200, minutes: 10 },
};

const PACE_LABELS: Record<PaceStatus, { label: string; variant: "success" | "warning" | "error" | "neutral" }> = {
  Complete: { label: "Complete", variant: "success" },
  GuaranteedByChallenges: { label: "Covered by Challenges", variant: "success" },
  OnPace: { label: "On Pace", variant: "success" },
  Tight: { label: "Tight Pace", variant: "warning" },
  Behind: { label: "Behind Pace", variant: "error" },
};

function clampInt(raw: string, min: number, max: number): number {
  const parsed = Number.parseInt(raw, 10);
  if (!Number.isFinite(parsed)) return min;
  return Math.max(min, Math.min(max, parsed));
}

function clampFloat(raw: string, min: number, max: number): number {
  const parsed = Number.parseFloat(raw);
  if (!Number.isFinite(parsed)) return min;
  return Math.max(min, Math.min(max, parsed));
}

export function BattlePassTab({ plan, onChangePlan }: BattlePassTabProps) {
  const [report, setReport] = useState<BattlePassReport | null>(null);
  const [calcError, setCalcError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    api
      .calculateBattlePass(plan)
      .then((res) => {
        if (!active) return;
        setReport(res);
        setCalcError(null);
      })
      .catch((err) => {
        if (!active) return;
        setCalcError(String(err));
      });
    return () => {
      active = false;
    };
  }, [plan]);

  const patch = (next: Partial<BattlePassPlan>) => {
    onChangePlan({ ...plan, ...next });
  };

  const applyMode = (mode: MatchModePreset) => {
    const preset = MODE_DEFAULTS[mode];
    patch({
      mode_preset: mode,
      base_match_xp: preset.baseXp,
      avg_match_minutes: preset.minutes,
    });
  };

  const availableLeftThisWeek = Math.max(
    0,
    plan.weeklies_available_this_week - plan.weeklies_completed_this_week,
  );
  const paceMeta = report ? PACE_LABELS[report.pace_status] : null;

  const xpRows: [string, number][] = report
    ? [
        ["Banked tier skips", report.xp.tier_skip_xp],
        ["Today remaining dailies (3,000 XP each)", report.xp.today_daily_xp],
        ["Future daily challenges", report.xp.future_daily_xp],
        ["First win of day bonus (500 XP/day)", report.xp.first_win_xp],
        ["Remaining weeklies this week (5,000 XP each)", report.xp.this_week_challenge_xp],
        ["Future weekly resets (5,000 XP each)", report.xp.future_week_challenge_xp],
        [
          `Weekly milestones (${report.xp.weekly_milestones_triggered} x 20,000 XP)`,
          report.xp.weekly_milestone_xp,
        ],
        ["Seasonal, event, and flat reward XP", report.xp.seasonal_and_event_xp],
      ]
    : [];

  return (
    <>
      {calcError && (
        <div className="ow-notice error" style={{ margin: 0 }}>
          <span>{calcError}</span>
        </div>
      )}

      {report && paceMeta && (
        <section className="ow-panel">
          <div className="ow-panel-header">
            <div style={{ display: "flex", alignItems: "baseline", gap: 14, flexWrap: "wrap" }}>
              <span className="ow-big-num">
                {report.games_needed_total.toLocaleString()} GAMES
              </span>
              <Badge label={paceMeta.label} variant={paceMeta.variant} />
              <span className="ow-mono ow-muted">
                Target Tier {plan.target_tier} / Projected Tier {report.projected_final_tier} (+
                {report.projected_final_tier_xp.toLocaleString()} XP) at{" "}
                {plan.planned_games_per_day.toFixed(1)} games/day
              </span>
            </div>
            <Button
              size="sm"
              variant="ghost"
              label="Reset defaults"
              onClick={() => onChangePlan(DEFAULT_BATTLE_PASS_PLAN)}
            />
          </div>

          <div className="ow-kpi-strip">
            <div className="ow-kpi-cell">
              <div className="ow-label">Required Pace</div>
              <div className="ow-stat-val">
                {report.games_per_day.toFixed(2)} /day | {report.games_per_week.toFixed(1)} /wk
              </div>
            </div>
            <div className="ow-kpi-cell">
              <div className="ow-label">Estimated Time</div>
              <div className="ow-stat-val">
                {report.estimated_hours_total.toFixed(1)} hrs ({Math.round(report.estimated_minutes_per_day)}{" "}
                min/day)
              </div>
            </div>
            <div className="ow-kpi-cell">
              <div className="ow-label">Effective Match XP</div>
              <div className="ow-stat-val">
                {Math.round(report.effective_xp_per_match).toLocaleString()} XP (
                {report.match_xp_multiplier.toFixed(2)}x)
              </div>
            </div>
            <div className="ow-kpi-cell">
              <div className="ow-label">
                {report.xp.surplus_xp > 0 ? "Challenge Surplus" : "Match XP Remaining"}
              </div>
              <div className="ow-stat-val">
                {report.xp.surplus_xp > 0
                  ? `+${report.xp.surplus_xp.toLocaleString()} XP`
                  : `${report.xp.match_xp_needed.toLocaleString()} XP`}
              </div>
            </div>
          </div>
        </section>
      )}

      <div className="ow-grid-2">
        <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
          <section className="ow-panel">
            <div className="ow-panel-header">
              <span className="ow-panel-title">Progress & Target</span>
              <div style={{ display: "flex", gap: 4 }}>
                {[80, 100, 150, 200].map((t) => (
                  <Button
                    key={t}
                    size="sm"
                    variant={plan.target_tier === t ? "primary" : "ghost"}
                    label={`T${t}`}
                    onClick={() => patch({ target_tier: t })}
                  />
                ))}
              </div>
            </div>
            <div className="ow-panel-body">
              <div className="ow-form-grid">
                <label className="ow-field">
                  <span className="ow-label">Current Tier (1 to 200)</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={1}
                    max={200}
                    value={plan.current_tier}
                    onChange={(e) => patch({ current_tier: clampInt(e.target.value, 1, 200) })}
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">XP Into Current Tier (0 to 9999)</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={9999}
                    step={250}
                    value={plan.current_tier_xp}
                    onChange={(e) => patch({ current_tier_xp: clampInt(e.target.value, 0, 9999) })}
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Target Tier (1 to 200)</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={1}
                    max={200}
                    value={plan.target_tier}
                    onChange={(e) => patch({ target_tier: clampInt(e.target.value, 1, 200) })}
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Days Left in Season</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={1}
                    max={120}
                    value={plan.days_remaining}
                    onChange={(e) => {
                      const days = clampInt(e.target.value, 1, 120);
                      patch({
                        days_remaining: days,
                        future_weekly_resets: Math.floor(Math.max(0, days - 1) / 7),
                      });
                    }}
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Banked Tier Skips</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={200}
                    value={plan.tier_skips}
                    onChange={(e) => patch({ tier_skips: clampInt(e.target.value, 0, 200) })}
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Your Planned Games / Day</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={50}
                    step={0.5}
                    value={plan.planned_games_per_day}
                    onChange={(e) =>
                      patch({ planned_games_per_day: clampFloat(e.target.value, 0, 50) })
                    }
                  />
                </label>
              </div>
            </div>
          </section>

          <section className="ow-panel">
            <div className="ow-panel-header">
              <span className="ow-panel-title">Dailies & Weeklies</span>
              <span className="ow-label">{availableLeftThisWeek} left this week</span>
            </div>
            <div className="ow-panel-body">
              <div className="ow-form-grid">
                <label className="ow-field">
                  <span className="ow-label">Dailies Done Today (0 to 3)</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={3}
                    value={plan.dailies_completed_today}
                    onChange={(e) =>
                      patch({ dailies_completed_today: clampInt(e.target.value, 0, 3) })
                    }
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Planned Dailies / Day (0 to 3)</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={3}
                    value={plan.planned_dailies_per_day}
                    onChange={(e) =>
                      patch({ planned_dailies_per_day: clampInt(e.target.value, 0, 3) })
                    }
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Weeklies Done This Week</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={plan.weeklies_available_this_week}
                    value={plan.weeklies_completed_this_week}
                    onChange={(e) => {
                      const done = clampInt(e.target.value, 0, plan.weeklies_available_this_week);
                      const maxLeft = Math.max(0, plan.weeklies_available_this_week - done);
                      patch({
                        weeklies_completed_this_week: done,
                        weeklies_planned_left_this_week: Math.min(
                          plan.weeklies_planned_left_this_week,
                          maxLeft,
                        ),
                      });
                    }}
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">
                    Planned Left This Week (max {availableLeftThisWeek})
                  </span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={availableLeftThisWeek}
                    value={plan.weeklies_planned_left_this_week}
                    onChange={(e) =>
                      patch({
                        weeklies_planned_left_this_week: clampInt(
                          e.target.value,
                          0,
                          availableLeftThisWeek,
                        ),
                      })
                    }
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Weekly Milestone Carry-Over (0 to 2)</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={2}
                    value={plan.weekly_milestone_progress}
                    onChange={(e) =>
                      patch({ weekly_milestone_progress: clampInt(e.target.value, 0, 2) })
                    }
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Future Weekly Resets</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={20}
                    value={plan.future_weekly_resets}
                    onChange={(e) => patch({ future_weekly_resets: clampInt(e.target.value, 0, 20) })}
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Weeklies / Future Week (0 to 11)</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={11}
                    value={plan.planned_weeklies_per_future_week}
                    onChange={(e) =>
                      patch({ planned_weeklies_per_future_week: clampInt(e.target.value, 0, 11) })
                    }
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Weeklies Pool Size</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={1}
                    max={20}
                    value={plan.weeklies_available_this_week}
                    onChange={(e) =>
                      patch({ weeklies_available_this_week: clampInt(e.target.value, 1, 20) })
                    }
                  />
                </label>
              </div>

              <div className="ow-switch-stack">
                <Switch
                  label="Include First Win of the Day (+500 XP/day)"
                  value={plan.include_first_win_daily}
                  onChange={(include_first_win_daily) => patch({ include_first_win_daily })}
                />
              </div>
            </div>
          </section>
        </div>

        <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
          <section className="ow-panel">
            <div className="ow-panel-header">
              <span className="ow-panel-title">Rewards & Flat Bonus XP</span>
              <span className="ow-label">Unmultiplied XP</span>
            </div>
            <div className="ow-panel-body">
              <div className="ow-form-grid">
                <label className="ow-field">
                  <span className="ow-label">Seasonal Challenges XP</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={500000}
                    step={1000}
                    value={plan.seasonal_challenges_xp}
                    onChange={(e) =>
                      patch({ seasonal_challenges_xp: clampInt(e.target.value, 0, 500000) })
                    }
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Event / Limited Challenges XP</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={500000}
                    step={1000}
                    value={plan.event_rewards_xp}
                    onChange={(e) => patch({ event_rewards_xp: clampInt(e.target.value, 0, 500000) })}
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Endorsement / Other Bonus XP</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={500000}
                    step={500}
                    value={plan.other_bonus_xp}
                    onChange={(e) => patch({ other_bonus_xp: clampInt(e.target.value, 0, 500000) })}
                  />
                </label>
              </div>
            </div>
          </section>

          <section className="ow-panel">
            <div className="ow-panel-header">
              <span className="ow-panel-title">Match XP & Stackable Multipliers</span>
              <div style={{ display: "flex", gap: 4 }}>
                {(["QuickPlay", "Competitive", "Arcade", "Custom"] as MatchModePreset[]).map((m) => (
                  <Button
                    key={m}
                    size="sm"
                    variant={plan.mode_preset === m ? "primary" : "ghost"}
                    label={m === "QuickPlay" ? "QP" : m === "Competitive" ? "Comp" : m}
                    onClick={() => applyMode(m)}
                  />
                ))}
              </div>
            </div>
            <div className="ow-panel-body">
              <div className="ow-form-grid">
                <label className="ow-field">
                  <span className="ow-label">Base Match XP</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={100}
                    max={5000}
                    step={50}
                    value={plan.base_match_xp}
                    onChange={(e) =>
                      patch({
                        mode_preset: "Custom",
                        base_match_xp: clampInt(e.target.value, 100, 5000),
                      })
                    }
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Avg Match Minutes</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={1}
                    max={60}
                    step={0.5}
                    value={plan.avg_match_minutes}
                    onChange={(e) =>
                      patch({
                        mode_preset: "Custom",
                        avg_match_minutes: clampFloat(e.target.value, 1, 60),
                      })
                    }
                  />
                </label>

                <label className="ow-field">
                  <span className="ow-label">Expected Win Rate (%)</span>
                  <input
                    className="ow-input"
                    type="number"
                    min={0}
                    max={100}
                    step={1}
                    value={plan.win_rate_pct}
                    onChange={(e) => patch({ win_rate_pct: clampFloat(e.target.value, 0, 100) })}
                  />
                </label>
              </div>

              <div className="ow-slider-row" style={{ marginTop: 12 }}>
                <span>Double XP Games Share</span>
                <input
                  type="range"
                  min={0}
                  max={100}
                  step={5}
                  value={plan.double_xp_share_pct}
                  onChange={(e) => patch({ double_xp_share_pct: Number(e.target.value) })}
                />
                <span className="ow-mono" style={{ textAlign: "right" }}>
                  {Math.round(plan.double_xp_share_pct)}%
                </span>
              </div>

              <div className="ow-switch-stack">
                <Switch
                  label="Premium Battle Pass (+20% match XP)"
                  value={plan.premium_bp_bonus}
                  onChange={(premium_bp_bonus) => patch({ premium_bp_bonus })}
                />
                <Switch
                  label="Group / Party Bonus (+20% match XP)"
                  value={plan.group_bonus}
                  onChange={(group_bonus) => patch({ group_bonus })}
                />
                <Switch
                  label="Xbox Game Pass Perk (+10% match XP)"
                  value={plan.game_pass_bonus}
                  onChange={(game_pass_bonus) => patch({ game_pass_bonus })}
                />
                <Switch
                  label="Consecutive Match Bonus (+100 XP/match)"
                  value={plan.consecutive_match_bonus}
                  onChange={(consecutive_match_bonus) => patch({ consecutive_match_bonus })}
                />
              </div>
            </div>
          </section>
        </div>
      </div>

      {report && (
        <div className="ow-grid-2">
          <section className="ow-panel">
            <div className="ow-panel-header">
              <span className="ow-panel-title">XP Source Ledger</span>
              <span className="ow-label">
                {report.xp.total_xp_needed.toLocaleString()} XP total needed
              </span>
            </div>
            <table className="ow-table">
              <thead>
                <tr>
                  <th>Source</th>
                  <th style={{ textAlign: "right" }}>XP</th>
                  <th style={{ textAlign: "right" }}>Tiers</th>
                </tr>
              </thead>
              <tbody>
                {xpRows.map(([label, xp]) => (
                  <tr key={label}>
                    <td>{label}</td>
                    <td className="ow-mono" style={{ textAlign: "right" }}>
                      {xp.toLocaleString()}
                    </td>
                    <td className="ow-mono ow-muted" style={{ textAlign: "right" }}>
                      {(xp / 10000).toFixed(2)}
                    </td>
                  </tr>
                ))}
                <tr>
                  <td>
                    <strong>Total Challenge & Reward XP</strong>
                  </td>
                  <td className="ow-pos" style={{ textAlign: "right" }}>
                    {report.xp.total_guaranteed_xp.toLocaleString()}
                  </td>
                  <td className="ow-mono" style={{ textAlign: "right", fontWeight: 600 }}>
                    {(report.xp.total_guaranteed_xp / 10000).toFixed(2)}
                  </td>
                </tr>
                <tr>
                  <td>
                    <strong>Remaining Match XP Needed</strong>
                  </td>
                  <td
                    className={report.xp.match_xp_needed === 0 ? "ow-pos" : "ow-mono"}
                    style={{ textAlign: "right", fontWeight: 600 }}
                  >
                    {report.xp.match_xp_needed.toLocaleString()}
                  </td>
                  <td className="ow-mono" style={{ textAlign: "right" }}>
                    {(report.xp.match_xp_needed / 10000).toFixed(2)}
                  </td>
                </tr>
              </tbody>
            </table>
          </section>

          <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
            <section className="ow-panel">
              <div className="ow-panel-header">
                <span className="ow-panel-title">What-If Scenarios</span>
                <span className="ow-label">Games saved vs current plan</span>
              </div>
              <table className="ow-table">
                <thead>
                  <tr>
                    <th>Adjustment</th>
                    <th style={{ textAlign: "right" }}>Games</th>
                    <th style={{ textAlign: "right" }}>Saved</th>
                    <th style={{ textAlign: "right" }}>Hours Saved</th>
                  </tr>
                </thead>
                <tbody>
                  {report.scenarios.map((sc) => (
                    <tr key={sc.id}>
                      <td>{sc.label}</td>
                      <td className="ow-mono" style={{ textAlign: "right" }}>
                        {sc.games_needed.toLocaleString()}
                      </td>
                      <td
                        className={sc.games_saved > 0 ? "ow-pos" : "ow-mono ow-muted"}
                        style={{ textAlign: "right" }}
                      >
                        {sc.games_saved > 0 ? `-${sc.games_saved}` : "0"}
                      </td>
                      <td
                        className={sc.hours_saved > 0.05 ? "ow-pos" : "ow-mono ow-muted"}
                        style={{ textAlign: "right" }}
                      >
                        {sc.hours_saved > 0.05 ? `-${sc.hours_saved.toFixed(1)}h` : "0.0h"}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </section>

            <section className="ow-panel">
              <div className="ow-panel-header">
                <span className="ow-panel-title">Milestone Roadmap</span>
                <span className="ow-label">Games & hours from current tier</span>
              </div>
              <table className="ow-table">
                <thead>
                  <tr>
                    <th>Checkpoint</th>
                    <th style={{ textAlign: "right" }}>Match XP</th>
                    <th style={{ textAlign: "right" }}>Games</th>
                    <th style={{ textAlign: "right" }}>Hours</th>
                  </tr>
                </thead>
                <tbody>
                  {report.milestones.map((m) => (
                    <tr key={m.tier}>
                      <td style={{ fontWeight: m.tier === plan.target_tier ? 700 : 400 }}>
                        {m.label}
                      </td>
                      <td className="ow-mono" style={{ textAlign: "right" }}>
                        {m.match_xp_needed.toLocaleString()}
                      </td>
                      <td className="ow-mono" style={{ textAlign: "right" }}>
                        {m.games_needed.toLocaleString()}
                      </td>
                      <td className="ow-mono ow-muted" style={{ textAlign: "right" }}>
                        {m.estimated_hours.toFixed(1)}h
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </section>
          </div>
        </div>
      )}
    </>
  );
}
