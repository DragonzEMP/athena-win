#![allow(dead_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsQuery {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LyricsSource {
    Lrclib,
    Lrc,
    Plain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricWord {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: Option<u64>,
    pub words: Option<Vec<LyricWord>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricTimeline {
    pub source: LyricsSource,
    pub has_word_sync: bool,
    pub lines: Vec<LyricLine>,
}

pub trait LyricsProvider: Send + Sync {
    fn fetch(&self, _query: &LyricsQuery) -> LyricTimeline {
        LyricTimeline {
            source: LyricsSource::Plain,
            has_word_sync: false,
            lines: vec![],
        }
    }
}

pub struct NullLyricsProvider;

impl LyricsProvider for NullLyricsProvider {
    fn fetch(&self, _query: &LyricsQuery) -> LyricTimeline {
        LyricTimeline {
            source: LyricsSource::Plain,
            has_word_sync: false,
            lines: vec![],
        }
    }
}