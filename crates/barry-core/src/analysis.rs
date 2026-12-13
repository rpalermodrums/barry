//! Rule auditor for single-note bebop melodies and Barry Harris progression analyzer.

use amadeus_core::{Chord, Meter, MetricPosition, Pitch, Rational, Timeline};
use serde::{Deserialize, Serialize};

use crate::genesis::{are_brothers, diminished_parent_of, DiminishedParent};
use crate::melody::{valid_half_step_rules, BebopScaleFamily};
use crate::sixth_dim::{map_chord_to_scales, ScaleMapping};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParityIssue {
    pub onset: Rational,
    pub pitch: Pitch,
    pub active_chord: String,
    pub suggestion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MelodyAuditReport {
    pub total_downbeats: usize,
    pub chord_tone_downbeats: usize,
    pub downbeat_chord_tone_ratio: f64,
    pub detected_half_step_runs: usize,
    pub parity_issues: Vec<ParityIssue>,
}

/// Audit a symbolic melody against a chord progression under Barry Harris's rhythmic parity laws.
pub fn audit_melody(
    melody: &Timeline<Pitch>,
    progression: &Timeline<Chord>,
    meter: Meter,
) -> MelodyAuditReport {
    let mut total_downbeats = 0usize;
    let mut chord_tone_downbeats = 0usize;
    let mut parity_issues = Vec::new();
    let mut detected_half_step_runs = 0usize;

    let evs = melody.events();
    for w in evs.windows(3) {
        let d1 = w[1].value.semitones() - w[0].value.semitones();
        let d2 = w[2].value.semitones() - w[1].value.semitones();
        if d1 == -1 && d2 == -1 {
            detected_half_step_runs += 1;
        }
    }

    for ev in evs {
        let pos = MetricPosition::from_quarter_notes(ev.onset, meter);
        if !pos.is_downbeat_subdivision(Rational::EIGHTH) {
            continue;
        }
        let Some(span) = progression
            .events()
            .iter()
            .find(|c| ev.onset >= c.onset && ev.onset < c.end())
        else {
            continue;
        };
        total_downbeats += 1;
        let chord = &span.value;
        let family = BebopScaleFamily::from_chord(chord);
        let scale = family.base_scale(chord.root);
        let mut allowed_pcs: Vec<u8> = chord.pcset().to_vec();
        for d in family.chord_tone_degrees() {
            let pc = scale.degree(d as i32).unwrap().chroma();
            if !allowed_pcs.contains(&pc) {
                allowed_pcs.push(pc);
            }
        }

        if allowed_pcs.contains(&ev.value.chroma()) {
            chord_tone_downbeats += 1;
        } else {
            let suggestion = if let Some(deg) = scale.degree_of(ev.value.spc()) {
                let rules = valid_half_step_rules(family, deg as u8).unwrap_or_default();
                let hs_list: Vec<String> = rules
                    .iter()
                    .map(|r| format!("{} half-step(s) at {:?}", r.half_step_count, r.insertions))
                    .collect();
                format!(
                    "Non-chord degree {deg} on downbeat; apply Barry Harris rule: {}",
                    hs_list.join(" or ")
                )
            } else {
                "Chromatic tone on downbeat; enclose or resolve by half-step into nearest chord tone"
                    .to_string()
            };
            parity_issues.push(ParityIssue {
                onset: ev.onset,
                pitch: ev.value,
                active_chord: chord.to_string(),
                suggestion,
            });
        }
    }

    let ratio = if total_downbeats == 0 {
        1.0
    } else {
        chord_tone_downbeats as f64 / total_downbeats as f64
    };
    MelodyAuditReport {
        total_downbeats,
        chord_tone_downbeats,
        downbeat_chord_tone_ratio: ratio,
        detected_half_step_runs,
        parity_issues,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpanAnalysis {
    pub onset: Rational,
    pub chord: String,
    pub diminished_parent: Option<DiminishedParent>,
    pub primary_scale: ScaleMapping,
    pub brother_of_previous: bool,
    pub ii_v_merged_with_next: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressionAnalysis {
    pub spans: Vec<SpanAnalysis>,
}

/// Analyze a chord progression through Barry Harris's diminished-parent, Four-Brother,
/// ii-as-V, and 6th-diminished lens.
pub fn analyze_progression(progression: &Timeline<Chord>) -> ProgressionAnalysis {
    let evs = progression.events();
    let mut spans = Vec::with_capacity(evs.len());
    for i in 0..evs.len() {
        let chord = &evs[i].value;
        let mappings = map_chord_to_scales(chord);
        let brother_of_previous = i > 0 && are_brothers(&evs[i - 1].value, chord);
        let ii_v_merged_with_next = if i + 1 < evs.len() {
            let next = &evs[i + 1].value;
            let root_down_p5 = (chord.root.chroma() + 5) % 12 == next.root.chroma();
            let is_ii = matches!(
                chord.quality,
                amadeus_core::ChordQuality::Minor7 | amadeus_core::ChordQuality::HalfDiminished7
            );
            let is_v = matches!(
                next.quality,
                amadeus_core::ChordQuality::Dominant7 | amadeus_core::ChordQuality::Dominant7Alt
            );
            root_down_p5 && is_ii && is_v
        } else {
            false
        };
        spans.push(SpanAnalysis {
            onset: evs[i].onset,
            chord: chord.to_string(),
            diminished_parent: diminished_parent_of(chord),
            primary_scale: mappings[0].clone(),
            brother_of_previous,
            ii_v_merged_with_next,
        });
    }
    ProgressionAnalysis { spans }
}
