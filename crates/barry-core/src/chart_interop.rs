//! Native iReal Pro (`irealb://` / `irealbook://`) and Impro-Visor (`.ls`) Chart Interop.
//!
//! Pure-Rust, zero-dependency codecs that unlock the entire iReal Pro playlist and
//! Impro-Visor open-source lead-sheet ecosystems directly inside `barry-core`, WASM, CLI, and Python:
//! - Exact self-inverse `obfusc50` chunk scrambler (`obfusc50(obfusc50(s)) == s`)
//! - Percent-decoding / encoding without external crates
//! - Multi-song `irealb://` / `irealbook://` playlist parser + round-trippable URL exporter
//! - Recursive S-expression Impro-Visor `.ls` leadsheet parser (chords + optional melody) + exporter

use amadeus_core::{Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline};

use crate::chart::{parse_custom_chart_text, CustomChart};
use crate::error::BarryError;

/// Magic sentinel prefix marking an `obfusc50`-scrambled iReal Pro chord body.
pub const IREAL_OBFUSC_PREFIX: &str = "1r34LbKcu7";

/// Exact self-inverse iReal Pro `obfusc50` scrambler (`obfusc50(obfusc50(s)) == s`).
///
/// While the remaining slice has strictly `> 50` characters (any trailing remainder of
/// `<= 50` characters is left untouched), take each 50-character chunk and swap indices
/// `0..5` with `49..45` (`c.swap(i, 49 - i)`) and `10..24` with `39..25` (`c.swap(i, 49 - i)`).
pub fn obfusc50(input: &str) -> String {
    let mut chars: Vec<char> = input.chars().collect();
    let mut offset = 0usize;
    while chars.len().saturating_sub(offset) > 50 {
        let chunk = &mut chars[offset..offset + 50];
        for i in 0..5 {
            chunk.swap(i, 49 - i);
        }
        for i in 10..24 {
            chunk.swap(i, 49 - i);
        }
        offset += 50;
    }
    chars.into_iter().collect()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Zero-dependency RFC 3986 percent-decoder (UTF-8 safe).
pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Zero-dependency RFC 3986 percent-encoder.
pub fn percent_encode(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() * 3 / 2);
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

fn map_ireal_style_to_groove(style: &str) -> &'static str {
    let s = style.to_ascii_lowercase();
    if s.contains("bossa") || s.contains("samba") || s.contains("latin") || s.contains("bolero") {
        "bossa"
    } else if s.contains("ballad") || s.contains("slow") {
        "ballad"
    } else if s.contains("funk") || s.contains("hip") || s.contains("rock") || s.contains("soul") {
        "boombap"
    } else {
        "swing"
    }
}

fn normalize_ireal_key(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "C major".into();
    }
    if let Some(root) = trimmed.strip_suffix('-') {
        format!("{} minor", root.trim())
    } else if trimmed.ends_with("min") || trimmed.ends_with('m') && !trimmed.ends_with("maj") {
        let root = trimmed
            .trim_end_matches("min")
            .trim_end_matches('m')
            .trim();
        format!("{root} minor")
    } else {
        format!("{trimmed} major")
    }
}

fn to_ireal_key(key_label: &str) -> String {
    let lower = key_label.to_ascii_lowercase();
    let root = key_label.split_whitespace().next().unwrap_or("C");
    if lower.contains("minor") || lower.ends_with('m') && !lower.contains("major") {
        format!("{root}-")
    } else {
        root.to_string()
    }
}

