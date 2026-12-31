import { useState } from "react";
import { Button } from "@astryxdesign/core";
import type { Hero, HeroOverride, OverrideSet } from "../types";

interface BalanceTabProps {
  heroes: Hero[];
  overrides: OverrideSet;
  onChangeOverrides: (next: OverrideSet) => void;
}

export function BalanceTab({ heroes, overrides, onChangeOverrides }: BalanceTabProps) {
  const [selectedHeroId, setSelectedHeroId] = useState(heroes[0]?.id ?? "");
  const hero = heroes.find((h) => h.id === selectedHeroId) ?? heroes[0];
  const current: HeroOverride = hero ? overrides.heroes[hero.id] ?? {} : {};

  const updateField = (field: keyof HeroOverride, value: number) => {
    if (!hero) return;
    const nextHero: HeroOverride = { ...current, [field]: value };
    onChangeOverrides({
      heroes: { ...overrides.heroes, [hero.id]: nextHero },
    });
  };

  const removeHeroOverride = (heroId: string) => {
    const next = { ...overrides.heroes };
    delete next[heroId];
    onChangeOverrides({ heroes: next });
  };

  const activeEntries = Object.entries(overrides.heroes);

  return (
    <>
      <section className="ow-panel">
        <div className="ow-panel-header">
          <span className="ow-panel-title">Balance Override Editor</span>
          <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
            <select
              className="ow-select"
              aria-label="Hero to override"
              value={hero?.id ?? ""}
              onChange={(e) => setSelectedHeroId(e.target.value)}
            >
              {heroes.map((h) => (
                <option key={h.id} value={h.id}>
                  {h.name} ({h.role})
                </option>
              ))}
            </select>
            <Button
              size="sm"
              variant="destructive"
              label="Reset all"
              isDisabled={activeEntries.length === 0}
              onClick={() => onChangeOverrides({ heroes: {} })}
            />
          </div>
        </div>

        {hero && (
          <div className="ow-panel-body" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
            <div className="ow-slider-row">
              <span>Base HP (150 to 800)</span>
              <input
                type="range"
                min={150}
                max={800}
                step={5}
                value={current.base_hp ?? hero.stats.base_hp}
                onChange={(e) => updateField("base_hp", Number(e.target.value))}
              />
              <span className="ow-mono" style={{ textAlign: "right" }}>
                {Math.round(current.base_hp ?? hero.stats.base_hp)} HP
              </span>
            </div>

            <div className="ow-slider-row">
              <span>Base Armor (0 to 450)</span>
              <input
                type="range"
                min={0}
                max={450}
                step={5}
                value={current.base_armor ?? hero.stats.armor}
                onChange={(e) => updateField("base_armor", Number(e.target.value))}
              />
              <span className="ow-mono" style={{ textAlign: "right" }}>
                {Math.round(current.base_armor ?? hero.stats.armor)}
              </span>
            </div>

            <div className="ow-slider-row">
              <span>Damage Multiplier</span>
              <input
                type="range"
                min={0.6}
                max={1.5}
                step={0.02}
                value={current.damage_mult ?? 1.0}
                onChange={(e) => updateField("damage_mult", Number(e.target.value))}
              />
              <span className="ow-mono" style={{ textAlign: "right" }}>
                {Math.round((current.damage_mult ?? 1.0) * 100)}%
              </span>
            </div>

            <div className="ow-slider-row">
              <span>Healing Multiplier</span>
              <input
                type="range"
                min={0.6}
                max={1.5}
                step={0.02}
                value={current.healing_mult ?? 1.0}
                onChange={(e) => updateField("healing_mult", Number(e.target.value))}
              />
              <span className="ow-mono" style={{ textAlign: "right" }}>
                {Math.round((current.healing_mult ?? 1.0) * 100)}%
              </span>
            </div>

            <div className="ow-slider-row">
              <span>Ultimate Cost Mult</span>
              <input
                type="range"
                min={0.7}
                max={1.4}
                step={0.02}
                value={current.ult_cost_mult ?? 1.0}
                onChange={(e) => updateField("ult_cost_mult", Number(e.target.value))}
              />
              <span className="ow-mono" style={{ textAlign: "right" }}>
                {Math.round((current.ult_cost_mult ?? 1.0) * 100)}%
              </span>
            </div>

            <div className="ow-slider-row">
              <span>Base Power Rating</span>
              <input
                type="range"
                min={0.8}
                max={1.25}
                step={0.01}
                value={current.base_power ?? hero.stats.base_power}
                onChange={(e) => updateField("base_power", Number(e.target.value))}
              />
              <span className="ow-mono" style={{ textAlign: "right" }}>
                {(current.base_power ?? hero.stats.base_power).toFixed(2)}
              </span>
            </div>
          </div>
        )}
      </section>

      <section className="ow-panel">
        <div className="ow-panel-header">
          <span className="ow-panel-title">Active Overrides</span>
          <span className="ow-label">{activeEntries.length} modified</span>
        </div>
        {activeEntries.length === 0 ? (
          <div className="ow-panel-body">
            <span className="ow-muted">
              No custom overrides active. Running calibrated official Blizzard stats.
            </span>
          </div>
        ) : (
          <table className="ow-table">
            <thead>
              <tr>
                <th>Hero</th>
                <th>Overrides</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {activeEntries.map(([heroId, cfg]) => {
                const name = heroes.find((h) => h.id === heroId)?.name ?? heroId;
                const parts: string[] = [];
                if (cfg.base_hp != null) parts.push(`HP ${cfg.base_hp}`);
                if (cfg.base_armor != null) parts.push(`ARMOR ${cfg.base_armor}`);
                if (cfg.damage_mult != null) parts.push(`DMG ${Math.round(cfg.damage_mult * 100)}%`);
                if (cfg.healing_mult != null) parts.push(`HPS ${Math.round(cfg.healing_mult * 100)}%`);
                if (cfg.ult_cost_mult != null) {
                  parts.push(`ULT ${Math.round(cfg.ult_cost_mult * 100)}%`);
                }
                if (cfg.base_power != null) parts.push(`PWR ${cfg.base_power.toFixed(2)}`);

                return (
                  <tr key={heroId}>
                    <td style={{ fontWeight: 600 }}>{name}</td>
                    <td className="ow-mono">{parts.join(" / ")}</td>
                    <td style={{ textAlign: "right" }}>
                      <Button
                        size="sm"
                        variant="ghost"
                        label="Remove"
                        onClick={() => removeHeroOverride(heroId)}
                      />
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </section>
    </>
  );
}
