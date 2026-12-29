//! Clean SMTC / YouTube metadata for LRCLIB lookup only (UI keeps raw strings).

const TITLE_NOISE_PHRASES: &[&str] = &[
    "(official music video)",
    "(official 4k music video)",
    "(official video)",
    "(lyrics)",
    "(lyric video)",
    "(audio)",
    "(official audio)",
    "(hd)",
    "(4k)",
    "(8k)",
    "(visualizer)",
    "(live)",
    "(live performance)",
    "(remastered)",
    "(remaster)",
];

pub fn normalize_lookup(raw_title: &str, raw_artist: &str) -> (String, String) {
    let mut title = clean_title(raw_title);
    let mut artist = clean_artist(raw_artist);

    if let Some((parsed_artist, parsed_title)) = split_artist_and_title(&title) {
        title = clean_title(&parsed_title);
        artist = clean_artist(&parsed_artist);
    }

    if artist.is_empty() && !raw_artist.trim().is_empty() {
        artist = clean_artist(raw_artist);
    }

    (title, artist)
}

fn clean_title(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    if s.is_empty() {
        return s;
    }
    s = strip_app_site_suffixes(&s);
    loop {
        let next = strip_title_noise_once(&s);
        if next == s {
            break;
        }
        s = next;
    }
    collapse_whitespace(&s)
}

const APP_SITE_SUFFIX_LABELS: &[&str] = &["lunaria"];

/// Strip trailing app/site labels (`| Lunaria`, `- Lunaria`) from browser/PWA SMTC titles.
fn strip_app_site_suffixes(s: &str) -> String {
    let mut buf = s.trim().to_string();
    loop {
        let next = strip_app_site_suffixes_once(&buf);
        if next == buf {
            break;
        }
        buf = next;
    }
    buf
}

fn strip_app_site_suffixes_once(s: &str) -> String {
    let trimmed = s.trim();
    for label in APP_SITE_SUFFIX_LABELS {
        for sep in [" | ", " - ", " – ", " — "] {
            let needle = format!("{sep}{label}");
            if let Some(idx) = find_insensitive_trailing(trimmed, &needle) {
                let left = trimmed[..idx].trim();
                if !left.is_empty() {
                    return left.to_string();
                }
            }
        }
    }
    trimmed.to_string()
}

fn find_insensitive_trailing(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let h = haystack.to_ascii_lowercase();
    let n = needle.to_ascii_lowercase();
    h.rfind(&n)
}

fn strip_title_noise_once(s: &str) -> String {
    let mut out = strip_case_insensitive_phrases(s, TITLE_NOISE_PHRASES);
    out = strip_trailing_group(&out, '(', ')');
    out = strip_trailing_group(&out, '[', ']');
    strip_case_insensitive_phrases(&out, TITLE_NOISE_PHRASES)
}

fn strip_trailing_group(s: &str, open: char, close: char) -> String {
    let s = s.trim();
    if !s.ends_with(close) {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut depth = 0;
    for i in (0..chars.len()).rev() {
        if chars[i] == close {
            depth += 1;
        } else if chars[i] == open {
            depth -= 1;
            if depth == 0 {
                let inner: String = chars[i + 1..chars.len() - 1].iter().collect();
                if should_strip_paren_group(inner.trim()) {
                    let prefix: String = chars[..i].iter().collect();
                    return prefix.trim().to_string();
                }
                return s.to_string();
            }
        }
    }
    s.to_string()
}

fn should_strip_paren_group(inner: &str) -> bool {
    let lower = inner.to_ascii_lowercase();
    if TITLE_NOISE_PHRASES
        .iter()
        .any(|p| lower == p.trim_matches(|c| c == '(' || c == ')'))
    {
        return true;
    }
    lower.starts_with("ft.")
        || lower.starts_with("feat.")
        || lower.starts_with("featuring ")
        || lower.starts_with("from ")
        || lower.contains("official")
            && (lower.contains("video") || lower.contains("audio") || lower.contains("music"))
}

fn strip_case_insensitive_phrases(s: &str, phrases: &[&str]) -> String {
    let mut buf = s.to_string();
    let mut changed = true;
    while changed {
        changed = false;
        for phrase in phrases {
            if let Some(idx) = find_insensitive(&buf, phrase) {
                buf = format!("{}{}", &buf[..idx], &buf[idx + phrase.len()..]);
                changed = true;
            }
        }
    }
    collapse_whitespace(&buf)
}

fn find_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    let h = haystack.to_ascii_lowercase();
    let n = needle.to_ascii_lowercase();
    h.find(&n)
}

fn split_artist_and_title(title: &str) -> Option<(String, String)> {
    for sep in [" — ", " – ", " - "] {
        if let Some((artist, track)) = title.split_once(sep) {
            let artist = artist.trim();
            let track = track.trim();
            if !artist.is_empty() && !track.is_empty() {
                return Some((artist.to_string(), track.to_string()));
            }
        }
    }
    None
}

fn clean_artist(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    if s.is_empty() {
        return s;
    }
    if let Some(stripped) = strip_suffix_case_insensitive(&s, " - topic") {
        s = stripped.to_string();
    }
    if let Some(stripped) = strip_suffix_case_insensitive(&s, "-topic") {
        s = stripped.trim().to_string();
    }
    for suffix in ["vevo", "official", "music"] {
        if let Some(stripped) = strip_suffix_case_insensitive(&s, suffix) {
            s = stripped.trim().to_string();
        }
    }
    collapse_whitespace(&s)
}

fn strip_suffix_case_insensitive<'a>(s: &'a str, suffix: &str) -> Option<&'a str> {
    if suffix.is_empty() || s.len() < suffix.len() {
        return None;
    }
    let split = s.len() - suffix.len();
    if s[split..].eq_ignore_ascii_case(suffix) {
        Some(s[..split].trim_end())
    } else {
        None
    }
}

fn collapse_whitespace(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(c);
            prev_space = false;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_artist_dash_title_and_strips_vevo() {
        let (track, artist) = normalize_lookup("Eminem - Not Afraid", "EminemVEVO");
        assert_eq!(artist, "Eminem");
        assert_eq!(track, "Not Afraid");
    }

    #[test]
    fn strips_official_music_video_suffix() {
        let (track, artist) = normalize_lookup(
            "Not Afraid (Official Music Video)",
            "EminemVEVO",
        );
        assert_eq!(artist, "Eminem");
        assert_eq!(track, "Not Afraid");
    }

    #[test]
    fn strips_topic_channel_suffix() {
        let (track, artist) = normalize_lookup("Song Title", "Some Artist - Topic");
        assert_eq!(artist, "Some Artist");
        assert_eq!(track, "Song Title");
    }

    #[test]
    fn leaves_simple_spotify_style_metadata() {
        let (track, artist) = normalize_lookup("Not Afraid", "Eminem");
        assert_eq!(artist, "Eminem");
        assert_eq!(track, "Not Afraid");
    }

    #[test]
    fn strips_lunaria_app_suffix_and_splits_artist() {
        let (track, artist) = normalize_lookup("Adele - Hello | Lunaria", "");
        assert_eq!(artist, "Adele");
        assert_eq!(track, "Hello");
    }
}