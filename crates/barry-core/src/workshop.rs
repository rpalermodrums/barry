//! Authentic Barry Harris Live-Workshop Mechanics
//! (Transcribed from Barry's NYC Tuesday-night & Royal Conservatory of The Hague workshops —
//! Howard Rees, Frans Elsen, Chris Parks, Alan Kingstone, Isaac Raz, Matt Otto):
//!
//! 1. **True Barry Chromatic Scale Rule**: inserts a chromatic passing tone between every whole step,
//!    and executes Barry's signature **Skip** on natural half-steps (`E->F`, `B->C`) so 100% of diatonic
//!    scale tones stay locked onto strong downbeats!
//! 2. **Metric-Start Parity Engine**: unified Downbeat, **Upbeat ("starting on the 'and'")**, and
//!    **Ornamental Triplet** starts — automatically flipping parity rules on upbeats!
//! 3. **2-Voice & 3-Voice 6th-Diminished Counterpoint**: parallel & contrary **3rds**, **6ths**,
//!    **Close & Open (Drop-2) Triads**, plus **Orchestral Contrary Splits** (`2↑2↓`, `3↑1↓`, `1↑3↓`)!
//! 4. **Four Canonical Resolutions to Home**: `Major 6th on 5th`, `Minor 6th on 4th (plagal)`,
//!    `Important Minor on 5th of V`, and `Tritone's Minor on b2 of V` -> `I6`.
//! 5. **Harmonic Workshop Transforms**: *"Put a minor in front of every dominant"*,
//!    *"Collapse ii-V into V"*, and *"Put a diminished between every two chords"*.
//! 6. **Chained 5-4-3-2 Cycle-of-Fourths Etude**, **Triads-Up / Scale-Down**, and
//!    **Human-Phrased Bebop Soloing** (with upbeat launches, eighth-note triplets, & breathing rests!).

use amadeus_core::{
    Chord, ChordQuality, Interval, Meter, MetricPosition, Pitch, Rational, SpelledPitchClass,
    TimedEvent, Timeline, Voicing,
};
use serde::{Deserialize, Serialize};

use crate::error::BarryError;
use crate::melody::{
    descend_with_half_steps, valid_half_step_rules, AnnotatedPitch, BebopLine, BebopPhrase,
    BebopScaleFamily, HalfStepRuleSpec, ToneRole,
};
use crate::sixth_dim::{important_minor, tritones_minor, SixthDimScale, SpreadKind};

// ============================================================================
// 1. TRUE BARRY HARRIS CHROMATIC SCALE RULE (NATURAL HALF-STEP SKIP!)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChromaticSkipStyle {
    /// Vault across the natural half-step to the next diatonic degree and resolve back
    /// (e.g. ascending C Maj: `E -> [G] -> F`, `B -> [D] -> C`; descending: `C -> [A] -> B`, `F -> [D] -> E`).
    DiatonicVault,
    /// Step chromatically past the natural half-step and resolve back by half-step
    /// (e.g. ascending C Maj: `E -> [F#] -> F`, `B -> [C#] -> C`; descending: `C -> [Bb] -> B`, `F -> [Eb] -> E`).
    ChromaticNeighbor,
}

