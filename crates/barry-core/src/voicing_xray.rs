//! Polyphonic Voicing X-Ray Coach (Wave 4B.1).
//!
//! Decomposes any 2–8 note piano, guitar, or acoustic-mic chord voicing into its exact
//! Barry Harris 6th-Diminished scale, Diminished Parent (`D0`/`D1`/`D2`), 1/2/3-note
//! borrow provenance, Bipolar `{-1, 0, +1}^4` perturbation vector, voicing geometry
//! (Drop-2, Drop-3, Rootless A/B, Red Garland Locked-Hands, Upper-Structure, Monk Cluster),
//! and minimal-`L1` voice-leading resolution cards ready for instant worklet audition.

use std::str::FromStr;

use amadeus_core::{
    detect_chords, Chord, ChordQuality, Interval, PCSet, Pitch, SpelledPitchClass,
    SpellingPreference,
};
use serde::{Deserialize, Serialize};

use crate::genesis::DiminishedParent;
use crate::sixth_dim::{map_chord_to_scales, SixthDimScale, SpreadKind};
use crate::theory::{closest_bipolar_origin, explain_any_voicing};

/// A single suggested minimal-L1 voice-leading resolution card for the Voicing X-Ray Coach.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoicingResolutionCard {
    /// Target chord symbol (e.g. `"Cmaj6"`, `"G7(b9,13)"`, `"Cm6"`).
    pub target_chord: String,
    /// Short pill label (e.g. `"V→I Smooth Guide-Tone"`, `"Tritone Sub"`, `"6th-Dim Step Up"`).
    pub label: String,
    /// Voiced target MIDI notes matched to the player's register.
    pub midi_notes: Vec<u8>,
    /// Spelled note names corresponding to `midi_notes`.
    pub note_names: Vec<String>,
    /// Total L1 semitone voice-leading distance across voices.
    pub l1_distance: u32,
    /// Concise voice-leading coaching note explaining which guide tones move by half-step.
    pub explanation: String,
}

/// Complete Polyphonic Voicing X-Ray analysis returned to `practice.html`, CLI, and Python.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoicingXrayReport {
    /// Primary detected or context-resolved chord symbol (e.g. `"G7b9"`, `"Dm9"`, `"Cmaj6"`).
    pub detected_symbol: String,
    /// Harmonic family label (e.g. `"Dominant 7th Altered"`, `"Minor 6th / II-7"`, `"Major 6th Tonic"`).
    pub quality_family: String,
    /// Active Barry Harris 6th-Diminished scale (e.g. `"D minor 6th diminished"`).
    pub barry_scale: String,
    /// Nearest Diminished Parent code (`"D0"`, `"D1"`, or `"D2"`).
    pub dim_parent: String,
    /// Numeric Diminished Parent index (`0`, `1`, or `2`).
    pub dim_parent_index: u8,
    /// Number of voices borrowed/perturbed from the diminished parent (`0..=4`).
    pub borrow_order: u8,
    /// Plain-language Barry Harris borrow provenance explanation.
    pub borrow_explanation: String,
    /// Idiomatic voicing style classification (e.g. `"Bill Evans Rootless A/B"`, `"Drop-2"`).
    pub voicing_style: String,
    /// Specific drop/spread geometry (`"Close"`, `"Drop-2"`, `"Drop-3"`, `"Locked-Hands"`, `"Upper-Structure"`, `"Spread"`).
    pub drop_kind: String,
    /// Signed Bipolar `{-1, 0, +1}^4` perturbation vector from `dim_parent`.
    pub bipolar_vector: [i8; 4],
    /// Sorted unique pitch classes (`0..=11`).
    pub pitch_classes: Vec<u8>,
    /// Spelled note names of the input MIDI voicing from bass to soprano.
    pub note_names: Vec<String>,
    /// Functional chord-tone / tension role for each voice from bass to soprano (e.g. `"3"`, `"b7"`, `"b9"`, `"13"`).
    pub roles: Vec<String>,
    /// Concise harmonic color summary (e.g. `"Lush b9 + 13 Dominant"`, `"Warm 6/9 Tonic"`).
    pub tension_color: String,
    /// One-line coaching headline.
    pub coach_headline: String,
    /// Detailed Barry Harris coaching insight.
    pub coach_detail: String,
    /// Ranked minimal-L1 voice-leading resolution cards ready for audition.
    pub resolutions: Vec<VoicingResolutionCard>,
}

fn midi_to_name(midi: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
    ];
    let pc = (midi % 12) as usize;
    let oct = (i32::from(midi) / 12) - 1;
    format!("{}{}", NAMES[pc], oct)
}

