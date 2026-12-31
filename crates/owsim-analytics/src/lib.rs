pub mod advisor;
pub mod error;
pub mod matchup;
pub mod perks;
pub mod tournament;

pub use advisor::{
    CompCandidateResult, CounterSwapRecommendation, FullCompOptimizationResult, SwapAdvisorRequest,
    optimize_full_comp, recommend_counter_swaps,
};
pub use error::AnalyticsError;
pub use matchup::{
    CrossRankPoint, HeroImpactScore, MatchupAnalysisRequest, MatchupAnalysisResult, MatchupVerdict,
    analyze_matchup,
};
pub use perks::{
    HeroPerkOptimization, PerkBuildScore, PerkHandbookEntry, PerkHandbookFilter,
    TeamPerkOptimizationResult, optimize_team_perks, search_perk_handbook,
};
pub use tournament::{
    MetaTournamentResult, TournamentCacheKey, TournamentStanding, run_meta_tournament,
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use owsim_domain::{
        Hero, HeroOverride, HeroPerkSelection, HeroRateEntry, MapInfo, OfficialDataset,
        OverrideSet, Perk, PerkDelta, PerkGuide, PerkTier, Queue, RankTier, Region, Role,
        TeamRoster, TelemetryBucketKey, TelemetryTable, default_hero_profile, official_map_catalog,
        synthesize_counter_matrix, synthesize_synergy_matrix,
    };
    use owsim_sim::{CalibrationBundle, CompiledEngine};

    use super::*;

    fn test_dataset() -> OfficialDataset {
        let roster = [
            (
                "winston",
                "Winston",
                Role::Tank,
                "initiator",
                50.4,
                7.0,
                15.2,
            ),
            (
                "reinhardt",
                "Reinhardt",
                Role::Tank,
                "stalwart",
                51.0,
                8.5,
                4.0,
            ),
            ("sigma", "Sigma", Role::Tank, "stalwart", 50.8, 6.2, 3.0),
            ("orisa", "Orisa", Role::Tank, "bruiser", 49.5, 9.0, 18.0),
            ("tracer", "Tracer", Role::Damage, "flanker", 51.2, 9.5, 19.0),
            ("genji", "Genji", Role::Damage, "flanker", 50.1, 8.8, 12.0),
            (
                "cassidy",
                "Cassidy",
                Role::Damage,
                "sharpshooter",
                48.8,
                13.0,
                6.0,
            ),
            ("mei", "Mei", Role::Damage, "specialist", 49.6, 5.2, 2.0),
            ("ashe", "Ashe", Role::Damage, "sharpshooter", 50.3, 9.0, 1.5),
            ("reaper", "Reaper", Role::Damage, "flanker", 50.5, 7.5, 2.5),
            ("ana", "Ana", Role::Support, "tactician", 49.2, 18.0, 16.5),
            (
                "brigitte",
                "Brigitte",
                Role::Support,
                "survivor",
                51.8,
                6.3,
                1.2,
            ),
            (
                "lucio",
                "Lúcio",
                Role::Support,
                "tactician",
                51.1,
                11.0,
                2.0,
            ),
            (
                "baptiste",
                "Baptiste",
                Role::Support,
                "tactician",
                49.6,
                7.5,
                0.5,
            ),
            ("kiriko", "Kiriko", Role::Support, "medic", 50.0, 14.0, 17.0),
        ];

        let mut heroes = Vec::new();
        let mut entries = BTreeMap::new();
        for (id, name, role, subrole, wr, pr, br) in roster {
            let profile = default_hero_profile(id, role, subrole);
            let perk = |tier: PerkTier, slot: u8, label: &str, bonus: f32| Perk {
                hero_id: id.to_string(),
                tier,
                slot,
                name: format!("{name} {label}"),
                icon_url: String::new(),
                description: format!("{label} perk for {name}"),
                is_meta: slot == 0,
                archetype: if slot == 0 { "Tempo" } else { "Counter" }.to_string(),
                delta: PerkDelta {
                    dps: [bonus, bonus, bonus * 0.5],
                    hps: if role == Role::Support { bonus } else { 0.0 },
                    ..Default::default()
                },
                granted_flags: Default::default(),
                guide: PerkGuide {
                    best_against: vec!["Dive".to_string()],
                    best_with: vec!["Rush".to_string()],
                    best_maps: vec!["King's Row".to_string()],
                    avoid_when: vec!["Poke".to_string()],
                    decision_rule: format!("Use {label}"),
                },
            };
            heroes.push(Hero {
                id: id.to_string(),
                name: name.to_string(),
                role,
                subrole: subrole.to_string(),
                portrait_url: String::new(),
                hero_page_url: String::new(),
                color: String::new(),
                playstyle_tags: profile.playstyle_tags,
                stats: profile.stats,
                flags: profile.flags,
                perks: [
                    perk(PerkTier::Minor, 0, "Minor Meta", 6.0),
                    perk(PerkTier::Minor, 1, "Minor Counter", 14.0),
                    perk(PerkTier::Major, 0, "Major Meta", 8.0),
                    perk(PerkTier::Major, 1, "Major Counter", 18.0),
                ],
            });
            entries.insert(
                id.to_string(),
                HeroRateEntry {
                    winrate: wr,
                    pickrate: pr,
                    banrate: br,
                },
            );
        }

        let counters = synthesize_counter_matrix(&heroes);
        let synergies = synthesize_synergy_matrix(&heroes);
        let map_spec = official_map_catalog()[0];
        let bucket =
            TelemetryBucketKey::normalized(Queue::Competitive, Region::Americas, RankTier::All);
        let mut telemetry = BTreeMap::new();
        telemetry.insert(bucket.key_string(), TelemetryTable { bucket, entries });

        OfficialDataset {
            synced_at_utc: "2026-12-30T00:00:00Z".to_string(),
            patch_version: "Integration Test".to_string(),
            patch_notes: Vec::new(),
            heroes,
            counters,
            synergies,
            maps: vec![MapInfo {
                id: map_spec.id.to_string(),
                name: map_spec.name.to_string(),
                mode: map_spec.mode,
                archetype_favor: map_spec.archetype_favor,
                hero_winrates: BTreeMap::new(),
            }],
            telemetry,
        }
    }

    #[test]
    fn matchup_swaps_comp_perks_handbook_and_overrides_work_end_to_end() {
        let dataset = test_dataset();
        let Ok(engine) = CompiledEngine::compile(
            &dataset,
            &OverrideSet::default(),
            CalibrationBundle::default(),
        ) else {
            panic!("engine compilation should succeed");
        };

        let team_a = TeamRoster {
            heroes: [
                "winston".to_string(),
                "tracer".to_string(),
                "genji".to_string(),
                "ana".to_string(),
                "brigitte".to_string(),
            ],
            perks: [HeroPerkSelection::default(); 5],
        };
        let team_b = TeamRoster {
            heroes: [
                "reinhardt".to_string(),
                "mei".to_string(),
                "cassidy".to_string(),
                "lucio".to_string(),
                "baptiste".to_string(),
            ],
            perks: [HeroPerkSelection::default(); 5],
        };
        let bucket =
            TelemetryBucketKey::normalized(Queue::Competitive, Region::Americas, RankTier::All);

        let Ok(analysis) = analyze_matchup(
            &dataset,
            &engine,
            &MatchupAnalysisRequest {
                team_a: team_a.clone(),
                team_b: team_b.clone(),
                map_id: "kings-row".to_string(),
                bucket,
                trials: 10_000,
            },
        ) else {
            panic!("matchup analysis should succeed");
        };
        assert_eq!(analysis.cross_rank_curve.len(), 8);
        assert_eq!(analysis.impact_a.len(), 5);
        assert_eq!(analysis.impact_b.len(), 5);

        // Locked tank slot 0 must not appear in recommendations.
        let Ok(swaps) = recommend_counter_swaps(
            &dataset,
            &engine,
            &SwapAdvisorRequest {
                team_a: team_a.clone(),
                team_b: team_b.clone(),
                map_id: "kings-row".to_string(),
                bucket,
                locked_slots: [true, false, false, false, false],
                banned_heroes: vec!["reaper".to_string()],
                auto_ban_top_4: false,
                trials: 8_000,
            },
        ) else {
            panic!("swap advisor should succeed");
        };
        assert!(!swaps.is_empty());
        assert!(
            swaps
                .iter()
                .all(|s| s.slot != 0 && s.to_hero_id != "reaper")
        );

        let Ok(full_opt) = optimize_full_comp(
            &dataset,
            &engine,
            &SwapAdvisorRequest {
                team_a: team_a.clone(),
                team_b: team_b.clone(),
                map_id: "kings-row".to_string(),
                bucket,
                locked_slots: [false; 5],
                banned_heroes: Vec::new(),
                auto_ban_top_4: true,
                trials: 12_000,
            },
        ) else {
            panic!("full comp optimization should succeed");
        };
        assert!(full_opt.best_counter.win_rate_a >= full_opt.worst_trap.win_rate_a);

        let Ok(perk_opt) = optimize_team_perks(
            &dataset,
            &engine,
            &team_a,
            &team_b,
            "kings-row",
            bucket,
            12_000,
        ) else {
            panic!("perk optimization should succeed");
        };
        assert_eq!(perk_opt.heroes.len(), 5);
        assert!(perk_opt.optimal_win_rate >= perk_opt.current_win_rate);

        let filtered = search_perk_handbook(
            &dataset,
            &PerkHandbookFilter {
                role: Some(Role::Support),
                query: "ana".to_string(),
            },
        );
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].hero_id, "ana");

        // Verify live what-if override measurably shifts Team A win rate upward.
        let mut overrides = OverrideSet::default();
        overrides.heroes.insert(
            "winston".to_string(),
            HeroOverride {
                damage_mult: Some(1.45),
                base_power: Some(1.25),
                ..Default::default()
            },
        );
        let Ok(buffed_engine) =
            CompiledEngine::compile(&dataset, &overrides, CalibrationBundle::default())
        else {
            panic!("buffed engine compilation should succeed");
        };
        let Ok(buffed) = analyze_matchup(
            &dataset,
            &buffed_engine,
            &MatchupAnalysisRequest {
                team_a,
                team_b,
                map_id: "kings-row".to_string(),
                bucket,
                trials: 10_000,
            },
        ) else {
            panic!("buffed matchup analysis should succeed");
        };
        assert!(buffed.telemetry.win_rate_a > analysis.telemetry.win_rate_a + 0.05);
    }
}