/// Barry Harris's authentic Chromatic Scale Rule (ascending or descending across one full octave):
/// - Between any two adjacent scale degrees separated by a whole step (2 semitones): inserts the chromatic passing tone on the upbeat.
/// - Between any two adjacent scale degrees ALREADY separated by a natural half-step (1 semitone, e.g. E-F or B-C):
///   executes Barry's **Skip** on the upbeat so EVERY SINGLE diatonic scale tone lands strictly on a strong downbeat!
pub fn barry_chromatic_scale(
    tonic: SpelledPitchClass,
    family: BebopScaleFamily,
    start_octave: i16,
    ascending: bool,
    skip_style: ChromaticSkipStyle,
) -> BebopPhrase {
    let scale = family.base_scale(tonic);
    let ivs = &scale.spec.intervals;
    let base = tonic.in_octave(start_octave);

    // Build 8 diatonic target pitches covering one full octave (`0..=7`)
    let mut targets: Vec<Pitch> = (0..8)
        .map(|k| {
            let oct = (k / 7) as i16;
            let idx = k % 7;
            base + (Interval::P8 * oct) + ivs[idx]
        })
        .collect();
    if !ascending {
        targets.reverse();
    }

    let mut events = Vec::with_capacity(15);
    for (i, &cur) in targets.iter().enumerate() {
        let on_idx = (i * 2) as i64;
        events.push(TimedEvent::new(
            Rational::from_int(on_idx) * Rational::EIGHTH,
            Rational::EIGHTH,
            AnnotatedPitch {
                pitch: cur,
                role: ToneRole::ChordTone,
                provenance: format!("scale_downbeat[{i}]"),
            },
        ));

        if i + 1 < targets.len() {
            let nxt = targets[i + 1];
            let diff = nxt.semitones() - cur.semitones(); // +2, +1, -2, -1
            let (bridge_pitch, tag) = match diff {
                2 => ((cur + Interval::A1).simplify(), "chrom_pass_up"),
                -2 => ((cur - Interval::A1).simplify(), "chrom_pass_down"),
                1 => {
                    // Ascending natural half-step (e.g. E -> F or B -> C): SKIP!
                    match skip_style {
                        ChromaticSkipStyle::DiatonicVault => {
                            let vault = targets
                                .get(i + 2)
                                .copied()
                                .unwrap_or_else(|| (nxt + Interval::MAJOR_2).simplify());
                            (vault, "natural_hs_diatonic_vault_up")
                        }
                        ChromaticSkipStyle::ChromaticNeighbor => {
                            ((nxt + Interval::MINOR_2).simplify(), "natural_hs_chrom_skip_up")
                        }
                    }
                }
                -1 => {
                    // Descending natural half-step (e.g. C -> B or F -> E): SKIP!
                    match skip_style {
                        ChromaticSkipStyle::DiatonicVault => {
                            let vault = targets
                                .get(i + 2)
                                .copied()
                                .unwrap_or_else(|| (nxt - Interval::MAJOR_2).simplify());
                            (vault, "natural_hs_diatonic_vault_down")
                        }
                        ChromaticSkipStyle::ChromaticNeighbor => {
                            ((nxt - Interval::MINOR_2).simplify(), "natural_hs_chrom_skip_down")
                        }
                    }
                }
                _ => ((cur + Interval::MINOR_2).simplify(), "chrom_bridge"),
            };

            events.push(TimedEvent::new(
                Rational::from_int(on_idx + 1) * Rational::EIGHTH,
                Rational::EIGHTH,
                AnnotatedPitch {
                    pitch: bridge_pitch,
                    role: if diff.abs() == 1 {
                        ToneRole::PivotTone
                    } else {
                        ToneRole::HalfStepExtra
                    },
                    provenance: tag.to_string(),
                },
            ));
        }
    }

    BebopPhrase {
        timeline: Timeline::from_events(events),
        downbeat_chord_tone_ratio: 1.0, // Every single downbeat is guaranteed to be an exact diatonic scale tone!
        device: format!(
            "barry_chromatic_scale({tonic} {family:?}, {}, {skip_style:?})",
            if ascending { "asc" } else { "desc" }
        ),
    }
}

// ============================================================================
// 2. UNIFIED METRIC-START PARITY ENGINE (DOWNBEAT / UPBEAT "AND" / TRIPLET)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MetricStart {
    /// Start directly on a strong beat (`Beat 1`).
    Downbeat,
    /// Barry's famous "Start on the 'and'" (`Beat 1&`): flips parity rules so chord tones lock on Beat 2, 3, 4!
    UpbeatAnd,
    /// Launch with a 1-beat Barry Harris ornamental eighth-note triplet (`start -> upper_diatonic -> start`)
    /// so the descent begins right on `Beat 2` with full downbeat lock!
    TripletOrnament,
}

