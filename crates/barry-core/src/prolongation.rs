//! Dual-Lens Hierarchical Reduction: Classical GTTM / Schenkerian Prolongation vs.
//! Barry Harris 3-Parent (`D0`/`D1`/`D2`) Genesis Stability (Wave 4C).
//!
//! Pairs `amadeus_core::reduction` (`analyze_gttm_reduction`, `analyze_gttm_chord_reduction`,
//! `reduce_at_threshold`) with Barry Harris's 3 Diminished Parents (`D0`/`D1`/`D2`) and
//! Bipolar `{-1, 0, +1}^4` lattice so users can continuously zoom from `100%` surface notes
//! down through middleground pillars to the `15%` *Ursatz* skeleton while seeing exactly
//! where Classical prolongation and Barry 3-Parent stability converge or diverge.

use std::collections::HashSet;
use std::str::FromStr;

use amadeus_core::{
    analyze_gttm_chord_reduction, analyze_gttm_reduction, reduce_at_threshold, Chord, ChordQuality,
    Key, KeyMode, Meter, Pitch, ProlongationBranch, Rational, ReductionLevel, ReductionReport,
    SpelledPitchClass, Timeline,
};
use serde::{Deserialize, Serialize};

use crate::chart::parse_custom_chart;
use crate::dual_lens::builtin_dual_lens_benchmarks;
use crate::error::BarryError;
use crate::genesis::DiminishedParent;
use crate::standards::lookup_standard;
use crate::theory::closest_bipolar_origin;

/// Single node in the Dual-Lens GTTM / Schenkerian vs. Barry 3-Parent prolongation tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HierarchyTreeNode {
    /// Zero-based event index.
    pub index: usize,
    /// Onset position in quarter-note beats.
    pub beat: f64,
    /// Spelled pitch name (e.g. `"G4"`, `"C4"`).
    pub pitch: String,
    /// MIDI note number (`0..=127`).
    pub midi: u8,
    /// Associated chord symbol (if available).
    pub chord_symbol: String,
    /// Normalized GTTM structural salience (`0.0..=1.0`).
    pub salience: f64,
    /// Structural level label (`"Background Ursatz"`, `"Middleground Pillar"`, `"Local Passing"`, `"Surface Ornament"`).
    pub level_label: String,
    /// Prolongation branch type (`"StrongProlongation"`, `"WeakProlongation"`, `"Progression"`, `"Root"`).
    pub branch_kind: String,
    /// Optional parent node index in the time-span / prolongation tree.
    pub parent_index: Option<usize>,
    /// `true` if retained at the active reduction `threshold`.
    pub retained: bool,
    /// Barry Harris Diminished Parent (`"D0"`, `"D1"`, or `"D2"`).
    pub barry_parent_dim: String,
    /// Barry structural role (e.g. `"Tonic Anchor"`, `"Dominant Brother"`, `"Passing °7"`, `"Bipolar Bridge"`).
    pub barry_role: String,
}

/// Audition-ready note emitted by the active reduction depth (`reduced_notes` for worklet playback).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReducedPlaybackNote {
    /// MIDI note number (`0..=127`).
    pub midi: u8,
    /// Spelled pitch label.
    pub pitch: String,
    /// Onset in beats.
    pub onset_beats: f64,
    /// Sustained duration in beats (automatically prolonged across elided surface ornaments!).
    pub duration_beats: f64,
    /// Expressive velocity scaled by structural salience (`62..=114`).
    pub velocity: u8,
    /// Structural salience (`0.0..=1.0`).
    pub salience: f64,
    /// Role tag (`"urlinie"`, `"bassbrechung"`, `"middleground"`, `"surface"`).
    pub role: String,
}

