import { Badge, Button } from "@astryxdesign/core";
import type { MatchupAnalysisResult } from "../types";
import { fmtPct } from "../types";

interface MatchupTabProps {
  analysis: MatchupAnalysisResult | null;
  loading: boolean;
  onRun: () => void;
}

export function MatchupTab({ analysis, loading, onRun }: MatchupTabProps) {
  if (!analysis) {
    return (
      <section className="ow-panel">
        <div className="ow-panel-header">
          <span className="ow-panel-title">5v5 Matchup Simulation</span>
          <Button label="Run simulation" variant="primary" isLoading={loading} onClick={onRun} />
        </div>
        <div className="ow-panel-body">
          <span className="ow-muted">
            Select rosters in the left rail and run the simulation to inspect win probability, 95%
            Wilson interval, phase telemetry, 8-factor attribution, and cross-rank scaling.
          </span>
        </div>
      </section>
    );
  }

  const {
    telemetry,
    verdict,
    attribution,
    profile_a,
    profile_b,
    impact_a,
    impact_b,
    cross_rank_curve,
  } = analysis;

  const verdictVariant =
    verdict === "Favored" ? "success" : verdict === "Countered" ? "error" : "warning";

  const factors: [string, number][] = [
    ["Hero counters", attribution.hero_counters],
    ["Team synergy", attribution.team_synergy],
    ["Map fit", attribution.map_fit],
    ["Archetype RPS", attribution.archetype_rps],
    ["Perk advantage", attribution.perk_advantage],
    ["Sustain & utility", attribution.sustain_utility],
    ["Cooldown cycling", attribution.cooldown_cycling],
    ["Range DPS & burst", attribution.range_dps_burst],
  ];

  const maxAbs = Math.max(1.5, ...factors.map(([, val]) => Math.abs(val)));

  return (
    <>
      <section className="ow-panel">
        <div className="ow-panel-header">
          <div style={{ display: "flex", alignItems: "baseline", gap: 14, flexWrap: "wrap" }}>
            <span className="ow-big-num">{fmtPct(telemetry.win_rate_a)}</span>
            <Badge label={verdict} variant={verdictVariant} />
            <span className="ow-mono ow-muted">
              95% CI [{fmtPct(telemetry.ci_low)}, {fmtPct(telemetry.ci_high)}] / Team B{" "}
              {fmtPct(1 - telemetry.win_rate_a)}
            </span>
          </div>
          <Button label="Run simulation" variant="primary" isLoading={loading} onClick={onRun} />
        </div>

        <div className="ow-kpi-strip">
          <div className="ow-kpi-cell">
            <div className="ow-label">Fight / Poke / Attrition</div>
            <div className="ow-stat-val">
              {fmtPct(telemetry.fight_win_rate_a, 1)} / {fmtPct(telemetry.poke_win_rate_a, 1)} /{" "}
              {fmtPct(telemetry.attrition_win_rate_a, 1)}
            </div>
          </div>
          <div className="ow-kpi-cell">
            <div className="ow-label">First Pick (A / B)</div>
            <div className="ow-stat-val">
              {fmtPct(telemetry.first_pick_rate_a, 1)} / {fmtPct(telemetry.first_pick_rate_b, 1)}
            </div>
          </div>
          <div className="ow-kpi-cell">
            <div className="ow-label">Ultimates / Match (A / B)</div>
            <div className="ow-stat-val">
              {telemetry.avg_ults_a.toFixed(2)} / {telemetry.avg_ults_b.toFixed(2)}
            </div>
          </div>
          <div className="ow-kpi-cell">
            <div className="ow-label">Throughput / Calibration</div>
            <div className="ow-stat-val">
              {Math.round(telemetry.matches_per_sec).toLocaleString()} /s (
              {telemetry.elapsed_ms.toFixed(0)} ms) / MAE {telemetry.calibration_mae.toFixed(2)}%
            </div>
          </div>
        </div>
      </section>

      <div className="ow-grid-2">
        <section className="ow-panel">
          <div className="ow-panel-header">
            <span className="ow-panel-title">8-Factor Attribution</span>
            <span className="ow-label">Team A edge</span>
          </div>
          <div className="ow-panel-body" style={{ display: "flex", flexDirection: "column", gap: 9 }}>
            {factors.map(([label, value]) => {
              const pctWidth = Math.min(50, (Math.abs(value) / maxAbs) * 50);
              const isPos = value >= 0;
              return (
                <div key={label} className="ow-bar-row">
                  <span>{label}</span>
                  <div className="ow-div-track">
                    <div className="ow-div-center" />
                    <div
                      style={{
                        position: "absolute",
                        top: 0,
                        bottom: 0,
                        left: isPos ? "50%" : `${50 - pctWidth}%`,
                        width: `${pctWidth}%`,
                        background: isPos ? "var(--pos)" : "var(--neg)",
                      }}
                    />
                  </div>
                  <span className={isPos ? "ow-pos" : "ow-neg"} style={{ textAlign: "right" }}>
                    {isPos ? "+" : ""}
                    {value.toFixed(2)}
                  </span>
                </div>
              );
            })}
          </div>
        </section>

        <section className="ow-panel">
          <div className="ow-panel-header">
            <span className="ow-panel-title">Cross-Rank Curve</span>
            <span className="ow-label">Bronze to Grandmaster</span>
          </div>
          <div className="ow-panel-body">
            <div className="ow-rank-bars">
              {cross_rank_curve.map((pt) => {
                const heightPct = Math.max(8, Math.min(100, (pt.win_rate_a - 0.3) * 250));
                const isFav = pt.win_rate_a >= 0.5;
                return (
                  <div key={pt.tier} className="ow-rank-col">
                    <span className="ow-mono" style={{ fontSize: 11 }}>
                      {fmtPct(pt.win_rate_a, 1)}
                    </span>
                    <div
                      style={{
                        width: "72%",
                        height: `${heightPct}%`,
                        background: isFav ? "var(--pos)" : "var(--neg)",
                      }}
                    />
                    <span className="ow-label">{pt.tier.slice(0, 3)}</span>
                  </div>
                );
              })}
            </div>
          </div>
        </section>
      </div>

      <div className="ow-grid-2">
        {[
          { title: "Team A Output & Impact", p: profile_a, impacts: impact_a },
          { title: "Team B Output & Impact", p: profile_b, impacts: impact_b },
        ].map(({ title, p, impacts }) => (
          <section key={title} className="ow-panel">
            <div className="ow-panel-header">
              <span className="ow-panel-title">{title}</span>
              <Badge label={p.label} variant="neutral" />
            </div>
            <div
              className="ow-mono"
              style={{
                padding: "8px 14px",
                borderBottom: "1px solid var(--rule)",
                fontSize: 11.5,
                color: "var(--ink-secondary)",
              }}
            >
              Dive {p.dive_pct.toFixed(0)}% / Brawl {p.brawl_pct.toFixed(0)}% / Poke{" "}
              {p.poke_pct.toFixed(0)}% | DPS {p.total_mid_dps.toFixed(0)} | HPS{" "}
              {p.total_hps.toFixed(0)} | MIT {p.total_mitigation.toFixed(0)}
            </div>
            <table className="ow-table">
              <thead>
                <tr>
                  <th>Hero</th>
                  <th>Net</th>
                  <th>Matchup Notes</th>
                </tr>
              </thead>
              <tbody>
                {impacts.map((hero) => (
                  <tr key={hero.hero_id}>
                    <td style={{ whiteSpace: "nowrap", fontWeight: 600 }}>{hero.hero_name}</td>
                    <td className={hero.net_score >= 0 ? "ow-pos" : "ow-neg"}>
                      {hero.net_score >= 0 ? "+" : ""}
                      {hero.net_score.toFixed(2)}
                    </td>
                    <td>
                      {hero.counter_notes.length === 0 && hero.synergy_notes.length === 0 ? (
                        <span className="ow-muted">Neutral pairwise profile</span>
                      ) : (
                        <ul className="ow-list">
                          {hero.counter_notes.map((n, i) => (
                            <li key={`c-${i}`}>{n}</li>
                          ))}
                          {hero.synergy_notes.map((n, i) => (
                            <li key={`s-${i}`}>{n}</li>
                          ))}
                        </ul>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>
        ))}
      </div>
    </>
  );
}
