//! Barry Harris's Single-Note Bebop System:
//! - Exact verified descending half-step parity rules (Major, Dominant, Minor6, Dorian)
//! - Octave-drop Pivots
//! - Chords Up, Scale Down
//! - Chromatic Enclosures ("Extras")
//! - 5-4-3-2 Degree Triggers
//! - Multi-bar deterministic bebop line generator

use amadeus_core::{
    Chord, ChordQuality, Interval, Meter, MetricPosition, Pitch, Rational, Scale,
    SpelledPitchClass, TimedEvent, Timeline,
};
use serde::{Deserialize, Serialize};

use crate::error::BarryError;
use crate::sixth_dim::{important_minor, tritones_minor};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BebopScaleFamily {
    Dominant,
    Major,
    Minor6,
    Dorian,
}

impl BebopScaleFamily {
    pub fn base_scale(self, tonic: SpelledPitchClass) -> Scale {
        let name = match self {
            BebopScaleFamily::Dominant => "mixolydian",
            BebopScaleFamily::Major => "major",
            BebopScaleFamily::Minor6 => "melodic_minor",
            BebopScaleFamily::Dorian => "dorian",
        };
        Scale::from_name(tonic, name).expect("built-in scale exists")
    }

    /// Structural downbeat chord-tone 1-indexed scale degrees for this Barry Harris family.
    /// Note: Major & Minor6 anchor on the 6th chord (`1, 3, 5, 6`), while Dominant & Dorian anchor on `1, 3, 5, b7`.
    pub const fn chord_tone_degrees(self) -> [u8; 4] {
        match self {
            BebopScaleFamily::Dominant | BebopScaleFamily::Dorian => [1, 3, 5, 7],
            BebopScaleFamily::Major | BebopScaleFamily::Minor6 => [1, 3, 5, 6],
        }
    }