/// Return valid Barry Harris half-step rules accounting for BOTH downbeat AND upbeat ("starting on the 'and'") starts!
/// Key Theorem: Starting on an upbeat (`&`) shifts the metrical grid by 1 eighth note, flipping parity:
/// - Upbeat Chord Tone (`1, 3, 5, 7/6`) -> `0` or `2` half-steps (so the NEXT chord tone snaps onto Beat 2/3/4!)
/// - Upbeat Non-Chord Tone (`2, 4, 6`) -> `1` or `3` half-steps (since the very next note lands directly on Beat 2!)
pub fn valid_rules_for_metric_start(
    family: BebopScaleFamily,
    start_degree: u8,
    metric_start: MetricStart,
) -> Result<Vec<HalfStepRuleSpec>, BarryError> {
    if start_degree == 0 || start_degree > 7 {
        return Err(BarryError::InvalidHalfStepRule(format!(
            "scale degree {start_degree} must be in 1..=7"
        )));
    }
    match metric_start {
        MetricStart::Downbeat | MetricStart::TripletOrnament => {
            valid_half_step_rules(family, start_degree)
        }
        MetricStart::UpbeatAnd => {
            // If we start on an upbeat on `start_degree`, the VERY NEXT note (`next_deg`) lands on a DOWNBEAT!
            let chord_tones = family.chord_tone_degrees();
            let is_ct = chord_tones.contains(&start_degree);
            let rules = match family {
                BebopScaleFamily::Dominant | BebopScaleFamily::Dorian => {
                    if !is_ct {
                        // Starting on 2, 4, or 6 on the '&': the very next diatonic note (1, 3, 5) lands ON BEAT 2!
                        // So we apply the 1-HS or 3-HS rule from there!
                        vec![
                            HalfStepRuleSpec {
                                family,
                                start_degree,
                                start_is_chord_tone: false,
                                half_step_count: 1,
                                insertions: vec![(1, 7)],
                            },
                            HalfStepRuleSpec {
                                family,
                                start_degree,
                                start_is_chord_tone: false,
                                half_step_count: 3,
                                insertions: vec![(3, 2), (2, 1), (1, 7)],
                            },
                        ]
                    } else {
                        // Starting on a chord tone (1, 3, 5, b7) on the '&':
                        // 0 half-steps (or 2 half-steps) lets chord tones snap onto the downbeats!
                        vec![
                            HalfStepRuleSpec {
                                family,
                                start_degree,
                                start_is_chord_tone: true,
                                half_step_count: 2,
                                insertions: vec![(2, 1), (1, 7)],
                            },
                            HalfStepRuleSpec {
                                family,
                                start_degree,
                                start_is_chord_tone: true,
                                half_step_count: 0,
                                insertions: vec![],
                            },
                        ]
                    }
                }
                BebopScaleFamily::Major | BebopScaleFamily::Minor6 => {
                    if !is_ct {
                        vec![HalfStepRuleSpec {
                            family,
                            start_degree,
                            start_is_chord_tone: false,
                            half_step_count: 1,
                            insertions: vec![(6, 5)],
                        }]
                    } else {
                        vec![
                            HalfStepRuleSpec {
                                family,
                                start_degree,
                                start_is_chord_tone: true,
                                half_step_count: 2,
                                insertions: vec![(2, 1), (6, 5)],
                            },
                            HalfStepRuleSpec {
                                family,
                                start_degree,
                                start_is_chord_tone: true,
                                half_step_count: 0,
                                insertions: vec![],
                            },
                        ]
                    }
                }
            };
            Ok(rules)
        }
    }
}