/// Convert an iReal Pro chord symbol (e.g. `C^7`, `D-7`, `A-7b5`, `Dh7`, `G7alt`, `Eo7`, `C-^7`, `G7#9#5`, `F/G`)
/// into a canonical chord symbol accepted by `barry::chart` & `amadeus_core::Chord`.
fn normalize_ireal_chord(raw: &str) -> Option<String> {
    let s = raw.trim().trim_matches(|c| matches!(c, '(' | ')' | '*' | ','));
    if s.is_empty() {
        return None;
    }
    let first = s.chars().next()?;
    if !matches!(first, 'A'..='G') {
        return None;
    }

    // Split optional slash bass
    let (body, bass) = if let Some(idx) = s.rfind('/') {
        let before = &s[..idx];
        let after = &s[idx + 1..];
        if before.ends_with('6') && after.starts_with('9') {
            (s, None)
        } else {
            (before, Some(after))
        }
    } else {
        (s, None)
    };

    let bytes = body.as_bytes();
    let mut root_end = 1usize;
    if bytes.len() > 1 && matches!(bytes[1], b'#' | b'b') {
        root_end = 2;
    }
    let root = &body[..root_end];
    let q = &body[root_end..];

    let norm_q: String = match q {
        "" => String::new(),
        "^" | "^7" | "^9" | "^13" | "maj" | "maj7" => "maj7".into(),
        "^7#11" | "^#11" | "maj7#11" | "2" => "maj7".into(),
        "6" | "69" | "6/9" => "6".into(),
        "-" | "-7" | "-9" | "-11" | "-13" | "m7" | "m9" | "m11" => "m7".into(),
        "-6" | "-69" | "m6" => "m6".into(),
        "-^" | "-^7" | "-^9" | "m^7" | "m(maj7)" | "mmaj7" => "m(maj7)".into(),
        "h" | "h7" | "h9" | "-7b5" | "m7b5" | "ø" | "ø7" => "m7b5".into(),
        "o" | "o7" | "dim" | "dim7" => "dim7".into(),
        "+" | "aug" => "aug".into(),
        "+7" | "7+" | "7#5" | "aug7" => "aug7".into(),
        "7alt" | "alt" | "7b9#5" | "7#9#5" | "7b9b5" | "7#9b5" | "7b9#9" | "7b9b13"
        | "7#9b13" | "7b13" => "7alt".into(),
        "7sus" | "7sus4" | "9sus" | "9sus4" | "13sus" | "13sus4" | "sus" | "sus4" => "7sus4".into(),
        "7b5" | "7#11" | "9#11" | "13#11" => "7b5".into(),
        "7" | "9" | "13" | "7b9" | "7#9" | "13b9" | "9b5" => "7".into(),
        other => {
            if other.starts_with("h7") || other.starts_with("-7b5") {
                "m7b5".into()
            } else if other.starts_with("-^") {
                "m(maj7)".into()
            } else if other.starts_with('-') {
                "m7".into()
            } else if other.starts_with('^') {
                "maj7".into()
            } else if other.starts_with('o') {
                "dim7".into()
            } else if other.starts_with("7alt") || other.contains("alt") {
                "7alt".into()
            } else if other.contains("sus") {
                "7sus4".into()
            } else if other.starts_with('+') {
                "aug7".into()
            } else if other.starts_with('7') || other.starts_with('9') || other.starts_with("13") {
                "7".into()
            } else {
                other.to_string()
            }
        }
    };

    let mut out = format!("{root}{norm_q}");
    if let Some(b) = bass {
        let bt = b.trim();
        if let Some(bf) = bt.chars().next() {
            if matches!(bf, 'A'..='G') {
                out.push('/');
                out.push_str(bt);
            }
        }
    }
    Some(out)
}

/// Convert a canonical chord symbol back into iReal Pro notation for export.
fn to_ireal_chord(sym: &str) -> String {
    let s = sym.trim();
    if s.is_empty() {
        return String::new();
    }
    let (body, bass) = if let Some(idx) = s.rfind('/') {
        let before = &s[..idx];
        let after = &s[idx + 1..];
        if before.ends_with('6') && after.starts_with('9') {
            (s, None)
        } else {
            (before, Some(after))
        }
    } else {
        (s, None)
    };
    let bytes = body.as_bytes();
    let mut root_end = 1usize;
    if bytes.len() > 1 && matches!(bytes[1], b'#' | b'b') {
        root_end = 2;
    }
    let root = &body[..root_end];
    let q = &body[root_end..];
    let iq = match q {
        "maj7" | "M7" => "^7",
        "maj9" => "^9",
        "m7b5" | "ø7" => "h7",
        "m7" => "-7",
        "m6" => "-6",
        "m" | "min" => "-",
        "m(maj7)" | "mmaj7" => "-^7",
        "dim7" | "dim" => "o7",
        "aug7" => "7#5",
        "7sus4" => "7sus",
        other => other,
    };
    let mut out = format!("{root}{iq}");
    if let Some(b) = bass {
        out.push('/');
        out.push_str(b);
    }
    out
}

