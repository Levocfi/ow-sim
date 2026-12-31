import { Badge, Button, Switch } from "@astryxdesign/core";
import type {
  CounterSwapRecommendation,
  FullCompOptimizationResult,
  Hero,
  TeamRoster,
} from "../types";
import { fmtDelta, fmtPct } from "../types";

interface SwapsTabProps {
  heroes: Hero[];
  bannedHeroes: string[];
  autoBanTop4: boolean;
  swaps: CounterSwapRecommendation[];
  compOpt: FullCompOptimizationResult | null;
  loadingSwaps: boolean;
  loadingComp: boolean;
  onToggleBan: (heroId: string) => void;
  onToggleAutoBanTop4: (enabled: boolean) => void;
  onRunSwaps: () => void;
  onRunFullOpt: () => void;
  onApplySwap: (rec: CounterSwapRecommendation) => void;
  onLoadComp: (roster: TeamRoster) => void;
}

export function SwapsTab({
  heroes,
  bannedHeroes,
  autoBanTop4,
  swaps,
  compOpt,
  loadingSwaps,
  loadingComp,
  onToggleBan,
  onToggleAutoBanTop4,
  onRunSwaps,
  onRunFullOpt,
  onApplySwap,
  onLoadComp,
}: SwapsTabProps) {
  const heroName = (id: string) => heroes.find((h) => h.id === id)?.name ?? id;

  return (
    <>
      <section className="ow-panel">
        <div className="ow-panel-header">
          <span className="ow-panel-title">Ban & Lock Constraints</span>
          <div style={{ display: "flex", gap: 8 }}>
            <Button
              size="sm"
              label="Rank swaps"
              variant="primary"
              isLoading={loadingSwaps}
              onClick={onRunSwaps}
            />
            <Button
              size="sm"
              label="Optimize full comp"
              variant="secondary"
              isLoading={loadingComp}
              onClick={onRunFullOpt}
            />
          </div>
        </div>
        <div className="ow-panel-body">
          <div style={{ display: "flex", alignItems: "center", gap: 16, flexWrap: "wrap" }}>
            <Switch
              label="Auto-ban top 4 banned heroes in active region/tier"
              value={autoBanTop4}
              onChange={onToggleAutoBanTop4}
            />
            <select
              className="ow-select"
              aria-label="Add manual hero ban"
              defaultValue=""
              onChange={(e) => {
                if (e.target.value) onToggleBan(e.target.value);
                e.target.value = "";
              }}
            >
              <option value="" disabled>
                Add manual ban
              </option>
              {heroes
                .filter((h) => !bannedHeroes.includes(h.id))
                .map((h) => (
                  <option key={h.id} value={h.id}>
                    {h.name} ({h.role})
                  </option>
                ))}
            </select>
          </div>

          {bannedHeroes.length > 0 && (
            <div style={{ display: "flex", flexWrap: "wrap", gap: 6, marginTop: 10 }}>
              {bannedHeroes.map((id) => (
                <Button
                  key={id}
                  size="sm"
                  variant="destructive"
                  label={`Remove ${heroName(id)}`}
                  onClick={() => onToggleBan(id)}
                />
              ))}
            </div>
          )}
        </div>
      </section>

      {compOpt && (
        <div className="ow-grid-2">
          {[
            { title: "Best Counter Comp", data: compOpt.best_counter, variant: "success" as const },
            { title: "Worst Trap Comp", data: compOpt.worst_trap, variant: "error" as const },
          ].map(({ title, data, variant }) => (
            <section key={title} className="ow-panel">
              <div className="ow-panel-header">
                <div>
                  <span className="ow-panel-title">{title}</span>
                  <span className="ow-label" style={{ marginLeft: 10 }}>
                    {data.archetype_label}
                  </span>
                </div>
                <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                  <Badge
                    label={`${fmtPct(data.win_rate_a)} (${fmtDelta(data.delta_vs_current)})`}
                    variant={variant}
                  />
                  {variant === "success" && (
                    <Button
                      size="sm"
                      variant="primary"
                      label="Load Team A"
                      onClick={() => onLoadComp(data.roster)}
                    />
                  )}
                </div>
              </div>
              <div className="ow-panel-body">
                <div className="ow-mono" style={{ fontSize: 12.5, fontWeight: 600 }}>
                  {data.roster.heroes.map(heroName).join(" / ")}
                </div>
                <ul className="ow-list" style={{ marginTop: 8 }}>
                  {data.highlights.map((note, idx) => (
                    <li key={idx}>{note}</li>
                  ))}
                </ul>
              </div>
            </section>
          ))}
        </div>
      )}

      <section className="ow-panel">
        <div className="ow-panel-header">
          <span className="ow-panel-title">Counter-Swap Ranking (CRN Paired)</span>
          <span className="ow-label">{swaps.length} candidates</span>
        </div>
        {swaps.length === 0 ? (
          <div className="ow-panel-body">
            <span className="ow-muted">
              Run Rank swaps to test every legal single-hero replacement across unlocked slots.
            </span>
          </div>
        ) : (
          <table className="ow-table">
            <thead>
              <tr>
                <th>Role</th>
                <th>Replacement</th>
                <th>Projected</th>
                <th>Delta</th>
                <th>Blizzard WR / PR / Ban</th>
                <th>Tactical Notes</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {swaps.map((rec) => (
                <tr key={`${rec.slot}-${rec.to_hero_id}`}>
                  <td>
                    <span className="ow-role-tag">{rec.role}</span>
                  </td>
                  <td>
                    <strong>
                      {rec.from_hero_name} to {rec.to_hero_name}
                    </strong>
                    {rec.ban_warning && (
                      <div style={{ marginTop: 4 }}>
                        <Badge label={rec.ban_warning} variant="warning" />
                      </div>
                    )}
                  </td>
                  <td className="ow-mono">{fmtPct(rec.projected_win_rate)}</td>
                  <td className={rec.delta_win_rate >= 0 ? "ow-pos" : "ow-neg"}>
                    {fmtDelta(rec.delta_win_rate)}
                  </td>
                  <td className="ow-mono">
                    {rec.live_win_rate.toFixed(1)}% / {rec.live_pick_rate.toFixed(1)}% /{" "}
                    {rec.live_ban_rate.toFixed(1)}%
                  </td>
                  <td>
                    <div>{rec.primary_reason}</div>
                    <div className="ow-muted">{rec.secondary_reason}</div>
                  </td>
                  <td>
                    <Button
                      size="sm"
                      variant="primary"
                      label="Apply"
                      onClick={() => onApplySwap(rec)}
                    />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </>
  );
}