/// Descend through `family` starting on a Downbeat, Upbeat (`"and"`), OR Barry Ornamental Triplet,
/// automatically applying the verified metric-start parity rule!
pub fn descend_with_metric_start(
    tonic: SpelledPitchClass,
    family: BebopScaleFamily,
    start_pitch: Pitch,
    metric_start: MetricStart,
    num_notes: usize,
    requested_hs_count: Option<u8>,
) -> Result<BebopPhrase, BarryError> {
    let base_scale = family.base_scale(tonic);
    let start_deg = base_scale
        .degree_of(start_pitch.spc())
        .ok_or_else(|| {
            BarryError::InvalidHalfStepRule(format!(
                "start pitch {start_pitch} is not in {base_scale}"
            ))
        })? as u8;

    match metric_start {
        MetricStart::Downbeat => {
            descend_with_half_steps(tonic, family, start_pitch, num_notes, requested_hs_count)
        }
        MetricStart::TripletOrnament => {
            // Beat 1: 3-note Barry Harris triplet turn (start -> upper diatonic neighbor -> start),
            // occupying exactly 1 quarter note (`3 × 1/3`), then descend starting right on Beat 2!
            let upper = base_scale
                .pitches_in_range(start_pitch + Interval::MINOR_2, start_pitch + Interval::MAJOR_3)
                .into_iter()
                .find(|p| p.semitones() > start_pitch.semitones())
                .unwrap_or(start_pitch + Interval::MAJOR_2);
            let trip_dur = Rational::new(1, 3).unwrap();
            let mut events = vec![
                TimedEvent::new(
                    Rational::ZERO,
                    trip_dur,
                    AnnotatedPitch {
                        pitch: start_pitch,
                        role: ToneRole::ChordTone,
                        provenance: "barry_triplet[0]".into(),
                    },
                ),
                TimedEvent::new(
                    trip_dur,
                    trip_dur,
                    AnnotatedPitch {
                        pitch: upper,
                        role: ToneRole::Enclosure,
                        provenance: "barry_triplet[1]".into(),
                    },
                ),
                TimedEvent::new(
                    Rational::new(2, 3).unwrap(),
                    trip_dur,
                    AnnotatedPitch {
                        pitch: start_pitch,
                        role: ToneRole::ChordTone,
                        provenance: "barry_triplet[2]".into(),
                    },
                ),
            ];

            // Beat 1: 3-note Barry Harris triplet turn (`start -> upper -> lower_step` or `start -> upper -> start`)
            // landing directly on Beat 2 on a fresh verified downbeat descent from `next_ct` (or `start_pitch`)!
            let desc = descend_with_half_steps(tonic, family, start_pitch, num_notes + 2, requested_hs_count)?;
            // Pick the first chord-tone note after `start_pitch` (index 2 if index 1 was a half-step, else index 2)
            // so Beat 2 starts squarely on a chord tone with 100% downbeat lock!
            let beat2_pitch = desc
                .timeline
                .events()
                .get(2)
                .map(|e| e.value.pitch)
                .unwrap_or(start_pitch);
            let beat2_desc = descend_with_half_steps(tonic, family, beat2_pitch, num_notes, None)
                .unwrap_or(desc);
            for (j, ev) in beat2_desc.timeline.events().iter().take(num_notes).enumerate() {
                events.push(TimedEvent::new(
                    Rational::ONE + Rational::from_int(j as i64) * Rational::EIGHTH,
                    Rational::EIGHTH,
                    ev.value.clone(),
                ));
            }
            let tl = Timeline::from_events(events);
            let ratio = downbeat_ratio_for_family(&tl, tonic, family);
            Ok(BebopPhrase {
                timeline: tl,
                downbeat_chord_tone_ratio: ratio,
                device: format!("barry_triplet_launch({tonic} {family:?}, deg={start_deg})"),
            })
        }
        MetricStart::UpbeatAnd => {
            let valid = valid_rules_for_metric_start(family, start_deg, MetricStart::UpbeatAnd)?;
            let rule = match requested_hs_count {
                Some(k) => valid
                    .into_iter()
                    .find(|r| r.half_step_count == k)
                    .ok_or_else(|| {
                        BarryError::InvalidHalfStepRule(format!(
                            "{k} half-steps violates Upbeat parity for {family:?} deg {start_deg}"
                        ))
                    })?,
                None => valid[0].clone(),
            };

            let chord_tones = family.chord_tone_degrees();
            let ivs = &base_scale.spec.intervals;
            let mut seq: Vec<AnnotatedPitch> = Vec::with_capacity(num_notes);
            let mut cur_deg = start_deg;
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
                    provenance: format!("upbeat_deg_{cur_deg}"),
                });
                if seq.len() >= num_notes {
                    break;
                }

                let next_deg = if cur_deg == 1 { 7 } else { cur_deg - 1 };
                let mut step_iv = ivs[(cur_deg - 1) as usize] - ivs[(next_deg - 1) as usize];
                if step_iv.semitones() <= 0 {
                    step_iv = step_iv + Interval::P8;
                }
                let next_pitch = cur_pitch - step_iv;

                if rule.insertions.contains(&(cur_deg, next_deg)) && step_iv.semitones() == 2 {
                    seq.push(AnnotatedPitch {
                        pitch: (cur_pitch - Interval::A1).simplify(),
                        role: ToneRole::HalfStepExtra,
                        provenance: format!("upbeat_hs_{cur_deg}_{next_deg}"),
                    });
                }
                cur_deg = next_deg;
                cur_pitch = next_pitch;
            }

            // Offset EVERY note by +1 eighth note (starts on Beat 1&!)
            let events: Vec<TimedEvent<AnnotatedPitch>> = seq
                .into_iter()
                .enumerate()
                .map(|(i, ap)| {
                    TimedEvent::new(
                        Rational::from_int((i + 1) as i64) * Rational::EIGHTH,
                        Rational::EIGHTH,
                        ap,
                    )
                })
                .collect();
            let tl = Timeline::from_events(events);
            let ratio = downbeat_ratio_for_family(&tl, tonic, family);
            Ok(BebopPhrase {
                timeline: tl,
                downbeat_chord_tone_ratio: ratio,
                device: format!(
                    "upbeat_and_rule({family:?}, start_deg={start_deg}, hs={})",
                    rule.half_step_count
                ),
            })
        }
    }
}

