//! Two-Hand Solo Piano & Real Chord-Melody Arranger:
//! - Three contrasting authentic solo styles on the EXACT same melody & changes:
//!   1. `CleanBarry`: LH wide open-10th/shell + RH pure 6th-diminished small chords + inner-voice movement on long notes
//!   2. `MonkBite`: LH angular open 10ths/tritones + RH Retained-Borrow minor-2nd rubs & M7 halos
//!   3. `LockedHands`: Classic George Shearing / Barry Harris 5-voice locked-hands block chords (melody doubled an octave below!)
//! - `harmonize_line_locked_hands`: converts ANY generated Barry Harris bebop line into a two-hand block-chord solo.

use amadeus_core::{Chord, ChordQuality, Interval, Pitch, Rational, TimedEvent, Timeline, Voicing};
use serde::{Deserialize, Serialize};

use crate::melody::BebopLine;
use crate::sixth_dim::{map_chord_to_scales, DegreeRole, SixthDimScale};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SoloStyle {
    CleanBarry,
    MonkBite,
    LockedHands,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MelodyNote {
    pub onset_eighths: i64,
    pub duration_eighths: i64,
    pub pitch: Pitch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChordMelodyPiece {
    pub slug: String,
    pub title: String,
    pub key_name: String,
    pub default_bpm: f64,
    pub swing: f64,
    pub chords: Timeline<Chord>,
    pub melody: Vec<MelodyNote>,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoloPianoSlice {
    pub onset: Rational,
    pub duration: Rational,
    pub chord_symbol: String,
    pub scale_used: String,
    pub melody_pitch: Pitch,
    pub lh_pitches: Vec<Pitch>,
    pub rh_pitches: Vec<Pitch>,
    pub technique: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoloPianoArrangement {
    pub piece_slug: String,
    pub style: SoloStyle,
    pub slices: Vec<SoloPianoSlice>,
    pub retained_rub_count: usize,
    pub inner_motion_count: usize,
}

fn parse_chord_tl(specs: &[(&str, i64)]) -> Timeline<Chord> {
    let mut evs = Vec::new();
    let mut cursor = Rational::ZERO;
    for &(sym, beats) in specs {
        let dur = Rational::from_int(beats);
        evs.push(TimedEvent::new(
            cursor,
            dur,
            sym.parse::<Chord>().expect("valid built-in solo piece chord"),
        ));
        cursor = cursor + dur;
    }
    Timeline::from_events(evs)
}

fn parse_melody(specs: &[(i64, i64, &str)]) -> Vec<MelodyNote> {
    specs
        .iter()
        .map(|&(on, dur, p)| MelodyNote {
            onset_eighths: on,
            duration_eighths: dur,
            pitch: p.parse().expect("valid melody pitch"),
        })
        .collect()
}

/// Three original concert-level chord-melody studies engineered to showcase Barry Harris,
/// Thelonious Monk, and George Shearing two-hand solo piano!
pub fn builtin_solo_pieces() -> Vec<ChordMelodyPiece> {
    vec![
        ChordMelodyPiece {
            slug: "ruby-ballad".into(),
            title: "Ballad for Ruby (Full 16-Bar F Major A-A' Form)".into(),
            key_name: "F major".into(),
            default_bpm: 84.0,
            swing: 0.56,
            chords: parse_chord_tl(&[
                // A (Bars 1–8)
                ("Fmaj7", 4), ("Gm7", 2), ("C7", 2),
                ("Am7", 2), ("D7alt", 2), ("Gm7", 2), ("C7alt", 2),
                ("F6", 4), ("Bbm6", 4),
                ("Am7", 2), ("D7alt", 2), ("Gm7", 2), ("C7alt", 2),
                // A' (Bars 9–16)
                ("Fmaj7", 4), ("Cm7", 2), ("F7", 2),
                ("Bbmaj7", 4), ("Bbm6", 4),
                ("Am7", 2), ("D7", 2), ("Gm7", 2), ("C7alt", 2),
                ("F6", 2), ("Db7", 2), ("Fmaj7", 4),
            ]),
            melody: parse_melody(&[
                // A (Bars 1–8: eighths 0..64)
                (0, 4, "A4"), (4, 2, "C5"), (6, 2, "D5"),
                (8, 3, "F5"), (11, 1, "E5"), (12, 2, "D5"), (14, 2, "Bb4"),
                (16, 4, "C5"), (20, 2, "Bb4"), (22, 2, "Ab4"),
                (24, 4, "A4"), (28, 2, "G4"), (30, 2, "E4"),
                (32, 6, "A4"), (38, 2, "G4"),
                (40, 4, "Db5"), (44, 4, "C5"),
                (48, 4, "C5"), (52, 2, "Bb4"), (54, 2, "Ab4"),
                (56, 4, "A4"), (60, 4, "G4"),
                // A' (Bars 9–16: eighths 64..128)
                (64, 4, "A4"), (68, 2, "C5"), (70, 2, "D5"),
                (72, 4, "Eb5"), (76, 2, "D5"), (78, 2, "C5"),
                (80, 6, "D5"), (86, 2, "C5"),
                (88, 4, "Db5"), (92, 4, "C5"),
                (96, 2, "A4"), (98, 2, "C5"), (100, 2, "B4"), (102, 2, "A4"),
                (104, 2, "Bb4"), (106, 2, "A4"), (108, 2, "Ab4"), (110, 2, "G4"),
                (112, 4, "A4"), (116, 4, "Ab4"),
                (120, 8, "F4"),
            ]),
            notes: "Full 16-bar F major ballad with inner-voice movement, plagal Bbm6 lifts, and a shimmering M7 ending halo.".into(),
        },
        ChordMelodyPiece {
            slug: "midnight-study".into(),
            title: "Midnight Diminished Study (Full 16-Bar Eb Minor Form)".into(),
            key_name: "Eb minor".into(),
            default_bpm: 78.0,
            swing: 0.55,
            chords: parse_chord_tl(&[
                // A (Bars 1–8)
                ("Ebm6", 4), ("Cm7b5", 4), ("B7", 4), ("Bb7alt", 4),
                ("Ebm6", 4), ("Abm6", 4), ("Fm7b5", 2), ("Bb7alt", 2), ("Ebm6", 4),
                // B (Bars 9–16: lifts to Gb/Cb before returning down the chromatic bassline!)
                ("Abm7", 4), ("Db7", 4), ("Gbmaj7", 4), ("B7", 4),
                ("Ebm6", 4), ("Abm6", 4), ("F7", 2), ("Bb7alt", 2), ("Ebm(maj7)", 4),
            ]),
            melody: parse_melody(&[
                // A (eighths 0..64)
                (0, 4, "Bb4"), (4, 2, "Eb5"), (6, 2, "F5"),
                (8, 4, "Gb5"), (12, 2, "F5"), (14, 2, "Eb5"),
                (16, 4, "D#5"), (20, 2, "C#5"), (22, 2, "B4"),
                (24, 4, "Ab4"), (28, 4, "G4"),
                (32, 4, "Gb4"), (36, 2, "Bb4"), (38, 2, "C5"),
                (40, 4, "Cb5"), (44, 2, "Bb4"), (46, 2, "Ab4"),
                (48, 2, "Ab4"), (50, 2, "Gb4"), (52, 2, "F4"), (54, 2, "D4"),
                (56, 8, "Eb4"),
                // B (eighths 64..128)
                (64, 4, "Cb5"), (68, 2, "Bb4"), (70, 2, "Ab4"),
                (72, 4, "Bb4"), (76, 2, "Ab4"), (78, 2, "Gb4"),
                (80, 6, "Bb4"), (86, 2, "Ab4"),
                (88, 4, "A4"), (92, 4, "F#4"),
                (96, 4, "Gb4"), (100, 2, "Bb4"), (102, 2, "Db5"),
                (104, 4, "Cb5"), (108, 2, "Bb4"), (110, 2, "Ab4"),
                (112, 2, "A4"), (114, 2, "G4"), (116, 2, "Gb4"), (118, 2, "F4"),
                (120, 8, "Eb4"),
            ]),
            notes: "Full 16-bar nocturnal Eb minor chromatic line-cliché bridged by Barry diminished chords & wide open 10ths.".into(),
        },
        ChordMelodyPiece {
            slug: "coltrane-lattice".into(),
            title: "Three-Parent Coltrane Matrix (Full 16-Bar Giant Steps Form)".into(),
            key_name: "B -> G -> Eb".into(),
            default_bpm: 162.0,
            swing: 0.60,
            chords: parse_chord_tl(&[
                // Bars 1–8
                ("Bmaj7", 2), ("D7", 2),
                ("Gmaj7", 2), ("Bb7", 2),
                ("Ebmaj7", 4),
                ("Am7", 2),   ("D7", 2),
                ("Gmaj7", 2), ("Bb7", 2),
                ("Ebmaj7", 2), ("F#7", 2),
                ("Bmaj7", 4),
                ("Fm7", 2),   ("Bb7", 2),
                // Bars 9–16 (complete Giant Steps turnaround half!)
                ("Ebmaj7", 4),
                ("Am7", 2),   ("D7", 2),
                ("Gmaj7", 4),
                ("C#m7", 2),  ("F#7", 2),
                ("Bmaj7", 4),
                ("Fm7", 2),   ("Bb7", 2),
                ("Ebmaj7", 4),
                ("C#m7", 2),  ("F#7", 2),
            ]),
            melody: parse_melody(&[
                // Bars 1–8 (eighths 0..64)
                (0, 4, "F#5"), (4, 4, "D5"),
                (8, 4, "B4"),  (12, 4, "G4"),
                (16, 4, "Bb4"), (20, 4, "G4"),
                (24, 2, "C5"), (26, 2, "B4"), (28, 2, "A4"), (30, 2, "F#4"),
                (32, 4, "B4"), (36, 4, "D5"),
                (40, 4, "G4"), (44, 4, "A#4"),
                (48, 8, "B4"),
                (56, 4, "C5"), (60, 4, "D5"),
                // Bars 9–16 (eighths 64..128)
                (64, 6, "Eb5"), (70, 2, "D5"),
                (72, 4, "C5"),  (76, 4, "F#4"),
                (80, 6, "G4"),  (86, 2, "B4"),
                (88, 4, "E5"),  (92, 4, "A#4"),
                (96, 6, "B4"),  (102, 2, "D#5"),
                (104, 4, "F5"), (108, 4, "D5"),
                (112, 6, "Eb5"), (118, 2, "G5"),
                (120, 4, "G#5"), (124, 4, "F#5"),
            ]),
            notes: "Full 16-bar Giant Steps form cycling smoothly across all 3 Diminished Parents (D0, D1, D2).".into(),
        },
    ]
}

pub fn lookup_solo_piece(slug: &str) -> Option<ChordMelodyPiece> {
    let key = slug.to_ascii_lowercase();
    builtin_solo_pieces()
        .into_iter()
        .find(|p| p.slug == key || p.title.to_ascii_lowercase().contains(&key))
}

fn chord_at_time(tl: &Timeline<Chord>, t: Rational) -> Chord {
    for ev in tl.events() {
        if t >= ev.onset && t < ev.end() {
            return ev.value.clone();
        }
    }
    tl.events()
        .last()
        .map(|e| e.value.clone())
        .unwrap_or_else(|| "C6".parse().unwrap())
}

/// Build 3 close 6th-diminished inner voices directly underneath `melody` inside `scale`.
fn build_close_under_melody(melody: Pitch, scale: SixthDimScale) -> (Vec<Pitch>, DegreeRole) {
    let base_oct = melody.octave() - 2;
    if let Some(step) = scale.step_of_pitch(melody, base_oct) {
        let role = SixthDimScale::degree_role(step);
        let v = vec![
            scale.pitch_at_step(step - 6, base_oct),
            scale.pitch_at_step(step - 4, base_oct),
            scale.pitch_at_step(step - 2, base_oct),
            melody,
        ];
        (v, role)
    } else {
        // Melody note is chromatic/outside the 8-note scale: harmonize via nearest scale step below + keep melody on top!
        let mut best_step = 0i32;
        let mut best_err = i16::MAX;
        for s in -8..=32 {
            let p = scale.pitch_at_step(s, base_oct);
            let err = (melody.semitones() - p.semitones()).abs();
            if err < best_err && p.semitones() < melody.semitones() {
                best_err = err;
                best_step = s;
            }
        }
        let v = vec![
            scale.pitch_at_step(best_step - 4, base_oct),
            scale.pitch_at_step(best_step - 2, base_oct),
            scale.pitch_at_step(best_step, base_oct),
            melody,
        ];
        (v, DegreeRole::Diminished)
    }
}

/// Build an idiomatic Left-Hand accompaniment (`Open 10th`, `Shell`, or `Tritone`) for `chord` below `ceiling`.
fn build_lh_for_chord(chord: &Chord, ceiling: Pitch, monk_style: bool) -> Vec<Pitch> {
    let mut root = chord.root.in_octave(2);
    if root.semitones() > 45 {
        root = root - Interval::P8; // keep bass rich in C2..A2
    }
    let third = match chord.quality {
        ChordQuality::Minor
        | ChordQuality::Minor6
        | ChordQuality::Minor7
        | ChordQuality::MinorMajor7
        | ChordQuality::HalfDiminished7
        | ChordQuality::Diminished
        | ChordQuality::Diminished7 => root + Interval::MINOR_3 + Interval::P8,
        _ => root + Interval::MAJOR_3 + Interval::P8,
    };
    let fifth = root + Interval::P5;
    let seventh = match chord.quality {
        ChordQuality::Major7 | ChordQuality::MinorMajor7 => root + Interval::MAJOR_7,
        ChordQuality::Major6 | ChordQuality::Minor6 => root + Interval::MAJOR_6,
        _ => root + Interval::MINOR_7,
    };

    if monk_style {
        // Monk alternates wide open 10ths (root + 10th) on tonics/minors with stark tritones/shells on dominants!
        if matches!(
            chord.quality,
            ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Augmented7
        ) {
            let mut lh = vec![root];
            if seventh.semitones() < ceiling.semitones() - 2 {
                lh.push(seventh);
            }
            let t3 = root + Interval::MAJOR_3;
            if t3.semitones() > 40 && t3.semitones() < ceiling.semitones() - 3 {
                lh.push(t3);
            }
            lh.sort_by_key(|p| p.semitones());
            lh.dedup_by_key(|p| p.semitones());
            lh
        } else {
            // Classic Monk/Tatum open 10th (`root + 5th + 10th` or `root + 10th`)!
            let mut lh = vec![root];
            if fifth.semitones() < ceiling.semitones() - 5 {
                lh.push(fifth);
            }
            if third.semitones() < ceiling.semitones() - 2 {
                lh.push(third);
            }
            lh
        }
    } else {
        // Clean Barry: warm root + 7th/6th or open 10th
        let mut lh = vec![root];
        if seventh.semitones() < ceiling.semitones() - 3 {
            lh.push(seventh);
        } else if fifth.semitones() < ceiling.semitones() - 3 {
            lh.push(fifth);
        }
        lh
    }
}

/// Arrange a `ChordMelodyPiece` into a complete two-hand solo piano performance in any of the 3 styles!
pub fn arrange_solo_piano(piece: &ChordMelodyPiece, style: SoloStyle) -> SoloPianoArrangement {
    let mut slices = Vec::new();
    let mut retained_rub_count = 0usize;
    let mut inner_motion_count = 0usize;

    for note in &piece.melody {
        let onset = Rational::from_int(note.onset_eighths) * Rational::EIGHTH;
        let total_dur = Rational::from_int(note.duration_eighths) * Rational::EIGHTH;
        let chord = chord_at_time(&piece.chords, onset);
        let scale = map_chord_to_scales(&chord)
            .into_iter()
            .next()
            .map(|m| m.scale)
            .unwrap_or_else(|| SixthDimScale::major6(chord.root));

        let (close4, role) = build_close_under_melody(note.pitch, scale);

        match style {
            SoloStyle::LockedHands => {
                // George Shearing / Barry Harris Locked-Hands:
                // RH = 4 close voices (`close4`); LH = melody doubled an octave below + subtle low bass on bar downbeats!
                let doubled_mel = note.pitch - Interval::P8;
                let mut lh = vec![doubled_mel];
                if (note.onset_eighths % 8) == 0 {
                    let mut bass = chord.root.in_octave(2);
                    if bass.semitones() >= doubled_mel.semitones() - 4 {
                        bass = bass - Interval::P8;
                    }
                    lh.insert(0, bass);
                }
                slices.push(SoloPianoSlice {
                    onset,
                    duration: total_dur,
                    chord_symbol: chord.to_string(),
                    scale_used: scale.to_string(),
                    melody_pitch: note.pitch,
                    lh_pitches: lh,
                    rh_pitches: close4,
                    technique: format!("Locked-Hands 5-voice ({role:?})"),
                });
            }
            SoloStyle::CleanBarry => {
                // If sustained (>= 4 eighths = 2 beats), split into 2 halves and move inner voices smoothly ("Movers vs. Hitters")!
                let lh = build_lh_for_chord(&chord, close4[1], false);
                if note.duration_eighths >= 4 {
                    let half = total_dur * Rational::EIGHTH * Rational::from_int(4); // exact half
                    let half_dur = Rational::from_int(note.duration_eighths / 2) * Rational::EIGHTH;
                    let rem_dur = total_dur - half_dur;
                    let _ = half;

                    // Slice 1: pure small chord (top 3 voices of close4)
                    let rh1 = vec![close4[1], close4[2], close4[3]];
                    slices.push(SoloPianoSlice {
                        onset,
                        duration: half_dur,
                        chord_symbol: chord.to_string(),
                        scale_used: scale.to_string(),
                        melody_pitch: note.pitch,
                        lh_pitches: lh.clone(),
                        rh_pitches: rh1,
                        technique: format!("Clean Barry Small Chord ({role:?})"),
                    });

                    // Slice 2: keep melody pinned, step the 2 inner voices down 1 step in the 6th-dim scale!
                    let base_oct = note.pitch.octave() - 2;
                    let rh2 = if let Some(s1) = scale.step_of_pitch(close4[1], base_oct) {
                        let s2 = scale.step_of_pitch(close4[2], base_oct).unwrap_or(s1 + 2);
                        inner_motion_count += 1;
                        vec![
                            scale.pitch_at_step(s1 - 1, base_oct),
                            scale.pitch_at_step(s2 - 1, base_oct),
                            note.pitch,
                        ]
                    } else {
                        vec![close4[1] - Interval::MINOR_2, close4[2] - Interval::MINOR_2, note.pitch]
                    };
                    slices.push(SoloPianoSlice {
                        onset: onset + half_dur,
                        duration: rem_dur,
                        chord_symbol: chord.to_string(),
                        scale_used: scale.to_string(),
                        melody_pitch: note.pitch,
                        lh_pitches: vec![], // sustain LH pedal/shell
                        rh_pitches: rh2,
                        technique: "Static-Melody Inner Movement (Movers vs. Hitters)".into(),
                    });
                } else {
                    let rh = vec![close4[1], close4[2], close4[3]];
                    slices.push(SoloPianoSlice {
                        onset,
                        duration: total_dur,
                        chord_symbol: chord.to_string(),
                        scale_used: scale.to_string(),
                        melody_pitch: note.pitch,
                        lh_pitches: if (note.onset_eighths % 4) == 0 { lh } else { vec![] },
                        rh_pitches: rh,
                        technique: format!("Clean Barry Small Chord ({role:?})"),
                    });
                }
            }
            SoloStyle::MonkBite => {
                // Monk Solo Style:
                // Wide LH open-10th / stark tritone + RH with Retained-Borrow minor-2nd rub directly below melody or inner voice!
                let lh = build_lh_for_chord(&chord, close4[1], true);
                let mut rh = vec![close4[1], close4[2], close4[3]];
                let mut tech = "Monk Open-10th + Angular Shell".to_string();

                // Inject Monk Retained-Borrow rub ONLY as a momentary cadential/accent color (never every bar!)
                if note.duration_eighths >= 6 || (note.onset_eighths % 16) == 0 {
                    // Add the passing diminished / M7 tone 1 semitone below top melody (or 1 semitone above inner voice)!
                    let rub = (note.pitch - Interval::MINOR_2).simplify();
                    if !rh.iter().any(|p| p.semitones() == rub.semitones()) {
                        rh.push(rub);
                        rh.sort_by_key(|p| p.semitones());
                        retained_rub_count += 1;
                        tech = format!("Monk Open-10th + Retained-Borrow Rub ({rub} against {})", note.pitch);
                    }
                }
                slices.push(SoloPianoSlice {
                    onset,
                    duration: total_dur,
                    chord_symbol: chord.to_string(),
                    scale_used: scale.to_string(),
                    melody_pitch: note.pitch,
                    lh_pitches: if (note.onset_eighths % 4) == 0 || note.duration_eighths >= 4 {
                        lh
                    } else {
                        vec![]
                    },
                    rh_pitches: rh,
                    technique: tech,
                });
            }
        }
    }

    SoloPianoArrangement {
        piece_slug: piece.slug.clone(),
        style,
        slices,
        retained_rub_count,
        inner_motion_count,
    }
}

/// Convert ANY generated Barry Harris `BebopLine` into a roaring two-hand George Shearing / Barry Harris
/// **Locked-Hands Block-Chord Solo** (5 voices per eighth note: melody doubled an octave below + 3 close 6th-dim inner voices)!
pub fn harmonize_line_locked_hands(
    line: &BebopLine,
    progression: &Timeline<Chord>,
) -> Timeline<Voicing> {
    let mut events = Vec::with_capacity(line.timeline.len());
    for ev in line.timeline.events() {
        let chord = chord_at_time(progression, ev.onset);
        let scale = map_chord_to_scales(&chord)
            .into_iter()
            .next()
            .map(|m| m.scale)
            .unwrap_or_else(|| SixthDimScale::major6(chord.root));

        let (mut voices, _) = build_close_under_melody(ev.value.pitch, scale);
        // Double the melody an octave below (classic Shearing / Barry Locked-Hands 5th voice!)
        let doubled = ev.value.pitch - Interval::P8;
        voices.insert(0, doubled);
        voices.sort_by_key(|p| p.semitones());
        voices.dedup_by_key(|p| p.semitones());
        if let Ok(v) = Voicing::new(voices) {
            events.push(TimedEvent::new(ev.onset, ev.duration, v));
        }
    }
    Timeline::from_events(events)
}