/// Quantitative comparison of Classical GTTM/Schenker pillars vs. Barry Harris 3-Parent stability.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BarryProlongationComparison {
    /// Count of high-salience classical functional pillars (`MiddlegroundPillar` + `BackgroundUrsatz`).
    pub functional_pillars: usize,
    /// Number of Barry `D0`/`D1`/`D2` Diminished Parent switches across the piece.
    pub barry_parent_switches: usize,
    /// Structural agreement rate (`0.0..=1.0`) between GTTM pillar boundaries and Barry parent anchors.
    pub agreement_rate: f64,
    /// Musician-readable analytical synthesis explaining where both lenses agree or diverge.
    pub commentary: String,
}

/// Complete Dual-Lens Hierarchical Reduction payload matching the `#97` WASM/UI contract.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualLensHierarchyReport {
    /// Piece, standard, or chart title.
    pub title: String,
    /// Detected or declared tonal key label (e.g. `"G minor"`, `"C major"`).
    pub key_label: String,
    /// Total surface events analyzed.
    pub total_events: usize,
    /// Number of events retained at the requested `threshold`.
    pub retained_events: usize,
    /// Ratio `retained_events / total_events` (`0.0..=1.0`).
    pub compression_ratio: f64,
    /// Active retention threshold (`0.05..=1.0`, where `1.0` = all surface notes, `0.15` = Ursatz skeleton).
    pub threshold: f64,
    /// Concise Schenkerian *Ursatz* summary (e.g. `"Urlinie ^3-^2-^1 over Bassbrechung I-V-I in C major"`).
    pub ursatz_summary: String,
    /// Detected *Urlinie* scale-degree labels (e.g. `["^3", "^2", "^1"]`).
    pub urlinie_degrees: Vec<String>,
    /// Detected *Bassbrechung* harmonic/pitch pillars (e.g. `["I (C)", "V (G)", "I (C)"]`).
    pub bass_pillars: Vec<String>,
    /// Full hierarchical tree nodes with both Classical GTTM and Barry `D0/D1/D2` annotations.
    pub tree_nodes: Vec<HierarchyTreeNode>,
    /// Playback-ready sustained notes representing the piece stripped to `threshold`.
    pub reduced_notes: Vec<ReducedPlaybackNote>,
    /// Side-by-side Classical vs. Barry structural stability synthesis.
    pub barry_comparison: BarryProlongationComparison,
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn level_label(level: ReductionLevel) -> &'static str {
    match level {
        ReductionLevel::BackgroundUrsatz => "Background Ursatz",
        ReductionLevel::MiddlegroundPillar => "Middleground Pillar",
        ReductionLevel::LocalPassing => "Local Passing",
        ReductionLevel::SurfaceOrnament => "Surface Ornament",
    }
}

fn branch_label(branch: ProlongationBranch) -> &'static str {
    match branch {
        ProlongationBranch::StrongProlongation => "StrongProlongation",
        ProlongationBranch::WeakProlongation => "WeakProlongation",
        ProlongationBranch::Progression => "Progression",
    }
}

fn barry_parent_and_role_for_chord(sym: &str, pitch_midi: u8) -> (String, String) {
    if let Ok(ch) = Chord::from_str(sym.trim()) {
        let bip = closest_bipolar_origin(ch.pcset());
        let parent = format!("D{}", bip.parent.index());
        let role = match ch.quality {
            ChordQuality::Major | ChordQuality::Major6 | ChordQuality::Major7 => {
                "Tonic 6th-Dim Anchor".to_string()
            }
            ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4 => {
                "Dominant Brother Axis".to_string()
            }
            ChordQuality::Minor | ChordQuality::Minor6 | ChordQuality::Minor7 => {
                "Minor-6th Sister".to_string()
            }
            ChordQuality::Diminished | ChordQuality::Diminished7 => "Diminished Mother °7".to_string(),
            ChordQuality::HalfDiminished7 => "Minor-6th Inv (m7b5)".to_string(),
            _ => format!("{:?}", bip.class),
        };
        return (parent, role);
    }

    let pc = pitch_midi % 12;
    let p = DiminishedParent::from_pc(pc);
    (format!("D{}", p.index()), "Chromatic Pitch Axis".to_string())
}