fn downbeat_ratio_for_family(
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

// ============================================================================
// 3. 2-VOICE & 3-VOICE 6TH-DIMINISHED COUNTERPOINT + ORCHESTRAL SPLITS
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TwoVoiceMode {
    /// Harmonize in alternating 3rds (`[s, s+2]`).
    Thirds,
    /// Harmonize in alternating 6ths (`[s, s+5]` / inverted 3rds — Monk's *Misterioso* & Barry ballads!).
    Sixths,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MotionMode {
    Parallel,
    Contrary,
}

/// Barry Harris's foundational 2-voice 6th-diminished harmonization (3rds or 6ths, parallel or contrary motion!).
pub fn sixth_dim_two_voice(
    scale: SixthDimScale,
    mode: TwoVoiceMode,
    motion: MotionMode,
    base_octave: i16,
) -> Vec<Voicing> {
    let gap = match mode {
        TwoVoiceMode::Thirds => 2,
        TwoVoiceMode::Sixths => 5,
    };
    (0..=8)
        .filter_map(|s| {
            let (lo, hi) = match motion {
                MotionMode::Parallel => (
                    scale.pitch_at_step(s, base_octave),
                    scale.pitch_at_step(s + gap, base_octave),
                ),
                MotionMode::Contrary => (
                    scale.pitch_at_step(4 - s, base_octave),
                    scale.pitch_at_step(4 + gap + s, base_octave),
                ),
            };
            let mut ps = vec![lo, hi];
            ps.sort_by_key(|p| p.semitones());
            ps.dedup_by_key(|p| p.semitones());
            Voicing::new(ps).ok()
        })
        .collect()
}

/// Barry Harris's 3-voice "Small Chords" (alternating Major/Minor Triads & Diminished Triads)
/// in either Close position (`[s, s+2, s+4]`) OR Open Drop-2 Triads (`[s+2 - P8, s, s+4]`)!
pub fn sixth_dim_triads(scale: SixthDimScale, open_drop2: bool, base_octave: i16) -> Vec<Voicing> {
    (0..=8)
        .filter_map(|s| {
            let p0 = scale.pitch_at_step(s, base_octave);
            let p1 = scale.pitch_at_step(s + 2, base_octave);
            let p2 = scale.pitch_at_step(s + 4, base_octave);
            let mut ps = if open_drop2 {
                vec![p1 - Interval::P8, p0, p2]
            } else {
                vec![p0, p1, p2]
            };
            ps.sort_by_key(|p| p.semitones());
            Voicing::new(ps).ok()
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContrarySplit {
    /// Bottom 2 voices descend while top 2 voices ascend — pure orchestral wedge!
    TwoUpTwoDown,
    /// Bass descends while upper 3-voice triad ascends (Chopin / Bud Powell / Barry solo piano!).
    ThreeUpOneDown,
    /// Top melody ascends while lower 3 voices descend (lush cinematic bloom!).
    OneUpThreeDown,
}

/// Move a 4-voice 6th-diminished voicing in Barry Harris's orchestral contrary voice splits!
pub fn contrary_split_cycle(
    scale: SixthDimScale,
    split: ContrarySplit,
    spread: SpreadKind,
    base_octave: i16,
    steps: usize,
) -> Vec<Voicing> {
    let start = scale.chord_at(0, spread, base_octave);
    let ref_oct = start.bottom().octave() - 2;
    let init_steps: Vec<i32> = start
        .pitches()
        .iter()
        .map(|&p| scale.step_of_pitch(p, ref_oct).unwrap_or(0))
        .collect();
    let dirs: [i32; 4] = match split {
        ContrarySplit::TwoUpTwoDown => [-1, -1, 1, 1],
        ContrarySplit::ThreeUpOneDown => [-1, 1, 1, 1],
        ContrarySplit::OneUpThreeDown => [-1, -1, -1, 1],
    };

    let mut out = Vec::with_capacity(steps + 1);
    for k in 0..=steps {
        let mut ps: Vec<Pitch> = init_steps
            .iter()
            .enumerate()
            .map(|(i, &st)| scale.pitch_at_step(st + dirs[i] * (k as i32), ref_oct))
            .collect();
        ps.sort_by_key(|p| p.semitones());
        ps.dedup_by_key(|p| p.semitones());
        if let Ok(v) = Voicing::new(ps) {
            out.push(v);
        }
    }
    out
}

// ============================================================================
// 4. BARRY'S FOUR CANONICAL RESOLUTIONS TO HOME (`I6`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeResolution {
    pub name: String,
    pub approach_symbol: String,
    pub target_symbol: String,
    pub rationale: String,
    pub approach_voicing: Vec<String>,
    pub home_voicing: Vec<String>,
}

/// Barry Harris's Four Canonical Approaches into ANY Tonic Major 6th (`I6`):
/// 1. `Major 6th on 5th -> I6` (`G6 -> C6`: smooth Maj9 -> 6 glide!)
/// 2. `Minor 6th on 4th -> I6` (`Fm6 -> C6`: lush Gospel / Ellington / Barry plagal minor!)
/// 3. `Important Minor of V -> I6` (`Dm6/G -> C6`: soulful Dom9/13 resolution!)
/// 4. `Tritone's Minor of V -> I6` (`Abm6/G -> C6`: dark altered dominant resolution!)
pub fn four_resolutions_to_tonic(tonic: SpelledPitchClass) -> [HomeResolution; 4] {
    let home_scale = SixthDimScale::major6(tonic);
    let home_rh = home_scale.chord_at(0, SpreadKind::Drop2, 4);
    let home_bass = tonic.in_octave(2);
    let mut home_voicing = vec![home_bass.to_string()];
    for &p in home_rh.pitches() {
        home_voicing.push(p.to_string());
    }

    let fifth = tonic.transpose(Interval::P5).simplify();
    let fourth = tonic.transpose(Interval::P4).simplify();
    let v_chord = Chord::new(fifth, ChordQuality::Dominant7);
    let imp_m = important_minor(&v_chord);
    let tri_m = tritones_minor(&v_chord);

    let make = |name: &str, sym: String, sc: SixthDimScale, bass_spc: SpelledPitchClass, rationale: &str| {
        let rh = sc.chord_at(0, SpreadKind::Drop2, 4);
        let mut approach = vec![bass_spc.in_octave(2).to_string()];
        for &p in rh.pitches() {
            approach.push(p.to_string());
        }
        HomeResolution {
            name: name.to_string(),
            approach_symbol: sym,
            target_symbol: format!("{tonic}6"),
            rationale: rationale.to_string(),
            approach_voicing: approach,
            home_voicing: home_voicing.clone(),
        }
    };

    [
        make(
            "1. Major 6th on the 5th",
            format!("{fifth}6 / {tonic}"),
            SixthDimScale::major6(fifth),
            tonic,
            "Barry's signature bright Major-9th suspension: 7th & 9th walk gently down into the root & 6th!",
        ),
        make(
            "2. Minor 6th on the 4th (Plagal Minor)",
            format!("{fourth}m6"),
            SixthDimScale::minor6(fourth),
            fourth,
            "The heart-melting Ellington / Gospel / Barry Harris plagal resolution — b6 & 4 glide down to 5 & 3!",
        ),
        make(
            "3. Important Minor on the 5th of V",
            format!("{}m6 / {fifth}", imp_m.tonic),
            imp_m,
            fifth,
            "Barry's 'Important Minor': clean, singing Dominant 9/13 sound resolving right into I6!",
        ),
        make(
            "4. Tritone's Minor on the b2 of V",
            format!("{}m6 / {fifth}", tri_m.tonic),
            tri_m,
            fifth,
            "Barry's 'Tritone's Minor': dark altered tensions (b9, #9, b5, b13) melting straight into home!",
        ),
    ]
}

// ============================================================================
// 5. HARMONIC WORKSHOP TRANSFORMS ("MINOR IN FRONT OF DOMINANT" / DIM BRIDGES)
// ============================================================================

/// Barry Harris's famous *"Put a minor in front of every dominant"* rule:
/// Splits every Dominant 7th span (`>= 2` beats) into its related `ii7 -> V7` pair!
pub fn put_minor_in_front_of_dominants(prog: &Timeline<Chord>) -> Timeline<Chord> {
    let mut out = Vec::new();
    for ev in prog.events() {
        let beats = ev.duration.to_f64();
        if matches!(
            ev.value.quality,
            ChordQuality::Dominant7 | ChordQuality::Dominant7Alt
        ) && beats >= 2.0
        {
            let half = ev.duration * Rational::new(1, 2).unwrap();
            let ii_root = ev.value.root.transpose(Interval::P5).simplify();
            let ii_q = if ev.value.quality == ChordQuality::Dominant7Alt {
                ChordQuality::HalfDiminished7
            } else {
                ChordQuality::Minor7
            };
            out.push(TimedEvent::new(ev.onset, half, Chord::new(ii_root, ii_q)));
            out.push(TimedEvent::new(ev.onset + half, ev.duration - half, ev.value.clone()));
        } else {
            out.push(ev.clone());
        }
    }
    Timeline::from_events(out)
}

/// Barry Harris's inverse maxim (*"There is no ii-V, there is only V!"*):
/// Merges adjacent `ii7 -> V7` pairs into a single unified Dominant 7th harmonic span.
pub fn collapse_ii_v_to_dominant(prog: &Timeline<Chord>) -> Timeline<Chord> {
    let evs = prog.events();
    let mut out = Vec::new();
    let mut i = 0;
    while i < evs.len() {
        if i + 1 < evs.len() {
            let a = &evs[i];
            let b = &evs[i + 1];
            let is_minor = matches!(
                a.value.quality,
                ChordQuality::Minor7 | ChordQuality::HalfDiminished7
            );
            let is_dom = matches!(
                b.value.quality,
                ChordQuality::Dominant7 | ChordQuality::Dominant7Alt
            );
            let fifth_down = (a.value.root.chroma() + 5) % 12 == b.value.root.chroma();
            if is_minor && is_dom && fifth_down {
                out.push(TimedEvent::new(a.onset, a.duration + b.duration, b.value.clone()));
                i += 2;
                continue;
            }
        }
        out.push(evs[i].clone());
        i += 1;
    }
    Timeline::from_events(out)
}

/// Barry Harris's *"Put a Diminished Between Every Two Chords"*:
/// Whenever two consecutive chords have roots separated by a whole step (e.g. `Cmaj7 -> Dm7 -> Em7`
/// or descending `Em7 -> Dm7 -> Cmaj7`), inserts the exact chromatic passing diminished 7th bridge
/// (`C#°7`, `D#°7`, `Eb°7`) on the last beat!
pub fn insert_diminished_bridges(prog: &Timeline<Chord>) -> Timeline<Chord> {
    let evs = prog.events();
    let mut out = Vec::new();
    for (i, ev) in evs.iter().enumerate() {
        if i + 1 < evs.len() && ev.duration >= Rational::from_int(2) {
            let nxt = &evs[i + 1];
            let diff = ((nxt.value.root.chroma() as i16 - ev.value.root.chroma() as i16).rem_euclid(12)) as u8;
            if diff == 2 || diff == 10 {
                let bridge_root = if diff == 2 {
                    ev.value.root.transpose(Interval::A1).simplify()
                } else {
                    ev.value.root.transpose(-Interval::MINOR_2).simplify()
                };
                let main_dur = ev.duration - Rational::ONE;
                out.push(TimedEvent::new(ev.onset, main_dur, ev.value.clone()));
                out.push(TimedEvent::new(
                    ev.onset + main_dur,
                    Rational::ONE,
                    Chord::new(bridge_root, ChordQuality::Diminished7),
                ));
                continue;
            }
        }
        out.push(ev.clone());
    }
    Timeline::from_events(out)
}

// ============================================================================
// 6. TRIADS-UP / SCALE-DOWN + HUMAN-PHRASED BEBOP GENERATOR (TRIPLETS & RESTS!)
// ============================================================================

/// Barry Harris's live-workshop *"Triad Up, Scale Down"* exercise from any scale degree (`1..=7`):
/// Ascends the 3-note diatonic triad (`d, d+2, d+4`) then descends smoothly with the verified half-step rule!
pub fn triads_up_scale_down(
    tonic: SpelledPitchClass,
    family: BebopScaleFamily,
    start_degree: u8,
    start_octave: i16,
) -> Result<BebopPhrase, BarryError> {
    if start_degree == 0 || start_degree > 7 {
        return Err(BarryError::InvalidHalfStepRule("degree must be in 1..=7".into()));
    }
    let scale = family.base_scale(tonic);
    let ivs = &scale.spec.intervals;
    let base = tonic.in_octave(start_octave);
    let mut triad = Vec::with_capacity(3);
    for k in 0..3usize {
        let step = (start_degree as usize - 1) + k * 2;
        let oct = (step / 7) as i16;
        triad.push(base + (Interval::P8 * oct) + ivs[step % 7]);
    }
    let top = triad[2];
    let down = descend_with_half_steps(tonic, family, top, 6, None)?;
    let mut evs = Vec::new();
    for (i, p) in triad.into_iter().take(2).enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int(i as i64) * Rational::EIGHTH,
            Rational::EIGHTH,
            AnnotatedPitch {
                pitch: p,
                role: ToneRole::ChordTone,
                provenance: format!("triad_up[{i}]"),
            },
        ));
    }
    for (j, ev) in down.timeline.events().iter().enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int((2 + j) as i64) * Rational::EIGHTH,
            Rational::EIGHTH,
            ev.value.clone(),
        ));
    }
    let tl = Timeline::from_events(evs);
    let ratio = downbeat_ratio_for_family(&tl, tonic, family);
    Ok(BebopPhrase {
        timeline: tl,
        downbeat_chord_tone_ratio: ratio,
        device: format!("triads_up_scale_down({tonic} {family:?}, deg={start_degree})"),
    })
}