fn role_relative_to_root(root_pc: u8, note_pc: u8, is_minor_context: bool) -> &'static str {
    match (note_pc + 12 - (root_pc % 12)) % 12 {
        0 => "1",
        1 => "b9",
        2 => "9",
        3 => {
            if is_minor_context {
                "b3"
            } else {
                "#9"
            }
        }
        4 => "3",
        5 => "11",
        6 => "#11/b5",
        7 => "5",
        8 => "b13/#5",
        9 => "13/6",
        10 => "b7",
        11 => "M7",
        _ => "?",
    }
}

fn classify_voicing_geometry(
    sorted_midi: &[u8],
    context_root: Option<u8>,
    has_semitone_rub: bool,
) -> (String, String) {
    let n = sorted_midi.len();
    if n < 3 {
        return ("Guide-Tone Shell".into(), "Shell".into());
    }
    let span = sorted_midi[n - 1].saturating_sub(sorted_midi[0]);
    let gaps: Vec<u8> = sorted_midi
        .windows(2)
        .map(|w| w[1].saturating_sub(w[0]))
        .collect();

    // Check locked-hands octave doubling (Red Garland / Barry Harris 5-voice block)
    if n == 5 && sorted_midi[4].saturating_sub(sorted_midi[0]) == 12 {
        return (
            "Red Garland / Barry Locked-Hands Block".into(),
            "Locked-Hands".into(),
        );
    }

    // Check Monk retained-borrow semitone rub cluster
    if has_semitone_rub && gaps.contains(&1) {
        return (
            "Monk Retained-Borrow Cluster".into(),
            if span <= 12 { "Close".into() } else { "Spread".into() },
        );
    }

    // Check Quartal / So What voicing (at least two *adjacent* 5-semitone fourths, e.g. [5, 5, ...])
    let adj_fourths = gaps.windows(2).any(|w| w[0] == 5 && w[1] == 5);
    if adj_fourths && span >= 12 {
        return ("Bill Evans Quartal / So What".into(), "Quartal".into());
    }

    // Check Upper-Structure Triad over LH tritone/shell (5+ notes with wide gap or triad on top)
    if n >= 5 && span >= 15 {
        let top3 = &sorted_midi[n - 3..];
        let g1 = top3[1].saturating_sub(top3[0]);
        let g2 = top3[2].saturating_sub(top3[1]);
        if matches!((g1, g2), (4, 3) | (3, 4) | (3, 5) | (5, 3) | (4, 5) | (5, 4)) {
            return ("Upper-Structure Triad over Shell".into(), "Upper-Structure".into());
        }
    }

    // Check Rootless A/B (4 notes, omits context root, spans 8..=13)
    if let Some(r_pc) = context_root {
        let has_root = sorted_midi.iter().any(|&m| m % 12 == r_pc);
        if !has_root && n == 4 && (7..=14).contains(&span) {
            return ("Bill Evans Rootless A/B".into(), "Rootless".into());
        }
    }

    // Check Alan Kingstone Drop-2 vs Drop-3 on 4-note voicings
    if n == 4 {
        if span <= 11 {
            return ("Close Position 6th-Dim".into(), "Close".into());
        }
        if gaps[0] >= 7 && span >= 15 {
            return ("Alan Kingstone Drop-3".into(), "Drop-3".into());
        }
        if (12..=18).contains(&span) && gaps[0] >= 4 {
            return ("Barry Harris / Kingstone Drop-2".into(), "Drop-2".into());
        }
    }

    if span <= 12 {
        ("Close Jazz Voicing".into(), "Close".into())
    } else {
        ("Open Spread Jazz Voicing".into(), "Spread".into())
    }
}

