use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use futures::{StreamExt, stream};
use owsim_domain::{
    Hero, HeroRateEntry, MapInfo, OfficialDataset, PatchNoteEntry, PerkTier, Queue, RankTier,
    Region, Role, TelemetryBucketKey, TelemetryTable, default_hero_profile, official_map_catalog,
    synthesize_counter_matrix, synthesize_synergy_matrix,
};
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

use crate::error::IngestError;
use crate::perk_analyzer::{RawOfficialPerk, analyze_hero_perks};

const BLIZZARD_ORIGIN: &str = "https://overwatch.blizzard.com";
const USER_AGENT: &str = "OW-SIM/0.1 (official-data-sync)";

/// Reports live progress during a Blizzard dataset sync.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncProgress {
    pub stage: String,
    pub completed: usize,
    pub total: usize,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct BlizzardRatesEnvelope {
    rates: BlizzardRatesPayload,
}

#[derive(Debug, Deserialize)]
struct BlizzardRatesPayload {
    rates: Vec<BlizzardHeroRateRow>,
}

#[derive(Debug, Deserialize)]
struct BlizzardHeroRateRow {
    id: String,
    cells: BlizzardRateCells,
    hero: BlizzardHeroMeta,
}

#[derive(Debug, Deserialize)]
struct BlizzardRateCells {
    name: String,
    #[serde(default)]
    winrate: f32,
    #[serde(default)]
    pickrate: f32,
    #[serde(default)]
    banrate: f32,
}

#[derive(Debug, Deserialize)]
struct BlizzardHeroMeta {
    #[serde(default)]
    color: String,
    name: String,
    #[serde(default)]
    portrait: String,
    #[serde(default)]
    subrole: String,
    role: String,
}