fn parse_key_loose(key_str: &str, fallback_root: SpelledPitchClass, is_minor: bool) -> Key {
    let trimmed = key_str.trim();
    if !trimmed.is_empty() {
        if let Ok(k) = Key::from_str(trimmed) {
            return k;
        }
        let lower = trimmed.to_ascii_lowercase();
        let mode = if (lower.ends_with('m') && !lower.ends_with("maj")) || lower.contains("min") {
            KeyMode::Minor
        } else {
            KeyMode::Major
        };
        let root_tok = trimmed
            .split_whitespace()
            .next()
            .unwrap_or(trimmed)
            .trim_end_matches("maj")
            .trim_end_matches("min")
            .trim_end_matches('m');
        if let Ok(spc) = SpelledPitchClass::from_str(root_tok) {
            return Key::new(spc, mode);
        }
    }
    Key::new(
        fallback_root,
        if is_minor {
            KeyMode::Minor
        } else {
            KeyMode::Major
        },
    )
}

/// Convert an `amadeus_core::ReductionReport` into a synchronized [`DualLensHierarchyReport`]
/// enriched with Barry Harris 3-Parent (`D0`/`D1`/`D2`) annotations and agreement metrics.
pub fn build_dual_lens_hierarchy_from_report(
    title: String,
    report: &ReductionReport,
    threshold: f64,
) -> DualLensHierarchyReport {
    let eff_thresh = if threshold.is_finite() {
        threshold.clamp(0.05, 1.0)
    } else {
        0.55
    };
    let reduced = reduce_at_threshold(report, eff_thresh);
    let retained_set: HashSet<usize> = reduced.retained_indices.iter().copied().collect();

    let mut tree_nodes = Vec::with_capacity(report.nodes.len());
    let mut functional_pillars = 0usize;
    let mut barry_parent_switches = 0usize;
    let mut agreement_hits = 0usize;
    let mut prev_parent: Option<String> = None;

    for node in &report.nodes {
        let chord_sym = node
            .chord_symbol
            .clone()
            .unwrap_or_else(|| node.pitch_name.clone());
        let midi_u8 = node.midi.clamp(0, 127) as u8;
        let (barry_parent_dim, barry_role) =
            barry_parent_and_role_for_chord(&chord_sym, midi_u8);

        let is_pillar = matches!(
            node.level,
            ReductionLevel::BackgroundUrsatz | ReductionLevel::MiddlegroundPillar
        );
        if is_pillar {
            functional_pillars += 1;
        }
        let switched = match &prev_parent {
            Some(prev) => prev != &barry_parent_dim,
            None => false,
        };
        if switched {
            barry_parent_switches += 1;
        }
        // Agreement: either a structural pillar coincides with a parent switch/anchor, or a passing ornament stays inside the same parent!
        if (is_pillar && (switched || node.is_urlinie || node.is_bassbrechung))
            || (!is_pillar && !switched)
        {
            agreement_hits += 1;
        }
        prev_parent = Some(barry_parent_dim.clone());

        tree_nodes.push(HierarchyTreeNode {
            index: node.index,
            beat: round3(node.onset_beats),
            pitch: node.pitch_name.clone(),
            midi: midi_u8,
            chord_symbol: chord_sym,
            salience: round3(node.salience),
            level_label: level_label(node.level).to_string(),
            branch_kind: branch_label(node.branch_kind).to_string(),
            parent_index: node.parent_index,
            retained: retained_set.contains(&node.index),
            barry_parent_dim,
            barry_role,
        });
    }

    // Build playback-ready reduced notes (extending durations across elided surface ornaments so audition sounds seamless!)
    let mut reduced_notes = Vec::with_capacity(reduced.nodes.len());
    for (i, n) in reduced.nodes.iter().enumerate() {
        let next_onset = reduced
            .nodes
            .get(i + 1)
            .map(|nxt| nxt.onset_beats)
            .unwrap_or(n.onset_beats + n.duration_beats.max(1.0));
        let prolonged_dur = (next_onset - n.onset_beats)
            .max(n.duration_beats)
            .clamp(0.25, 4.0);
        let role = if n.is_urlinie {
            "urlinie"
        } else if n.is_bassbrechung {
            "bassbrechung"
        } else if n.level == ReductionLevel::MiddlegroundPillar {
            "middleground"
        } else {
            "surface"
        };
        let vel = (68.0 + n.salience * 42.0).clamp(60.0, 114.0).round() as u8;
        reduced_notes.push(ReducedPlaybackNote {
            midi: n.midi.clamp(0, 127) as u8,
            pitch: n.pitch_name.clone(),
            onset_beats: round3(n.onset_beats),
            duration_beats: round3(prolonged_dur),
            velocity: vel,
            salience: round3(n.salience),
            role: role.to_string(),
        });
    }

    let urlinie_degrees: Vec<String> = if report.urlinie_degrees.is_empty() {
        vec!["^3".into(), "^2".into(), "^1".into()]
    } else {
        report
            .urlinie_degrees
            .iter()
            .map(|d| format!("^{d}"))
            .collect()
    };

    let bass_pillars: Vec<String> = report
        .bass_pillar_indices
        .iter()
        .filter_map(|&idx| report.nodes.get(idx))
        .map(|n| {
            let sym = n
                .chord_symbol
                .as_deref()
                .unwrap_or(n.pitch_name.as_str());
            format!("{sym} (b.{:.0})", n.onset_beats.floor() + 1.0)
        })
        .collect();

    let key_label = report.key.to_string();
    let ursatz_summary = format!(
        "Urlinie {} over {} Bassbrechung pillars in {} ({}/{} events @ {:.0}% depth)",
        urlinie_degrees.join("–"),
        bass_pillars.len().max(1),
        key_label,
        reduced.retained_events,
        reduced.total_events,
        eff_thresh * 100.0
    );

    let agreement_rate = if report.nodes.is_empty() {
        1.0
    } else {
        round3(agreement_hits as f64 / report.nodes.len() as f64)
    };
    let commentary = if agreement_rate >= 0.72 {
        format!(
            "High Dual-Lens convergence ({:.0}%): Classical GTTM pillars ({functional_pillars}) align closely with Barry Harris 3-Parent ({barry_parent_switches} D0/D1/D2 shifts).",
            agreement_rate * 100.0
        )
    } else {
        format!(
            "Complementary Dual-Lens insight ({:.0}%): Barry's 3 Diminished Parents ({barry_parent_switches} shifts) compress chromatic/symmetric motion beneath {functional_pillars} Classical functional pillars.",
            agreement_rate * 100.0
        )
    };

    DualLensHierarchyReport {
        title,
        key_label,
        total_events: reduced.total_events,
        retained_events: reduced.retained_events,
        compression_ratio: round3(reduced.compression_ratio),
        threshold: round3(eff_thresh),
        ursatz_summary,
        urlinie_degrees,
        bass_pillars,
        tree_nodes,
        reduced_notes,
        barry_comparison: BarryProlongationComparison {
            functional_pillars,
            barry_parent_switches,
            agreement_rate,
            commentary,
        },
    }
}

