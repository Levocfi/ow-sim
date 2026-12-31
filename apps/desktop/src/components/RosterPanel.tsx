import { Button } from "@astryxdesign/core";
import type { Hero, HeroPerkSelection, MetaComp, Role, TeamRoster } from "../types";
import { SLOT_ROLES, defaultMetaPerks } from "../types";

interface RosterPanelProps {
  heroes: Hero[];
  metaComps: MetaComp[];
  teamA: TeamRoster;
  teamB: TeamRoster;
  lockedSlots: [boolean, boolean, boolean, boolean, boolean];
  onChangeTeamA: (next: TeamRoster) => void;
  onChangeTeamB: (next: TeamRoster) => void;
  onToggleLock: (slot: number) => void;
  onSwapSides: () => void;
}

const ROLE_SHORT: Record<Role, string> = {
  Tank: "TNK",
  Damage: "DPS",
  Support: "SUP",
};

function heroesForRole(heroes: Hero[], role: Role): Hero[] {
  return heroes.filter((h) => h.role === role);
}

function applyPreset(heroes: Hero[], comp: MetaComp): TeamRoster {
  const perks = comp.heroes.map((id) => {
    const hero = heroes.find((h) => h.id === id);
    return hero ? defaultMetaPerks(hero) : { minor: 0, major: 0 };
  }) as TeamRoster["perks"];
  return {
    heroes: [...comp.heroes] as TeamRoster["heroes"],
    perks,
  };
}

export function RosterPanel({
  heroes,
  metaComps,
  teamA,
  teamB,
  lockedSlots,
  onChangeTeamA,
  onChangeTeamB,
  onToggleLock,
  onSwapSides,
}: RosterPanelProps) {
  const renderTeam = (
    title: string,
    sideClass: "team-a" | "team-b",
    roster: TeamRoster,
    onChange: (next: TeamRoster) => void,
    showLocks: boolean,
  ) => (
    <div className="ow-team-block">
      <div className={`ow-team-head ${sideClass}`}>
        <span className="ow-panel-title">{title}</span>
        <select
          className="ow-select"
          aria-label={`${title} preset`}
          defaultValue=""
          onChange={(e) => {
            const comp = metaComps.find((c) => c.id === e.target.value);
            if (!comp) return;
            onChange(applyPreset(heroes, comp));
            e.target.value = "";
          }}
        >
          <option value="" disabled>
            Preset comp
          </option>
          {metaComps.map((comp) => (
            <option key={comp.id} value={comp.id}>
              {comp.name}
            </option>
          ))}
        </select>
      </div>

      <div>
        {SLOT_ROLES.map((role, slot) => {
          const heroId = roster.heroes[slot];
          const hero = heroes.find((h) => h.id === heroId);
          const pool = heroesForRole(heroes, role);
          const perkSel = roster.perks[slot];

          const setHero = (nextId: string) => {
            const nextHero = heroes.find((h) => h.id === nextId);
            if (!nextHero) return;
            const nextHeroes = [...roster.heroes] as TeamRoster["heroes"];
            const nextPerks = [...roster.perks] as TeamRoster["perks"];
            const dupIdx = nextHeroes.findIndex((id, i) => i !== slot && id === nextId);
            if (dupIdx !== -1) {
              nextHeroes[dupIdx] = nextHeroes[slot];
              nextPerks[dupIdx] = nextPerks[slot];
            }
            nextHeroes[slot] = nextId;
            nextPerks[slot] = defaultMetaPerks(nextHero);
            onChange({ heroes: nextHeroes, perks: nextPerks });
          };

          const setPerk = (patch: Partial<HeroPerkSelection>) => {
            const nextPerks = [...roster.perks] as TeamRoster["perks"];
            nextPerks[slot] = { ...nextPerks[slot], ...patch };
            onChange({ ...roster, perks: nextPerks });
          };

          return (
            <div key={slot} className="ow-slot-row">
              {hero?.portrait_url ? (
                <img className="ow-portrait" src={hero.portrait_url} alt={hero.name} />
              ) : (
                <div className="ow-portrait" />
              )}

              <div style={{ minWidth: 0 }}>
                <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                  <span className="ow-role-tag">{ROLE_SHORT[role]}</span>
                  <select
                    className="ow-select"
                    style={{ flex: 1, minWidth: 0 }}
                    aria-label={`${title} ${role} ${slot + 1}`}
                    value={heroId}
                    onChange={(e) => setHero(e.target.value)}
                  >
                    {pool.map((candidate) => (
                      <option key={candidate.id} value={candidate.id}>
                        {candidate.name}
                      </option>
                    ))}
                  </select>
                  {showLocks && (
                    <button
                      type="button"
                      className={`ow-lock-btn ${lockedSlots[slot] ? "locked" : ""}`}
                      onClick={() => onToggleLock(slot)}
                    >
                      {lockedSlots[slot] ? "LOCKED" : "LOCK"}
                    </button>
                  )}
                </div>

                {hero && (
                  <div className="ow-perk-grid">
                    {[0, 1].map((minorIdx) => (
                      <button
                        key={`m-${minorIdx}`}
                        type="button"
                        className={`ow-perk-btn ${perkSel.minor === minorIdx ? "active" : ""}`}
                        onClick={() => setPerk({ minor: minorIdx })}
                        title={`L2 Minor: ${hero.perks[minorIdx].name} - ${hero.perks[minorIdx].description}`}
                      >
                        L2 {hero.perks[minorIdx].name}
                      </button>
                    ))}
                    {[0, 1].map((majorIdx) => (
                      <button
                        key={`j-${majorIdx}`}
                        type="button"
                        className={`ow-perk-btn ${perkSel.major === majorIdx ? "active" : ""}`}
                        onClick={() => setPerk({ major: majorIdx })}
                        title={`L3 Major: ${hero.perks[2 + majorIdx].name} - ${hero.perks[2 + majorIdx].description}`}
                      >
                        L3 {hero.perks[2 + majorIdx].name}
                      </button>
                    ))}
                  </div>
                )}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );

  return (
    <>
      <div className="ow-rail-header">
        <span className="ow-label">5v5 Role Lock (1T / 2D / 2S)</span>
        <Button size="sm" variant="ghost" label="Swap sides" onClick={onSwapSides} />
      </div>
      {renderTeam("Team A (Yours)", "team-a", teamA, onChangeTeamA, true)}
      {renderTeam("Team B (Enemy)", "team-b", teamB, onChangeTeamB, false)}
    </>
  );
}
