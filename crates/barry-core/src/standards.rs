//! Built-in Barry Harris pedagogical & continuous-jam jazz standard corpus —
//! EVERY standard uses its complete, canonical full song form (12, 16, 32, 36, or 64 bars).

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
    #[serde(default)]
    pub provenance: String,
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

/// All 10 built-in Barry Harris jazz standards in their complete, canonical full forms.
pub fn builtin_standards() -> Vec<JazzStandard> {
    vec![
        // 1. AUTUMN LEAVES — Full 32-Bar AABC Form (128 beats)
        JazzStandard {
            slug: "autumn-leaves".into(),
            title: "Autumn Leaves (Full 32-Bar AABC)".into(),
            key_name: "G minor".into(),
            default_bpm: 152.0,
            start_solo_pitch: "Bb4".parse().unwrap(),
            progression: prog_from_pairs(&[
                // A1 (Bars 1–8)
                ("Cm7", 4), ("F7", 4), ("Bbmaj7", 4), ("Ebmaj7", 4),
                ("Am7b5", 4), ("D7alt", 4), ("Gm6", 8),
                // A2 (Bars 9–16)
                ("Cm7", 4), ("F7", 4), ("Bbmaj7", 4), ("Ebmaj7", 4),
                ("Am7b5", 4), ("D7alt", 4), ("Gm6", 8),
                // B (Bars 17–24)
                ("Am7b5", 4), ("D7alt", 4), ("Gm6", 8),
                ("Cm7", 4), ("F7", 4), ("Bbmaj7", 8),
                // C (Bars 25–32)
                ("Am7b5", 4), ("D7alt", 4),
                ("Gm7", 2), ("C7", 2), ("Fm7", 2), ("Bb7", 2),
                ("Am7b5", 4), ("D7alt", 4), ("Gm6", 8),
            ]),
            // Original CC0 pedagogical Barry Harris guide-tone contrafact (3rds <-> 7ths + 6th-dim steps, 128 beats)
            melody: Some(mel_from_pairs(&[
                // A1 (32 beats): G4 -> Bb4 -> A4 -> G4 -> F4 -> G4 -> A4 -> Bb4 -> A4 -> G4
                ("G4", 2, 1), ("Bb4", 2, 1), ("A4", 2, 1), ("C5", 2, 1),
                ("D5", 2, 1), ("Bb4", 2, 1), ("G4", 4, 1),
                ("G4", 2, 1), ("Eb5", 2, 1), ("C5", 2, 1), ("F#4", 2, 1),
                ("A4", 4, 1), ("G4", 4, 1),
                // A2 (32 beats): contrafact variation climbing through 6th-dim degrees
                ("Bb4", 2, 1), ("D5", 2, 1), ("C5", 2, 1), ("A4", 2, 1),
                ("D5", 4, 1), ("Bb4", 2, 1), ("G4", 2, 1),
                ("C5", 2, 1), ("G4", 2, 1), ("Ab4", 2, 1), ("F#4", 2, 1),
                ("G4", 4, 1), ("Bb4", 4, 1),
                // B (32 beats): guide-tone pivot bridge
                ("C5", 2, 1), ("G4", 2, 1), ("F#4", 2, 1), ("C5", 2, 1),
                ("Bb4", 4, 1), ("G4", 4, 1),
                ("Eb5", 2, 1), ("Bb4", 2, 1), ("A4", 2, 1), ("C5", 2, 1),
                ("D5", 4, 1), ("F4", 4, 1),
                // C (32 beats): descending chromatic turnaround contrafact home to Gm6
                ("G4", 2, 1), ("C5", 2, 1), ("F#4", 2, 1), ("A4", 2, 1),
                ("Bb4", 2, 1), ("E4", 2, 1), ("Ab4", 2, 1), ("D4", 2, 1),
                ("G4", 2, 1), ("Eb5", 2, 1), ("C5", 2, 1), ("F#4", 2, 1),
                ("A4", 4, 1), ("G4", 4, 1),
            ])),
            provenance: "Changes: uncopyrightable standard jazz progression · Melody: Original CC0 Barry Harris guide-tone contrafact".into(),
        },

        // 2. RHYTHM CHANGES — Full 32-Bar AABA Form (128 beats)
        JazzStandard {
            slug: "rhythm-changes".into(),
            title: "Bb Rhythm Changes (Full 32-Bar AABA)".into(),
            key_name: "Bb major".into(),
            default_bpm: 192.0,
            start_solo_pitch: "D5".parse().unwrap(),
            progression: prog_from_pairs(&[
                // A1 (Bars 1–8)
                ("Bbmaj7", 2), ("G7", 2), ("Cm7", 2), ("F7", 2),
                ("Dm7", 2),    ("G7", 2), ("Cm7", 2), ("F7", 2),
                ("Fm7", 2),    ("Bb7", 2), ("Ebmaj7", 2), ("Edim7", 2),
                ("Dm7", 2),    ("G7", 2), ("Cm7", 2), ("F7", 2),
                // A2 (Bars 9–16)
                ("Bbmaj7", 2), ("G7", 2), ("Cm7", 2), ("F7", 2),
                ("Dm7", 2),    ("G7", 2), ("Cm7", 2), ("F7", 2),
                ("Fm7", 2),    ("Bb7", 2), ("Ebmaj7", 2), ("Edim7", 2),
                ("Cm7", 2),    ("F7", 2), ("Bb6", 4),
                // B Bridge (Bars 17–24 — classic dominant cycle)
                ("D7", 8), ("G7", 8), ("C7", 8), ("F7", 8),
                // A3 (Bars 25–32)
                ("Bbmaj7", 2), ("G7", 2), ("Cm7", 2), ("F7", 2),
                ("Dm7", 2),    ("G7", 2), ("Cm7", 2), ("F7", 2),
                ("Fm7", 2),    ("Bb7", 2), ("Ebmaj7", 2), ("Edim7", 2),
                ("Cm7", 2),    ("F7", 2), ("Bb6", 2), ("F7", 2),
            ]),
            melody: None,
            provenance: "Changes: uncopyrightable standard jazz progression · No melody bundled (BYO or generative Barry solo)".into(),
        },

        // 3. ALL THE THINGS YOU ARE — Full 36-Bar AABA' Form (144 beats)
        JazzStandard {
            slug: "all-the-things".into(),
            title: "All The Things You Are (Full 36-Bar AABA')".into(),
            key_name: "Ab major".into(),
            default_bpm: 156.0,
            start_solo_pitch: "Ab4".parse().unwrap(),
            progression: prog_from_pairs(&[
                // A1 (Bars 1–8: Ab -> C)
                ("Fm7", 4), ("Bbm7", 4), ("Eb7", 4), ("Abmaj7", 4),
                ("Dbmaj7", 4), ("G7", 4), ("Cmaj7", 8),
                // A2 (Bars 9–16: C -> G)
                ("Cm7", 4), ("Fm7", 4), ("Bb7", 4), ("Ebmaj7", 4),
                ("Abmaj7", 4), ("D7", 4), ("Gmaj7", 8),
                // B Bridge (Bars 17–24: G -> E -> C7alt)
                ("Am7", 4), ("D7", 4), ("Gmaj7", 8),
                ("F#m7", 4), ("B7", 4), ("Emaj7", 4), ("C7alt", 4),
                // A3 Extended (Bars 25–36: Ab home + classic turnaround)
                ("Fm7", 4), ("Bbm7", 4), ("Eb7", 4), ("Abmaj7", 4),
                ("Dbmaj7", 4), ("Dbm6", 4), ("Cm7", 4), ("Bdim7", 4),
                ("Bbm7", 4), ("Eb7", 4), ("Ab6", 4), ("Gm7b5", 2), ("C7alt", 2),
            ]),
            // Original CC0 pedagogical Barry Harris 3rd-7th contrafact (144 beats)
            melody: Some(mel_from_pairs(&[
                // A1 (32 beats)
                ("C5", 2, 1), ("Eb5", 2, 1), ("Db5", 2, 1), ("Ab4", 2, 1),
                ("G4", 2, 1), ("Bb4", 2, 1), ("C5", 4, 1),
                ("C5", 2, 1), ("F4", 2, 1), ("F4", 2, 1), ("B4", 2, 1),
                ("E5", 4, 1), ("G4", 4, 1),
                // A2 (32 beats)
                ("G4", 2, 1), ("Bb4", 2, 1), ("Ab4", 2, 1), ("Eb5", 2, 1),
                ("D5", 2, 1), ("F4", 2, 1), ("G4", 4, 1),
                ("G4", 2, 1), ("C5", 2, 1), ("F#4", 2, 1), ("C5", 2, 1),
                ("B4", 4, 1), ("D5", 4, 1),
                // B Bridge (32 beats)
                ("G4", 2, 1), ("C5", 2, 1), ("F#4", 2, 1), ("A4", 2, 1),
                ("B4", 4, 1), ("D5", 4, 1),
                ("E4", 2, 1), ("A4", 2, 1), ("D#4", 2, 1), ("A4", 2, 1),
                ("G#4", 4, 1), ("Bb4", 4, 1),
                // A3 Extended (48 beats)
                ("C5", 2, 1), ("Eb5", 2, 1), ("Db5", 2, 1), ("Ab4", 2, 1),
                ("G4", 2, 1), ("Db5", 2, 1), ("C5", 4, 1),
                ("F4", 4, 1), ("E4", 4, 1), ("G4", 4, 1), ("Ab4", 4, 1),
                ("Ab4", 2, 1), ("Db5", 2, 1), ("G4", 2, 1), ("Db5", 2, 1),
                ("C5", 4, 1), ("Bb4", 2, 1), ("E4", 2, 1),
            ])),
            provenance: "Changes: uncopyrightable standard jazz progression · Melody: Original CC0 Barry Harris guide-tone contrafact".into(),
        },

        // 4. BB BEBOP BLUES — Full 12-Bar Form (48 beats)
        JazzStandard {
            slug: "jazz-blues".into(),
            title: "Bb Bebop Blues (Full 12-Bar Form)".into(),
            key_name: "Bb major".into(),
            default_bpm: 168.0,
            start_solo_pitch: "F5".parse().unwrap(),
            progression: prog_from_pairs(&[
                ("Bb7", 4),
                ("Eb7", 2), ("Edim7", 2),
                ("Bb7", 4),
                ("Fm7", 2), ("Bb7", 2),
                ("Eb7", 4),
                ("Edim7", 4),
                ("Bb7", 4),
                ("Dm7", 2), ("G7alt", 2),
                ("Cm7", 4),
                ("F7", 4),
                ("Dm7", 2), ("G7", 2),
                ("Cm7", 2), ("F7", 2),
            ]),
            melody: None,
            provenance: "Changes: uncopyrightable 12-bar blues progression · No melody bundled (BYO or generative Barry solo)".into(),
        },

        // 5. CHEROKEE — Full 64-Bar AABA Form (256 beats)
        JazzStandard {
            slug: "cherokee-bridge".into(),
            title: "Cherokee (Full 64-Bar AABA)".into(),
            key_name: "Bb major".into(),
            default_bpm: 214.0,
            start_solo_pitch: "F5".parse().unwrap(),
            progression: prog_from_pairs(&[
                // A1 (16 bars = 64 beats)
                ("Bbmaj7", 8), ("Fm7", 4), ("Bb7", 4),
                ("Ebmaj7", 8), ("Ab7", 8),
                ("Bbmaj7", 8), ("C7", 8),
                ("Cm7", 8),    ("F7", 8),
                // A2 (16 bars = 64 beats)
                ("Bbmaj7", 8), ("Fm7", 4), ("Bb7", 4),
                ("Ebmaj7", 8), ("Ab7", 8),
                ("Bbmaj7", 8), ("C7", 4), ("F7", 4),
                ("Bb6", 16),
                // B Bridge (16 bars = 64 beats — iconic descending II-V cycle)
                ("C#m7", 4), ("F#7", 4), ("Bmaj7", 8),
                ("Bm7", 4),  ("E7", 4),  ("Amaj7", 8),
                ("Am7", 4),  ("D7", 4),  ("Gmaj7", 8),
                ("Gm7", 4),  ("C7", 4),  ("Cm7", 4), ("F7", 4),
                // A3 (16 bars = 64 beats)
                ("Bbmaj7", 8), ("Fm7", 4), ("Bb7", 4),
                ("Ebmaj7", 8), ("Ab7", 8),
                ("Bbmaj7", 4), ("G7", 4), ("Cm7", 4), ("F7", 4),
                ("Bb6", 8),    ("Cm7", 4), ("F7", 4),
            ]),
            melody: None,
            provenance: "Changes: uncopyrightable standard jazz progression · No melody bundled (BYO or generative Barry solo)".into(),
        },

        // 6. BLUE BOSSA — Full 16-Bar Form (64 beats)
        JazzStandard {
            slug: "blue-bossa".into(),
            title: "Blue Bossa (Full 16-Bar Form)".into(),
            key_name: "C minor".into(),
            default_bpm: 134.0,
            start_solo_pitch: "G5".parse().unwrap(),
            progression: prog_from_pairs(&[
                ("Cm6", 8),
                ("Fm7", 8),
                ("Dm7b5", 4), ("G7alt", 4),
                ("Cm6", 8),
                ("Ebm7", 4),  ("Ab7", 4),
                ("Dbmaj7", 8),
                ("Dm7b5", 4), ("G7alt", 4),
                ("Cm6", 4),   ("G7alt", 4),
            ]),
            melody: None,
            provenance: "Changes: uncopyrightable standard jazz progression · No melody bundled (BYO or generative Barry solo)".into(),
        },

        // 7. SO WHAT / IMPRESSIONS — Full 32-Bar AABA Modal Form with Dorian II-III Sway (128 beats)
        JazzStandard {
            slug: "so-what-modal".into(),
            title: "Modal Dorian Drift (Full 32-Bar AABA)".into(),
            key_name: "D minor".into(),
            default_bpm: 132.0,
            start_solo_pitch: "A4".parse().unwrap(),
            progression: prog_from_pairs(&[
                // A1 (8 bars: D Dorian with subtle Bill Evans Em7 -> Dm7 breath!)
                ("Dm7", 8), ("Em7", 4), ("Dm7", 4),
                ("Dm7", 8), ("Em7", 4), ("Dm7", 4),
                // A2 (8 bars)
                ("Dm7", 8), ("Em7", 4), ("Dm7", 4),
                ("Dm7", 8), ("Em7", 4), ("Dm7", 4),
                // B Bridge (8 bars — up a half-step to Eb Dorian!)
                ("Ebm7", 8), ("Fm7", 4), ("Ebm7", 4),
                ("Ebm7", 8), ("Fm7", 4), ("Ebm7", 4),
                // A3 (8 bars — home to D Dorian!)
                ("Dm7", 8), ("Em7", 4), ("Dm7", 4),
                ("Dm7", 8), ("Em7", 4), ("Dm7", 4),
            ]),
            melody: None,
            provenance: "Changes: uncopyrightable modal Dorian vamp · No melody bundled (BYO or generative Barry solo)".into(),
        },

        // 8. GIANT STEPS / THREE-PARENT MATRIX — Full 16-Bar Form (64 beats)
        JazzStandard {
            slug: "giant-steps-cycle".into(),
            title: "Giant Steps · Three-Parent Matrix (Full 16-Bar Form)".into(),
            key_name: "B / G / Eb".into(),
            default_bpm: 174.0,
            start_solo_pitch: "F#5".parse().unwrap(),
            progression: prog_from_pairs(&[
                // Bars 1–8
                ("Bmaj7", 2),  ("D7", 2),
                ("Gmaj7", 2),  ("Bb7", 2),
                ("Ebmaj7", 4),
                ("Am7", 2),    ("D7", 2),
                ("Gmaj7", 2),  ("Bb7", 2),
                ("Ebmaj7", 2), ("F#7", 2),
                ("Bmaj7", 4),
                ("Fm7", 2),    ("Bb7", 2),
                // Bars 9–16
                ("Ebmaj7", 4),
                ("Am7", 2),    ("D7", 2),
                ("Gmaj7", 4),
                ("C#m7", 2),   ("F#7", 2),
                ("Bmaj7", 4),
                ("Fm7", 2),    ("Bb7", 2),
                ("Ebmaj7", 4),
                ("C#m7", 2),   ("F#7", 2),
            ]),
            melody: None,
            provenance: "Changes: uncopyrightable major-3rd symmetric cycle · No melody bundled (BYO or generative Barry solo)".into(),
        },

        // 9. MIDNIGHT C MINOR BLUES — Full 12-Bar Form (48 beats)
        JazzStandard {
            slug: "minor-blues".into(),
            title: "Midnight C Minor Blues (Full 12-Bar Form)".into(),
            key_name: "C minor".into(),
            default_bpm: 124.0,
            start_solo_pitch: "G5".parse().unwrap(),
            progression: prog_from_pairs(&[
                ("Cm6", 4),
                ("Fm6", 4),
                ("Cm6", 4),
                ("Gm7b5", 2), ("C7alt", 2),
                ("Fm6", 4),
                ("Fm6", 4),
                ("Cm6", 4),
                ("Eb7", 2),   ("D7", 2),
                ("Ab7", 4),
                ("G7alt", 4),
                ("Cm6", 2),   ("Ab7", 2),
                ("Dm7b5", 2), ("G7alt", 2),
            ]),
            melody: None,
            provenance: "Changes: uncopyrightable 12-bar minor blues · No melody bundled (BYO or generative Barry solo)".into(),
        },

        // 10. MIDNIGHT CRATE-DIG SUITE — Full 16-Bar AB Form (64 beats)
        JazzStandard {
            slug: "dusty-rhodes-loop".into(),
            title: "Midnight Crate-Dig Suite (Full 16-Bar AB)".into(),
            key_name: "Eb minor".into(),
            default_bpm: 88.0,
            start_solo_pitch: "Bb4".parse().unwrap(),
            progression: prog_from_pairs(&[
                // A (Bars 1–8)
                ("Ebm7", 4), ("Ab7", 4), ("Dbmaj7", 4), ("Bb7alt", 4),
                ("Gbmaj7", 4), ("F7alt", 4), ("Bbm7", 4), ("Eb7alt", 4),
                // B (Bars 9–16: lifts to Abm7 -> Db7 -> Gbmaj7 -> turnaround home!)
                ("Abm7", 4), ("Db7", 4), ("Gbmaj7", 4), ("Cbmaj7", 4),
                ("Fm7b5", 4), ("Bb7alt", 4), ("Ebm6", 4), ("Fm7b5", 2), ("Bb7alt", 2),
            ]),
            melody: None,
            provenance: "Original CC0 harmonic progression · No melody bundled (generative Barry solo)".into(),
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
