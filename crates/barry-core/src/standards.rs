//! Built-in Barry Harris pedagogical jazz-standard corpus (progressions + classic melodies).

use amadeus_core::{Chord, Pitch, Rational, TimedEvent, Timeline};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JazzStandard {
    pub slug: String,
    pub title: String,
    pub key_name: String,
    pub default_bpm: f64,
    pub start_solo_pitch: Pitch,
    pub progression: Timeline<Chord>,
    pub melody: Option<Timeline<Pitch>>,
}

fn prog_from_pairs(pairs: &[(&str, i64)]) -> Timeline<Chord> {
    let mut onset = Rational::ZERO;
    let mut evs = Vec::with_capacity(pairs.len());
    for &(sym, beats) in pairs {
        let dur = Rational::from_int(beats);
        evs.push(TimedEvent::new(onset, dur, sym.parse::<Chord>().unwrap()));
        onset = onset + dur;
    }
    Timeline::from_events(evs)
}

fn mel_from_pairs(pairs: &[(&str, i64, i64)]) -> Timeline<Pitch> {
    let mut onset = Rational::ZERO;
    let mut evs = Vec::with_capacity(pairs.len());
    for &(p, num, den) in pairs {
        let dur = Rational::new(num, den).unwrap();
        evs.push(TimedEvent::new(onset, dur, p.parse::<Pitch>().unwrap()));
        onset = onset + dur;
    }
    Timeline::from_events(evs)
}

/// All 5 built-in Barry Harris pedagogical jazz standards.
pub fn builtin_standards() -> Vec<JazzStandard> {
    vec![
        JazzStandard {
            slug: "autumn-leaves".into(),
            title: "Autumn Leaves (A-Section)".into(),
            key_name: "G minor".into(),
            default_bpm: 156.0,
            start_solo_pitch: "Bb4".parse().unwrap(),
            progression: prog_from_pairs(&[
                ("Cm7", 4),
                ("F7", 4),
                ("Bbmaj7", 4),
                ("Ebmaj7", 4),
                ("Am7b5", 4),
                ("D7alt", 4),
                ("Gm6", 8),
            ]),
            melody: Some(mel_from_pairs(&[
                ("Eb5", 4, 1),
                ("D5", 2, 1),
                ("C5", 2, 1),
                ("D5", 4, 1),
                ("C5", 2, 1),
                ("Bb4", 2, 1),
                ("C5", 4, 1),
                ("Bb4", 2, 1),
                ("A4", 2, 1),
                ("Bb4", 4, 1),
                ("G4", 4, 1),
            ])),
        },
        JazzStandard {
            slug: "rhythm-changes".into(),
            title: "Bb Rhythm Changes (A-Section + Bridge)".into(),
            key_name: "Bb major".into(),
            default_bpm: 196.0,
            start_solo_pitch: "D5".parse().unwrap(),
            progression: prog_from_pairs(&[
                // A-section (8 bars)
                ("Bbmaj7", 2), ("G7", 2),
                ("Cm7", 2),    ("F7", 2),
                ("Dm7", 2),    ("G7", 2),
                ("Cm7", 2),    ("F7", 2),
                ("Fm7", 2),    ("Bb7", 2),
                ("Ebmaj7", 2), ("Edim7", 2),
                ("Dm7", 2),    ("G7", 2),
                ("Cm7", 2),    ("F7", 2),
                // Bridge (8 bars — classic dominant cycle)
                ("D7", 8),
                ("G7", 8),
                ("C7", 8),
                ("F7", 8),
            ]),
            melody: None,
        },
        JazzStandard {
            slug: "all-the-things".into(),
            title: "All The Things You Are (First 8 Bars)".into(),
            key_name: "Ab major".into(),
            default_bpm: 164.0,
            start_solo_pitch: "Ab4".parse().unwrap(),
            progression: prog_from_pairs(&[
                ("Fm7", 4),
                ("Bbm7", 4),
                ("Eb7", 4),
                ("Abmaj7", 4),
                ("Dbmaj7", 4),
                ("G7", 4),
                ("Cmaj7", 8),
            ]),
            melody: Some(mel_from_pairs(&[
                ("Ab4", 4, 1),
                ("Db5", 4, 1),
                ("C5", 2, 1),
                ("Bb4", 2, 1),
                ("C5", 4, 1),
                ("F4", 4, 1),
                ("B4", 2, 1),
                ("A4", 2, 1),
                ("G4", 8, 1),
            ])),
        },
        JazzStandard {
            slug: "jazz-blues".into(),
            title: "Bb Bebop Blues (12 Bars)".into(),
            key_name: "Bb major".into(),
            default_bpm: 172.0,
            start_solo_pitch: "F5".parse().unwrap(),
            progression: prog_from_pairs(&[
                ("Bb7", 4),
                ("Eb7", 2), ("Edim7", 2),
                ("Bb7", 4),
                ("Fm7", 2), ("Bb7", 2),
                ("Eb7", 4),
                ("Edim7", 4),
                ("Bb7", 2), ("G7alt", 2),
                ("Cm7", 4),
                ("F7", 4),
                ("Dm7", 2), ("G7", 2),
                ("Cm7", 2), ("F7", 2),
            ]),
            melody: None,
        },
        JazzStandard {
            slug: "cherokee-bridge".into(),
            title: "Cherokee Bridge (II-V Modulation Cycle)".into(),
            key_name: "Bb major".into(),
            default_bpm: 210.0,
            start_solo_pitch: "F#5".parse().unwrap(),
            progression: prog_from_pairs(&[
                ("C#m7", 4), ("F#7", 4), ("Bmaj7", 8),
                ("Bm7", 4),  ("E7", 4),  ("Amaj7", 8),
                ("Am7", 4),  ("D7", 4),  ("Gmaj7", 8),
                ("Gm7", 4),  ("C7", 4),  ("Cm7", 4), ("F7", 4),
            ]),
            melody: None,
        },
    ]
}

/// Look up a built-in standard by slug (case-insensitive, supports `_` or `-`).
pub fn lookup_standard(name: &str) -> Option<JazzStandard> {
    let key = name.trim().to_ascii_lowercase().replace(['_', ' '], "-");
    builtin_standards()
        .into_iter()
        .find(|s| s.slug == key || s.title.to_ascii_lowercase().contains(&key))
}
