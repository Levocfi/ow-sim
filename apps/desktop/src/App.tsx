import { useEffect, useRef, useState } from "react";
import { Button, ProgressBar, Theme } from "@astryxdesign/core";
import { neutralTheme } from "@astryxdesign/theme-neutral";
import { api, isTauriRuntime } from "./api";
import { BalanceTab } from "./components/BalanceTab";
import { BattlePassTab } from "./components/BattlePassTab";
import { MatchupTab } from "./components/MatchupTab";
import { PerksTab } from "./components/PerksTab";
import { RosterPanel } from "./components/RosterPanel";
import { SwapsTab } from "./components/SwapsTab";
import { TournamentTab } from "./components/TournamentTab";
import type {
  BenchmarkResult,
  BootstrapState,
  CounterSwapRecommendation,
  FullCompOptimizationResult,
  HeroPerkSelection,
  MatchupAnalysisResult,
  MetaComp,
  MetaTournamentResult,
  Queue,
  RankTier,
  Region,
  SyncProgress,
  TeamPerkOptimizationResult,
  TeamRoster,
  WorkspaceState,
} from "./types";
import {
  ALL_REGIONS,
  ALL_TIERS,
  DEFAULT_BATTLE_PASS_PLAN,
  defaultMetaPerks,
  fmtPct,
} from "./types";

type ActiveTab = "matchup" | "swaps" | "perks" | "tournament" | "balance" | "battlepass";