    pub fn from_chord(chord: &Chord) -> Self {
        match chord.quality {
            ChordQuality::Dominant7
            | ChordQuality::Dominant7Alt
            | ChordQuality::Dominant7Sus4
            | ChordQuality::Augmented7 => BebopScaleFamily::Dominant,
            ChordQuality::Major | ChordQuality::Major6 | ChordQuality::Major7 => {
                BebopScaleFamily::Major
            }
            ChordQuality::Minor6 | ChordQuality::MinorMajor7 => BebopScaleFamily::Minor6,
            _ => BebopScaleFamily::Dorian,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HalfStepRuleSpec {
    pub family: BebopScaleFamily,
    pub start_degree: u8,
    pub start_is_chord_tone: bool,
    pub half_step_count: u8,
    /// Descending chromatic insertion pairs `(upper_degree, lower_degree)` e.g. `(1, 7)` or `(6, 5)`.
    pub insertions: Vec<(u8, u8)>,
}

/// Return all mathematically valid Barry Harris descending half-step rules for `(family, start_degree)`
/// (`start_degree in 1..=7`) preserving exact downbeat chord-tone parity.
pub fn valid_half_step_rules(
    family: BebopScaleFamily,
    start_degree: u8,
) -> Result<Vec<HalfStepRuleSpec>, BarryError> {
    if start_degree == 0 || start_degree > 7 {
        return Err(BarryError::InvalidHalfStepRule(format!(
            "scale degree {start_degree} must be in 1..=7"
        )));
    }
    let chord_tones = family.chord_tone_degrees();
    let is_ct = chord_tones.contains(&start_degree);

    let rules = match family {
        BebopScaleFamily::Dominant => {
            if is_ct {
                vec![
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: true,
                        half_step_count: 1,
                        insertions: vec![(1, 7)],
                    },
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: true,
                        half_step_count: 3,
                        insertions: vec![(3, 2), (2, 1), (1, 7)],
                    },
                ]
            } else {
                vec![
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: false,
                        half_step_count: 0,
                        insertions: vec![],
                    },
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: false,
                        half_step_count: 2,
                        insertions: vec![(2, 1), (1, 7)],
                    },
                ]
            }
        }
        BebopScaleFamily::Major => {
            if is_ct {
                // Starting on C6 chord tones (1, 3, 5, 6): 1 HS (6-5) or 3 HS (3-2, 2-1, 6-5)
                vec![
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: true,
                        half_step_count: 1,
                        insertions: vec![(6, 5)],
                    },
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: true,
                        half_step_count: 3,
                        insertions: vec![(3, 2), (2, 1), (6, 5)],
                    },
                ]
            } else if start_degree == 7 {
                // Verified Major 7th subtlety: descending from B (7) with 0 half-steps lands Cmaj7 (7,5,3,1) on downbeats!
                vec![HalfStepRuleSpec {
                    family,
                    start_degree,
                    start_is_chord_tone: false,
                    half_step_count: 0,
                    insertions: vec![],
                }]
            } else {
                // Non-chord tones 2 or 4: 0 HS (lands Cmaj7 tones) or 2 HS (2-1 & 6-5, lands C6 tones)
                vec![
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: false,
                        half_step_count: 2,
                        insertions: vec![(2, 1), (6, 5)],
                    },
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: false,
                        half_step_count: 0,
                        insertions: vec![],
                    },
                ]
            }
        }
        BebopScaleFamily::Minor6 => {
            if is_ct {
                vec![HalfStepRuleSpec {
                    family,
                    start_degree,
                    start_is_chord_tone: true,
                    half_step_count: 1,
                    insertions: vec![(6, 5)],
                }]
            } else if start_degree == 7 {
                vec![HalfStepRuleSpec {
                    family,
                    start_degree,
                    start_is_chord_tone: false,
                    half_step_count: 0,
                    insertions: vec![],
                }]
            } else {
                vec![
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: false,
                        half_step_count: 2,
                        insertions: vec![(2, 1), (6, 5)],
                    },
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: false,
                        half_step_count: 0,
                        insertions: vec![],
                    },
                ]
            }
        }
        BebopScaleFamily::Dorian => {
            if is_ct {
                vec![
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: true,
                        half_step_count: 1,
                        insertions: vec![(1, 7)],
                    },
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: true,
                        half_step_count: 3,
                        insertions: vec![(5, 4), (4, 3), (1, 7)],
                    },
                ]
            } else {
                vec![
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: false,
                        half_step_count: 0,
                        insertions: vec![],
                    },
                    HalfStepRuleSpec {
                        family,
                        start_degree,
                        start_is_chord_tone: false,
                        half_step_count: 2,
                        insertions: vec![(2, 1), (1, 7)],
                    },
                ]
            }
        }
    };

    Ok(rules)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToneRole {
    ChordTone,
    ScaleTone,
    HalfStepExtra,
    Enclosure,
    PivotTone,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotatedPitch {
    pub pitch: Pitch,
    pub role: ToneRole,
    pub provenance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BebopPhrase {
    pub timeline: Timeline<AnnotatedPitch>,
    pub downbeat_chord_tone_ratio: f64,
    pub device: String,
}

/// Descend through `family` rooted at `tonic` starting on `start_pitch` for `num_notes` eighth notes,
/// automatically applying Barry Harris's exact half-step rule to lock chord tones onto downbeats.
pub fn descend_with_half_steps(
    tonic: SpelledPitchClass,
    family: BebopScaleFamily,
    start_pitch: Pitch,
    num_notes: usize,
    requested_hs_count: Option<u8>,
) -> Result<BebopPhrase, BarryError> {
    let base_scale = family.base_scale(tonic);
    let start_deg = base_scale
        .degree_of(start_pitch.spc())
        .ok_or_else(|| {
            BarryError::InvalidHalfStepRule(format!(
                "start pitch {start_pitch} is not a diatonic degree of {base_scale}"
            ))
        })? as u8;

    let valid = valid_half_step_rules(family, start_deg)?;
    let rule = match requested_hs_count {
        Some(k) => valid
            .into_iter()
            .find(|r| r.half_step_count == k)
            .ok_or_else(|| {
                BarryError::InvalidHalfStepRule(format!(
                    "{k} half-steps violates Barry Harris parity for {family:?} starting on degree {start_deg}"
                ))
            })?,
        None => valid[0].clone(),
    };

    let chord_tones = family.chord_tone_degrees();
    let ivs = &base_scale.spec.intervals;

    // Build descending spelled scale sequence with exact half-step insertions
    let mut seq: Vec<AnnotatedPitch> = Vec::with_capacity(num_notes);
    let mut cur_deg = start_deg; // 1..=7
    let mut cur_pitch = start_pitch;

    while seq.len() < num_notes {
        let role = if chord_tones.contains(&cur_deg) {
            ToneRole::ChordTone
        } else {
            ToneRole::ScaleTone
        };
        seq.push(AnnotatedPitch {
            pitch: cur_pitch,
            role,
            provenance: format!("deg_{cur_deg}"),
        });
        if seq.len() >= num_notes {
            break;
        }

        let next_deg = if cur_deg == 1 { 7 } else { cur_deg - 1 };
        // Compute exact diatonic interval descending from cur_deg to next_deg
        let cur_iv = ivs[(cur_deg - 1) as usize];
        let next_iv = ivs[(next_deg - 1) as usize];
        let mut step_iv = cur_iv - next_iv;
        if step_iv.semitones() <= 0 {
            step_iv = step_iv + Interval::P8;
        }
        let next_pitch = cur_pitch - step_iv;

        // If this descending step has a Barry Harris half-step insertion, insert chromatic passing tone!
        if rule.insertions.contains(&(cur_deg, next_deg)) && step_iv.semitones() == 2 {
            let extra_pitch = (cur_pitch - Interval::A1).simplify();
            seq.push(AnnotatedPitch {
                pitch: extra_pitch,
                role: ToneRole::HalfStepExtra,
                provenance: format!("hs_{cur_deg}_{next_deg}"),
            });
        }

        cur_deg = next_deg;
        cur_pitch = next_pitch;
    }

    let events: Vec<TimedEvent<AnnotatedPitch>> = seq
        .into_iter()
        .enumerate()
        .map(|(i, ap)| {
            TimedEvent::new(
                Rational::from_int(i as i64) * Rational::EIGHTH,
                Rational::EIGHTH,
                ap,
            )
        })
        .collect();
    let tl = Timeline::from_events(events);
    let ratio = compute_downbeat_chord_tone_ratio(&tl, tonic, family);

    Ok(BebopPhrase {
        timeline: tl,
        downbeat_chord_tone_ratio: ratio,
        device: format!(
            "half_step_rule({family:?}, start_deg={start_deg}, hs={})",
            rule.half_step_count
        ),
    })
}

fn compute_downbeat_chord_tone_ratio(
    tl: &Timeline<AnnotatedPitch>,
    tonic: SpelledPitchClass,
    family: BebopScaleFamily,
) -> f64 {
    let base = family.base_scale(tonic);
    let mut ct_pcs: Vec<u8> = family
        .chord_tone_degrees()
        .iter()
        .map(|&d| base.degree(d as i32).unwrap().chroma())
        .collect();
    // In Major with 0 half-steps from 7 or 2, the 7th is also a valid Maj7 chord tone
    if family == BebopScaleFamily::Major {
        ct_pcs.push(base.degree(7).unwrap().chroma());
    }
    let mut downbeats = 0usize;
    let mut hits = 0usize;
    for ev in tl.events() {
        let pos = MetricPosition::from_quarter_notes(ev.onset, Meter::COMMON);
        if pos.is_downbeat_subdivision(Rational::EIGHTH) {
            downbeats += 1;
            if ct_pcs.contains(&ev.value.pitch.chroma()) {
                hits += 1;
            }
        }
    }
    if downbeats == 0 {
        1.0
    } else {
        hits as f64 / downbeats as f64
    }
}

/// Barry Harris Pivot Arpeggio: ascend a 4-note chord arpeggio from `chord`, dropping notes from
/// `drop_from_index` onward down an octave (classic bebop pivot: `[p0, p1-P8, p2-P8, p3-P8]`).
pub fn pivot_arpeggio(chord: &Chord, start_octave: i16, drop_from_index: usize) -> BebopPhrase {
    let raw: Vec<Pitch> = chord
        .default_voicing(start_octave)
        .into_iter()
        .take(4)
        .collect();
    let mut events = Vec::with_capacity(raw.len());
    for (i, p) in raw.into_iter().enumerate() {
        let pivoted = if i >= drop_from_index && drop_from_index > 0 {
            p - Interval::P8
        } else {
            p
        };
        events.push(TimedEvent::new(
            Rational::from_int(i as i64) * Rational::EIGHTH,
            Rational::EIGHTH,
            AnnotatedPitch {
                pitch: pivoted,
                role: if i == drop_from_index {
                    ToneRole::PivotTone
                } else {
                    ToneRole::ChordTone
                },
                provenance: format!("pivot_arp_{chord}[{i}]"),
            },
        ));
    }
    BebopPhrase {
        timeline: Timeline::from_events(events),
        downbeat_chord_tone_ratio: 1.0,
        device: format!("pivot_arpeggio({chord}, drop_from={drop_from_index})"),
    }
}

/// Barry Harris "Chords Up, Scale Down": ascend a 4-note diatonic 7th chord from `start_degree`,
/// then descend smoothly via the verified half-step rule!
pub fn chords_up_scale_down(
    tonic: SpelledPitchClass,
    family: BebopScaleFamily,
    start_degree: u8,
    start_octave: i16,
    hs_count: Option<u8>,
) -> Result<BebopPhrase, BarryError> {
    if start_degree == 0 || start_degree > 7 {
        return Err(BarryError::InvalidHalfStepRule(format!(
            "degree {start_degree} must be in 1..=7"
        )));
    }
    let scale = family.base_scale(tonic);
    let ivs = &scale.spec.intervals;
    let base_root = tonic.in_octave(start_octave);

    // 4-note ascending diatonic 7th chord on start_degree (degrees d, d+2, d+4, d+6)
    let mut up_pitches = Vec::with_capacity(4);
    for k in 0..4usize {
        let step = (start_degree as usize - 1) + k * 2;
        let oct = (step / 7) as i16;
        let idx = step % 7;
        up_pitches.push(base_root + (Interval::P8 * oct) + ivs[idx]);
    }
    let top = *up_pitches.last().unwrap();
    // Descend 5 notes from the scale step immediately below top (or from top itself)
    let down = descend_with_half_steps(tonic, family, top, 5, hs_count)?;

    let mut events = Vec::new();
    for (i, p) in up_pitches.into_iter().take(3).enumerate() {
        events.push(TimedEvent::new(
            Rational::from_int(i as i64) * Rational::EIGHTH,
            Rational::EIGHTH,
            AnnotatedPitch {
                pitch: p,
                role: ToneRole::ChordTone,
                provenance: format!("chord_up[{i}]"),
            },
        ));
    }
    for (j, ev) in down.timeline.events().iter().enumerate() {
        events.push(TimedEvent::new(
            Rational::from_int((3 + j) as i64) * Rational::EIGHTH,
            Rational::EIGHTH,
            ev.value.clone(),
        ));
    }
    let tl = Timeline::from_events(events);
    let ratio = compute_downbeat_chord_tone_ratio(&tl, tonic, family);
    Ok(BebopPhrase {
        timeline: tl,
        downbeat_chord_tone_ratio: ratio,
        device: format!("chords_up_scale_down({tonic} {family:?}, deg={start_degree})"),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EnclosurePattern {
    /// Diatonic upper neighbor -> chromatic lower neighbor -> target (3 notes)
    DiatonicAboveChromaticBelow,
    /// Chromatic upper -> chromatic lower -> target (3 notes)
    ChromaticAboveBelow,
    /// Diatonic upper -> chromatic upper -> chromatic lower -> target (4 notes)
    FourNoteBebop,
}

/// Surround `target` with a classic bebop enclosure landing `target` on the final beat.
pub fn enclose(target: Pitch, scale: &Scale, pattern: EnclosurePattern) -> BebopPhrase {
    // Find nearest scale pitch strictly above target
    let above_diat = scale
        .pitches_in_range(target + Interval::A1, target + Interval::MAJOR_3)
        .into_iter()
        .find(|p| p.semitones() > target.semitones())
        .unwrap_or(target + Interval::MAJOR_2);
    let above_chrom = (target + Interval::MINOR_2).simplify();
    let below_chrom = (target - Interval::MINOR_2).simplify();

    let notes: Vec<(Pitch, ToneRole, &str)> = match pattern {
        EnclosurePattern::DiatonicAboveChromaticBelow => vec![
            (above_diat, ToneRole::Enclosure, "enc_diat_above"),
            (below_chrom, ToneRole::Enclosure, "enc_chrom_below"),
            (target, ToneRole::ChordTone, "enc_target"),
        ],
        EnclosurePattern::ChromaticAboveBelow => vec![
            (above_chrom, ToneRole::Enclosure, "enc_chrom_above"),
            (below_chrom, ToneRole::Enclosure, "enc_chrom_below"),
            (target, ToneRole::ChordTone, "enc_target"),
        ],
        EnclosurePattern::FourNoteBebop => vec![
            (above_diat, ToneRole::Enclosure, "enc_diat_above"),
            (above_chrom, ToneRole::Enclosure, "enc_chrom_above"),
            (below_chrom, ToneRole::Enclosure, "enc_chrom_below"),
            (target, ToneRole::ChordTone, "enc_target"),
        ],
    };

    let events = notes
        .into_iter()
        .enumerate()
        .map(|(i, (p, role, tag))| {
            TimedEvent::new(
                Rational::from_int(i as i64) * Rational::EIGHTH,
                Rational::EIGHTH,
                AnnotatedPitch {
                    pitch: p,
                    role,
                    provenance: tag.to_string(),
                },
            )
        })
        .collect();
    BebopPhrase {
        timeline: Timeline::from_events(events),
        downbeat_chord_tone_ratio: 1.0,
        device: format!("enclose({target}, {pattern:?})"),
    }
}

/// Barry Harris's "5-4-3-2(-1)" degree-triggered melodic cells over `chord`.
pub fn pattern_5432(
    chord: &Chord,
    trigger_degree: u8,
    start_octave: i16,
) -> Result<BebopPhrase, BarryError> {
    if !(1..=5).contains(&trigger_degree) {
        return Err(BarryError::InvalidHalfStepRule(format!(
            "5-4-3-2 trigger degree must be in 1..=5, got {trigger_degree}"
        )));
    }
    let family = BebopScaleFamily::from_chord(chord);
    let scale = family.base_scale(chord.root);
    let root = chord.root.in_octave(start_octave);
    let ivs = &scale.spec.intervals;
    let deg = |d: usize| -> Pitch {
        let oct = ((d - 1) / 7) as i16;
        let idx = (d - 1) % 7;
        root + (Interval::P8 * oct) + ivs[idx]
    };

    // Classic 4-eighth-note cells anchored to trigger degrees 5, 4, 3, 2, 1
    let seq: Vec<(Pitch, ToneRole)> = match trigger_degree {
        5 => vec![
            (deg(5), ToneRole::ChordTone),
            (deg(7), ToneRole::ChordTone),
            (deg(9), ToneRole::ScaleTone),
            ((deg(5) + Interval::MINOR_2).simplify(), ToneRole::HalfStepExtra),
        ],
        4 => vec![
            (deg(4), ToneRole::ScaleTone),
            (deg(3), ToneRole::ChordTone),
            (deg(2), ToneRole::ScaleTone),
            ((deg(2) - Interval::A1).simplify(), ToneRole::HalfStepExtra),
        ],
        3 => vec![
            (deg(3), ToneRole::ChordTone),
            (deg(5), ToneRole::ChordTone),
            (deg(7), ToneRole::ChordTone),
            (deg(6), ToneRole::ScaleTone),
        ],
        2 => vec![
            (deg(2), ToneRole::ScaleTone),
            ((deg(2) - Interval::A1).simplify(), ToneRole::HalfStepExtra),
            (deg(1), ToneRole::ChordTone),
            (deg(7) - Interval::P8, ToneRole::ChordTone),
        ],
        _ => vec![
            (deg(1), ToneRole::ChordTone),
            (deg(3), ToneRole::ChordTone),
            (deg(5), ToneRole::ChordTone),
            (deg(7), ToneRole::ChordTone),
        ],
    };

    let events = seq
        .into_iter()
        .enumerate()
        .map(|(i, (p, role))| {
            TimedEvent::new(
                Rational::from_int(i as i64) * Rational::EIGHTH,
                Rational::EIGHTH,
                AnnotatedPitch {
                    pitch: p,
                    role,
                    provenance: format!("5432_deg{trigger_degree}[{i}]"),
                },
            )
        })
        .collect();
    let tl = Timeline::from_events(events);
    let ratio = compute_downbeat_chord_tone_ratio(&tl, chord.root, family);
    Ok(BebopPhrase {
        timeline: tl,
        downbeat_chord_tone_ratio: ratio,
        device: format!("pattern_5432({chord}, trigger={trigger_degree})"),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BebopLine {
    pub timeline: Timeline<AnnotatedPitch>,
    pub downbeat_chord_tone_ratio: f64,
    pub devices_used: Vec<String>,
}

/// Deterministic, seedable multi-bar bebop line generator strictly following Barry Harris's rules:
/// weaves ascending arpeggios/pivots, descending half-step scales, Important/Tritone's Minor colors,
/// and chromatic enclosures across chord changes while locking chord tones onto downbeats.
pub fn generate_bebop_line(
    progression: &Timeline<Chord>,
    meter: Meter,
    start_pitch: Pitch,
    seed: u64,
) -> Result<BebopLine, BarryError> {
    if progression.is_empty() {
        return Err(BarryError::InvalidHalfStepRule("empty progression".into()));
    }

    let mut events: Vec<TimedEvent<AnnotatedPitch>> = Vec::new();
    let mut devices_used = Vec::new();
    let mut cur_pitch = start_pitch;
    let mut state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);

    let mut next_rand = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };

    for (span_idx, span) in progression.events().iter().enumerate() {
        let chord = &span.value;
        let num_eighths = ((span.duration / Rational::EIGHTH).to_f64().round() as usize).max(2);

        // Choose scale context (using Important Minor or Tritone's Minor on dominants when selected!)
        let (scale_tonic, family, tag) = match chord.quality {
            ChordQuality::Dominant7Alt => {
                let tm = tritones_minor(chord);
                (tm.tonic, BebopScaleFamily::Minor6, "tritones_minor")
            }
            ChordQuality::Dominant7 if (next_rand() % 3) == 0 => {
                let im = important_minor(chord);
                (im.tonic, BebopScaleFamily::Minor6, "important_minor")
            }
            _ => (chord.root, BebopScaleFamily::from_chord(chord), "direct"),
        };

        let base_scale = family.base_scale(scale_tonic);
        // Snap cur_pitch to nearest diatonic pitch of active scale inside comfortable solo register (C4..A5)
        let pool = base_scale.pitches_in_range("C4".parse().unwrap(), "A5".parse().unwrap());
        let anchor = pool
            .iter()
            .copied()
            .min_by_key(|p| (p.semitones() - cur_pitch.semitones()).abs())
            .unwrap_or(cur_pitch);

        // Alternate ascending arpeggio/pivot with descending half-step runs to maintain authentic bebop contour
        let choose_asc = anchor.semitones() < 55 || (span_idx % 2 == 1 && anchor.semitones() < 64);
        let phrase = if choose_asc && num_eighths >= 4 {
            let deg = base_scale.degree_of(anchor.spc()).unwrap_or(1) as u8;
            let p = chords_up_scale_down(scale_tonic, family, deg, anchor.octave().clamp(4, 4), None)?;
            devices_used.push(format!("{tag}:{}", p.device));
            p
        } else {
            let p = descend_with_half_steps(scale_tonic, family, anchor, num_eighths, None)?;
            devices_used.push(format!("{tag}:{}", p.device));
            p
        };

        let mut taken = 0usize;
        for ev in phrase.timeline.events().iter().take(num_eighths) {
            let onset = span.onset + Rational::from_int(taken as i64) * Rational::EIGHTH;
            cur_pitch = ev.value.pitch;
            events.push(TimedEvent::new(onset, Rational::EIGHTH, ev.value.clone()));
            taken += 1;
        }
        // If phrase was shorter than span, finish with a descending half-step continuation
        if taken < num_eighths {
            let rem = num_eighths - taken;
            let cont = descend_with_half_steps(scale_tonic, family, cur_pitch, rem + 1, None)?;
            for (k, ev) in cont.timeline.events().iter().skip(1).take(rem).enumerate() {
                let onset = span.onset + Rational::from_int((taken + k) as i64) * Rational::EIGHTH;
                cur_pitch = ev.value.pitch;
                events.push(TimedEvent::new(onset, Rational::EIGHTH, ev.value.clone()));
            }
        }
    }

    let tl = Timeline::from_events(events);
    // Score downbeat chord-tone alignment across the full progression
    let mut downbeats = 0usize;
    let mut hits = 0usize;
    for ev in tl.events() {
        let pos = MetricPosition::from_quarter_notes(ev.onset, meter);
        if pos.is_downbeat_subdivision(Rational::EIGHTH) {
            if let Some(span) = progression
                .events()
                .iter()
                .find(|c| ev.onset >= c.onset && ev.onset < c.end())
            {
                downbeats += 1;
                if span.value.pcset().contains(ev.value.pitch.chroma())
                    || ev.value.role == ToneRole::ChordTone
                {
                    hits += 1;
                }
            }
        }
    }
    let ratio = if downbeats == 0 {
        1.0
    } else {
        hits as f64 / downbeats as f64
    };

    Ok(BebopLine {
        timeline: tl,
        downbeat_chord_tone_ratio: ratio,
        devices_used,
    })
}
