//! Spaced-Repetition Daily Barry Harris Trainer (Deterministic Drill Generator + SM-2 Grader).
//!
//! Generates interactive ear-training, keyboard/MIDI/mic, and harmonic theory drills across
//! 5 Barry Harris curriculum categories (`sixth_dim_inversion`, `borrow_chord`,
//! `half_step_parity`, `dim_parent_ear`, `upper_structure`) with exact SuperMemo SM-2 scheduling.

use amadeus_core::{Chord, ChordQuality, Pitch, SpelledPitchClass, SpellingPreference, SymbolStyle};
use serde::{Deserialize, Serialize};

use crate::borrowing::all_borrows;
use crate::error::BarryError;
use crate::genesis::{diminished_parent_of, DiminishedParent};
use crate::lattice::dominant_eight_triads;
use crate::melody::{valid_half_step_rules, BebopScaleFamily};
use crate::sixth_dim::{SixthDimKind, SixthDimScale, SpreadKind};

/// One selectable multiple-choice option for a Barry Trainer drill.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrillChoice {
    pub label: String,
    pub value: String,
    pub midi: Vec<u8>,
}

/// Complete deterministic drill payload consumed by CLI, Python, WASM, and `practice.html`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BarryDrill {
    pub id: String,
    pub category: String,
    pub prompt: String,
    pub hint: String,
    pub key: String,
    pub chord_symbol: String,
    pub reference_midi: Vec<u8>,
    pub expected_pcs: Vec<u8>,
    pub choices: Vec<DrillChoice>,
    pub correct_value: String,
    pub explanation: String,
}

/// SM-2 graded evaluation of a user's answer (multiple-choice OR live MIDI/Mic pitch-class set).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BarryDrillGrade {
    pub correct: bool,
    /// SuperMemo SM-2 quality score (`0..=5`; `>= 3` passes and advances interval).
    pub quality: u8,
    pub feedback: String,
    pub explanation: String,
    pub next_ease: f64,
    pub next_interval_days: f64,
    pub next_reps: u32,
}

fn mix_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

const KEYS_EASY: [SpelledPitchClass; 4] = [
    SpelledPitchClass::C,
    SpelledPitchClass::F,
    SpelledPitchClass::BB,
    SpelledPitchClass::G,
];

const KEYS_MED: [SpelledPitchClass; 8] = [
    SpelledPitchClass::C,
    SpelledPitchClass::F,
    SpelledPitchClass::BB,
    SpelledPitchClass::EB,
    SpelledPitchClass::G,
    SpelledPitchClass::D,
    SpelledPitchClass::AB,
    SpelledPitchClass::A,
];

const KEYS_ALL: [SpelledPitchClass; 12] = [
    SpelledPitchClass::C,
    SpelledPitchClass::DB,
    SpelledPitchClass::D,
    SpelledPitchClass::EB,
    SpelledPitchClass::E,
    SpelledPitchClass::F,
    SpelledPitchClass::GB,
    SpelledPitchClass::G,
    SpelledPitchClass::AB,
    SpelledPitchClass::A,
    SpelledPitchClass::BB,
    SpelledPitchClass::B,
];

fn pick_key(difficulty: u8, r: u32) -> SpelledPitchClass {
    match difficulty {
        0 | 1 => KEYS_EASY[(r as usize) % KEYS_EASY.len()],
        2 => KEYS_MED[(r as usize) % KEYS_MED.len()],
        _ => KEYS_ALL[(r as usize) % KEYS_ALL.len()],
    }
}

fn voicing_midis(pitches: &[Pitch]) -> Vec<u8> {
    pitches.iter().filter_map(|p| p.midi()).collect()
}

fn unique_pcs(midis: &[u8]) -> Vec<u8> {
    let mut pcs: Vec<u8> = midis.iter().map(|&m| m % 12).collect();
    pcs.sort_unstable();
    pcs.dedup();
    pcs
}