fn minimal_l1_voice_lead(source_midi: &[u8], target_pcs: &[u8]) -> (Vec<u8>, u32) {
    if source_midi.is_empty() || target_pcs.is_empty() {
        return (vec![60, 64, 67, 69], 0);
    }
    let avg = source_midi.iter().map(|&m| i32::from(m)).sum::<i32>() / source_midi.len() as i32;

    // Build candidate voicings by aligning each target_pc to the nearest octave of each source voice
    let mut target_notes: Vec<u8> = Vec::with_capacity(target_pcs.len());
    for (i, &pc) in target_pcs.iter().enumerate() {
        let anchor = if i < source_midi.len() {
            i32::from(source_midi[i])
        } else {
            avg
        };
        let mut best = anchor;
        let mut best_dist = 999i32;
        for oct in 2..=7 {
            let cand = oct * 12 + i32::from(pc % 12);
            if !(40..=84).contains(&cand) {
                continue;
            }
            let d = (cand - anchor).abs();
            if d < best_dist {
                best_dist = d;
                best = cand;
            }
        }
        target_notes.push(best as u8);
    }
    target_notes.sort_unstable();
    target_notes.dedup();
    // Ensure clean spacing if dedup reduced count
    if target_notes.len() < 3 && target_pcs.len() >= 3 {
        let base_oct = ((avg / 12) - 1).clamp(3, 5) as u8;
        target_notes = target_pcs
            .iter()
            .enumerate()
            .map(|(i, &pc)| {
                let mut m = (base_oct + 1) * 12 + (pc % 12);
                if i > 0 && m <= (base_oct + 1) * 12 + (target_pcs[0] % 12) {
                    m += 12;
                }
                m.min(84)
            })
            .collect();
        target_notes.sort_unstable();
    }

    // Compute L1 voice-leading distance between closest matched voices
    let mut l1 = 0u32;
    let min_len = source_midi.len().min(target_notes.len());
    for i in 0..min_len {
        l1 += u32::from(source_midi[i].abs_diff(target_notes[i]));
    }
    // Slight adjustment for unmatched voice count difference
    if source_midi.len() > min_len {
        for &s in &source_midi[min_len..] {
            let nearest = target_notes
                .iter()
                .map(|&t| u32::from(s.abs_diff(t)))
                .min()
                .unwrap_or(0);
            l1 += nearest;
        }
    }

    (target_notes, l1)
}

fn build_resolution_card(
    source_midi: &[u8],
    target_chord: &Chord,
    label: &str,
    explanation: String,
) -> VoicingResolutionCard {
    let pcs = target_chord.pcset().to_vec();
    let (midi_notes, l1_distance) = minimal_l1_voice_lead(source_midi, &pcs);
    let note_names = midi_notes.iter().map(|&m| midi_to_name(m)).collect();
    VoicingResolutionCard {
        target_chord: target_chord.to_string(),
        label: label.to_string(),
        midi_notes,
        note_names,
        l1_distance,
        explanation,
    }
}