export function App() {
  const [bootstrap, setBootstrap] = useState<BootstrapState | null>(null);
  const [tab, setTab] = useState<ActiveTab>("matchup");
  const [error, setError] = useState<string | null>(null);

  const [syncing, setSyncing] = useState(false);
  const [syncProgress, setSyncProgress] = useState<SyncProgress | null>(null);

  const [analysis, setAnalysis] = useState<MatchupAnalysisResult | null>(null);
  const [loadingAnalysis, setLoadingAnalysis] = useState(false);

  const [swaps, setSwaps] = useState<CounterSwapRecommendation[]>([]);
  const [loadingSwaps, setLoadingSwaps] = useState(false);
  const [compOpt, setCompOpt] = useState<FullCompOptimizationResult | null>(null);
  const [loadingComp, setLoadingComp] = useState(false);

  const [perkOpt, setPerkOpt] = useState<TeamPerkOptimizationResult | null>(null);
  const [loadingPerks, setLoadingPerks] = useState(false);

  const [tournament, setTournament] = useState<MetaTournamentResult | null>(null);
  const [loadingTournament, setLoadingTournament] = useState(false);

  const [benchmark, setBenchmark] = useState<BenchmarkResult | null>(null);
  const [loadingBench, setLoadingBench] = useState(false);

  const fileInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    api
      .getBootstrapState()
      .then((state) => setBootstrap(state))
      .catch((err) => setError(String(err)));

    const unlistenPromise = api.onSyncProgress((progress) => setSyncProgress(progress));
    return () => {
      unlistenPromise.then((fn) => fn()).catch(() => {});
    };
  }, []);

  const workspace = bootstrap?.workspace ?? null;
  const dataset = bootstrap?.dataset ?? null;
  const mode = workspace?.theme === "light" ? "light" : "dark";
  const isNative = isTauriRuntime();

  const persistWorkspace = async (next: WorkspaceState) => {
    setError(null);
    try {
      const updated = await api.saveWorkspace(next);
      setBootstrap(updated);
    } catch (err) {
      setError(String(err));
    }
  };

  const handleLiveSync = async () => {
    setSyncing(true);
    setError(null);
    setSyncProgress({
      stage: "init",
      completed: 0,
      total: 1,
      message: isNative
        ? "Connecting to overwatch.blizzard.com"
        : "Fetching hosted snapshot.json",
    });
    try {
      const updated = await api.syncBlizzardData();
      setBootstrap(updated);
      setAnalysis(null);
      setSwaps([]);
      setCompOpt(null);
      setPerkOpt(null);
      setTournament(null);
    } catch (err) {
      setError(String(err));
    } finally {
      setSyncing(false);
    }
  };

  const activeBucket = (ws: WorkspaceState) => ({
    queue: ws.queue,
    region: ws.region,
    tier: ws.queue === "QuickPlay" ? ("All" as RankTier) : ws.tier,
  });

  const handleAnalyze = async (wsOverride?: WorkspaceState) => {
    const ws = wsOverride ?? workspace;
    if (!ws || !bootstrap?.synced) return;
    setLoadingAnalysis(true);
    setError(null);
    try {
      const res = await api.analyzeMatchup({
        team_a: ws.team_a,
        team_b: ws.team_b,
        map_id: ws.map_id,
        bucket: activeBucket(ws),
        trials: ws.trials,
      });
      setAnalysis(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoadingAnalysis(false);
    }
  };

  const handleRecommendSwaps = async () => {
    if (!workspace || !bootstrap?.synced) return;
    setLoadingSwaps(true);
    setError(null);
    try {
      const res = await api.recommendSwaps({
        team_a: workspace.team_a,
        team_b: workspace.team_b,
        map_id: workspace.map_id,
        bucket: activeBucket(workspace),
        locked_slots: workspace.locked_slots,
        banned_heroes: workspace.banned_heroes,
        auto_ban_top_4: workspace.auto_ban_top_4,
        trials: Math.min(workspace.trials, 40_000),
      });
      setSwaps(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoadingSwaps(false);
    }
  };

  const handleOptimizeComp = async () => {
    if (!workspace || !bootstrap?.synced) return;
    setLoadingComp(true);
    setError(null);
    try {
      const res = await api.optimizeComp({
        team_a: workspace.team_a,
        team_b: workspace.team_b,
        map_id: workspace.map_id,
        bucket: activeBucket(workspace),
        locked_slots: workspace.locked_slots,
        banned_heroes: workspace.banned_heroes,
        auto_ban_top_4: workspace.auto_ban_top_4,
        trials: Math.min(workspace.trials, 50_000),
      });
      setCompOpt(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoadingComp(false);
    }
  };

  const handleOptimizePerks = async () => {
    if (!workspace || !bootstrap?.synced) return;
    setLoadingPerks(true);
    setError(null);
    try {
      const res = await api.optimizePerks({
        team_a: workspace.team_a,
        team_b: workspace.team_b,
        map_id: workspace.map_id,
        bucket: activeBucket(workspace),
        trials: Math.min(workspace.trials, 40_000),
      });
      setPerkOpt(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoadingPerks(false);
    }
  };

  const handleRunTournament = async (forceRecompute: boolean) => {
    if (!bootstrap?.synced) return;
    setLoadingTournament(true);
    setError(null);
    try {
      const res = await api.runTournament(forceRecompute, 10_000);
      setTournament(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoadingTournament(false);
    }
  };

  const handleBenchmark = async () => {
    if (!bootstrap?.synced) return;
    setLoadingBench(true);
    setError(null);
    try {
      const res = await api.runBenchmark(2_000_000);
      setBenchmark(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoadingBench(false);
    }
  };

  const handleExportSnapshot = async () => {
    try {
      const json = await api.exportSnapshotJson();
      const blob = new Blob([json], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `owsim-snapshot-${new Date().toISOString().slice(0, 10)}.json`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (err) {
      setError(String(err));
    }
  };

  const handleImportFile = async (file: File | undefined) => {
    if (!file) return;
    setError(null);
    try {
      const text = await file.text();
      const updated = await api.importSnapshotJson(text);
      setBootstrap(updated);
      setAnalysis(null);
    } catch (err) {
      setError(String(err));
    }
  };

  const applySwap = async (rec: CounterSwapRecommendation) => {
    if (!workspace) return;
    const nextHeroes = [...workspace.team_a.heroes] as TeamRoster["heroes"];
    const nextPerks = [...workspace.team_a.perks] as TeamRoster["perks"];
    nextHeroes[rec.slot] = rec.to_hero_id;
    nextPerks[rec.slot] = rec.default_perks;
    const nextWs: WorkspaceState = {
      ...workspace,
      team_a: { heroes: nextHeroes, perks: nextPerks },
    };
    await persistWorkspace(nextWs);
    await handleAnalyze(nextWs);
  };

  const loadMetaComp = async (side: "A" | "B", comp: MetaComp) => {
    if (!workspace || !dataset) return;
    const perks = comp.heroes.map((id) => {
      const h = dataset.heroes.find((hero) => hero.id === id);
      return h ? defaultMetaPerks(h) : { minor: 0, major: 0 };
    }) as TeamRoster["perks"];
    const roster: TeamRoster = { heroes: [...comp.heroes] as TeamRoster["heroes"], perks };
    const nextWs =
      side === "A" ? { ...workspace, team_a: roster } : { ...workspace, team_b: roster };
    await persistWorkspace(nextWs);
  };

  const progressPct =
    syncProgress && syncProgress.total > 0
      ? Math.round((syncProgress.completed / syncProgress.total) * 100)
      : 0;

  const overrideCount = workspace ? Object.keys(workspace.overrides.heroes).length : 0;

  return (
    <Theme theme={neutralTheme} mode={mode}>
      <div className={`ow-shell ${mode === "light" ? "ow-light" : ""}`}>
        <input
          ref={fileInputRef}
          type="file"
          accept=".json,application/json"
          style={{ display: "none" }}
          onChange={(e) => {
            handleImportFile(e.target.files?.[0]);
            e.target.value = "";
          }}
        />

        <header className="ow-topbar">
          <div className="ow-brand">
            <div className="ow-wordmark">
              OW<span>/</span>SIM
            </div>
            <div className="ow-meta-strip">
              <span>{isNative ? "NATIVE" : "WASM"}</span>
              {dataset ? (
                <>
                  <span>/</span>
                  <span>{dataset.heroes.length} HEROES</span>
                  <span>/</span>
                  <span>{dataset.maps.length} MAPS</span>
                  <span>/</span>
                  <span>MAE {(bootstrap?.calibration_avg_mae ?? 0).toFixed(2)}%</span>
                </>
              ) : (
                <>
                  <span>/</span>
                  <span>UNSYNCED</span>
                </>
              )}
            </div>
          </div>

          <div className="ow-controls">
            {workspace && dataset && (
              <>
                <select
                  className="ow-select"
                  aria-label="Queue"
                  value={workspace.queue}
                  onChange={(e) =>
                    persistWorkspace({
                      ...workspace,
                      queue: e.target.value as Queue,
                      tier: e.target.value === "QuickPlay" ? "All" : workspace.tier,
                    })
                  }
                >
                  <option value="Competitive">Competitive</option>
                  <option value="QuickPlay">Quick Play</option>
                </select>

                <select
                  className="ow-select"
                  aria-label="Region"
                  value={workspace.region}
                  onChange={(e) =>
                    persistWorkspace({ ...workspace, region: e.target.value as Region })
                  }
                >
                  {ALL_REGIONS.map((r) => (
                    <option key={r} value={r}>
                      {r}
                    </option>
                  ))}
                </select>

                <select
                  className="ow-select"
                  aria-label="Rank Tier"
                  disabled={workspace.queue === "QuickPlay"}
                  value={workspace.queue === "QuickPlay" ? "All" : workspace.tier}
                  onChange={(e) =>
                    persistWorkspace({ ...workspace, tier: e.target.value as RankTier })
                  }
                >
                  {ALL_TIERS.map((t) => (
                    <option key={t} value={t}>
                      {t}
                    </option>
                  ))}
                </select>

                <select
                  className="ow-select"
                  aria-label="Map"
                  value={workspace.map_id}
                  onChange={(e) => persistWorkspace({ ...workspace, map_id: e.target.value })}
                >
                  {dataset.maps.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.name} ({m.mode})
                    </option>
                  ))}
                </select>

                <select
                  className="ow-select ow-mono"
                  aria-label="Simulation Trials"
                  value={workspace.trials}
                  onChange={(e) =>
                    persistWorkspace({ ...workspace, trials: Number(e.target.value) })
                  }
                >
                  <option value={50000}>50,000</option>
                  <option value={100000}>100,000</option>
                  <option value={250000}>250,000</option>
                  <option value={500000}>500,000</option>
                  <option value={1000000}>1,000,000</option>
                </select>
              </>
            )}

            <Button
              size="sm"
              variant="primary"
              label={syncing ? "Syncing" : isNative ? "Sync Blizzard" : "Reload Snapshot"}
              isLoading={syncing}
              onClick={handleLiveSync}
            />
            <Button
              size="sm"
              variant="secondary"
              label="Bench 2M"
              isDisabled={!bootstrap?.synced}
              isLoading={loadingBench}
              onClick={handleBenchmark}
            />
            <Button
              size="sm"
              variant="ghost"
              label="Export"
              isDisabled={!bootstrap?.synced}
              onClick={handleExportSnapshot}
            />
            <Button
              size="sm"
              variant="ghost"
              label="Import"
              onClick={() => fileInputRef.current?.click()}
            />
            {workspace && (
              <Button
                size="sm"
                variant="ghost"
                label={mode === "dark" ? "Light" : "Dark"}
                onClick={() =>
                  persistWorkspace({
                    ...workspace,
                    theme: mode === "dark" ? "light" : "dark",
                  })
                }
              />
            )}
          </div>
        </header>

        {error && (
          <div className="ow-notice error">
            <span>{error}</span>
            <Button size="sm" variant="ghost" label="Close" onClick={() => setError(null)} />
          </div>
        )}

        {syncing && syncProgress && (
          <div className="ow-notice">
            <div style={{ flex: 1 }}>
              <ProgressBar
                label={`${syncProgress.stage.toUpperCase()} / ${syncProgress.message}`}
                value={progressPct}
                max={100}
                hasValueLabel
              />
            </div>
          </div>
        )}

        {benchmark && (
          <div className="ow-notice info">
            <div className="ow-mono" style={{ fontSize: 12 }}>
              BENCHMARK 2,000,000 MATCHES: {Math.round(benchmark.matches_per_sec).toLocaleString()}{" "}
              matches/s / {benchmark.elapsed_ms.toFixed(1)} ms / {benchmark.threads} threads / sample{" "}
              {fmtPct(benchmark.sample_win_rate)}
            </div>
            <Button size="sm" variant="ghost" label="Dismiss" onClick={() => setBenchmark(null)} />
          </div>
        )}

        {!bootstrap?.synced || !dataset || !workspace ? (
          <div className="ow-onboard">
            <section className="ow-panel">
              <div className="ow-panel-header">
                <span className="ow-panel-title">
                  {isNative ? "Initial Blizzard Sync" : "Load Calibrated Snapshot"}
                </span>
                <span className="ow-label">{isNative ? "overwatch.blizzard.com" : "snapshot.json"}</span>
              </div>
              <div className="ow-panel-body">
                <p style={{ margin: "0 0 14px", color: "var(--ink-secondary)" }}>
                  {isNative
                    ? "Fetch official patch notes, 55 heroes, 220 perks, 16 maps, and 30 Mode/Region/Tier telemetry shards from overwatch.blizzard.com. Results are calibrated and written to local disk cache."
                    : "Load the pre-calibrated snapshot built from official overwatch.blizzard.com data, or import a portable snapshot JSON file offline."}
                </p>
                <div style={{ display: "flex", gap: 8 }}>
                  <Button
                    label={isNative ? "Sync Blizzard Data" : "Load Hosted Snapshot"}
                    variant="primary"
                    isLoading={syncing}
                    onClick={handleLiveSync}
                  />
                  <Button
                    label="Import Snapshot JSON"
                    variant="secondary"
                    onClick={() => fileInputRef.current?.click()}
                  />
                </div>
              </div>
            </section>
          </div>
        ) : (
          <div className="ow-workbench">
            <aside className="ow-rail">
              <RosterPanel
                heroes={dataset.heroes}
                metaComps={bootstrap.meta_comps}
                teamA={workspace.team_a}
                teamB={workspace.team_b}
                lockedSlots={workspace.locked_slots}
                onChangeTeamA={(team_a) => persistWorkspace({ ...workspace, team_a })}
                onChangeTeamB={(team_b) => persistWorkspace({ ...workspace, team_b })}
                onToggleLock={(slot) => {
                  const locked_slots = [...workspace.locked_slots] as WorkspaceState["locked_slots"];
                  locked_slots[slot] = !locked_slots[slot];
                  persistWorkspace({ ...workspace, locked_slots });
                }}
                onSwapSides={() =>
                  persistWorkspace({
                    ...workspace,
                    team_a: workspace.team_b,
                    team_b: workspace.team_a,
                  })
                }
              />
            </aside>

            <section className="ow-workspace">
              <div className="ow-status-bar">
                <span>PATCH {dataset.patch_version}</span>
                <span>CACHE {bootstrap.cache_path}</span>
              </div>

              <nav className="ow-tabs" aria-label="Analysis Views">
                {(
                  [
                    ["matchup", "Matchup"],
                    ["swaps", "Swaps & Optimizer"],
                    ["perks", "Perks & Handbook"],
                    ["tournament", "Meta Tournament"],
                    ["balance", overrideCount > 0 ? `Balance Lab (${overrideCount})` : "Balance Lab"],
                    ["battlepass", "Battle Pass"],
                  ] as [ActiveTab, string][]
                ).map(([key, label]) => (
                  <button
                    key={key}
                    type="button"
                    className={`ow-tab ${tab === key ? "active" : ""}`}
                    onClick={() => setTab(key)}
                  >
                    {label}
                  </button>
                ))}
              </nav>

              <div className="ow-pane">
                {tab === "matchup" && (
                  <MatchupTab
                    analysis={analysis}
                    loading={loadingAnalysis}
                    onRun={() => handleAnalyze()}
                  />
                )}

                {tab === "swaps" && (
                  <SwapsTab
                    heroes={dataset.heroes}
                    bannedHeroes={workspace.banned_heroes}
                    autoBanTop4={workspace.auto_ban_top_4}
                    swaps={swaps}
                    compOpt={compOpt}
                    loadingSwaps={loadingSwaps}
                    loadingComp={loadingComp}
                    onToggleBan={(heroId) => {
                      const exists = workspace.banned_heroes.includes(heroId);
                      const banned_heroes = exists
                        ? workspace.banned_heroes.filter((id) => id !== heroId)
                        : [...workspace.banned_heroes, heroId];
                      persistWorkspace({ ...workspace, banned_heroes });
                    }}
                    onToggleAutoBanTop4={(auto_ban_top_4) =>
                      persistWorkspace({ ...workspace, auto_ban_top_4 })
                    }
                    onRunSwaps={handleRecommendSwaps}
                    onRunFullOpt={handleOptimizeComp}
                    onApplySwap={applySwap}
                    onLoadComp={(roster) => persistWorkspace({ ...workspace, team_a: roster })}
                  />
                )}

                {tab === "perks" && (
                  <PerksTab
                    perkOpt={perkOpt}
                    loading={loadingPerks}
                    onRunOptimize={handleOptimizePerks}
                    onEquipHeroPerks={(slot, selection) => {
                      const nextPerks = [...workspace.team_a.perks] as TeamRoster["perks"];
                      nextPerks[slot] = selection;
                      persistWorkspace({
                        ...workspace,
                        team_a: { ...workspace.team_a, perks: nextPerks },
                      });
                    }}
                    onEquipAllOptimal={(optimal_perks) =>
                      persistWorkspace({
                        ...workspace,
                        team_a: { ...workspace.team_a, perks: optimal_perks },
                      })
                    }
                    onResetAllMeta={() => {
                      const metaPerks = workspace.team_a.heroes.map((id) => {
                        const h = dataset.heroes.find((hero) => hero.id === id);
                        return h ? defaultMetaPerks(h) : { minor: 0, major: 0 };
                      }) as [
                        HeroPerkSelection,
                        HeroPerkSelection,
                        HeroPerkSelection,
                        HeroPerkSelection,
                        HeroPerkSelection,
                      ];
                      persistWorkspace({
                        ...workspace,
                        team_a: { ...workspace.team_a, perks: metaPerks },
                      });
                    }}
                  />
                )}

                {tab === "tournament" && (
                  <TournamentTab
                    result={tournament}
                    loading={loadingTournament}
                    onRun={handleRunTournament}
                    onLoadComp={loadMetaComp}
                  />
                )}

                {tab === "balance" && (
                  <BalanceTab
                    heroes={dataset.heroes}
                    overrides={workspace.overrides}
                    onChangeOverrides={(overrides) => persistWorkspace({ ...workspace, overrides })}
                  />
                )}

                {tab === "battlepass" && (
                  <BattlePassTab
                    plan={workspace.battle_pass ?? DEFAULT_BATTLE_PASS_PLAN}
                    onChangePlan={(battle_pass) => persistWorkspace({ ...workspace, battle_pass })}
                  />
                )}
              </div>
            </section>
          </div>
        )}
      </div>
    </Theme>
  );
}