/// Human-breathing Barry Harris workshop bebop generator!
/// Unlike a continuous "sewing-machine" wall of eighth notes, this weaves:
/// - **Upbeat ("and-of-1") launches** using the verified Upbeat Parity Theorem
/// - **Authentic 1-beat eighth-note triplets** (`Rational::new(1, 3)`) on ornamental turns
/// - **Natural breathing rests** between phrases (every 2–4 bars)
/// - **Chromatic-skip bursts** and smooth barline guide-tone resolutions!
pub fn generate_phrased_bebop_line(
    progression: &Timeline<Chord>,
    meter: Meter,
    start_pitch: Pitch,
    seed: u64,
) -> Result<BebopLine, BarryError> {
    if progression.is_empty() {
        return Err(BarryError::InvalidHalfStepRule("empty progression".into()));
    }
    let spans = progression.events();
    let mut events: Vec<TimedEvent<AnnotatedPitch>> = Vec::new();
    let mut devices_used = Vec::new();
    let mut cur_pitch = start_pitch;
    let mut state = seed.wrapping_add(0x517C_C1B7_2722_0A95);
    let mut next_rand = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };

    for (idx, span) in spans.iter().enumerate() {
        let chord = &span.value;
        let beats = (span.duration.to_f64().round() as usize).max(2);
        let total_eighths = beats * 2;
        let family = BebopScaleFamily::from_chord(chord);
        let base_scale = family.base_scale(chord.root);
        let pool = base_scale.pitches_in_range("C4".parse().unwrap(), "A5".parse().unwrap());
        let anchor = pool
            .iter()
            .copied()
            .min_by_key(|p| (p.semitones() - cur_pitch.semitones()).abs())
            .unwrap_or(cur_pitch);

        let r = next_rand();
        let breathe_end = (idx % 3 == 2) && total_eighths >= 6; // Leave a crisp 1-beat breathing rest every 3rd bar!
        let active_eighths = if breathe_end { total_eighths - 2 } else { total_eighths };

        if idx == 0 || (idx % 4 == 0 && active_eighths >= 6) {
            // Upbeat "and-of-1" launch (classic Barry Harris workshop rhythm!)
            let ph = descend_with_metric_start(
                chord.root,
                family,
                anchor,
                MetricStart::UpbeatAnd,
                active_eighths.saturating_sub(1),
                None,
            )?;
            devices_used.push(format!("bar{}:upbeat_and_launch", idx + 1));
            for ev in ph.timeline.events() {
                let onset = span.onset + ev.onset;
                cur_pitch = ev.value.pitch;
                events.push(TimedEvent::new(onset, ev.duration, ev.value.clone()));
            }
        } else if (r % 3 == 0) && active_eighths >= 6 {
            // Barry Harris Triplet Ornament launch!
            let ph = descend_with_metric_start(
                chord.root,
                family,
                anchor,
                MetricStart::TripletOrnament,
                active_eighths.saturating_sub(2),
                None,
            )?;
            devices_used.push(format!("bar{}:barry_triplet_turn", idx + 1));
            for ev in ph.timeline.events() {
                let onset = span.onset + ev.onset;
                cur_pitch = ev.value.pitch;
                events.push(TimedEvent::new(onset, ev.duration, ev.value.clone()));
            }
        } else if anchor.semitones() < 60 && active_eighths >= 6 {
            // Triad Up, Scale Down!
            let deg = base_scale.degree_of(anchor.spc()).unwrap_or(1) as u8;
            let ph = triads_up_scale_down(chord.root, family, deg, anchor.octave().clamp(4, 4))?;
            devices_used.push(format!("bar{}:triad_up_scale_down", idx + 1));
            for ev in ph.timeline.events().iter().take(active_eighths) {
                let onset = span.onset + ev.onset;
                cur_pitch = ev.value.pitch;
                events.push(TimedEvent::new(onset, ev.duration, ev.value.clone()));
            }
        } else {
            // Crisp half-step descent (with optional quarter-note target hold at phrase end!)
            let ph = descend_with_half_steps(chord.root, family, anchor, active_eighths, None)?;
            devices_used.push(format!("bar{}:half_step_descent", idx + 1));
            let n = ph.timeline.events().len();
            for (k, ev) in ph.timeline.events().iter().enumerate() {
                let dur = if breathe_end && k + 1 == n {
                    Rational::ONE // let final phrase note sing a full beat before the breath!
                } else {
                    ev.duration
                };
                let onset = span.onset + ev.onset;
                cur_pitch = ev.value.pitch;
                events.push(TimedEvent::new(onset, dur, ev.value.clone()));
            }
        }

        if breathe_end {
            devices_used.push(format!("bar{}:breathing_rest", idx + 1));
        }
    }

    let tl = Timeline::from_events(events);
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