/// Decode the chord-progression stream of a single iReal Pro song into `(beats_per_bar, section_bars)`.
fn parse_ireal_body(raw_body: &str) -> (i64, Vec<(String, Vec<String>)>) {
    // Expand iReal Pro's standard post-obfusc50 shorthand compressions
    let expanded = raw_body
        .replace("XyQ", "   ")
        .replace("Kcl", "| x ")
        .replace("LZ", " |");

    // Strip `<...>` inline annotations/comments
    let mut cleaned = String::with_capacity(expanded.len());
    let mut in_comment = false;
    for ch in expanded.chars() {
        if ch == '<' {
            in_comment = true;
            cleaned.push(' ');
        } else if ch == '>' {
            in_comment = false;
            cleaned.push(' ');
        } else if !in_comment {
            cleaned.push(ch);
        }
    }

    let chars: Vec<char> = cleaned.chars().collect();
    let n = chars.len();
    let mut i = 0usize;
    let mut beats_per_bar: i64 = 4;
    let mut current_section = String::from("A");
    let mut bars: Vec<(String, Vec<String>)> = Vec::new();
    let mut cur_bar: Vec<String> = Vec::new();
    let mut last_chord: Option<String> = None;

    let flush_bar = |cur_bar: &mut Vec<String>,
                     bars: &mut Vec<(String, Vec<String>)>,
                     sec: &str| {
        if !cur_bar.is_empty() {
            bars.push((sec.to_string(), std::mem::take(cur_bar)));
        }
    };

    while i < n {
        let ch = chars[i];
        match ch {
            ' ' | '\t' | '\n' | '\r' | ',' => {
                i += 1;
            }
            // Barlines & repeat delimiters
            '|' | '[' | ']' | '{' | '}' | 'Z' => {
                flush_bar(&mut cur_bar, &mut bars, &current_section);
                i += 1;
            }
            // Section markers: `*A`, `*B`, `*C`, `*D`, `*i`, `*V`
            '*' => {
                flush_bar(&mut cur_bar, &mut bars, &current_section);
                if i + 1 < n {
                    let code = chars[i + 1];
                    current_section = match code {
                        'i' => "Intro".into(),
                        'V' | 'v' => "Verse".into(),
                        c => c.to_ascii_uppercase().to_string(),
                    };
                    i += 2;
                } else {
                    i += 1;
                }
            }
            // Time signatures: `T44`, `T34`, `T54`, `T68`, `T128`
            'T' => {
                if i + 2 < n && chars[i + 1].is_ascii_digit() && chars[i + 2].is_ascii_digit() {
                    let num = chars[i + 1];
                    if i + 3 < n && chars[i + 3].is_ascii_digit() {
                        // e.g. T128 -> 4/4 feel
                        beats_per_bar = 4;
                        i += 4;
                    } else {
                        beats_per_bar = if num == '3' { 3 } else { 4 };
                        i += 3;
                    }
                } else {
                    i += 1;
                }
            }
            // Ending brackets: `N1`, `N2`, `N3`, `N0`
            'N' => {
                if i + 1 < n && chars[i + 1].is_ascii_digit() {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            // 1-bar repeat
            'x' => {
                if let Some((_, prev)) = bars.last().cloned() {
                    cur_bar.extend(prev);
                } else if let Some(ref lc) = last_chord {
                    cur_bar.push(lc.clone());
                }
                i += 1;
            }
            // 2-bar repeat
            'r' => {
                flush_bar(&mut cur_bar, &mut bars, &current_section);
                if bars.len() >= 2 {
                    let b1 = bars[bars.len() - 2].1.clone();
                    let b2 = bars[bars.len() - 1].1.clone();
                    bars.push((current_section.clone(), b1));
                    bars.push((current_section.clone(), b2));
                } else if let Some((_, prev)) = bars.last().cloned() {
                    bars.push((current_section.clone(), prev));
                }
                i += 1;
            }
            // No-chord (`n`) — sustain previous chord if available so Barry X-Ray stays valid
            'n' => {
                if let Some(ref lc) = last_chord {
                    cur_bar.push(lc.clone());
                }
                i += 1;
            }
            // Layout / formatting tokens (skip cleanly)
            'Y' | 's' | 'l' | 'Q' | 'S' | 'p' | 'W' | 'U' | 'f' => {
                i += 1;
            }
            // Alternate chord in parentheses `(Dm7)` — skip optional alternate chord annotation
            '(' => {
                i += 1;
                while i < n && chars[i] != ')' {
                    i += 1;
                }
                if i < n {
                    i += 1;
                }
            }
            // Chord symbol starting with A..G
            'A'..='G' => {
                let start = i;
                i += 1;
                while i < n {
                    let c = chars[i];
                    // Stop on whitespace, barlines, section/layout markers, or start of next chord
                    if matches!(
                        c,
                        ' ' | '\t' | '\n' | '\r' | ',' | '|' | '[' | ']' | '{' | '}' | 'Z' | '*'
                            | 'T' | 'N' | 'Y' | 'Q' | 'S' | 'p' | 'W' | 'U' | 'x' | 'r' | '('
                            | ')'
                    ) {
                        break;
                    }
                    // Stop if a new chord root begins (unless right after `/`, which is slash bass!)
                    if matches!(c, 'A'..='G') && chars[i - 1] != '/' {
                        break;
                    }
                    // `l` is only part of `alt` inside a chord; otherwise it's the iReal large-font marker!
                    if c == 'l' {
                        let is_alt =
                            i >= 1 && chars[i - 1] == 'a' && i + 1 < n && chars[i + 1] == 't';
                        if !is_alt {
                            break;
                        }
                    }
                    // `s` is only part of `sus` inside a chord; otherwise it's the iReal small-font marker!
                    if c == 's' {
                        let is_sus = (i + 2 < n && chars[i + 1] == 'u' && chars[i + 2] == 's')
                            || (i >= 2 && chars[i - 2] == 's' && chars[i - 1] == 'u');
                        if !is_sus {
                            break;
                        }
                    }
                    i += 1;
                }
                let raw_tok: String = chars[start..i].iter().collect();
                if let Some(norm) = normalize_ireal_chord(&raw_tok) {
                    last_chord = Some(norm.clone());
                    cur_bar.push(norm);
                }
            }
            _ => {
                i += 1;
            }
        }
    }
    flush_bar(&mut cur_bar, &mut bars, &current_section);
    (beats_per_bar, bars)
}

/// Parse an `irealb://` or legacy `irealbook://` URL (single song OR multi-song playlist)
/// into full [`CustomChart`] objects with complete Barry Harris Harmonic X-Ray!
pub fn parse_ireal_url(url: &str) -> Result<Vec<CustomChart>, BarryError> {
    let trimmed = url.trim();
    let payload = trimmed
        .strip_prefix("irealb://")
        .or_else(|| trimmed.strip_prefix("irealbook://"))
        .or_else(|| trimmed.strip_prefix("IREALB://"))
        .or_else(|| trimmed.strip_prefix("IREALBOOK://"))
        .ok_or_else(|| {
            BarryError::InvalidHalfStepRule(
                "expected `irealb://` or `irealbook://` URL prefix".into(),
            )
        })?;

    let decoded = percent_decode(payload);
    let mut charts = Vec::new();

    for raw_song in decoded.split("===") {
        let song_str = raw_song.trim();
        if song_str.is_empty() || !song_str.contains('=') {
            continue;
        }
        let fields: Vec<&str> = song_str.split('=').collect();
        if fields.len() < 5 {
            continue;
        }

        let title = if fields[0].trim().is_empty() {
            "iReal Chart".to_string()
        } else {
            fields[0].trim().to_string()
        };

        // Locate body field: either prefixed with `1r34LbKcu7` (modern obfusc50) or raw body field
        let (body_idx, body_decoded) = if let Some((idx, f)) = fields
            .iter()
            .enumerate()
            .find(|(_, f)| f.starts_with(IREAL_OBFUSC_PREFIX))
        {
            let scrambled = &f[IREAL_OBFUSC_PREFIX.len()..];
            (idx, obfusc50(scrambled))
        } else {
            // Legacy `irealbook://` format: `title=composer=style=key=n=body` (index 5, or 6 if field 2 is empty)
            let idx = if fields.len() > 6 && fields[2].trim().is_empty() {
                6
            } else if fields.len() > 5 {
                5
            } else {
                fields.len() - 1
            };
            (idx, fields[idx].to_string())
        };

        // Extract style & key (handling modern empty field[2] `title=composer==style=key=n=body`)
        let (style_raw, key_raw) = if fields.len() > 5 && fields[2].trim().is_empty() {
            (fields.get(3).copied().unwrap_or("Swing"), fields.get(4).copied().unwrap_or("C"))
        } else {
            (fields.get(2).copied().unwrap_or("Swing"), fields.get(3).copied().unwrap_or("C"))
        };

        // Optional BPM stored in fields after body (modern iReal puts `compStyle=bpm=repeats`)
        let mut bpm = 140.0_f64;
        for f in fields.iter().skip(body_idx + 1) {
            if let Ok(v) = f.trim().parse::<f64>() {
                if (45.0..=260.0).contains(&v) {
                    bpm = v;
                    break;
                }
            }
        }

        let (beats_per_bar, bars) = parse_ireal_body(&body_decoded);
        if bars.is_empty() {
            continue;
        }

        let key_label = normalize_ireal_key(key_raw);
        let groove = map_ireal_style_to_groove(style_raw);
        let time_sig = if beats_per_bar == 3 { "3/4" } else { "4/4" };

        let mut text = format!(
            "title: {title}\nkey: {key_label}\nbpm: {:.0}\ngroove: {groove}\ntime: {time_sig}\n\n",
            bpm
        );
        let mut active_sec = String::new();
        for (idx, (sec, chords)) in bars.iter().enumerate() {
            if *sec != active_sec {
                if idx > 0 {
                    text.push('\n');
                }
                text.push_str(&format!("[{sec}] "));
                active_sec = sec.clone();
            }
            text.push_str("| ");
            text.push_str(&chords.join(" "));
            text.push(' ');
            if (idx + 1) % 4 == 0 {
                text.push_str("|\n");
            }
        }
        if !text.ends_with('\n') {
            text.push_str("|\n");
        }

        let chart = parse_custom_chart_text(&text)?;
        charts.push(chart);
    }

    if charts.is_empty() {
        return Err(BarryError::InvalidHalfStepRule(
            "could not decode any valid songs from iReal Pro URL".into(),
        ));
    }
    Ok(charts)
}

/// Encode any [`CustomChart`] into a valid, shareable `irealb://` URL (with `1r34LbKcu7` + `obfusc50`
/// + RFC 3986 percent-encoding) that round-trips identically through [`parse_ireal_url`].
pub fn export_ireal_url(chart: &CustomChart, composer: &str) -> String {
    let mut grouped: Vec<(String, Vec<String>)> = Vec::with_capacity(chart.total_bars);
    for bar_idx in 0..chart.total_bars {
        let sec = chart
            .section_by_bar
            .get(bar_idx)
            .cloned()
            .unwrap_or_else(|| "A".into());
        let chords: Vec<String> = chart
            .bars
            .iter()
            .filter(|b| b.bar_index == bar_idx)
            .map(|b| to_ireal_chord(&b.chord_symbol))
            .collect();
        if !chords.is_empty() {
            grouped.push((sec, chords));
        }
    }

    // Detect 3/4 vs 4/4 from first bar duration
    let first_bar_beats: f64 = chart
        .bars
        .iter()
        .filter(|b| b.bar_index == 0)
        .map(|b| b.duration_beats)
        .sum();
    let time_tok = if (first_bar_beats - 3.0).abs() < 0.1 {
        "T34"
    } else {
        "T44"
    };

    let mut body = String::new();
    let mut prev_sec = String::new();
    for (idx, (sec, chords)) in grouped.iter().enumerate() {
        if *sec != prev_sec {
            let code = sec
                .chars()
                .next()
                .unwrap_or('A')
                .to_ascii_uppercase();
            if idx == 0 {
                body.push_str(&format!("*{code}[{time_tok}"));
            } else {
                body.push_str(&format!("*{code}|"));
            }
            prev_sec = sec.clone();
        } else if idx > 0 {
            body.push('|');
        }
        body.push_str(&chords.join(" "));
        body.push(' ');
    }
    body.push('Z');

    let scrambled = format!("{IREAL_OBFUSC_PREFIX}{}", obfusc50(&body));
    let style = match chart.suggested_comp_style.as_str() {
        "bossa" => "Bossa Nova",
        "ballad" => "Ballad",
        "boombap" => "Funk",
        _ => "Medium Swing",
    };
    let key_str = to_ireal_key(&chart.key_label);
    let comp = if composer.trim().is_empty() {
        "Barry Export"
    } else {
        composer.trim()
    };

    let raw = format!(
        "{}={comp}=={style}={key_str}=n={scrambled}=={:.0}=3",
        chart.title, chart.default_bpm
    );
    format!("irealb://{}", percent_encode(&raw))
}

// ============================================================================
// Impro-Visor `.ls` S-Expression Leadsheet Parser & Exporter
// ============================================================================

#[derive(Debug, Clone)]
enum SExpr {
    Atom(String),
    List(Vec<SExpr>),
}

fn tokenize_sexpr(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == ';' || (c == '/' && i + 1 < n && chars[i + 1] == '/') {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '(' || c == ')' {
            tokens.push(c.to_string());
            i += 1;
        } else if c == '"' {
            i += 1;
            let mut s = String::new();
            while i < n && chars[i] != '"' {
                if chars[i] == '\\' && i + 1 < n {
                    i += 1;
                }
                s.push(chars[i]);
                i += 1;
            }
            if i < n {
                i += 1;
            }
            tokens.push(s);
        } else {
            let start = i;
            while i < n
                && !chars[i].is_whitespace()
                && !matches!(chars[i], '(' | ')' | '"')
            {
                i += 1;
            }
            tokens.push(chars[start..i].iter().collect());
        }
    }
    tokens
}

fn parse_sexprs(tokens: &[String]) -> Vec<SExpr> {
    const MAX_SEXPR_DEPTH: usize = 128;

    fn parse_one(tokens: &[String], pos: &mut usize, depth: usize) -> Option<SExpr> {
        if *pos >= tokens.len() {
            return None;
        }
        let tok = &tokens[*pos];
        if tok == "(" {
            *pos += 1;
            if depth >= MAX_SEXPR_DEPTH {
                // Skip past the over-nested sub-expression safely without blowing the stack
                let mut nest = 1usize;
                while *pos < tokens.len() && nest > 0 {
                    if tokens[*pos] == "(" {
                        nest += 1;
                    } else if tokens[*pos] == ")" {
                        nest -= 1;
                    }
                    *pos += 1;
                }
                return None;
            }
            let mut items = Vec::new();
            while *pos < tokens.len() && tokens[*pos] != ")" {
                if let Some(item) = parse_one(tokens, pos, depth + 1) {
                    items.push(item);
                }
            }
            if *pos < tokens.len() && tokens[*pos] == ")" {
                *pos += 1;
            }
            Some(SExpr::List(items))
        } else if tok == ")" {
            *pos += 1;
            None
        } else {
            *pos += 1;
            Some(SExpr::Atom(tok.clone()))
        }
    }
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < tokens.len() {
        if let Some(e) = parse_one(tokens, &mut pos, 0) {
            out.push(e);
        }
    }
    out
}

fn sexpr_list_head(expr: &SExpr) -> Option<(&str, &[SExpr])> {
    if let SExpr::List(items) = expr {
        if let Some(SExpr::Atom(head)) = items.first() {
            return Some((head.as_str(), &items[1..]));
        }
    }
    None
}

fn join_atoms(items: &[SExpr]) -> String {
    items
        .iter()
        .filter_map(|e| match e {
            SExpr::Atom(s) => Some(s.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_ls_chord(tok: &str) -> Option<String> {
    let t = tok.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("NC") || t.eq_ignore_ascii_case("NOCHORD") {
        return None;
    }
    if t == "/" {
        return Some("/".into());
    }
    let first = t.chars().next()?;
    if !matches!(first, 'A'..='G') {
        return None;
    }
    let norm = t
        .replace("M7", "maj7")
        .replace("M9", "maj9")
        .replace("o7", "dim7")
        .replace("ø7", "m7b5")
        .replace("-7b5", "m7b5")
        .replace("h7", "m7b5")
        .replace("7b9#5", "7alt")
        .replace("7#9#5", "7alt")
        .replace("7b9b5", "7alt")
        .replace("7#9b5", "7alt")
        .replace("7#11", "7b5")
        .replace("7sus", "7sus4");
    Some(norm)
}

/// Parse an Impro-Visor melody note token (e.g. `c+4`, `bb8`, `f#2.`, `r4`) into `(Option<Pitch>, Rational)`.
fn parse_ls_melody_token(tok: &str) -> Option<(Option<Pitch>, Rational)> {
    let s = tok.trim();
    if s.is_empty() || !s.is_ascii() {
        return None;
    }
    let bytes = s.as_bytes();
    let first = (bytes[0] as char).to_ascii_lowercase();
    let is_rest = first == 'r';
    if !is_rest && !matches!(first, 'a'..='g') {
        return None;
    }

    let mut idx = 1usize;
    let mut acc = "";
    if !is_rest && idx < bytes.len() {
        if bytes[idx] == b'#' {
            acc = "#";
            idx += 1;
        } else if bytes[idx] == b'b' {
            acc = "b";
            idx += 1;
        }
    }

    let mut octave: i16 = 4;
    while idx < bytes.len() {
        match bytes[idx] {
            b'+' => {
                octave = octave.saturating_add(1).min(9);
                idx += 1;
            }
            b'-' => {
                octave = octave.saturating_sub(1).max(0);
                idx += 1;
            }
            _ => break,
        }
    }

    let dur_str = &s[idx..];
    let dotted = dur_str.ends_with('.');
    let denom_str = dur_str.trim_end_matches('.');
    let denom: i64 = if denom_str.is_empty() {
        4
    } else {
        denom_str.parse::<i64>().ok()?
    };
    if denom <= 0 || denom > 32 {
        return None;
    }
    // In quarter-note beats: whole=4, half=2, quarter=1, eighth=1/2, sixteenth=1/4
    let mut beats = Rational::new(4, denom).ok()?;
    if dotted {
        beats = beats + (beats * Rational::new(1, 2).ok()?);
    }

    if is_rest {
        return Some((None, beats));
    }
    let spc_str = format!("{}{acc}", first.to_ascii_uppercase());
    let spc: SpelledPitchClass = spc_str.parse().ok()?;
    Some((Some(spc.in_octave(octave.clamp(1, 7))), beats))
}

/// Parse an Impro-Visor `.ls` S-expression leadsheet into a [`CustomChart`] plus optional decoded melody.
pub fn parse_improvisor_ls_with_melody(
    text: &str,
) -> Result<(CustomChart, Option<Timeline<Pitch>>), BarryError> {
    let tokens = tokenize_sexpr(text);
    let exprs = parse_sexprs(&tokens);
    if exprs.is_empty() {
        return Err(BarryError::InvalidHalfStepRule(
            "empty Impro-Visor `.ls` leadsheet".into(),
        ));
    }

    let mut title = String::from("Impro-Visor Chart");
    let mut key_fifths: i32 = 0;
    let mut bpm = 140.0_f64;
    let mut groove = String::from("swing");
    let mut beats_per_bar: i64 = 4;

    let mut mode: &str = "chords"; // "chords" or "melody"
    let mut section_counter = 0usize;
    let mut current_section = String::from("A");
    let mut bars: Vec<(String, Vec<String>)> = Vec::new();
    let mut cur_bar: Vec<String> = Vec::new();
    let mut last_chord: Option<String> = None;

    let mut mel_events: Vec<TimedEvent<Pitch>> = Vec::new();
    let mut mel_onset = Rational::ZERO;

    fn process_chord_token(
        raw: &str,
        current_section: &str,
        bars: &mut Vec<(String, Vec<String>)>,
        cur_bar: &mut Vec<String>,
        last_chord: &mut Option<String>,
    ) {
        if raw == "|" {
            if !cur_bar.is_empty() {
                bars.push((current_section.to_string(), std::mem::take(cur_bar)));
            }
            return;
        }
        let has_pipe = raw.contains('|');
        for piece in raw.split('|') {
            let p = piece.trim();
            if !p.is_empty() {
                if let Some(norm) = normalize_ls_chord(p) {
                    if norm == "/" {
                        if let Some(last) = cur_bar.last().cloned().or_else(|| last_chord.clone()) {
                            cur_bar.push(last);
                        }
                    } else {
                        *last_chord = Some(norm.clone());
                        cur_bar.push(norm);
                    }
                } else if p.eq_ignore_ascii_case("NC") {
                    if let Some(ref lc) = *last_chord {
                        cur_bar.push(lc.clone());
                    }
                }
            }
            if has_pipe && !cur_bar.is_empty() {
                bars.push((current_section.to_string(), std::mem::take(cur_bar)));
            }
        }
    }

    for expr in &exprs {
        match expr {
            SExpr::List(_) => {
                if let Some((head, rest)) = sexpr_list_head(expr) {
                    match head.to_ascii_lowercase().as_str() {
                        "title" => {
                            let t = join_atoms(rest);
                            if !t.is_empty() {
                                title = t;
                            }
                        }
                        "key" => {
                            if let Some(SExpr::Atom(k)) = rest.first() {
                                if let Ok(v) = k.parse::<i32>() {
                                    key_fifths = v;
                                }
                            }
                        }
                        "tempo" => {
                            if let Some(SExpr::Atom(t)) = rest.first() {
                                if let Ok(v) = t.parse::<f64>() {
                                    bpm = v.clamp(50.0, 260.0);
                                }
                            }
                        }
                        "meter" => {
                            if let Some(SExpr::Atom(num)) = rest.first() {
                                if let Ok(v) = num.parse::<i64>() {
                                    beats_per_bar = if v == 3 { 3 } else { 4 };
                                }
                            }
                        }
                        "style" => {
                            let st = join_atoms(rest);
                            groove = map_ireal_style_to_groove(&st).into();
                        }
                        "part" => {
                            for sub in rest {
                                if let Some((sh, sr)) = sexpr_list_head(sub) {
                                    if sh.eq_ignore_ascii_case("type") {
                                        let kind = join_atoms(sr).to_ascii_lowercase();
                                        if kind.contains("melody") {
                                            if !cur_bar.is_empty() {
                                                bars.push((
                                                    current_section.clone(),
                                                    std::mem::take(&mut cur_bar),
                                                ));
                                            }
                                            mode = "melody";
                                        } else {
                                            mode = "chords";
                                        }
                                    }
                                }
                            }
                        }
                        "section" => {
                            if !cur_bar.is_empty() {
                                bars.push((current_section.clone(), std::mem::take(&mut cur_bar)));
                            }
                            let labels = ["A", "B", "C", "D", "E", "F"];
                            current_section =
                                labels[section_counter.min(labels.len() - 1)].to_string();
                            section_counter += 1;
                            // Inspect any inline `(style ...)` or inline chord tokens inside `(section ...)`
                            for sub in rest {
                                match sub {
                                    SExpr::List(_) => {
                                        if let Some((sh, sr)) = sexpr_list_head(sub) {
                                            if sh.eq_ignore_ascii_case("style") {
                                                let st = join_atoms(sr);
                                                groove = map_ireal_style_to_groove(&st).into();
                                            }
                                        }
                                    }
                                    SExpr::Atom(tok) => {
                                        if mode == "chords" {
                                            process_chord_token(
                                                tok,
                                                &current_section,
                                                &mut bars,
                                                &mut cur_bar,
                                                &mut last_chord,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            SExpr::Atom(tok) => {
                if mode == "chords" {
                    process_chord_token(
                        tok,
                        &current_section,
                        &mut bars,
                        &mut cur_bar,
                        &mut last_chord,
                    );
                } else if let Some((opt_p, dur)) = parse_ls_melody_token(tok) {
                    if let Some(p) = opt_p {
                        mel_events.push(TimedEvent::new(mel_onset, dur, p));
                    }
                    mel_onset = mel_onset + dur;
                }
            }
        }
    }
    if !cur_bar.is_empty() {
        bars.push((current_section.clone(), cur_bar));
    }
    if bars.is_empty() {
        return Err(BarryError::InvalidHalfStepRule(
            "Impro-Visor `.ls` file contained no parseable chord bars".into(),
        ));
    }

    let key_name = match key_fifths {
        -6 => "Gb major",
        -5 => "Db major",
        -4 => "Ab major",
        -3 => "Eb major",
        -2 => "Bb major",
        -1 => "F major",
        0 => "C major",
        1 => "G major",
        2 => "D major",
        3 => "A major",
        4 => "E major",
        5 => "B major",
        6 => "F# major",
        _ => "C major",
    };

    let time_sig = if beats_per_bar == 3 { "3/4" } else { "4/4" };
    let mut text_out = format!(
        "title: {title}\nkey: {key_name}\nbpm: {:.0}\ngroove: {groove}\ntime: {time_sig}\n\n",
        bpm
    );
    let mut prev_sec = String::new();
    for (idx, (sec, chords)) in bars.iter().enumerate() {
        if *sec != prev_sec {
            if idx > 0 {
                text_out.push('\n');
            }
            text_out.push_str(&format!("[{sec}] "));
            prev_sec = sec.clone();
        }
        text_out.push_str("| ");
        text_out.push_str(&chords.join(" "));
        text_out.push(' ');
        if (idx + 1) % 4 == 0 {
            text_out.push_str("|\n");
        }
    }
    if !text_out.ends_with('\n') {
        text_out.push_str("|\n");
    }

    let chart = parse_custom_chart_text(&text_out)?;
    let mel_tl = if mel_events.is_empty() {
        None
    } else {
        Some(Timeline::from_events(mel_events))
    };
    Ok((chart, mel_tl))
}

/// Parse an Impro-Visor `.ls` S-expression leadsheet into a [`CustomChart`] with full Barry X-Ray.
pub fn parse_improvisor_ls(text: &str) -> Result<CustomChart, BarryError> {
    parse_improvisor_ls_with_melody(text).map(|(c, _)| c)
}

fn key_label_to_fifths(label: &str) -> i32 {
    let lower = label.to_ascii_lowercase();
    let root = label.split_whitespace().next().unwrap_or("C");
    let is_minor = lower.contains("minor");
    let major_fifths = match root {
        "Gb" => -6,
        "Db" => -5,
        "Ab" => -4,
        "Eb" => -3,
        "Bb" => -2,
        "F" => -1,
        "C" => 0,
        "G" => 1,
        "D" => 2,
        "A" => 3,
        "E" => 4,
        "B" => 5,
        "F#" => 6,
        _ => 0,
    };
    if is_minor {
        (major_fifths - 3).clamp(-6, 6)
    } else {
        major_fifths
    }
}

/// Export any [`CustomChart`] into valid Impro-Visor `.ls` leadsheet text that round-trips cleanly.
pub fn export_improvisor_ls(chart: &CustomChart, composer: &str) -> String {
    let fifths = key_label_to_fifths(&chart.key_label);
    let first_bar_beats: f64 = chart
        .bars
        .iter()
        .filter(|b| b.bar_index == 0)
        .map(|b| b.duration_beats)
        .sum();
    let meter = if (first_bar_beats - 3.0).abs() < 0.1 {
        "3 4"
    } else {
        "4 4"
    };
    let style = match chart.suggested_comp_style.as_str() {
        "bossa" => "bossa",
        "ballad" => "ballad",
        "boombap" => "funk",
        _ => "swing",
    };
    let comp = if composer.trim().is_empty() {
        "Barry Export"
    } else {
        composer.trim()
    };

    let mut out = format!(
        "(title {})\n(composer {comp})\n(meter {meter})\n(key {fifths})\n(tempo {:.0})\n(part\n    (type chords)\n    (title )\n    (composer )\n    (instrument 0)\n    (volume 65)\n    (key {fifths})\n)\n\n",
        chart.title, chart.default_bpm
    );

    let mut prev_sec = String::new();
    for bar_idx in 0..chart.total_bars {
        let sec = chart
            .section_by_bar
            .get(bar_idx)
            .cloned()
            .unwrap_or_else(|| "A".into());
        if sec != prev_sec {
            if bar_idx > 0 {
                out.push('\n');
            }
            out.push_str(&format!("(section (style {style}))\n\n"));
            prev_sec = sec;
        }
        let chords: Vec<String> = chart
            .bars
            .iter()
            .filter(|b| b.bar_index == bar_idx)
            .map(|b| b.chord_symbol.clone())
            .collect();
        if !chords.is_empty() {
            out.push_str(&chords.join(" "));
            out.push_str(" | ");
            if (bar_idx + 1) % 4 == 0 {
                out.push('\n');
            }
        }
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}
