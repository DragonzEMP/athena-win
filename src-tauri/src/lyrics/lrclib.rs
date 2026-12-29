use reqwest::Client;
use serde::Deserialize;

use super::normalize::normalize_lookup;
use super::parse::parse_lrclib_record;
use super::{LyricTimeline, LyricsQuery, LyricsSource};

const USER_AGENT: &str = "Athena/0.1.0 (https://github.com/DragonzEMP/athena-win)";
const DURATION_MATCH_SLACK_S: u64 = 5;

pub struct LrclibClient {
    http: Client,
}

impl LrclibClient {
    pub fn new() -> Self {
        let http = Client::builder()
            .user_agent(USER_AGENT)
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { http }
    }

    pub async fn fetch(&self, query: &LyricsQuery) -> Option<LyricTimeline> {
        let (track_name, artist_name) = normalize_lookup(&query.title, &query.artist);
        if track_name.trim().is_empty() {
            return None;
        }
        let duration_s = query.duration_ms.and_then(|ms| {
            if ms == 0 {
                None
            } else {
                Some((ms / 1000).max(1))
            }
        });

        let from_search = self
            .fetch_search(&track_name, &artist_name, duration_s)
            .await;

        let from_get = self
            .fetch_get(&track_name, &artist_name, duration_s)
            .await;

        if from_get
            .as_ref()
            .is_some_and(timeline_has_synced_lyrics)
        {
            return from_get;
        }

        if from_search
            .as_ref()
            .is_some_and(timeline_has_synced_lyrics)
        {
            return from_search;
        }

        if from_get.as_ref().is_some_and(|t| !t.lines.is_empty()) {
            return from_get;
        }

        if from_search.as_ref().is_some_and(|t| !t.lines.is_empty()) {
            return from_search;
        }

        None
    }

    async fn fetch_get(
        &self,
        track_name: &str,
        artist_name: &str,
        duration_s: Option<u64>,
    ) -> Option<LyricTimeline> {
        let mut url = format!(
            "https://lrclib.net/api/get?track_name={}&artist_name={}",
            urlencoding::encode(track_name),
            urlencoding::encode(artist_name),
        );
        if let Some(d) = duration_s {
            url.push_str(&format!("&duration={d}"));
        }

        let resp = self.http.get(&url).send().await.ok()?;
        let status = resp.status();
        if status == reqwest::StatusCode::NOT_FOUND {
            return None;
        }
        if !status.is_success() {
            return None;
        }
        let text = resp.text().await.ok()?;
        let body: LrclibRecord = serde_json::from_str(&text).ok()?;
        record_to_timeline(body)
    }

    async fn fetch_search(
        &self,
        track_name: &str,
        artist_name: &str,
        duration_s: Option<u64>,
    ) -> Option<LyricTimeline> {
        let q = if artist_name.trim().is_empty() {
            track_name.to_string()
        } else {
            format!("{artist_name} {track_name}")
        };
        let url = format!(
            "https://lrclib.net/api/search?q={}",
            urlencoding::encode(q.trim()),
        );

        let resp = self.http.get(&url).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let text = resp.text().await.ok()?;
        let records: Vec<LrclibRecord> = serde_json::from_str(&text).ok()?;
        let best = pick_search_record(records, duration_s)?;
        record_to_timeline(best)
    }
}

fn record_to_timeline(body: LrclibRecord) -> Option<LyricTimeline> {
    let timeline = parse_lrclib_record(
        body.plain_lyrics,
        body.synced_lyrics,
        body.lyricsfile,
        body.has_word_sync,
    );
    if timeline.lines.is_empty() {
        None
    } else {
        Some(timeline)
    }
}

fn record_has_synced_body(record: &LrclibRecord) -> bool {
    record.has_word_sync
        || record
            .synced_lyrics
            .as_ref()
            .is_some_and(|s| !s.trim().is_empty())
}

fn timeline_has_synced_lyrics(timeline: &LyricTimeline) -> bool {
    timeline.has_word_sync || matches!(timeline.source, LyricsSource::Lrc)
}

fn pick_search_record(
    records: Vec<LrclibRecord>,
    duration_s: Option<u64>,
) -> Option<LrclibRecord> {
    if records.is_empty() {
        return None;
    }
    let synced: Vec<LrclibRecord> = records
        .iter()
        .filter(|r| record_has_synced_body(r))
        .cloned()
        .collect();
    if let Some(best) = pick_by_duration(synced, duration_s) {
        return Some(best);
    }
    let plain: Vec<LrclibRecord> = records
        .into_iter()
        .filter(|r| {
            r.plain_lyrics
                .as_ref()
                .is_some_and(|s| !s.trim().is_empty())
        })
        .collect();
    pick_by_duration(plain, duration_s)
}

fn pick_by_duration(candidates: Vec<LrclibRecord>, duration_s: Option<u64>) -> Option<LrclibRecord> {
    if candidates.is_empty() {
        return None;
    }
    if let Some(target) = duration_s {
        let within: Vec<_> = candidates
            .iter()
            .filter(|r| duration_close(r.duration, target))
            .collect();
        if let Some(best) = within.first() {
            return Some((*best).clone());
        }
    }
    candidates.into_iter().next()
}

fn duration_close(record_duration: Option<u64>, target_s: u64) -> bool {
    let Some(d) = record_duration else {
        return false;
    };
    d.abs_diff(target_s) <= DURATION_MATCH_SLACK_S
}

/// LRCLIB returns JSON numbers like `254.0`; plain `u64` serde rejects floats.
fn deserialize_duration_secs<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum FlexDuration {
        Int(u64),
        Float(f64),
    }
    let opt = Option::<FlexDuration>::deserialize(deserializer)?;
    Ok(opt.map(|d| match d {
        FlexDuration::Int(i) => i,
        FlexDuration::Float(f) => f.round() as u64,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct LrclibRecord {
    #[serde(default)]
    _id: Option<u64>,
    #[serde(rename = "trackName", default)]
    _track_name: Option<String>,
    #[serde(rename = "artistName", default)]
    _artist_name: Option<String>,
    #[serde(rename = "albumName", default)]
    _album_name: Option<String>,
    #[serde(rename = "hasWordSync", default)]
    has_word_sync: bool,
    #[serde(rename = "plainLyrics", default)]
    plain_lyrics: Option<String>,
    #[serde(rename = "syncedLyrics", default)]
    synced_lyrics: Option<String>,
    #[serde(default)]
    lyricsfile: Option<String>,
    #[serde(default, deserialize_with = "deserialize_duration_secs")]
    duration: Option<u64>,
}