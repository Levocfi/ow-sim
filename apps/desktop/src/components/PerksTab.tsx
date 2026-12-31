import { useEffect, useState } from "react";
import { Badge, Button, TextInput } from "@astryxdesign/core";
import { api } from "../api";
import type {
  HeroPerkSelection,
  PerkHandbookEntry,
  Role,
  TeamPerkOptimizationResult,
} from "../types";
import { decodeFlagLabels, fmtDelta, fmtPct } from "../types";

interface PerksTabProps {
  perkOpt: TeamPerkOptimizationResult | null;
  loading: boolean;
  onRunOptimize: () => void;
  onEquipHeroPerks: (slot: number, selection: HeroPerkSelection) => void;
  onEquipAllOptimal: (
    perks: [
      HeroPerkSelection,
      HeroPerkSelection,
      HeroPerkSelection,
      HeroPerkSelection,
      HeroPerkSelection,
    ],
  ) => void;
  onResetAllMeta: () => void;
}

export function PerksTab({
  perkOpt,
  loading,
  onRunOptimize,
  onEquipHeroPerks,
  onEquipAllOptimal,
  onResetAllMeta,
}: PerksTabProps) {
  const [roleFilter, setRoleFilter] = useState<Role | null>(null);
  const [query, setQuery] = useState("");
  const [handbook, setHandbook] = useState<PerkHandbookEntry[]>([]);

  useEffect(() => {
    let active = true;
    api
      .searchPerkHandbook({ role: roleFilter, query })
      .then((entries) => {
        if (active) setHandbook(entries);
      })
      .catch(() => {
        if (active) setHandbook([]);
      });
    return () => {
      active = false;
    };
  }, [roleFilter, query]);

  return (
    <>
      <section className="ow-panel">
        <div className="ow-panel-header">
          <span className="ow-panel-title">Team Counter-Perk Optimizer (20 Builds CRN)</span>
          <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
            <Button
              size="sm"
              label="Optimize perks"
              variant="primary"
              isLoading={loading}
              onClick={onRunOptimize}
            />
            {perkOpt && (
              <Button
                size="sm"
                label="Equip all optimal"
                variant="secondary"
                onClick={() => onEquipAllOptimal(perkOpt.optimal_perks)}
              />
            )}
            <Button size="sm" label="Reset to meta" variant="ghost" onClick={onResetAllMeta} />
          </div>
        </div>

        {perkOpt ? (
          <div className="ow-kpi-strip">
            <div className="ow-kpi-cell">
              <div className="ow-label">Current Build</div>
              <div className="ow-stat-val">{fmtPct(perkOpt.current_win_rate)}</div>
            </div>
            <div className="ow-kpi-cell">
              <div className="ow-label">Optimal Counter Build</div>
              <div className="ow-stat-val">{fmtPct(perkOpt.optimal_win_rate)}</div>
            </div>
            <div className="ow-kpi-cell">
              <div className="ow-label">Team Perk Swing</div>
              <div
                className={`ow-stat-val ${perkOpt.total_perk_swing >= 0 ? "ow-pos" : "ow-neg"}`}
              >
                {fmtDelta(perkOpt.total_perk_swing)}
              </div>
            </div>
            <div className="ow-kpi-cell">
              <div className="ow-label">Counter Deviations / Time</div>
              <div className="ow-stat-val">
                {perkOpt.deviations_from_meta} / 5 ({perkOpt.elapsed_ms.toFixed(0)} ms)
              </div>
            </div>
          </div>
        ) : (
          <div className="ow-panel-body">
            <span className="ow-muted">
              Evaluates all 4 [Minor, Major] combinations per hero using CRN L1/L2/L3 teamfights.
            </span>
          </div>
        )}
      </section>

      {perkOpt && (
        <div className="ow-grid-2">
          {perkOpt.heroes.map((hero) => (
            <section key={hero.hero_id} className="ow-panel">
              <div className="ow-panel-header">
                <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                  <span className="ow-panel-title">{hero.hero_name}</span>
                  <Badge
                    label={hero.is_counter_build ? "Counter" : "Meta"}
                    variant={hero.is_counter_build ? "warning" : "neutral"}
                  />
                </div>
                <Button
                  size="sm"
                  variant="primary"
                  label="Equip optimal"
                  onClick={() => onEquipHeroPerks(hero.slot, hero.optimal)}
                />
              </div>

              <div className="ow-panel-body">
                <div className="ow-mono" style={{ fontSize: 12 }}>
                  L2 {hero.optimal_minor_name} ({fmtDelta(hero.minor_delta_wr)}) | L3{" "}
                  {hero.optimal_major_name} ({fmtDelta(hero.major_delta_wr)})
                </div>
                <div className="ow-muted" style={{ marginTop: 4 }}>
                  {hero.unlock_timing_note}
                </div>
                <ul className="ow-list" style={{ marginTop: 8 }}>
                  {hero.justification_bullets.map((b, i) => (
                    <li key={`j-${i}`}>{b}</li>
                  ))}
                  {hero.switch_triggers.map((t, i) => (
                    <li key={`s-${i}`}>{t}</li>
                  ))}
                </ul>
              </div>

              <table className="ow-table">
                <thead>
                  <tr>
                    <th>Build</th>
                    <th>WR</th>
                    <th>Delta</th>
                    <th />
                  </tr>
                </thead>
                <tbody>
                  {hero.ranked_builds.map((b, idx) => (
                    <tr key={idx}>
                      <td>
                        {b.minor_name} + {b.major_name}
                        {b.is_meta_default && (
                          <span className="ow-label" style={{ marginLeft: 8 }}>
                            META
                          </span>
                        )}
                      </td>
                      <td className="ow-mono">{fmtPct(b.win_rate_a)}</td>
                      <td className={b.delta_vs_current >= 0 ? "ow-pos" : "ow-neg"}>
                        {fmtDelta(b.delta_vs_current)}
                      </td>
                      <td>
                        <Button
                          size="sm"
                          variant="ghost"
                          label="Equip"
                          onClick={() => onEquipHeroPerks(hero.slot, b.selection)}
                        />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </section>
          ))}
        </div>
      )}

      <section className="ow-panel">
        <div className="ow-panel-header">
          <div>
            <span className="ow-panel-title">220-Perk Reference Compendium</span>
            <span className="ow-label" style={{ marginLeft: 10 }}>
              {handbook.length} heroes
            </span>
          </div>
          <div style={{ display: "flex", gap: 6, alignItems: "center", flexWrap: "wrap" }}>
            {([null, "Tank", "Damage", "Support"] as (Role | null)[]).map((r) => (
              <Button
                key={r ?? "All"}
                size="sm"
                variant={roleFilter === r ? "primary" : "ghost"}
                label={r ?? "All"}
                onClick={() => setRoleFilter(r)}
              />
            ))}
            <div style={{ width: 240 }}>
              <TextInput
                label="Filter perks"
                isLabelHidden
                placeholder="Filter hero, subrole, perk, tag"
                value={query}
                onChange={(val) => setQuery(val)}
              />
            </div>
          </div>
        </div>

        <div className="ow-panel-body" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
          {handbook.length === 0 ? (
            <span className="ow-muted">No heroes or perks match the active filter.</span>
          ) : (
            handbook.map((entry) => (
              <div
                key={entry.hero_id}
                style={{
                  border: "1px solid var(--rule)",
                  background: "var(--bg-canvas)",
                }}
              >
                <div
                  style={{
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    gap: 10,
                    padding: "8px 12px",
                    borderBottom: "1px solid var(--rule)",
                    background: "var(--bg-inset)",
                  }}
                >
                  <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                    {entry.portrait_url && (
                      <img className="ow-portrait" src={entry.portrait_url} alt={entry.hero_name} />
                    )}
                    <div>
                      <strong style={{ marginRight: 8 }}>{entry.hero_name}</strong>
                      <span className="ow-role-tag" style={{ marginRight: 6 }}>
                        {entry.role}
                      </span>
                      <span className="ow-label">{entry.subrole}</span>
                    </div>
                  </div>
                  <span className="ow-label">{entry.playstyle_tags.join(" / ")}</span>
                </div>

                <div className="ow-grid-2" style={{ gap: 0 }}>
                  {entry.perks.map((perk) => {
                    const granted = decodeFlagLabels(perk.granted_flags);
                    return (
                      <div
                        key={`${perk.tier}-${perk.slot}`}
                        style={{
                          padding: 12,
                          borderRight: "1px solid var(--rule)",
                          borderBottom: "1px solid var(--rule)",
                        }}
                      >
                        <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                          {perk.icon_url && (
                            <img
                              src={perk.icon_url}
                              alt={perk.name}
                              style={{ width: 24, height: 24, borderRadius: 2 }}
                            />
                          )}
                          <strong>{perk.name}</strong>
                          <span className="ow-role-tag">
                            {perk.tier === "Minor" ? "L2 Minor" : "L3 Major"}
                          </span>
                          <Badge
                            label={perk.is_meta ? "Meta" : "Counter"}
                            variant={perk.is_meta ? "neutral" : "warning"}
                          />
                          <span className="ow-label">{perk.archetype}</span>
                        </div>

                        <div style={{ fontSize: 12.5, marginTop: 6 }}>{perk.description}</div>

                        <div
                          className="ow-mono"
                          style={{ fontSize: 11, color: "var(--ink-muted)", marginTop: 6 }}
                        >
                          DPS {perk.delta.dps.map((v) => v.toFixed(1)).join("/")} | BURST{" "}
                          {perk.delta.burst.toFixed(1)} | HPS {perk.delta.hps.toFixed(1)} | MIT{" "}
                          {perk.delta.mitigation.toFixed(1)} | EFFHP {perk.delta.eff_hp.toFixed(1)}{" "}
                          | CD -{(perk.delta.cd_reduction * 100).toFixed(0)}%
                          {granted.length > 0 ? ` | FLAGS ${granted.join(", ")}` : ""}
                        </div>

                        <dl className="ow-dl">
                          <dt>Against</dt>
                          <dd>{perk.guide.best_against.join("; ")}</dd>
                          <dt>With</dt>
                          <dd>{perk.guide.best_with.join("; ")}</dd>
                          <dt>Maps</dt>
                          <dd>{perk.guide.best_maps.join("; ")}</dd>
                          <dt>Avoid</dt>
                          <dd>{perk.guide.avoid_when.join("; ")}</dd>
                          <dt>Rule</dt>
                          <dd>{perk.guide.decision_rule}</dd>
                        </dl>
                      </div>
                    );
                  })}
                </div>
              </div>
            ))
          )}
        </div>
      </section>
    </>
  );
}
