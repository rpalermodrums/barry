//! Custom Jazz Lead-Sheet / Chord Chart Parser & Barry Harris Harmonic X-Ray Engine.
//!
//! Parses human-friendly chord charts (Real Book barlines, iReal Pro shorthands, split bars,
//! `%` / `/` repeat bars, section tags like `[A]` / `[B]`, and optional metadata headers) into
//! a full [`JazzStandard`] ready for the entire Barry engine (walking bass, 6 comping styles,
//! Taste Critic soloist, 5-mode multi-voice ensemble, GO HARD, MPC sampler, WAV & 5-channel MIDI)
//! PLUS a bar-by-bar Barry Harris Harmonic X-Ray!

use amadeus_core::{
    Chord, ChordQuality, Pitch, Rational, SpellingPreference, SymbolStyle, TimedEvent, Timeline,
};
use serde::{Deserialize, Serialize};

use crate::error::BarryError;
use crate::genesis::{diminished_parent_of, four_brothers};
use crate::sixth_dim::map_chord_to_scales;
use crate::standards::JazzStandard;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartBarXray {
    pub bar_index: usize,
    pub section_label: String,
    pub start_beat: f64,
    pub duration_beats: f64,
    pub raw_symbol: String,
    pub chord_symbol: String,
    pub scale_name: String,
    pub scale_role: String,
    pub parent_dim: String,
    pub four_brothers: Vec<String>,
    pub movement_hint: String,
    pub barry_tip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomChart {
    pub title: String,
    pub key_label: String,
    pub default_bpm: f64,
    pub suggested_comp_style: String,
    pub total_bars: usize,
    pub total_beats: f64,
    pub bars: Vec<ChartBarXray>,
    pub section_by_bar: Vec<String>,
    pub progression: Timeline<Chord>,
    pub start_solo_pitch: Pitch,
}

impl CustomChart {
    /// Convert this parsed user chart into a full [`JazzStandard`] compatible with `JamEngine`.
    pub fn to_jazz_standard(&self) -> JazzStandard {
        let slug_clean: String = self
            .title
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        let slug = if slug_clean.is_empty() {
            "custom-chart".to_string()
        } else {
            format!("custom-{slug_clean}")
        };
        JazzStandard {
            slug,
            title: self.title.clone(),
            key_name: self.key_label.clone(),
            default_bpm: self.default_bpm,
            start_solo_pitch: self.start_solo_pitch,
            progression: self.progression.clone(),
            melody: None,
            provenance: "User-supplied BYO chord chart · No melody bundled".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartTemplate {
    pub slug: String,
    pub title: String,
    pub subtitle: String,
    pub groove: String,
    pub bpm: f64,
    pub chart_text: String,
}

/// 6 classic starter templates (distinct from the 10 built-in standards) for instant custom jamming.
pub fn builtin_chart_templates() -> Vec<ChartTemplate> {
    vec![
        ChartTemplate {
            slug: "blue-bossa".into(),
            title: "Blue Bossa (16-Bar)".into(),
            subtitle: "C minor → Db major modulation bossa standard".into(),
            groove: "bossa".into(),
            bpm: 136.0,
            chart_text: "\
title: Blue Bossa
key: C minor
bpm: 136
groove: bossa

[A] | Cm6 | % | Fm7 | % |
    | Dm7b5 | G7alt | Cm6 | % |
[B] | Ebm7 | Ab7 | Dbmaj7 | % |
    | Dm7b5 | G7alt | Cm6 | Dm7b5 G7alt |"
                .into(),
        },
        ChartTemplate {
            slug: "satin-doll".into(),
            title: "Satin Doll (32-Bar AABA)".into(),
            subtitle: "Ellington / Strayhorn classic II–V sequence".into(),
            groove: "swing".into(),
            bpm: 124.0,
            chart_text: "\
title: Satin Doll
key: C major
bpm: 124
groove: swing

[A1] | Dm7 G7 | Dm7 G7 | Em7 A7 | Em7 A7 |
     | Am7 D7 | Abm7 Db7 | Cmaj7 | A7alt |
[A2] | Dm7 G7 | Dm7 G7 | Em7 A7 | Em7 A7 |
     | Am7 D7 | Abm7 Db7 | C6 | % |
[B]  | Gm7 | C7 | Fmaj7 | % |
     | Am7 | D7 | G7 | % |
[A3] | Dm7 G7 | Dm7 G7 | Em7 A7 | Em7 A7 |
     | Am7 D7 | Abm7 Db7 | C6 | % |"
                .into(),
        },
        ChartTemplate {
            slug: "solar".into(),
            title: "Solar (12-Bar Cycle)".into(),
            subtitle: "Cascading minor-to-major II–V cycle (C → F → Eb → Db)".into(),
            groove: "swing".into(),
            bpm: 158.0,
            chart_text: "\
title: Solar
key: C minor
bpm: 158
groove: swing

[A] | Cm6 | % | Gm7 | C7 |
    | Fmaj7 | % | Fm7 | Bb7 |
    | Ebmaj7 | Ebm7 Ab7 | Dbmaj7 | Dm7b5 G7alt |"
                .into(),
        },
        ChartTemplate {
            slug: "moments-notice".into(),
            title: "Moment's Notice (Coltrane II–V)".into(),
            subtitle: "Side-stepping chromatic II–Vs — pure GO HARD & Barry fuel".into(),
            groove: "swing".into(),
            bpm: 184.0,
            chart_text: "\
title: Moment's Notice
key: Eb major
bpm: 184
groove: swing

[A] | Em7 A7 | Fm7 Bb7 | Ebmaj7 | Abm7 Db7 |
    | Dm7 G7 | Ebm7 Ab7 | Dbmaj7 | Dm7 G7 |
[B] | Cm7 | B7 | Bbm7 | Eb7 |
    | Abmaj7 | % | Fm7 | Bb7 |"
                .into(),
        },
        ChartTemplate {
            slug: "another-you".into(),
            title: "There Will Never Be Another You".into(),
            subtitle: "32-Bar ABAC swing favorite with backdoor & dim7 passing".into(),
            groove: "swing".into(),
            bpm: 162.0,
            chart_text: "\
title: There Will Never Be Another You
key: Eb major
bpm: 162
groove: swing

[A1] | Ebmaj7 | % | Dm7b5 | G7alt |
     | Cm7 | % | Bbm7 | Eb7 |
[B]  | Abmaj7 | Db7 | Ebmaj7 | Cm7 |
     | F7 | % | Fm7 | Bb7 |
[A2] | Ebmaj7 | % | Dm7b5 | G7alt |
     | Cm7 | % | Bbm7 | Eb7 |
[C]  | Abmaj7 | Db7 | Ebmaj7 | C7alt |
     | Fm7 | Bb7 | Eb6 | Fm7 Bb7 |"
                .into(),
        },
        ChartTemplate {
            slug: "c-minor-blues".into(),
            title: "C Minor Blues (12-Bar)".into(),
            subtitle: "Minor 6th-Diminished blues with bVI7 → V7alt turnaround".into(),
            groove: "swing".into(),
            bpm: 138.0,
            chart_text: "\
title: C Minor Blues
key: C minor
bpm: 138
groove: swing

[A] | Cm6 | % | Cm6 | Gm7b5 C7alt |
    | Fm6 | % | Cm6 | % |
    | Ab7 | G7alt | Cm6 | Dm7b5 G7alt |"
                .into(),
        },
    ]
}

/// Normalize real-world jazz/iReal Pro chord shorthands into canonical strings accepted by `amadeus_core::Chord`.
fn normalize_chord_token(raw: &str) -> String {
    let s = raw.trim().to_string();
    if s.is_empty() {
        return s;
    }
    // Separate optional slash bass so we normalize the upper chord body cleanly.
    let (body_part, slash_part) = if let Some(idx) = s.rfind('/') {
        // Keep `6/9` intact!
        let before = &s[..idx];
        let after = &s[idx + 1..];
        if before.ends_with('6') && after.starts_with('9') {
            (s.as_str(), None)
        } else {
            (before, Some(after))
        }
    } else {
        (s.as_str(), None)
    };

    let bytes = body_part.as_bytes();
    if bytes.is_empty() {
        return s;
    }
    let first = (bytes[0] as char).to_ascii_uppercase();
    let mut root_end = 1;
    if bytes.len() > 1 {
        let rest = &body_part[1..];
        if rest.starts_with('#') || rest.starts_with('b') {
            root_end = 2;
        } else if rest.starts_with('♯') || rest.starts_with('♭') {
            root_end = 1 + rest.chars().next().map(|c| c.len_utf8()).unwrap_or(0);
        }
    }
    let root_raw = &body_part[..root_end];
    let root = format!(
        "{first}{}",
        root_raw[1..].replace('♯', "#").replace('♭', "b")
    );
    let mut qual = body_part[root_end..]
        .replace('♯', "#")
        .replace('♭', "b")
        .replace("69", "6/9")
        .replace("MA7", "maj7")
        .replace("MA9", "maj9")
        .replace("Maj", "maj")
        .replace("mi7", "m7")
        .replace("mi6", "m6")
        .replace("mi9", "m9")
        .replace("mi", "m")
        .replace("^7", "maj7")
        .replace("^9", "maj9")
        .replace('^', "maj7");

    // iReal Pro half-diminished `h7` or `h`
    if qual == "h" || qual == "h7" {
        qual = "m7b5".to_string();
    } else if let Some(rest) = qual.strip_prefix("h7") {
        qual = format!("m7b5{rest}");
    }
    // Trailing `maj` alone -> `maj7`
    if qual == "maj" {
        qual = "maj7".to_string();
    }
    // `dim` alone -> `dim7` in jazz lead sheets
    if qual == "dim" || qual == "o" || qual == "°" {
        qual = "dim7".to_string();
    }
    // `-` alone -> `m7` in Real Book shorthand
    if qual == "-" {
        qual = "m7".to_string();
    }
    // `m7(b5)` / `-7b5` -> `m7b5`
    if qual == "-7b5" || qual == "m7(b5)" || qual == "-7(b5)" {
        qual = "m7b5".to_string();
    }

    let mut out = format!("{root}{qual}");
    if let Some(bass) = slash_part {
        let b = bass.trim().replace('♯', "#").replace('♭', "b");
        if !b.is_empty() {
            out.push('/');
            out.push_str(&b);
        }
    }
    out
}

/// Parse an optional `:beats` or `(beats)` duration suffix from a single chord token (e.g. `Dm7:2`).
fn split_token_duration(tok: &str) -> (&str, Option<i64>) {
    if let Some((head, tail)) = tok.rsplit_once(':') {
        if let Ok(b) = tail.parse::<i64>() {
            if (1..=16).contains(&b) && !head.is_empty() {
                return (head, Some(b));
            }
        }
    }
    (tok, None)
}

fn bar_beat_splits(count: usize, beats_per_bar: i64) -> Vec<Rational> {
    match (count, beats_per_bar) {
        (1, b) => vec![Rational::from_int(b)],
        (2, 4) => vec![Rational::from_int(2), Rational::from_int(2)],
        (3, 4) => vec![Rational::from_int(2), Rational::ONE, Rational::ONE],
        (4, 4) => vec![Rational::ONE; 4],
        (2, 3) => vec![Rational::from_int(2), Rational::ONE],
        (3, 3) => vec![Rational::ONE; 3],
        (n, b) => {
            let each = Rational::new(b, n as i64).unwrap_or(Rational::ONE);
            vec![each; n]
        }
    }
}

fn classify_movement(prev: Option<&Chord>, cur: &Chord, next: Option<&Chord>) -> (String, String) {
    let cur_pc = cur.root.chroma() as i32;
    let is_dom = matches!(
        cur.quality,
        ChordQuality::Dominant7
            | ChordQuality::Dominant7Alt
            | ChordQuality::Dominant7Sus4
            | ChordQuality::Augmented7
    );
    let is_min7 = matches!(
        cur.quality,
        ChordQuality::Minor7 | ChordQuality::HalfDiminished7
    );

    if is_min7 {
        if let Some(nx) = next {
            let nx_is_dom = matches!(
                nx.quality,
                ChordQuality::Dominant7
                    | ChordQuality::Dominant7Alt
                    | ChordQuality::Dominant7Sus4
            );
            let up4 = (nx.root.chroma() as i32 - cur_pc).rem_euclid(12);
            if nx_is_dom && up4 == 5 {
                let kind = if cur.quality == ChordQuality::HalfDiminished7 {
                    "Minor II–V (ø7 → V7alt)"
                } else {
                    "II–V Cadence"
                };
                return (
                    kind.into(),
                    format!(
                        "Barry rule: collapse {} → {} into {} Dominant — treat the ii7 as the 5th of {}!",
                        cur.format(SymbolStyle::Ascii),
                        nx.format(SymbolStyle::Ascii),
                        nx.root,
                        nx.format(SymbolStyle::Ascii)
                    ),
                );
            }
        }
    }

    if is_dom {
        if let Some(nx) = next {
            let up4 = (nx.root.chroma() as i32 - cur_pc).rem_euclid(12);
            let down1 = (cur_pc - nx.root.chroma() as i32).rem_euclid(12);
            let up2 = (nx.root.chroma() as i32 - cur_pc).rem_euclid(12);
            if up4 == 5 {
                let dom_dim = diminished_parent_of(cur)
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "Parent Dim7".into());
                let brothers = four_brothers(cur)
                    .map(|b| {
                        b.iter()
                            .map(|c| c.format(SymbolStyle::Ascii))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                return (
                    "V7 → I Resolution".into(),
                    format!(
                        "Descend {} Dom7 scale with 1/3 half-steps; Four Brothers from {dom_dim}: [{brothers}].",
                        cur.root
                    ),
                );
            }
            if down1 == 1 {
                return (
                    "Tritone Sub (bII7 → I)".into(),
                    format!(
                        "Same Parent Diminished as V7! Play {} Dominant / Tritone's Minor 6th-Dim.",
                        cur.root
                    ),
                );
            }
            if up2 == 2
                && matches!(
                    nx.quality,
                    ChordQuality::Major | ChordQuality::Major6 | ChordQuality::Major7
                )
            {
                return (
                    "Backdoor bVII7 → I".into(),
                    format!(
                        "Play the tonic's Minor 6th-Dim ({}m6-Dim) over {} for that lush gospel/Evans backdoor glow.",
                        cur.root.transpose(amadeus_core::Interval::P5),
                        cur.format(SymbolStyle::Ascii)
                    ),
                );
            }
        }
    }

    if cur.quality == ChordQuality::Diminished7 {
        return (
            "Parent Diminished Bridge".into(),
            "Pure diminished symmetry — every minor 3rd inversion is a legal voice-led pivot!".into(),
        );
    }

    if let Some(pv) = prev {
        let pv_is_dom = matches!(
            pv.quality,
            ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4
        );
        let up4 = (cur_pc - pv.root.chroma() as i32).rem_euclid(12);
        if pv_is_dom && up4 == 5 {
            return (
                "Tonic Resolution (Home)".into(),
                "Alternate Tonic 6th ↔ Passing Dim7 in Drop-2 or borrow 1–2 notes for color.".into(),
            );
        }
    }

    match cur.quality {
        ChordQuality::Minor6 | ChordQuality::MinorMajor7 | ChordQuality::Minor => (
            "Minor Tonic / 6th-Dim".into(),
            format!("Think {} Minor 6th-Diminished — move inner voices in contrary motion.", cur.root),
        ),
        ChordQuality::Major6 | ChordQuality::Major7 | ChordQuality::Major => (
            "Major Tonic / 6th-Dim".into(),
            format!(
                "Think {} Major 6th-Dim (6th replaces Maj7 for alternating Dim7 movement).",
                cur.root
            ),
        ),
        ChordQuality::Minor7 => (
            "Important Minor / Dorian".into(),
            "Play the relative Major 6th-Dim (up a minor 3rd) for instant Bud Powell / Barry comping."
                .into(),
        ),
        ChordQuality::HalfDiminished7 => (
            "Half-Dim = Minor 6th on b3".into(),
            "Barry shortcut: a m7b5 chord IS simply a Minor 6th chord built a minor 3rd up!".into(),
        ),
        _ => (
            "Barry 6th-Dim Movement".into(),
            "Voice-lead smoothly through alternating chord-tone and passing-diminished steps."
                .into(),
        ),
    }
}

/// Parse a custom jazz lead sheet / chord chart string into a [`CustomChart`] with full Barry X-Ray.
///
/// Automatically detects and dispatches:
/// - iReal Pro URLs (`irealb://...` or `irealbook://...`) -> returns first decoded song
/// - Impro-Visor `.ls` S-expression leadsheets (starting with `(` containing `(title` or `(section`)
/// - Standard human-friendly Real Book / barline text charts (`| Dm7 | G7 | Cmaj7 |`)
pub fn parse_custom_chart(input: &str) -> Result<CustomChart, BarryError> {
    let trimmed = input.trim();
    let lower_head: String = trimmed.chars().take(16).collect::<String>().to_ascii_lowercase();
    if lower_head.starts_with("irealb://") || lower_head.starts_with("irealbook://") {
        let mut songs = crate::chart_interop::parse_ireal_url(trimmed)?;
        return songs.drain(..).next().ok_or_else(|| {
            BarryError::InvalidHalfStepRule("iReal URL contained no songs".into())
        });
    }
    if trimmed.starts_with('(')
        && (trimmed.contains("(title")
            || trimmed.contains("(TITLE")
            || trimmed.contains("(section")
            || trimmed.contains("(SECTION")
            || trimmed.contains("(part"))
    {
        return crate::chart_interop::parse_improvisor_ls(trimmed);
    }
    parse_custom_chart_text(input)
}

/// Core text-chart parser (Real Book barlines, headers, section labels, `%`/`/` repeats).
pub(crate) fn parse_custom_chart_text(input: &str) -> Result<CustomChart, BarryError> {
    let mut title = String::from("Custom Chart");
    let mut key_override: Option<String> = None;
    let mut bpm: f64 = 144.0;
    let mut groove = String::from("swing");
    let mut beats_per_bar: i64 = 4;

    // Collect cleaned musical stream while extracting header lines & section labels.
    let mut current_section = String::from("A");
    let mut bar_chunks: Vec<(String, String)> = Vec::new();

    for raw_line in input.lines() {
        let trimmed_raw = raw_line.trim();
        if trimmed_raw.starts_with('#') {
            continue;
        }
        let line = trimmed_raw
            .split("//")
            .next()
            .unwrap_or("")
            .trim();
        if line.is_empty() {
            continue;
        }

        // Metadata headers (`title:`, `key:`, `bpm:`, `tempo:`, `groove:`, `time:`)
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if matches!(
                kl.as_str(),
                "title" | "name" | "key" | "bpm" | "tempo" | "groove" | "style" | "time"
            ) && !k.contains('|')
            {
                match kl.as_str() {
                    "title" | "name" => {
                        if !val.is_empty() {
                            title = val.to_string();
                        }
                    }
                    "key" => {
                        if !val.is_empty() {
                            key_override = Some(val.to_string());
                        }
                    }
                    "bpm" | "tempo" => {
                        if let Ok(b) = val.parse::<f64>() {
                            bpm = b.clamp(55.0, 260.0);
                        }
                    }
                    "groove" | "style" => {
                        if !val.is_empty() {
                            groove = val.to_ascii_lowercase();
                        }
                    }
                    "time" => {
                        if val.starts_with("3/4") {
                            beats_per_bar = 3;
                        } else {
                            beats_per_bar = 4;
                        }
                    }
                    _ => {}
                }
                continue;
            }
        }

        // Handle inline section labels like `[A] | Cm7 | F7 |` or `A: | Cm7 | F7 |`
        let mut work = line.to_string();
        loop {
            let trimmed = work.trim_start();
            if trimmed.starts_with('[') {
                if let Some(close) = trimmed.find(']') {
                    let sec = trimmed[1..close].trim();
                    if !sec.is_empty() {
                        current_section = sec.to_string();
                    }
                    work = trimmed[close + 1..].to_string();
                    continue;
                }
            }
            break;
        }

        // Check if a line has explicit barlines `|`; if not, split whitespace into 1-chord-per-bar!
        if work.contains('|') {
            for seg in work.split('|') {
                let mut s = seg.trim().to_string();
                if s.is_empty() {
                    continue;
                }
                // Check for embedded section marker inside a segment (e.g. `| Cm7 | [B] Dm7 |`)
                while s.starts_with('[') {
                    if let Some(close) = s.find(']') {
                        let sec = s[1..close].trim();
                        if !sec.is_empty() {
                            current_section = sec.to_string();
                        }
                        s = s[close + 1..].trim().to_string();
                    } else {
                        break;
                    }
                }
                // Handle repeat-bar markers like `:` at edges (`|: Cm7 | F7 :|`)
                let cleaned = s.trim_matches(':').trim();
                if !cleaned.is_empty() {
                    bar_chunks.push((current_section.clone(), cleaned.to_string()));
                }
            }
        } else {
            for tok in work.split_whitespace() {
                if tok.starts_with('[') && tok.ends_with(']') && tok.len() > 2 {
                    current_section = tok[1..tok.len() - 1].to_string();
                    continue;
                }
                if tok.ends_with(':') && tok.len() <= 8 {
                    current_section = tok.trim_end_matches(':').to_string();
                    continue;
                }
                bar_chunks.push((current_section.clone(), tok.to_string()));
            }
        }
    }

    if bar_chunks.is_empty() {
        return Err(BarryError::InvalidHalfStepRule(
            "empty chart — enter chords separated by `|` (e.g. `| Dm7 | G7 | Cmaj7 | A7alt |`)"
                .into(),
        ));
    }
    if bar_chunks.len() > 128 {
        return Err(BarryError::InvalidHalfStepRule(
            "chart exceeds maximum 128 bars".into(),
        ));
    }

    let mut parsed_events: Vec<(usize, String, Rational, Rational, String, Chord)> = Vec::new();
    let mut section_by_bar: Vec<String> = Vec::with_capacity(bar_chunks.len());
    let mut prev_bar_chords: Vec<(String, Chord, Rational)> = Vec::new();
    let mut onset = Rational::ZERO;

    for (bar_idx, (sec_lbl, chunk)) in bar_chunks.iter().enumerate() {
        section_by_bar.push(sec_lbl.clone());
        let tokens: Vec<&str> = chunk.split_whitespace().collect();

        // Full-bar repeat (`%`, `/`, or `x`)
        if tokens.len() == 1 && matches!(tokens[0], "%" | "/" | "x" | "X") {
            if prev_bar_chords.is_empty() {
                return Err(BarryError::InvalidHalfStepRule(format!(
                    "bar {} uses repeat `{}` with no previous chord",
                    bar_idx + 1,
                    tokens[0]
                )));
            }
            for (raw_sym, chord, dur) in &prev_bar_chords {
                parsed_events.push((
                    bar_idx,
                    sec_lbl.clone(),
                    onset,
                    *dur,
                    raw_sym.clone(),
                    chord.clone(),
                ));
                onset = onset + *dur;
            }
            continue;
        }

        // Parse each token in the bar (supporting `/` inside a bar to repeat the preceding chord!)
        let mut raw_and_chords: Vec<(String, Chord, Option<i64>)> = Vec::new();
        for &tok in &tokens {
            if matches!(tok, "/" | "%" | ".") {
                if let Some((last_raw, last_ch, _)) = raw_and_chords.last().cloned() {
                    raw_and_chords.push((last_raw, last_ch, None));
                    continue;
                } else if let Some((last_raw, last_ch, _)) = prev_bar_chords.last().cloned() {
                    raw_and_chords.push((last_raw, last_ch, None));
                    continue;
                }
            }
            let (sym_raw, explicit_beats) = split_token_duration(tok);
            let norm = normalize_chord_token(sym_raw);
            let chord: Chord = norm.parse().map_err(|e| {
                BarryError::InvalidHalfStepRule(format!(
                    "bar {}: could not parse chord `{sym_raw}` ({e})",
                    bar_idx + 1
                ))
            })?;
            raw_and_chords.push((sym_raw.to_string(), chord, explicit_beats));
        }

        let explicit_any = raw_and_chords.iter().any(|(_, _, d)| d.is_some());
        let durs: Vec<Rational> = if explicit_any {
            raw_and_chords
                .iter()
                .map(|(_, _, d)| Rational::from_int(d.unwrap_or(2)))
                .collect()
        } else {
            bar_beat_splits(raw_and_chords.len(), beats_per_bar)
        };

        let mut this_bar = Vec::with_capacity(raw_and_chords.len());
        for ((raw_sym, chord, _), dur) in raw_and_chords.into_iter().zip(durs.into_iter()) {
            parsed_events.push((
                bar_idx,
                sec_lbl.clone(),
                onset,
                dur,
                raw_sym.clone(),
                chord.clone(),
            ));
            this_bar.push((raw_sym, chord, dur));
            onset = onset + dur;
        }
        prev_bar_chords = this_bar;
    }

    // Build Timeline<Chord> and per-event Barry Harris Harmonic X-Ray!
    let mut tl_events = Vec::with_capacity(parsed_events.len());
    let mut xray_bars = Vec::with_capacity(parsed_events.len());

    for idx in 0..parsed_events.len() {
        let (bar_idx, ref sec_lbl, ev_onset, ev_dur, ref raw_sym, ref chord) = parsed_events[idx];
        tl_events.push(TimedEvent::new(ev_onset, ev_dur, chord.clone()));

        let prev_ch = if idx > 0 {
            Some(&parsed_events[idx - 1].5)
        } else {
            None
        };
        let next_ch = parsed_events.get(idx + 1).map(|t| &t.5);

        let mappings = map_chord_to_scales(chord);
        let (scale_name, scale_role) = mappings
            .first()
            .map(|m| {
                (
                    format!("{} {}", m.scale.tonic, m.scale.kind.name()),
                    format!("{:?}", m.role),
                )
            })
            .unwrap_or_else(|| (format!("{} Major 6th Dim", chord.root), "Primary".into()));
        let parent_dim = diminished_parent_of(chord)
            .map(|p| p.to_string())
            .or_else(|| {
                mappings.first().map(|m| {
                    let dim_root_pc = m.scale.diminished_chord().root.chroma();
                    crate::genesis::DiminishedParent::from_pc(dim_root_pc).to_string()
                })
            })
            .unwrap_or_else(|| "D0".into());
        let brothers = four_brothers(chord)
            .map(|arr| {
                arr.iter()
                    .map(|c| c.format(SymbolStyle::Ascii))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let (movement_hint, barry_tip) = classify_movement(prev_ch, chord, next_ch);

        xray_bars.push(ChartBarXray {
            bar_index: bar_idx,
            section_label: sec_lbl.clone(),
            start_beat: ev_onset.to_f64(),
            duration_beats: ev_dur.to_f64(),
            raw_symbol: raw_sym.clone(),
            chord_symbol: chord.format(SymbolStyle::Ascii),
            scale_name,
            scale_role,
            parent_dim,
            four_brothers: brothers,
            movement_hint,
            barry_tip,
        });
    }

    let progression = Timeline::from_events(tl_events);
    let total_beats = progression.total_duration().to_f64();
    let total_bars = section_by_bar.len();

    // Infer tonic key label if not explicitly provided
    let key_label = key_override.unwrap_or_else(|| {
        let anchor = parsed_events
            .last()
            .filter(|t| {
                matches!(
                    t.5.quality,
                    ChordQuality::Major
                        | ChordQuality::Major6
                        | ChordQuality::Major7
                        | ChordQuality::Minor
                        | ChordQuality::Minor6
                        | ChordQuality::Minor7
                )
            })
            .or_else(|| parsed_events.first())
            .map(|t| &t.5);
        match anchor {
            Some(ch) => {
                let mode = if matches!(
                    ch.quality,
                    ChordQuality::Minor
                        | ChordQuality::Minor6
                        | ChordQuality::Minor7
                        | ChordQuality::MinorMajor7
                ) {
                    "minor"
                } else {
                    "major"
                };
                format!("{} {mode}", ch.root)
            }
            None => "C major".into(),
        }
    });

    // Pick a warm singing soloist starting pitch near A4/Bb4 on the first chord's 3rd or 5th
    let first_root_pc = parsed_events
        .first()
        .map(|t| t.5.root.chroma() as i32)
        .unwrap_or(0);
    let mut start_midi = 60 + first_root_pc + 7; // 5th above C4-B4
    while start_midi > 74 {
        start_midi -= 12;
    }
    while start_midi < 65 {
        start_midi += 12;
    }
    let start_solo_pitch =
        Pitch::from_midi(start_midi as u8, SpellingPreference::Flat).unwrap_or_else(|_| "A4".parse().unwrap());

    Ok(CustomChart {
        title,
        key_label,
        default_bpm: bpm,
        suggested_comp_style: groove,
        total_bars,
        total_beats,
        bars: xray_bars,
        section_by_bar,
        progression,
        start_solo_pitch,
    })
}
