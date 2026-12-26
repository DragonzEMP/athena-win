use serde::Deserialize;

use super::{LyricLine, LyricTimeline, LyricWord, LyricsSource};

#[derive(Debug, Deserialize)]
struct LyricsFileDoc {
    lines: Option<Vec<LyricsFileLine>>,
    #[serde(default, rename = "plain")]
    _plain: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LyricsFileLine {
    text: Option<String>,
    start_ms: Option<u64>,
    end_ms: Option<u64>,
    words: Option<Vec<LyricsFileWord>>,
}

#[derive(Debug, Deserialize)]
struct LyricsFileWord {
    text: String,
    start_ms: u64,
    end_ms: Option<u64>,
}

pub fn parse_lrclib_record(
    plain: Option<String>,
    synced: Option<String>,
    lyricsfile: Option<String>,
    has_word_sync: bool,
) -> LyricTimeline {
    if has_word_sync {
        if let Some(yaml) = lyricsfile {
            if let Ok(doc) = serde_yaml::from_str::<LyricsFileDoc>(&yaml) {
                if let Some(lines) = doc.lines {
                    let parsed = lines
                        .into_iter()
                        .filter_map(|l| {
                            let text = l.text?.trim().to_string();
                            if text.is_empty() {
                                return None;
                            }
                            let start_ms = l.start_ms?;
                            let words = l.words.map(|ws| {
                                ws.into_iter()
                                    .map(|w| LyricWord {
                                        text: w.text,
                                        start_ms: w.start_ms,
                                        end_ms: w.end_ms,
                                    })
                                    .collect::<Vec<_>>()
                            });
                            Some(LyricLine {
                                text,
                                start_ms,
                                end_ms: l.end_ms,
                                words,
                            })
                        })
                        .collect::<Vec<_>>();
                    if !parsed.is_empty() {
                        return LyricTimeline {
                            source: LyricsSource::Lrclib,
                            has_word_sync: parsed.iter().any(|l| l.words.is_some()),
                            lines: parsed,
                        };
                    }
                }
            }
        }
    }
    if let Some(lrc) = synced {
        let lines = parse_lrc(&lrc);
        if !lines.is_empty() {
            return LyricTimeline {
                source: LyricsSource::Lrc,
                has_word_sync: false,
                lines,
            };
        }
    }
    if let Some(text) = plain {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return LyricTimeline {
                source: LyricsSource::Plain,
                has_word_sync: false,
                lines: vec![LyricLine {
                    text: trimmed.to_string(),
                    start_ms: 0,
                    end_ms: None,
                    words: None,
                }],
            };
        }
    }
    LyricTimeline {
        source: LyricsSource::Plain,
        has_word_sync: false,
        lines: vec![],
    }
}

fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for raw in lrc.lines() {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let mut rest = raw;
        let mut start_ms = None;
        while rest.starts_with('[') {
            if let Some(end) = rest.find(']') {
                let tag = &rest[1..end];
                rest = rest[end + 1..].trim_start();
                if let Some(ms) = parse_lrc_timestamp(tag) {
                    start_ms = Some(ms);
                }
            } else {
                break;
            }
        }
        if let Some(start_ms) = start_ms {
            let text = rest.trim();
            if !text.is_empty() {
                lines.push(LyricLine {
                    text: text.to_string(),
                    start_ms,
                    end_ms: None,
                    words: None,
                });
            }
        }
    }
    lines.sort_by_key(|l| l.start_ms);
    lines
}

#[cfg(test)]
mod tests {
    use super::parse_lrc;

    #[test]
    fn lrc_timestamps_ascend_including_mm_ss_without_fraction() {
        let lrc = "[00:12.00] First line\n[01:30] Second line\n[02:45.50] Third line\n";
        let lines = parse_lrc(lrc);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].start_ms, 12_000);
        assert_eq!(lines[1].start_ms, 90_000);
        assert_eq!(lines[2].start_ms, 165_500);
        assert!(lines.windows(2).all(|w| w[0].start_ms < w[1].start_ms));
    }
}

fn parse_lrc_timestamp(tag: &str) -> Option<u64> {
    let tag = tag.trim();
    let lower = tag.to_ascii_lowercase();
    if lower.starts_with("ar:")
        || lower.starts_with("ti:")
        || lower.starts_with("al:")
        || lower.starts_with("by:")
        || lower.starts_with("offset:")
    {
        return None;
    }

    let (min_sec, frac_ms) = match tag.split_once('.') {
        Some((left, frac)) => {
            let frac_digits: u64 = frac.parse().ok()?;
            let frac_ms = match frac.len() {
                1 => frac_digits * 100,
                2 => frac_digits * 10,
                _ => frac_digits,
            };
            (left, frac_ms)
        }
        None => (tag, 0),
    };
    let (mins, secs) = min_sec.split_once(':')?;
    let mins: u64 = mins.parse().ok()?;
    let secs: u64 = secs.parse().ok()?;
    Some(mins * 60_000 + secs * 1000 + frac_ms)
}