/// Generate a deterministic Barry Harris practice drill for one of the 5 supported categories:
/// - `"sixth_dim_inversion"`
/// - `"borrow_chord"`
/// - `"half_step_parity"`
/// - `"dim_parent_ear"`
/// - `"upper_structure"`
pub fn generate_barry_drill(category: &str, difficulty: u8, seed: u32) -> BarryDrill {
    let cat_norm = category.trim().to_ascii_lowercase().replace('-', "_");
    let cat = match cat_norm.as_str() {
        "sixth_dim_inversion" | "inversion" | "sixth_dim" => "sixth_dim_inversion",
        "borrow_chord" | "borrow" | "borrowing" => "borrow_chord",
        "half_step_parity" | "half_step" | "parity" => "half_step_parity",
        "dim_parent_ear" | "dim_parent" | "parent" | "ear" => "dim_parent_ear",
        "upper_structure" | "ust" | "triads" => "upper_structure",
        _ => "sixth_dim_inversion",
    };

    let diff = difficulty.clamp(1, 3);
    let r1 = mix_u32(seed.wrapping_add(17));
    let r2 = mix_u32(r1.wrapping_add(131));
    let r3 = mix_u32(r2.wrapping_add(977));
    let tonic = pick_key(diff, r1);
    let key_str = tonic.to_string();

    match cat {
        "sixth_dim_inversion" => {
            let kinds: &[SixthDimKind] = match diff {
                1 => &[SixthDimKind::Major6Dim, SixthDimKind::Minor6Dim],
                2 => &[
                    SixthDimKind::Major6Dim,
                    SixthDimKind::Minor6Dim,
                    SixthDimKind::Dom7Dim,
                ],
                _ => &[
                    SixthDimKind::Major6Dim,
                    SixthDimKind::Minor6Dim,
                    SixthDimKind::MelodicMinor6Dim,
                    SixthDimKind::HarmonicMinor6Dim,
                    SixthDimKind::Dom7Dim,
                    SixthDimKind::Dom7b5Dim,
                ],
            };
            let kind = kinds[(r2 as usize) % kinds.len()];
            let scale = SixthDimScale::new(tonic, kind);
            let step = (r3 % 8) as i32;
            let is_dim = step % 2 == 1;
            let v = scale.chord_at(step, SpreadKind::Drop2, 4);
            let target_midis = voicing_midis(v.pitches());
            let expected_pcs = unique_pcs(&target_midis);
            let tonic_sym = scale.tonic_chord().format(SymbolStyle::Ascii);
            let dim_sym = scale.diminished_chord().format(SymbolStyle::Ascii);
            let correct_role = if is_dim { "diminished" } else { "tonic" };

            let step_names: Vec<String> = v.pitches().iter().map(|p| p.to_string()).collect();
            let v_tonic = scale.chord_at(0, SpreadKind::Drop2, 4);
            let v_dim = scale.chord_at(1, SpreadKind::Drop2, 4);

            let choices = vec![
                DrillChoice {
                    label: format!("Tonic Chord ({tonic_sym} inversion)"),
                    value: "tonic".into(),
                    midi: voicing_midis(v_tonic.pitches()),
                },
                DrillChoice {
                    label: format!("Passing Diminished ({dim_sym} inversion)"),
                    value: "diminished".into(),
                    midi: voicing_midis(v_dim.pitches()),
                },
            ];

            BarryDrill {
                id: format!("sd-inv-{key_str}-{}-{step}-{seed}", kind.name()),
                category: cat.into(),
                prompt: format!(
                    "In {key_str} {}, step {} (1-indexed) is [{}]. Is this Drop-2 grip a Tonic chord ({tonic_sym}) or the Passing Diminished ({dim_sym}) — or play its pitch classes on MIDI/Mic!",
                    kind.name().replace('_', " "),
                    step + 1,
                    step_names.join(" ")
                ),
                hint: "Even scale degrees (1, 3, 5, 6/b7) build Tonic inversions; odd degrees (2, 4, b6/#5, 7) build the Passing °7.".into(),
                key: key_str.clone(),
                chord_symbol: if is_dim { dim_sym.clone() } else { tonic_sym.clone() },
                reference_midi: target_midis,
                expected_pcs,
                choices,
                correct_value: correct_role.into(),
                explanation: format!(
                    "Step {} of {key_str} {} is {} ({}) with Drop-2 voicing [{}]. Barry's 8-note Scale of Chords strictly alternates Tonic ↔ Passing °7.",
                    step + 1,
                    kind.name().replace('_', " "),
                    if is_dim { "odd → Passing °7" } else { "even → Tonic" },
                    if is_dim { &dim_sym } else { &tonic_sym },
                    step_names.join(" ")
                ),
            }
        }
        "borrow_chord" => {
            let kinds = [
                SixthDimKind::Major6Dim,
                SixthDimKind::Minor6Dim,
                SixthDimKind::HarmonicMinor6Dim,
            ];
            let kind = kinds[(r2 as usize) % if diff == 1 { 2 } else { 3 }];
            let scale = SixthDimScale::new(tonic, kind);
            let base = scale.chord_at(0, SpreadKind::Drop2, 4);
            let borrow_count = if diff >= 3 && r3 % 2 == 1 { 2 } else { 1 };
            let borrows = all_borrows(&base, &scale, borrow_count);
            let picked = &borrows[(r3 as usize) % borrows.len().max(1)];
            let target_midis = voicing_midis(picked.voicing.pitches());
            let expected_pcs = unique_pcs(&target_midis);
            let correct_sym = picked
                .detected_symbol
                .clone()
                .unwrap_or_else(|| {
                    picked
                        .voicing
                        .pitches()
                        .iter()
                        .map(|p| p.to_string())
                        .collect::<Vec<_>>()
                        .join("-")
                });

            let mut choices: Vec<DrillChoice> = Vec::new();
            let mut seen = Vec::new();
            for b in &borrows {
                let sym = b
                    .detected_symbol
                    .clone()
                    .unwrap_or_else(|| {
                        b.voicing
                            .pitches()
                            .iter()
                            .map(|p| p.to_string())
                            .collect::<Vec<_>>()
                            .join("-")
                    });
                if !seen.contains(&sym) {
                    seen.push(sym.clone());
                    choices.push(DrillChoice {
                        label: sym.clone(),
                        value: sym,
                        midi: voicing_midis(b.voicing.pitches()),
                    });
                }
                if choices.len() >= 4 {
                    break;
                }
            }
            if !seen.contains(&correct_sym) {
                choices.push(DrillChoice {
                    label: correct_sym.clone(),
                    value: correct_sym.clone(),
                    midi: target_midis.clone(),
                });
            }

            let base_names: Vec<String> = base.pitches().iter().map(|p| p.to_string()).collect();
            let target_names: Vec<String> =
                picked.voicing.pitches().iter().map(|p| p.to_string()).collect();
            let base_sym = scale.tonic_chord().format(SymbolStyle::Ascii);

            BarryDrill {
                id: format!("borrow-{key_str}-{}-{borrow_count}-{seed}", kind.name()),
                category: cat.into(),
                prompt: format!(
                    "Start on {base_sym} [{}] in {key_str} {}. Borrow {borrow_count} note(s) from the passing °7 to form [{}]. What jazz chord is produced?",
                    base_names.join(" "),
                    kind.name().replace('_', " "),
                    target_names.join(" ")
                ),
                hint: "Listen for which tonic note stepped by 1 scale degree into the neighboring °7 — e.g. 6→7 turns Maj6 into Maj7, 5→b6 creates a lush bVI/altered color.".into(),
                key: key_str.clone(),
                chord_symbol: correct_sym.clone(),
                reference_midi: target_midis,
                expected_pcs,
                choices,
                correct_value: correct_sym.clone(),
                explanation: format!(
                    "Borrowing {borrow_count} voice(s) from {}'s passing {} turns {} into {} [{}].",
                    scale.tonic,
                    scale.diminished_chord().format(SymbolStyle::Ascii),
                    base_sym,
                    correct_sym,
                    target_names.join(" ")
                ),
            }
        }
        "half_step_parity" => {
            let fams = [
                BebopScaleFamily::Dominant,
                BebopScaleFamily::Major,
                BebopScaleFamily::Minor6,
            ];
            let fam = fams[(r2 as usize) % fams.len()];
            let deg = ((r3 % 7) + 1) as u8;
            let rules = valid_half_step_rules(fam, deg).unwrap_or_default();
            let best_count = rules.first().map(|r| r.half_step_count).unwrap_or(1);
            let base_scale = fam.base_scale(tonic);
            let start_p = base_scale
                .degree(deg as i32)
                .unwrap_or(tonic)
                .in_octave(5);
            let ref_midi = start_p.midi().map(|m| vec![m]).unwrap_or_else(|| vec![72]);
            let expected_pcs = vec![start_p.chroma()];
            let fam_label = match fam {
                BebopScaleFamily::Dominant => "Dominant (Mixolydian)",
                BebopScaleFamily::Major => "Major (Ionian)",
                _ => "Minor (Dorian/m6)",
            };

            let choices = [0u8, 1, 2, 3]
                .into_iter()
                .map(|n| DrillChoice {
                    label: format!("{n} half-step{}", if n == 1 { "" } else { "s" }),
                    value: n.to_string(),
                    midi: ref_midi.clone(),
                })
                .collect();

            let valid_list: Vec<String> = rules
                .iter()
                .map(|r| r.half_step_count.to_string())
                .collect();

            BarryDrill {
                id: format!("parity-{key_str}-{fam:?}-deg{deg}-{seed}"),
                category: cat.into(),
                prompt: format!(
                    "Descending a {key_str} {fam_label} scale starting on Beat 1 from scale degree {deg} ({start_p}): how many Barry Harris chromatic half-steps lock chord tones onto every downbeat?"
                ),
                hint: "Starting on a chord tone (1, 3, 5, b7/6) uses an odd/1-or-3 half-step rule on Dominant/Major; non-chord tones (2, 4, 6) use 0 or 2 half-steps to snap Beat 2 onto a chord tone!".into(),
                key: key_str.clone(),
                chord_symbol: format!("{key_str} {fam_label}"),
                reference_midi: ref_midi,
                expected_pcs,
                choices,
                correct_value: best_count.to_string(),
                explanation: format!(
                    "From degree {deg} ({start_p}) in {key_str} {fam_label}, valid Barry rhythmic-parity rules are [{}] half-step(s) (canonical choice: {best_count}).",
                    valid_list.join(", ")
                ),
            }
        }
        "dim_parent_ear" => {
            let dom_chord = Chord::new(tonic, ChordQuality::Dominant7);
            let parent = diminished_parent_of(&dom_chord).unwrap_or(DiminishedParent::D2);
            let parent_id = match parent {
                DiminishedParent::D0 => "D0",
                DiminishedParent::D1 => "D1",
                DiminishedParent::D2 => "D2",
            };
            let ref_midis: Vec<u8> = parent
                .pcs()
                .iter()
                .map(|&pc| 60 + pc)
                .collect();
            let expected_pcs = parent.pcs().to_vec();

            let choices = [
                (DiminishedParent::D0, "D0", "D0 {C, Eb, Gb, A}"),
                (DiminishedParent::D1, "D1", "D1 {Db, E, G, Bb}"),
                (DiminishedParent::D2, "D2", "D2 {D, F, Ab, B}"),
            ]
            .into_iter()
            .map(|(p, val, lbl)| DrillChoice {
                label: lbl.into(),
                value: val.into(),
                midi: p.pcs().iter().map(|&pc| 60 + pc).collect(),
            })
            .collect();

            BarryDrill {
                id: format!("dim-parent-{key_str}-{seed}"),
                category: cat.into(),
                prompt: format!(
                    "Which of Barry Harris's 3 Diminished Parents generates {key_str}7 (by lowering any one note a half-step — its Four Brothers parent)?"
                ),
                hint: format!("Find the diminished 7th chord built on the 3rd, 5th, b7th, and b9th of {key_str}7 (one half-step above {key_str}!)."),
                key: key_str.clone(),
                chord_symbol: format!("{key_str}7"),
                reference_midi: ref_midis,
                expected_pcs,
                choices,
                correct_value: parent_id.into(),
                explanation: format!(
                    "{key_str}7's guide-tone/b9 diminished parent is {parent_id} ({parent}). Lowering any of its 4 notes yields the Four Brothers dominant family!"
                ),
            }
        }
        _ => {
            // "upper_structure"
            let dom_chord = Chord::new(tonic, ChordQuality::Dominant7);
            let triads = dominant_eight_triads(&dom_chord);
            let picked = &triads[(r2 as usize) % triads.len().max(1)];
            let tritone_3 = 48 + ((tonic.chroma() + 4) % 12);
            let tritone_7 = 48 + ((tonic.chroma() + 10) % 12);
            let triad_midis: Vec<u8> = picked.pcs.iter().map(|&pc| 60 + pc).collect();
            let mut ref_midis = vec![tritone_3, tritone_7];
            ref_midis.extend_from_slice(&triad_midis);
            let expected_pcs = picked.pcs.to_vec();

            let mut choices: Vec<DrillChoice> = Vec::new();
            for t in triads.iter().take(4) {
                let mut m = vec![tritone_3, tritone_7];
                m.extend(t.pcs.iter().map(|&pc| 60 + pc));
                choices.push(DrillChoice {
                    label: format!("{} ({})", t.symbol, t.upper_structure_label),
                    value: t.symbol.clone(),
                    midi: m,
                });
            }
            if !choices.iter().any(|c| c.value == picked.symbol) {
                choices[3] = DrillChoice {
                    label: format!("{} ({})", picked.symbol, picked.upper_structure_label),
                    value: picked.symbol.clone(),
                    midi: ref_midis.clone(),
                };
            }

            let note_str: Vec<String> = picked
                .pcs
                .iter()
                .filter_map(|&pc| Pitch::from_midi(60 + pc, SpellingPreference::Flat).ok())
                .map(|p: Pitch| p.spc().to_string())
                .collect();

            BarryDrill {
                id: format!("ust-{key_str}-{}-{seed}", picked.symbol),
                category: "upper_structure".into(),
                prompt: format!(
                    "Over a {key_str}7 tritone shell, which Barry Harris Upper-Structure Triad (from the 8 Triads of the Dominant's Diminished Parent) spells [{}] ({})?",
                    note_str.join(" - "),
                    picked.upper_structure_label
                ),
                hint: "Lowering 1 note of the dominant's diminished parent builds 4 Major upper-structure triads; raising 1 note builds 4 Minor upper-structure triads.".into(),
                key: key_str.clone(),
                chord_symbol: format!("{key_str}7"),
                reference_midi: ref_midis,
                expected_pcs,
                choices,
                correct_value: picked.symbol.clone(),
                explanation: format!(
                    "{} ({}) = [{}] is one of the 8 triads derived by moving a single note of {key_str}7's diminished parent.",
                    picked.symbol,
                    picked.upper_structure_label,
                    note_str.join(" - ")
                ),
            }
        }
    }
}