/// Reduce a pitched [`Timeline<Pitch>`] (such as an unrolled `.abc`, `.mei`, or `.musicxml` score)
/// through the synchronized Dual-Lens GTTM / Schenkerian vs. Barry 3-Parent reducer.
pub fn reduce_dual_lens_timeline(
    title: &str,
    timeline: &Timeline<Pitch>,
    key: &Key,
    meter: Meter,
    threshold: f64,
) -> DualLensHierarchyReport {
    let report = analyze_gttm_reduction(timeline, key, meter);
    build_dual_lens_hierarchy_from_report(title.to_string(), &report, threshold)
}

/// Reduce any standard slug, Dual-Lens benchmark slug, or custom chord chart text into a
/// synchronized Dual-Lens GTTM / Schenkerian vs. Barry 3-Parent hierarchy at `threshold` (`0.05..=1.0`).
pub fn reduce_dual_lens_hierarchy(
    input_text: &str,
    threshold: f64,
) -> Result<DualLensHierarchyReport, BarryError> {
    let trimmed = input_text.trim();
    if trimmed.is_empty() {
        return Err(BarryError::InvalidHalfStepRule(
            "Empty input for Dual-Lens hierarchical reduction".into(),
        ));
    }

    let slug = trimmed.to_ascii_lowercase().replace([' ', '_'], "-");
    let alias = match slug.as_str() {
        "giant-steps" | "coltrane" => "giant-steps-cycle",
        "all-the-things-you-are" => "all-the-things",
        other => other,
    };

    // 1. Check built-in Dual-Lens cross-genre benchmarks first (Bach, Chopin, Rhythm Changes, Coltrane, Monk, Debussy)
    let (title, key_str, chords_timed): (String, String, Vec<(Rational, Rational, Chord)>) =
        if let Some(bm) = builtin_dual_lens_benchmarks()
            .into_iter()
            .find(|b| b.slug.eq_ignore_ascii_case(&slug) || b.slug.eq_ignore_ascii_case(alias))
        {
            let custom = parse_custom_chart(&bm.chart_text)?;
            let evs = custom
                .progression
                .events()
                .iter()
                .map(|e| (e.onset, e.duration, e.value.clone()))
                .collect();
            (bm.title, custom.key_label, evs)
        } else if let Some(std_chart) = lookup_standard(alias) {
            let evs = std_chart
                .progression
                .events()
                .iter()
                .map(|e| (e.onset, e.duration, e.value.clone()))
                .collect();
            (std_chart.title, std_chart.key_name, evs)
        } else if let Ok(custom) = parse_custom_chart(trimmed) {
            let evs: Vec<(Rational, Rational, Chord)> = custom
                .progression
                .events()
                .iter()
                .map(|e| (e.onset, e.duration, e.value.clone()))
                .collect();
            if evs.is_empty() {
                return Err(BarryError::InvalidHalfStepRule(
                    "No parseable chords found in chart".into(),
                ));
            }
            (custom.title, custom.key_label, evs)
        } else {
            // Raw space/bar-separated chord tokens
            let tokens: Vec<&str> = trimmed
                .split(|c: char| c == '|' || c == ',' || c == ';' || c.is_whitespace())
                .map(str::trim)
                .filter(|t| !t.is_empty() && *t != "%" && *t != "/")
                .collect();
            let mut evs = Vec::new();
            let mut onset = Rational::ZERO;
            for tok in tokens {
                if let Ok(ch) = Chord::from_str(tok) {
                    evs.push((onset, Rational::from_int(2), ch));
                    onset = onset + Rational::from_int(2);
                }
            }
            if evs.is_empty() {
                return Err(BarryError::InvalidHalfStepRule(
                    "Unable to parse chord progression for reduction".into(),
                ));
            }
            let last_c = &evs[evs.len() - 1].2;
            let k_label = format!(
                "{} {}",
                last_c.root,
                if matches!(
                    last_c.quality,
                    ChordQuality::Minor | ChordQuality::Minor6 | ChordQuality::Minor7
                ) {
                    "minor"
                } else {
                    "major"
                }
            );
            ("Custom Dual-Lens Reduction".to_string(), k_label, evs)
        };

    let fallback_root = chords_timed
        .last()
        .map(|(_, _, c)| c.root)
        .unwrap_or(SpelledPitchClass::C);
    let fallback_minor = chords_timed.last().is_some_and(|(_, _, c)| {
        matches!(
            c.quality,
            ChordQuality::Minor | ChordQuality::Minor6 | ChordQuality::Minor7
        )
    });
    let key = parse_key_loose(&key_str, fallback_root, fallback_minor);

    let report = analyze_gttm_chord_reduction(&chords_timed, &key, Meter::COMMON);
    Ok(build_dual_lens_hierarchy_from_report(
        title, &report, threshold,
    ))
}