/// Fetches patch notes, hero roster, 30 telemetry shards, 16 map tables, and all hero perks from `overwatch.blizzard.com`.
pub async fn sync_official_dataset<F>(on_progress: F) -> Result<OfficialDataset, IngestError>
where
    F: Fn(SyncProgress) + Send + Sync + 'static,
{
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(25))
        .build()?;
    let progress = Arc::new(on_progress);

    progress(SyncProgress {
        stage: "patch_notes".to_string(),
        completed: 0,
        total: 1,
        message: "Fetching official Blizzard patch notes".to_string(),
    });
    let patch_notes = fetch_patch_notes(&client).await.unwrap_or_default();
    let patch_version = patch_notes
        .first()
        .map(|entry| format!("{} ({})", entry.title, entry.date))
        .unwrap_or_else(|| format!("Live Official Sync {}", Utc::now().format("%Y-%m-%d")));

    progress(SyncProgress {
        stage: "roster".to_string(),
        completed: 0,
        total: 1,
        message: "Fetching official 55-hero roster from overwatch.blizzard.com".to_string(),
    });
    let baseline_rows = fetch_rates_rows(
        &client,
        "all-maps",
        Queue::Competitive,
        Region::Americas,
        RankTier::All,
    )
    .await?;
    if baseline_rows.is_empty() {
        return Err(IngestError::EmptyRoster);
    }

    // Fetch all 30 official Mode x Region x Tier telemetry buckets concurrently.
    let buckets = TelemetryBucketKey::all_official_buckets();
    let total_buckets = buckets.len();
    let mut telemetry = BTreeMap::new();
    let bucket_results: Vec<(
        TelemetryBucketKey,
        Result<Vec<BlizzardHeroRateRow>, IngestError>,
    )> = stream::iter(buckets)
        .map(|bucket| {
            let client = client.clone();
            async move {
                let res = fetch_rates_rows(
                    &client,
                    "all-maps",
                    bucket.queue,
                    bucket.region,
                    bucket.tier,
                )
                .await;
                (bucket, res)
            }
        })
        .buffer_unordered(8)
        .enumerate()
        .map(|(idx, item)| {
            progress(SyncProgress {
                stage: "telemetry".to_string(),
                completed: idx + 1,
                total: total_buckets,
                message: format!("Synced telemetry shard {}/{total_buckets}", idx + 1),
            });
            item
        })
        .collect()
        .await;

    for (bucket, result) in bucket_results {
        let rows = result?;
        let mut entries = BTreeMap::new();
        for row in rows {
            entries.insert(
                row.id,
                HeroRateEntry {
                    winrate: row.cells.winrate,
                    pickrate: row.cells.pickrate,
                    banrate: row.cells.banrate,
                },
            );
        }
        telemetry.insert(bucket.key_string(), TelemetryTable { bucket, entries });
    }

    // Fetch per-hero win rates across all 16 official maps concurrently.
    let map_specs = official_map_catalog();
    let total_maps = map_specs.len();
    let map_results: Vec<_> = stream::iter(map_specs.iter().copied())
        .map(|spec| {
            let client = client.clone();
            async move {
                let rows = fetch_rates_rows(
                    &client,
                    spec.id,
                    Queue::Competitive,
                    Region::Americas,
                    RankTier::All,
                )
                .await;
                (spec, rows)
            }
        })
        .buffer_unordered(6)
        .enumerate()
        .map(|(idx, item)| {
            progress(SyncProgress {
                stage: "maps".to_string(),
                completed: idx + 1,
                total: total_maps,
                message: format!("Synced official map stats {}/{total_maps}", idx + 1),
            });
            item
        })
        .collect()
        .await;

    let mut maps = Vec::with_capacity(total_maps);
    for (spec, rows_res) in map_results {
        let mut hero_winrates = BTreeMap::new();
        if let Ok(rows) = rows_res {
            for row in rows {
                hero_winrates.insert(row.id, row.cells.winrate);
            }
        }
        maps.push(MapInfo {
            id: spec.id.to_string(),
            name: spec.name.to_string(),
            mode: spec.mode,
            archetype_favor: spec.archetype_favor,
            hero_winrates,
        });
    }
    maps.sort_by(|a, b| a.name.cmp(&b.name));

    // Fetch all 4 official perks from each hero's official Blizzard hero page.
    let total_heroes = baseline_rows.len();
    let perk_results: Vec<_> = stream::iter(baseline_rows)
        .map(|row| {
            let client = client.clone();
            async move {
                let raw_perks = fetch_hero_perks(&client, &row.id, &row.hero.name).await;
                (row, raw_perks)
            }
        })
        .buffer_unordered(8)
        .enumerate()
        .map(|(idx, item)| {
            progress(SyncProgress {
                stage: "perks".to_string(),
                completed: idx + 1,
                total: total_heroes,
                message: format!("Synced official hero perks {}/{total_heroes}", idx + 1),
            });
            item
        })
        .collect()
        .await;

    let mut heroes = Vec::with_capacity(total_heroes);
    for (row, raw_perks_res) in perk_results {
        let role = Role::from_blizzard_str(&row.hero.role).unwrap_or(Role::Damage);
        let profile = default_hero_profile(&row.id, role, &row.hero.subrole);
        let raw_perks = raw_perks_res?;
        let display_name = if row.hero.name.is_empty() {
            row.cells.name
        } else {
            row.hero.name
        };
        let perks = analyze_hero_perks(&row.id, &display_name, role, &profile.stats, &raw_perks);
        heroes.push(Hero {
            id: row.id.clone(),
            name: display_name,
            role,
            subrole: row.hero.subrole,
            portrait_url: row.hero.portrait,
            hero_page_url: format!("{BLIZZARD_ORIGIN}/en-us/heroes/{}/", row.id),
            color: row.hero.color,
            playstyle_tags: profile.playstyle_tags,
            stats: profile.stats,
            flags: profile.flags,
            perks,
        });
    }
    heroes.sort_by(|a, b| a.name.cmp(&b.name));

    let counters = synthesize_counter_matrix(&heroes);
    let synergies = synthesize_synergy_matrix(&heroes);

    Ok(OfficialDataset {
        synced_at_utc: Utc::now().to_rfc3339(),
        patch_version,
        patch_notes,
        heroes,
        counters,
        synergies,
        maps,
        telemetry,
    })
}

async fn fetch_rates_rows(
    client: &reqwest::Client,
    map_slug: &str,
    queue: Queue,
    region: Region,
    tier: RankTier,
) -> Result<Vec<BlizzardHeroRateRow>, IngestError> {
    let url = format!(
        "{BLIZZARD_ORIGIN}/en-us/rates/data/?input=PC&map={map_slug}&region={}&role=All&rq={}&tier={}",
        region.api_param(),
        queue.rq_param(),
        tier.api_param(),
    );
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|source| IngestError::Http {
            url: url.clone(),
            source,
        })?;
    let status = response.status();
    if !status.is_success() {
        return Err(IngestError::UnexpectedStatus {
            url,
            status: status.as_u16(),
        });
    }
    let body = response.text().await.map_err(|source| IngestError::Http {
        url: url.clone(),
        source,
    })?;
    let envelope: BlizzardRatesEnvelope =
        serde_json::from_str(&body).map_err(|source| IngestError::JsonParse { url, source })?;
    Ok(envelope.rates.rates)
}