/// Grade a user's drill response (either multiple-choice `answer_value` OR live MIDI/Mic
/// `played_midi` pitches) and compute the next SuperMemo SM-2 review interval & ease factor.
pub fn grade_barry_drill(
    drill: &BarryDrill,
    answer_value: &str,
    played_midi: &[u8],
    prev_ease: f64,
    prev_interval_days: f64,
    prev_reps: u32,
) -> Result<BarryDrillGrade, BarryError> {
    let ease = if prev_ease.is_finite() {
        prev_ease.clamp(1.3, 3.5)
    } else {
        2.5
    };
    let interval = if prev_interval_days.is_finite() && prev_interval_days >= 0.0 {
        prev_interval_days
    } else {
        0.0
    };

    let ans_trim = answer_value.trim();
    let (correct, quality, feedback) = if !played_midi.is_empty() && ans_trim.is_empty() {
        // Live MIDI / Acoustic Mic pitch-class verification!
        let played_pcs = unique_pcs(played_midi);
        let expected = &drill.expected_pcs;
        let hits = expected.iter().filter(|pc| played_pcs.contains(pc)).count();
        let extra = played_pcs.iter().filter(|pc| !expected.contains(pc)).count();
        if !expected.is_empty() && hits == expected.len() && extra == 0 {
            (
                true,
                5u8,
                "Exact live MIDI/Mic pitch-class match! Crisp Barry voice-leading.".into(),
            )
        } else if !expected.is_empty() && hits == expected.len() && extra <= 1 {
            (
                true,
                4u8,
                "All target tones nailed live (with 1 passing/extra tone).".into(),
            )
        } else {
            let pct = if expected.is_empty() {
                0
            } else {
                (hits * 100) / expected.len()
            };
            (
                false,
                if pct >= 50 { 2 } else { 1 },
                format!("Matched {hits}/{} target pitch classes ({pct}%). Listen to the reference and try again!", expected.len()),
            )
        }
    } else if ans_trim.eq_ignore_ascii_case(drill.correct_value.trim()) {
        (true, 5u8, "Spot-on! Locked into your SM-2 spaced-repetition schedule.".into())
    } else {
        (
            false,
            1u8,
            format!(
                "Not quite — you answered `{ans_trim}`, while the Barry answer is `{}`.",
                drill.correct_value
            ),
        )
    };

    // SuperMemo SM-2 update
    let q = quality as f64;
    let next_ease = (ease + (0.1 - (5.0 - q) * (0.08 + (5.0 - q) * 0.02))).max(1.3);
    let (next_reps, next_interval_days) = if quality < 3 {
        (0u32, 1.0_f64)
    } else {
        let nr = prev_reps.saturating_add(1);
        let ni = match nr {
            1 => 1.0,
            2 => 6.0,
            _ => (interval.max(1.0) * next_ease).round().max(1.0),
        };
        (nr, ni)
    };

    Ok(BarryDrillGrade {
        correct,
        quality,
        feedback,
        explanation: drill.explanation.clone(),
        next_ease: (next_ease * 100.0).round() / 100.0,
        next_interval_days,
        next_reps,
    })
}