/// Analyze any polyphonic MIDI voicing (`2..=10` notes) through Barry Harris's unified
/// 6th-Diminished + Bipolar Diminished-Parent X-Ray and generate minimal-L1 resolution cards.
pub fn xray_polyphonic_voicing(
    midi_notes: &[u8],
    context_chord: Option<&str>,
    next_chord: Option<&str>,
) -> VoicingXrayReport {
    let mut sorted: Vec<u8> = midi_notes
        .iter()
        .copied()
        .filter(|&m| (21..=108).contains(&m))
        .collect();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.is_empty() {
        sorted = vec![60, 64, 67, 69]; // Default C6 fallback if empty input
    }

    let pitches: Vec<Pitch> = sorted
        .iter()
        .map(|&m| {
            Pitch::from_midi(m, SpellingPreference::Flat)
                .unwrap_or_else(|_| Pitch::from_coords(0, 4))
        })
        .collect();

    let pcset = PCSet::from_pcs(sorted.iter().map(|&m| m % 12));
    let pitch_classes = pcset.to_vec();
    let note_names: Vec<String> = sorted.iter().map(|&m| midi_to_name(m)).collect();

    // Parse optional harmonic context
    let ctx_parsed = context_chord
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|s| Chord::from_str(s).ok());
    let next_parsed = next_chord
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|s| Chord::from_str(s).ok());

    // Run Barry Universal Voicing X-Ray + Bipolar Origin + Amadeus chord detection
    let proof = explain_any_voicing(&pitches);
    let bipolar = closest_bipolar_origin(pcset);
    let detected_matches = detect_chords(&pitches, true);

    let active_chord: Chord = if let Some(ref c) = ctx_parsed {
        c.clone()
    } else if let Some(best) = detected_matches.first() {
        best.chord.clone()
    } else {
        let bass_spc = SpelledPitchClass::from_chroma(sorted[0] % 12, SpellingPreference::Flat);
        Chord::new(bass_spc, ChordQuality::Major6)
    };

    let detected_symbol = if let Some(ref c) = ctx_parsed {
        if let Some(best) = detected_matches.first() {
            if best.chord.root.chroma() != c.root.chroma() {
                format!("{} (played as {} over {})", c, best.chord, c.root)
            } else {
                c.to_string()
            }
        } else {
            c.to_string()
        }
    } else if let Some(best) = detected_matches.first() {
        best.chord.to_string()
    } else {
        proof
            .bipolar_origin
            .detected_symbol
            .clone()
            .unwrap_or_else(|| format!("{} cluster", note_names[0]))
    };

    let is_minor_ctx = matches!(
        active_chord.quality,
        ChordQuality::Minor
            | ChordQuality::Minor6
            | ChordQuality::Minor7
            | ChordQuality::MinorMajor7
            | ChordQuality::HalfDiminished7
    );

    let root_pc = active_chord.root.chroma();
    let roles: Vec<String> = sorted
        .iter()
        .map(|&m| role_relative_to_root(root_pc, m % 12, is_minor_ctx).to_string())
        .collect();

    // Determine Barry 6th-Dim scale family
    let barry_scale_obj = map_chord_to_scales(&active_chord)
        .into_iter()
        .next()
        .map(|m| m.scale)
        .unwrap_or_else(|| {
            if is_minor_ctx {
                SixthDimScale::minor6(active_chord.root)
            } else if matches!(
                active_chord.quality,
                ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4
            ) {
                SixthDimScale::dom7(active_chord.root)
            } else {
                SixthDimScale::major6(active_chord.root)
            }
        });
    let barry_scale = format!("{} {}", barry_scale_obj.tonic, barry_scale_obj.kind.name());

    let parent: DiminishedParent = bipolar.parent;
    let dim_parent = format!("D{}", parent.index());
    let dim_parent_index = parent.index();
    let bipolar_vector = [
        bipolar.moves[0].delta(),
        bipolar.moves[1].delta(),
        bipolar.moves[2].delta(),
        bipolar.moves[3].delta(),
    ];
    let borrow_order = bipolar.l1_distance;

    let has_rub = !proof.retained_borrows.is_empty();
    let (voicing_style, drop_kind) =
        classify_voicing_geometry(&sorted, Some(root_pc), has_rub);

    let quality_family = match active_chord.quality {
        ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4 => {
            "Dominant 7th (Four-Brother Axis)".to_string()
        }
        ChordQuality::Major | ChordQuality::Major6 | ChordQuality::Major7 => {
            "Major 6th / Tonic Axis".to_string()
        }
        ChordQuality::Minor | ChordQuality::Minor6 | ChordQuality::Minor7 | ChordQuality::MinorMajor7 => {
            "Minor 6th / Subdominant Axis".to_string()
        }
        ChordQuality::HalfDiminished7 => "Half-Diminished (Minor-6 Inversion)".to_string(),
        ChordQuality::Diminished | ChordQuality::Diminished7 => {
            "Diminished 7th Mother Axis".to_string()
        }
        _ => format!("{:?}", active_chord.quality),
    };

    // Rich tension color summary
    let has_b9 = roles.iter().any(|r| r == "b9");
    let has_s9 = roles.iter().any(|r| r == "#9");
    let has_13 = roles.iter().any(|r| r == "13/6");
    let has_b13 = roles.iter().any(|r| r == "b13/#5");
    let has_9 = roles.iter().any(|r| r == "9");
    let has_s11 = roles.iter().any(|r| r == "#11/b5");
    let tension_color = if has_rub {
        "Monk Retained-Borrow Semitone Rub".to_string()
    } else if has_b9 && has_b13 {
        "Altered Dominant (b9 / b13 Tritone's Minor)".to_string()
    } else if has_b9 && has_13 {
        "Classic Bebop 13(b9) (Upper-Structure VI)".to_string()
    } else if has_s9 || has_b13 {
        "Dark Altered / Blues Dominant Color".to_string()
    } else if has_s11 {
        "Lydian / Dom7b5 Symmetric Color".to_string()
    } else if has_9 && has_13 {
        "Lush Bill Evans 9/13 Color".to_string()
    } else if has_9 {
        "Warm 9th Extension".to_string()
    } else if has_13 {
        "Pure Barry Harris 6th-Dim Consonance".to_string()
    } else {
        "Clean Core Guide-Tone Voicing".to_string()
    };

    let borrow_explanation = if borrow_order == 0 {
        format!(
            "Exact {} Diminished Mother chord ({:?}) — zero notes perturbed; ready to lower any 1 voice into the Four Dominant Brothers!",
            dim_parent,
            parent.pcs()
        )
    } else if has_rub {
        format!(
            "Retained-Borrow ({} active half-step rub(s)) around {} ({:?}): holds both the tonic note AND its adjacent passing-diminished neighbor simultaneously.",
            proof.retained_borrows.len(),
            dim_parent,
            bipolar_vector
        )
    } else {
        format!(
            "{}-note Bipolar perturbation {:?} from {} ({}) → {}.",
            borrow_order,
            bipolar_vector,
            dim_parent,
            parent,
            proof.bipolar_origin.explanation
        )
    };

    let coach_headline = format!(
        "{voicing_style} · {detected_symbol} → {barry_scale} ({dim_parent}, L1={borrow_order})"
    );
    let coach_detail = format!(
        "Roles [{}] deliver {tension_color}. {borrow_explanation}",
        roles.join(", ")
    );

    // Build 3–4 clickable minimal-L1 Voice-Leading Resolution Cards
    let mut resolutions: Vec<VoicingResolutionCard> = Vec::new();
    if let Some(ref nxt) = next_parsed {
        resolutions.push(build_resolution_card(
            &sorted,
            nxt,
            "Next Chart Chord (Min-L1)",
            format!(
                "Smoothly voice-leads your {voicing_style} into {nxt} along the shortest semitone paths."
            ),
        ));
    }

    // Natural Barry Harris resolutions based on harmonic family
    match active_chord.quality {
        ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4 => {
            let tonic_root = active_chord.root.transpose(Interval::P4).simplify();
            let maj6 = Chord::new(tonic_root, ChordQuality::Major6);
            let min6 = Chord::new(tonic_root, ChordQuality::Minor6);
            let tri_sub_root = active_chord.root.transpose(Interval::AUG_4).simplify();
            let tri_sub = Chord::new(tri_sub_root, ChordQuality::Dominant7);
            resolutions.push(build_resolution_card(
                &sorted,
                &maj6,
                "Resolve V7 → I6",
                format!("Barry's 3rd→1 & b7→3 guide-tone drop straight into {maj6}."),
            ));
            resolutions.push(build_resolution_card(
                &sorted,
                &min6,
                "Resolve V7 → Im6",
                format!("Dark minor resolution into {min6} keeping the 6th/b9 tension melting by half-step."),
            ));
            resolutions.push(build_resolution_card(
                &sorted,
                &tri_sub,
                "Tritone Brother Swap",
                format!("Shares the exact same tritone & {dim_parent} Diminished Parent ({tri_sub})!"),
            ));
        }
        ChordQuality::Minor | ChordQuality::Minor7 | ChordQuality::HalfDiminished7 => {
            let v7_root = active_chord.root.transpose(Interval::P4).simplify();
            let v7 = Chord::new(v7_root, ChordQuality::Dominant7);
            let i6_root = v7_root.transpose(Interval::P4).simplify();
            let i6 = Chord::new(i6_root, ChordQuality::Major6);
            resolutions.push(build_resolution_card(
                &sorted,
                &v7,
                "II → V7 (b7→3 Drop)",
                format!("Single-semitone b7→3 drop turns your {active_chord} into {v7}."),
            ));
            resolutions.push(build_resolution_card(
                &sorted,
                &i6,
                "Resolve II → I6",
                format!("Settles smoothly into {i6} via Barry's 6th-Diminished tonic frame."),
            ));
        }
        _ => {
            // 6th-Dim scale step up & down (passing dim7 + next tonic inversion!)
            let pass_v = barry_scale_obj.chord_at(1, SpreadKind::Drop2, 4);
            let pass_pcs: Vec<u8> = pass_v.pitches().iter().map(|p| p.chroma()).collect();
            let (pass_midi, pass_l1) = minimal_l1_voice_lead(&sorted, &pass_pcs);
            resolutions.push(VoicingResolutionCard {
                target_chord: barry_scale_obj.diminished_chord().to_string(),
                label: "6th-Dim Passing °7 (+1 step)".into(),
                note_names: pass_midi.iter().map(|&m| midi_to_name(m)).collect(),
                midi_notes: pass_midi,
                l1_distance: pass_l1,
                explanation: format!(
                    "Step every voice up 1 degree in {barry_scale} into the passing diminished chord!"
                ),
            });

            let v_of_ii_root = active_chord.root.transpose(Interval::MAJOR_6).simplify();
            let vi7 = Chord::new(v_of_ii_root, ChordQuality::Dominant7);
            resolutions.push(build_resolution_card(
                &sorted,
                &vi7,
                "Turnaround → VI7",
                format!("Classic jazz turnaround move into {vi7} (secondary dominant to II)."),
            ));
        }
    }

    // Deduplicate targets and sort by L1 distance (keeping explicit next_chord first if present)
    if next_parsed.is_none() {
        resolutions.sort_by_key(|r| r.l1_distance);
    }
    resolutions.truncate(4);

    VoicingXrayReport {
        detected_symbol,
        quality_family,
        barry_scale,
        dim_parent,
        dim_parent_index,
        borrow_order,
        borrow_explanation,
        voicing_style,
        drop_kind,
        bipolar_vector,
        pitch_classes,
        note_names,
        roles,
        tension_color,
        coach_headline,
        coach_detail,
        resolutions,
    }
}