async fn fetch_patch_notes(client: &reqwest::Client) -> Result<Vec<PatchNoteEntry>, IngestError> {
    let url = format!("{BLIZZARD_ORIGIN}/en-us/news/patch-notes/");
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|source| IngestError::Http {
            url: url.clone(),
            source,
        })?;
    let status = response.status();
    if !status.is_success() {
        return Err(IngestError::UnexpectedStatus {
            url,
            status: status.as_u16(),
        });
    }
    let html = response.text().await.map_err(|source| IngestError::Http {
        url: url.clone(),
        source,
    })?;
    Ok(parse_patch_notes_html(&html, &url))
}

async fn fetch_hero_perks(
    client: &reqwest::Client,
    hero_id: &str,
    hero_name: &str,
) -> Result<[RawOfficialPerk; 4], IngestError> {
    let url = format!("{BLIZZARD_ORIGIN}/en-us/heroes/{hero_id}/");
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|source| IngestError::Http {
            url: url.clone(),
            source,
        })?;
    let status = response.status();
    if !status.is_success() {
        return Err(IngestError::UnexpectedStatus {
            url,
            status: status.as_u16(),
        });
    }
    let html = response.text().await.map_err(|source| IngestError::Http {
        url: url.clone(),
        source,
    })?;
    parse_hero_perks_html(&html, &url, hero_name)
}

/// Parses patch titles and dates from official Blizzard patch notes HTML.
pub fn parse_patch_notes_html(html: &str, page_url: &str) -> Vec<PatchNoteEntry> {
    let document = Html::parse_document(html);
    let Ok(title_sel) = Selector::parse(".PatchNotes-patchTitle") else {
        return Vec::new();
    };
    let Ok(date_sel) = Selector::parse(".PatchNotes-date") else {
        return Vec::new();
    };

    let titles: Vec<String> = document
        .select(&title_sel)
        .map(|el| clean_text(&el.text().collect::<Vec<_>>().join(" ")))
        .collect();
    let dates: Vec<String> = document
        .select(&date_sel)
        .map(|el| clean_text(&el.text().collect::<Vec<_>>().join(" ")))
        .collect();

    titles
        .into_iter()
        .enumerate()
        .take(6)
        .map(|(idx, title)| PatchNoteEntry {
            title,
            date: dates.get(idx).cloned().unwrap_or_default(),
            url: page_url.to_string(),
        })
        .collect()
}

/// Parses the two Level 2 minor and two Level 3 major perks from official Blizzard hero page HTML.
pub fn parse_hero_perks_html(
    html: &str,
    page_url: &str,
    hero_name: &str,
) -> Result<[RawOfficialPerk; 4], IngestError> {
    let document = Html::parse_document(html);
    let detail_sel = Selector::parse("div.perk-details").map_err(|err| IngestError::HtmlParse {
        url: page_url.to_string(),
        message: err.to_string(),
    })?;
    let name_sel =
        Selector::parse("h3[slot='subheading'], h3").map_err(|err| IngestError::HtmlParse {
            url: page_url.to_string(),
            message: err.to_string(),
        })?;
    let desc_sel =
        Selector::parse("div[slot='description'], [slot='description']").map_err(|err| {
            IngestError::HtmlParse {
                url: page_url.to_string(),
                message: err.to_string(),
            }
        })?;
    let img_sel = Selector::parse("img").map_err(|err| IngestError::HtmlParse {
        url: page_url.to_string(),
        message: err.to_string(),
    })?;

    let mut minors = Vec::with_capacity(2);
    let mut majors = Vec::with_capacity(2);

    for node in document.select(&detail_sel) {
        let classes = node.value().attr("class").unwrap_or_default();
        let is_minor = classes.split_whitespace().any(|c| c == "minor");
        let is_major = classes.split_whitespace().any(|c| c == "major");
        if !is_minor && !is_major {
            continue;
        }
        let name = node
            .select(&name_sel)
            .next()
            .map(|el| clean_text(&el.text().collect::<Vec<_>>().join(" ")))
            .unwrap_or_default();
        let description = node
            .select(&desc_sel)
            .next()
            .map(|el| clean_text(&el.text().collect::<Vec<_>>().join(" ")))
            .unwrap_or_default();
        let icon_url = node
            .select(&img_sel)
            .next()
            .and_then(|el| el.value().attr("src"))
            .unwrap_or_default()
            .to_string();

        if name.is_empty() {
            continue;
        }

        if is_minor && minors.len() < 2 {
            let slot = minors.len() as u8;
            minors.push(RawOfficialPerk {
                tier: PerkTier::Minor,
                slot,
                name,
                icon_url,
                description,
            });
            continue;
        }
        if is_major && majors.len() < 2 {
            let slot = majors.len() as u8;
            majors.push(RawOfficialPerk {
                tier: PerkTier::Major,
                slot,
                name,
                icon_url,
                description,
            });
        }
    }

    if minors.len() != 2 || majors.len() != 2 {
        return Err(IngestError::HtmlParse {
            url: page_url.to_string(),
            message: format!(
                "expected 2 minor and 2 major perks for {hero_name}, found {} minor and {} major",
                minors.len(),
                majors.len()
            ),
        });
    }

    let m1 = minors.pop();
    let m0 = minors.pop();
    let j1 = majors.pop();
    let j0 = majors.pop();
    match (m0, m1, j0, j1) {
        (Some(a), Some(b), Some(c), Some(d)) => Ok([a, b, c, d]),
        _ => Err(IngestError::HtmlParse {
            url: page_url.to_string(),
            message: format!("incomplete perk set for {hero_name}"),
        }),
    }
}

fn clean_text(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_blizzard_hero_perk_markup() {
        let html = r#"
        <div class="perks">
          <div class="perk-details left minor 1">
            <div class="perk-icon perk-details-icon"><img alt="Local Anesthetic" src="https://d15f34w2p8l1cc.cloudfront.net/overwatch/1.png"/></div>
            <div class="perk-info"><blz-header><h3 slot="subheading">Local Anesthetic</h3><div slot="description">Sleep dart explodes on impact, slowing enemies and dealing 45 damage over 3 seconds.</div></blz-header></div>
          </div>
          <div class="perk-details right minor 2">
            <div class="perk-icon perk-details-icon"><img alt="Speed Serum" src="https://d15f34w2p8l1cc.cloudfront.net/overwatch/2.png"/></div>
            <div class="perk-info"><blz-header><h3 slot="subheading">Speed Serum</h3><div slot="description">Nano Boost grants a 25% movement speed boost to both Ana and her target.</div></blz-header></div>
          </div>
          <div class="perk-details left major 1">
            <div class="perk-icon perk-details-icon"><img alt="Biotic Bounce" src="https://d15f34w2p8l1cc.cloudfront.net/overwatch/3.png"/></div>
            <div class="perk-info"><blz-header><h3 slot="subheading">Biotic Bounce</h3><div slot="description">Biotic Grenade bounces once for a second detonation.</div></blz-header></div>
          </div>
          <div class="perk-details right major 2">
            <div class="perk-icon perk-details-icon"><img alt="Headhunter" src="https://d15f34w2p8l1cc.cloudfront.net/overwatch/4.png"/></div>
            <div class="perk-info"><blz-header><h3 slot="subheading">Headhunter</h3><div slot="description">Biotic Rifle can critically hit enemies.</div></blz-header></div>
          </div>
        </div>"#;

        let parsed = parse_hero_perks_html(
            html,
            "https://overwatch.blizzard.com/en-us/heroes/ana/",
            "Ana",
        );
        assert!(parsed.is_ok());
        if let Ok(perks) = parsed {
            assert_eq!(perks[0].name, "Local Anesthetic");
            assert_eq!(perks[0].tier, PerkTier::Minor);
            assert_eq!(perks[1].name, "Speed Serum");
            assert_eq!(perks[2].name, "Biotic Bounce");
            assert_eq!(perks[2].tier, PerkTier::Major);
            assert_eq!(perks[3].name, "Headhunter");
        }
    }

    #[test]
    fn parses_real_blizzard_patch_notes_markup() {
        let html = r#"
        <div class="PatchNotes-date">December 23, 2026</div>
        <h3 class="PatchNotes-patchTitle">Overwatch Retail Patch Notes – December 8, 2026 – Addendum</h3>
        <div class="PatchNotes-date">December 18, 2026</div>
        <h3 class="PatchNotes-patchTitle">Overwatch Retail Patch Notes – December 18, 2026</h3>
        "#;
        let entries = parse_patch_notes_html(
            html,
            "https://overwatch.blizzard.com/en-us/news/patch-notes/",
        );
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].date, "December 23, 2026");
        assert!(entries[0].title.contains("Addendum"));
    }
}
