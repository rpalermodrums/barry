//! Barry Harris's "Theory of Theories" Engine:
//! - Full Bipolar Diminished-Parent Genesis (`{-1, 0, +1}^4` around `D0, D1, D2`)
//! - Monk's "Retained Borrow" (simultaneous tonic + adjacent passing-diminished semitone rub)
//! - Universal Voicing X-Ray (`explain_any_voicing`) decomposing *any* 2–10 note jazz/classical voicing
//! - Canonical 10-voicing Thelonious Monk solo piano proof corpus.

use amadeus_core::{detect_chords, Interval, PCSet, Pitch, SpelledPitchClass, SpellingPreference, Voicing};
use serde::{Deserialize, Serialize};

use crate::genesis::{DiminishedParent, WholeToneFamily};
use crate::sixth_dim::{SixthDimKind, SixthDimScale};

/// Signed half-step perturbation of one voice of a diminished 7th parent chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BipolarMove {
    Lower = -1,
    Hold = 0,
    Raise = 1,
}

impl BipolarMove {
    pub const ALL: [Self; 3] = [Self::Lower, Self::Hold, Self::Raise];

    pub const fn delta(self) -> i8 {
        self as i8
    }

    pub const fn from_i8(v: i8) -> Self {
        match v {
            x if x < 0 => Self::Lower,
            x if x > 0 => Self::Raise,
            _ => Self::Hold,
        }
    }

    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Lower => "↓",
            Self::Hold => "•",
            Self::Raise => "↑",
        }
    }
}

/// Exact structural classification of any vertex in the bipolar `{-1, 0, +1}^4` diminished lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BipolarClass {
    DiminishedParent,
    DominantBrother,
    Minor6Sister,
    Major6Lower,
    Major6Raise,
    Dom7b5Tritone,
    ContraryMaj7,
    ContraryMinMaj7,
    ContraryDom7Sharp5,
    ContraryQuartal,
    MonkClusterRub,
    MultiStepTransform,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BipolarMorphResult {
    pub parent: DiminishedParent,
    pub moves: [BipolarMove; 4],
    pub l1_distance: u8,
    pub pcs: PCSet,
    pub pitches: Vec<Pitch>,
    pub class: BipolarClass,
    pub detected_symbol: Option<String>,
    pub whole_tone_split: (u8, u8),
    pub semitone_rubs: Vec<(u8, u8)>,
    pub explanation: String,
}

/// Apply a signed `{-1, 0, +1}^4` move vector to a diminished parent and classify the exact harmonic result.
pub fn bipolar_morph(parent: DiminishedParent, moves: [BipolarMove; 4], base_octave: i16) -> BipolarMorphResult {
    let base_pcs = parent.pcs();
    let mut pcs = PCSet::EMPTY;
    let mut raw_pitches: Vec<Pitch> = Vec::with_capacity(4);
    let mut l1 = 0u8;
    let mut lowers = 0u8;
    let mut raises = 0u8;

    for i in 0..4 {
        let d = moves[i].delta();
        l1 += d.unsigned_abs();
        if d < 0 {
            lowers += 1;
        } else if d > 0 {
            raises += 1;
        }
        let pc = ((base_pcs[i] as i16 + d as i16).rem_euclid(12)) as u8;
        pcs = pcs.with_pc(pc);
        let spc = SpelledPitchClass::from_chroma(pc, SpellingPreference::Neutral);
        let mut p = spc.in_octave(base_octave);
        if i > 0 && p.semitones() < raw_pitches[i - 1_usize].semitones() {
            p = p + Interval::P8;
        }
        raw_pitches.push(p);
    }
    raw_pitches.sort_by_key(|p| p.semitones());
    raw_pitches.dedup_by_key(|p| p.semitones());

    let semitone_rubs = find_pc_semitone_rubs(pcs);
    let w0 = (pcs & WholeToneFamily::W0.pcset()).len() as u8;
    let w1 = (pcs & WholeToneFamily::W1.pcset()).len() as u8;

    let detected = detect_chords(&raw_pitches, false)
        .into_iter()
        .next()
        .or_else(|| detect_chords(&raw_pitches, true).into_iter().next())
        .map(|m| m.chord.to_string());

    let (class, explanation) = classify_bipolar(parent, moves, pcs, lowers, raises, &semitone_rubs, detected.as_deref());

    BipolarMorphResult {
        parent,
        moves,
        l1_distance: l1,
        pcs,
        pitches: raw_pitches,
        class,
        detected_symbol: detected,
        whole_tone_split: (w0, w1),
        semitone_rubs,
        explanation,
    }
}

fn find_pc_semitone_rubs(pcs: PCSet) -> Vec<(u8, u8)> {
    let mut rubs = Vec::new();
    for a in 0..12u8 {
        let b = (a + 1) % 12;
        if pcs.contains(a) && pcs.contains(b) {
            rubs.push((a, b));
        }
    }
    rubs
}

fn classify_bipolar(
    parent: DiminishedParent,
    moves: [BipolarMove; 4],
    pcs: PCSet,
    lowers: u8,
    raises: u8,
    rubs: &[(u8, u8)],
    detected: Option<&str>,
) -> (BipolarClass, String) {
    let sym = detected.unwrap_or("color voicing");
    let lower_mask: u8 = (0..4).fold(0, |m, i| if moves[i] == BipolarMove::Lower { m | (1 << i) } else { m });
    let raise_mask: u8 = (0..4).fold(0, |m, i| if moves[i] == BipolarMove::Raise { m | (1 << i) } else { m });

    if lowers == 0 && raises == 0 {
        return (
            BipolarClass::DiminishedParent,
            format!("Pure Mother Chord {parent} (symmetric dim7; 2 WT0 + 2 WT1 tones)"),
        );
    }
    if lowers == 1 && raises == 0 {
        return (
            BipolarClass::DominantBrother,
            format!("Lower 1 voice of {parent} -> {sym} (Family of Four Dominant Brothers)"),
        );
    }
    if raises == 1 && lowers == 0 {
        return (
            BipolarClass::Minor6Sister,
            format!("Raise 1 voice of {parent} -> {sym} (Four Minor-6th / Half-Dim Sisters — Important/Tritone Minor)"),
        );
    }
    if lowers == 2 && raises == 0 {
        if lower_mask == 0b0101 || lower_mask == 0b1010 {
            return (
                BipolarClass::Dom7b5Tritone,
                format!("Lower 2 opposite (tritone) voices of {parent} -> {sym} (T6-symmetric French Aug6 / Dom7b5)"),
            );
        }
        return (
            BipolarClass::Major6Lower,
            format!("Lower 2 adjacent voices of {parent} -> {sym} (Major 6th / relative m7)"),
        );
    }
    if raises == 2 && lowers == 0 {
        if raise_mask == 0b0101 || raise_mask == 0b1010 {
            return (
                BipolarClass::Dom7b5Tritone,
                format!("Raise 2 opposite (tritone) voices of {parent} -> {sym} (T6-symmetric whole-tone Dom7b5)"),
            );
        }
        return (
            BipolarClass::Major6Raise,
            format!("Raise 2 adjacent voices of {parent} -> {sym} (Subdominant Major 6th / relative m7)"),
        );
    }
    if raises == 1 && lowers == 1 {
        // Check exact pitch-class set prime/interval structure!
        let iv = pcs.interval_vector();
        // Quartal / sus4+2 = {0,2,5,7} -> ICV [0,2,1,0,3,0]
        if iv == [0, 2, 1, 0, 3, 0] {
            return (
                BipolarClass::ContraryQuartal,
                format!("Contrary +1/-1 on {parent} -> {sym} (Quartal / 7sus4 / McCoy Tyner stack)"),
            );
        }
        // Maj7 = {0,4,7,11} -> ICV [1,0,1,2,2,0]
        if iv == [1, 0, 1, 2, 2, 0] {
            return (
                BipolarClass::ContraryMaj7,
                format!("Contrary +1/-1 on {parent} -> {sym} (Major 7th with internal M7/m2 tension)"),
            );
        }
        // MinMaj7 = {0,3,7,11} -> ICV [1,0,1,3,1,0]
        if iv == [1, 0, 1, 3, 1, 0] {
            return (
                BipolarClass::ContraryMinMaj7,
                format!("Contrary +1/-1 on {parent} -> {sym} (Minor-Major 7th — 'Round Midnight color)"),
            );
        }
        // Dom7#5 = {0,4,8,10} -> ICV [0,2,0,2,0,2]
        if iv == [0, 2, 0, 2, 0, 2] {
            return (
                BipolarClass::ContraryDom7Sharp5,
                format!("Contrary +1/-1 on {parent} -> {sym} (Whole-Tone Augmented Dominant 7#5)"),
            );
        }
        if !rubs.is_empty() {
            return (
                BipolarClass::MonkClusterRub,
                format!("Contrary +1/-1 on {parent} -> {sym} (Monk internal minor-2nd cluster rub!)"),
            );
        }
    }

    if !rubs.is_empty() {
        return (
            BipolarClass::MonkClusterRub,
            format!("Multi-voice bipolar transform on {parent} -> {sym} with {} minor-2nd rub(s)", rubs.len()),
        );
    }

    (
        BipolarClass::MultiStepTransform,
        format!("Bipolar transform ({raises}↑, {lowers}↓) on {parent} -> {sym}"),
    )
}

/// Find the shortest signed bipolar perturbation from any of the 3 diminished parents whose pitch-class set
/// covers (or equals) `target_pcs`.
pub fn closest_bipolar_origin(target_pcs: PCSet) -> BipolarMorphResult {
    let mut best: Option<(usize, u8, DiminishedParent, [BipolarMove; 4])> = None;

    for parent in DiminishedParent::ALL {
        for m0 in BipolarMove::ALL {
            for m1 in BipolarMove::ALL {
                for m2 in BipolarMove::ALL {
                    for m3 in BipolarMove::ALL {
                        let moves = [m0, m1, m2, m3];
                        let base = parent.pcs();
                        let mut pcs = PCSet::EMPTY;
                        let mut l1 = 0u8;
                        for i in 0..4 {
                            let d = moves[i].delta();
                            l1 += d.unsigned_abs();
                            let pc = ((base[i] as i16 + d as i16).rem_euclid(12)) as u8;
                            pcs = pcs.with_pc(pc);
                        }
                        // Symmetric difference distance (exact match = 0!)
                        let sym_diff = ((pcs.mask() ^ target_pcs.mask()).count_ones()) as usize;
                        let key = (sym_diff, l1);
                        let better = match best {
                            None => true,
                            Some((b_diff, b_l1, _, _)) => key < (b_diff, b_l1),
                        };
                        if better {
                            best = Some((sym_diff, l1, parent, moves));
                        }
                    }
                }
            }
        }
    }

    let (_, _, parent, moves) = best.unwrap();
    bipolar_morph(parent, moves, 4)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LhAnchorKind {
    SingleBass,
    OpenTenth,
    Shell37,
    Shell17,
    TritoneShell,
    PowerFifth,
    SemitoneCluster,
    CompactBlock,
}

/// A Monk "Retained Borrow": a Tonic 6th tone sounded SIMULTANEOUSLY with its adjacent Passing Diminished
/// neighbor (1 semitone away) rather than replacing it!
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetainedBorrowRub {
    pub tonic_note: String,
    pub dim_note: String,
    pub actual_interval_semitones: i32,
    pub is_tight_minor_second: bool,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UniversalVoicingProof {
    pub input_pitches: Vec<String>,
    pub detected_chord: Option<String>,
    pub style_signature: String,
    pub lh_anchor: LhAnchorKind,
    pub lh_pitches: Vec<String>,
    pub rh_pitches: Vec<String>,
    pub best_scale: SixthDimScale,
    pub best_scale_name: String,
    pub scale_coverage_pct: u8,
    pub tonic_tones: Vec<String>,
    pub passing_dim_tones: Vec<String>,
    pub secondary_parent_tones: Vec<String>,
    pub retained_borrows: Vec<RetainedBorrowRub>,
    pub bipolar_origin: BipolarMorphResult,
    pub whole_tone_split: (u8, u8),
    pub is_pure_whole_tone: bool,
    pub spans_multiple_parents: bool,
    pub clean_barry_counterpart: Vec<String>,
    pub summary: String,
}

/// The "Theory of Theories" Universal Voicing X-Ray:
/// Decomposes ANY 2–10 note voicing (Monk, Barry Harris, Bill Evans, Art Tatum, McCoy Tyner, etc.)
/// into its exact Barry Harris Diminished Parent, Bipolar vector, 6th-Diminished scale,
/// Retained-Borrow Monk semitone rubs, Whole-Tone parent split, and Clean-Barry A/B counterpart.
pub fn explain_any_voicing(pitches: &[Pitch]) -> UniversalVoicingProof {
    let mut sorted = pitches.to_vec();
    sorted.sort_by_key(|p| p.semitones());
    sorted.dedup_by_key(|p| p.semitones());

    let all_pcs = PCSet::from_pcs(sorted.iter().map(|p| p.chroma()));
    let bass = sorted[0];

    // 1. Classify Left-Hand Anchor from lowest 2–3 pitches
    let (lh_anchor, lh_count) = classify_lh_anchor(&sorted);
    let lh_pitches: Vec<String> = sorted.iter().take(lh_count).map(|p| p.to_string()).collect();
    let rh_pitches: Vec<String> = sorted.iter().skip(lh_count).map(|p| p.to_string()).collect();

    // 2. Detect chord symbol (full voicing, then rootless fallback)
    let detected = detect_chords(&sorted, false)
        .into_iter()
        .next()
        .or_else(|| detect_chords(&sorted, true).into_iter().next())
        .map(|m| m.chord.to_string());

    // 3. Find the optimal Barry Harris 6th-Diminished Scale explaining this voicing
    // Prefer scales rooted on the bass note (or its 5th / b2 / b3) with maximum pitch-class coverage!
    let mut best_scale = SixthDimScale::major6(bass.spc());
    let mut best_score = i32::MIN;
    let kinds = [
        SixthDimKind::Major6Dim,
        SixthDimKind::Minor6Dim,
        SixthDimKind::HarmonicMinor6Dim,
        SixthDimKind::MelodicMinor6Dim,
        SixthDimKind::Dom7Dim,
        SixthDimKind::Dom7b5Dim,
    ];
    for root_pc in 0..12u8 {
        let spc = if root_pc == bass.chroma() {
            bass.spc()
        } else {
            SpelledPitchClass::from_chroma(root_pc, SpellingPreference::Neutral)
        };
        for kind in kinds {
            let sd = SixthDimScale::new(spc, kind);
            let s_pcs = sd.as_scale().pcset();
            let t_pcs = sd.tonic_chord().pcset();
            let d_pcs = sd.diminished_chord().pcset();

            let covered = (all_pcs & s_pcs).len() as i32;
            let tonic_hits = (all_pcs & t_pcs).len() as i32;
            let dim_hits = (all_pcs & d_pcs).len() as i32;
            let outside = (all_pcs.len() as i32) - covered;

            let mut score = covered * 20 + tonic_hits * 6 + dim_hits * 4 - outside * 25;
            if root_pc == bass.chroma() {
                score += 18;
            } else if root_pc == (bass.chroma() + 7) % 12 && kind == SixthDimKind::Minor6Dim {
                // Important Minor on 5th of dominant bass!
                score += 12;
            } else if root_pc == (bass.chroma() + 1) % 12 && kind == SixthDimKind::Minor6Dim {
                // Tritone's Minor on b2 of altered dominant bass!
                score += 10;
            }
            if matches!(kind, SixthDimKind::Major6Dim | SixthDimKind::Minor6Dim) {
                score += 3;
            }
            if score > best_score {
                best_score = score;
                best_scale = sd;
            }
        }
    }

    let t_pcs = best_scale.tonic_chord().pcset();
    let d_pcs = best_scale.diminished_chord().pcset();

    let mut tonic_tones = Vec::new();
    let mut passing_dim_tones = Vec::new();
    let mut secondary_parent_tones = Vec::new();

    for &p in &sorted {
        let c = p.chroma();
        if t_pcs.contains(c) {
            tonic_tones.push(p.to_string());
        } else if d_pcs.contains(c) {
            passing_dim_tones.push(p.to_string());
        } else {
            secondary_parent_tones.push(p.to_string());
        }
    }

    // 4. Identify Monk "Retained Borrows" (simultaneous Tonic + adjacent Passing Dim7 semitone rubs!)
    let mut retained_borrows = Vec::new();
    for i in 0..sorted.len() {
        for j in (i + 1)..sorted.len() {
            let a = sorted[i];
            let b = sorted[j];
            let pc_diff = ((b.chroma() as i16 - a.chroma() as i16).rem_euclid(12)) as u8;
            if pc_diff == 1 || pc_diff == 11 {
                let actual = i32::from((b.semitones() - a.semitones()).abs());
                let a_in_t = t_pcs.contains(a.chroma());
                let b_in_t = t_pcs.contains(b.chroma());
                let a_in_d = d_pcs.contains(a.chroma());
                let b_in_d = d_pcs.contains(b.chroma());

                let (t_note, d_note, label) = if a_in_t && b_in_d {
                    (a.to_string(), b.to_string(), "Tonic vs Passing Dim7")
                } else if b_in_t && a_in_d {
                    (b.to_string(), a.to_string(), "Passing Dim7 vs Tonic")
                } else {
                    (a.to_string(), b.to_string(), "Cross-Parent Chromatic Rub")
                };

                let tight = actual == 1 || actual == 11;
                retained_borrows.push(RetainedBorrowRub {
                    tonic_note: t_note.clone(),
                    dim_note: d_note.clone(),
                    actual_interval_semitones: actual,
                    is_tight_minor_second: tight,
                    explanation: format!(
                        "{label}: {t_note} retained against {d_note} ({actual} {} — {})",
                        if actual == 1 { "semitone" } else { "semitones" },
                        if actual == 1 {
                            "Monk minor-2nd bite"
                        } else if actual == 11 {
                            "Monk M7 hollow shimmer"
                        } else {
                            "compound b9/M7 rub"
                        }
                    ),
                });
            }
        }
    }

    // 5. Closest Bipolar Origin for the upper/core 4-note pitch-class set
    let core_pcs = if sorted.len() > 4 {
        // Prioritize the upper 4 distinct pitch classes (the harmonic color above the bass anchor)
        let mut up = PCSet::EMPTY;
        for &p in sorted.iter().rev() {
            up = up.with_pc(p.chroma());
            if up.len() == 4 {
                break;
            }
        }
        up
    } else {
        all_pcs
    };
    let bipolar_origin = closest_bipolar_origin(core_pcs);

    // 6. Whole-Tone Parent Split
    let w0 = (all_pcs & WholeToneFamily::W0.pcset()).len() as u8;
    let w1 = (all_pcs & WholeToneFamily::W1.pcset()).len() as u8;
    let is_pure_whole_tone = (w0 == 0 || w1 == 0) && all_pcs.len() >= 3;

    // 7. Coverage & Multi-Parent Span
    let covered = (all_pcs & best_scale.as_scale().pcset()).len();
    let coverage_pct = if all_pcs.is_empty() {
        100
    } else {
        ((covered * 100) / all_pcs.len()) as u8
    };
    let spans_multiple_parents = !secondary_parent_tones.is_empty();

    // 8. Synthesize Clean Barry 6th-Diminished Counterpart (resolving retained rubs for A/B ear comparison!)
    let clean_barry_counterpart = build_clean_barry_counterpart(&sorted, best_scale);

    // 9. Style signature & human-readable Theory-of-Theories verdict
    let style_signature = if is_pure_whole_tone {
        "Monk Whole-Tone Parent Cluster (Pure W0/W1)".to_string()
    } else if !retained_borrows.is_empty() && lh_anchor == LhAnchorKind::OpenTenth {
        "Monk Open-10th + Retained-Borrow Rub".to_string()
    } else if retained_borrows.iter().any(|r| r.is_tight_minor_second) {
        "Monk Retained-Borrow Minor-2nd Cluster".to_string()
    } else if !retained_borrows.is_empty() {
        "Barry/Monk Compound M7/b9 Rub".to_string()
    } else if spans_multiple_parents {
        "Multi-Parent Polychord / Upper-Structure".to_string()
    } else if bipolar_origin.class == BipolarClass::ContraryQuartal {
        "Contrary-Diminished Quartal Voicing".to_string()
    } else if passing_dim_tones.is_empty() {
        "Pure Barry Tonic 6th Voicing".to_string()
    } else if tonic_tones.is_empty() {
        "Pure Barry Diminished Parent".to_string()
    } else {
        "Barry 6th-Diminished Borrowed Voicing".to_string()
    };

    let sym_str = detected.as_deref().unwrap_or("Color Voicing");
    let summary = format!(
        "{sym_str} -> {style_signature} | Scale: {best_scale} ({coverage_pct}% coverage) | Origin: {} | Rubs: {} | WT split: ({w0} W0 / {w1} W1)",
        bipolar_origin.explanation,
        retained_borrows.len()
    );

    UniversalVoicingProof {
        input_pitches: sorted.iter().map(|p| p.to_string()).collect(),
        detected_chord: detected,
        style_signature,
        lh_anchor,
        lh_pitches,
        rh_pitches,
        best_scale,
        best_scale_name: best_scale.to_string(),
        scale_coverage_pct: coverage_pct,
        tonic_tones,
        passing_dim_tones,
        secondary_parent_tones,
        retained_borrows,
        bipolar_origin,
        whole_tone_split: (w0, w1),
        is_pure_whole_tone,
        spans_multiple_parents,
        clean_barry_counterpart,
        summary,
    }
}

fn classify_lh_anchor(sorted: &[Pitch]) -> (LhAnchorKind, usize) {
    if sorted.len() < 2 {
        return (LhAnchorKind::SingleBass, sorted.len());
    }
    let iv01 = sorted[1].semitones() - sorted[0].semitones();
    let iv02 = if sorted.len() >= 3 {
        sorted[2].semitones() - sorted[0].semitones()
    } else {
        0
    };
    // Open 10th (root-5th-10th like C2-G2-E3, or direct C2-E3)
    if iv01 == 15 || iv01 == 16 {
        return (LhAnchorKind::OpenTenth, 2);
    }
    if sorted.len() >= 3 && iv01 == 7 && (iv02 == 15 || iv02 == 16) {
        return (LhAnchorKind::OpenTenth, 3);
    }
    if iv01 == 6 {
        return (LhAnchorKind::TritoneShell, 2);
    }
    if iv01 == 10 || iv01 == 11 {
        return (LhAnchorKind::Shell17, 2);
    }
    if iv01 == 7 {
        return (LhAnchorKind::PowerFifth, 2);
    }
    if iv01 == 1 || iv01 == 2 {
        return (LhAnchorKind::SemitoneCluster, 2);
    }
    if sorted.len() >= 3 && (sorted[1].semitones() - sorted[0].semitones()) == 6 {
        return (LhAnchorKind::Shell37, 2);
    }
    (LhAnchorKind::CompactBlock, 1.min(sorted.len()))
}

fn build_clean_barry_counterpart(sorted: &[Pitch], scale: SixthDimScale) -> Vec<String> {
    // Keep the bass anchor, then voice a pure 4-voice Tonic 6th (Drop-2) inside `scale` near the upper register!
    let bass = sorted[0];
    let top = *sorted.last().unwrap();
    let target_oct = (top.octave() - 1).clamp(3, 4);
    let mut best_v: Option<Voicing> = None;
    let mut best_err = i16::MAX;
    for step in (-4..=12).step_by(2) {
        let v = scale.chord_at(step, crate::sixth_dim::SpreadKind::Drop2, target_oct);
        let err = (v.top().semitones() - top.semitones()).abs();
        if err < best_err {
            best_err = err;
            best_v = Some(v);
        }
    }
    let mut out = vec![bass];
    if let Some(v) = best_v {
        for &p in v.pitches() {
            if p.semitones() > bass.semitones() + 2 {
                out.push(p);
            }
        }
    }
    out.sort_by_key(|p| p.semitones());
    out.dedup_by_key(|p| p.semitones());
    out.into_iter().map(|p| p.to_string()).collect()
}

/// Curated Thelonious Monk solo voicing study item for proofs and interactive demos.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonkVoicingStudy {
    pub id: String,
    pub title: String,
    pub tune_inspiration: String,
    pub context_chord: String,
    pub pitches: Vec<String>,
    pub monk_insight: String,
    pub proof: UniversalVoicingProof,
}

/// Return 10 canonical Thelonious Monk solo piano voicings, each accompanied by its live
/// Barry Harris "Theory of Theories" mathematical proof and Clean-Barry A/B counterpart!
pub fn monk_voicing_corpus() -> Vec<MonkVoicingStudy> {
    type MonkCorpusRow = (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static [&'static str],
        &'static str,
    );
    let raw: [MonkCorpusRow; 10] = [
        (
            "round-midnight-open10",
            "Opening Ebm(maj7) Open-10th + M7 Halo",
            "'Round Midnight",
            "Ebm(maj7)",
            &["Eb2", "Bb2", "Gb3", "C4", "D4", "F4"],
            "Tatum/Monk open 10th (Eb-Bb-Gb) supporting Ebm6 + D (from D°7) retained as a minor-2nd rub against C/Eb.",
        ),
        (
            "ruby-ending-m7-rub",
            "Iconic Ending Fmaj7 Top Minor-2nd Shriek",
            "Ruby, My Dear",
            "Fmaj7",
            &["F2", "C3", "A3", "D4", "E4", "F4"],
            "Wide open 10th (F-C-A) + F6 tonic with passing E°7 tone (E4) retained directly beneath top F4!",
        ),
        (
            "ruby-346-cluster",
            "Signature Major [3-4-6] Minor-2nd Cluster",
            "Ruby, My Dear",
            "Cmaj6(add4)",
            &["C2", "G2", "E3", "F3", "A3", "D4"],
            "C6 tonic (C-E-G-A) with F from B°7 retained directly against E3 — Monk's famous crunchy cluster!",
        ),
        (
            "monks-mood-b9-crunch",
            "Bb7(b9,13) Retained-Root Crunch",
            "Monk's Mood",
            "Bb7b9(13)",
            &["Bb2", "Ab3", "B3", "D4", "G4"],
            "B°7 parent (Ab-B-D) + G (13th) with lowered brother root Bb retained a b9 below B3!",
        ),
        (
            "ask-me-now-whole-tone",
            "Whole-Tone Tritone Dominant (Db7#5)",
            "Ask Me Now",
            "Db7#5",
            &["Db2", "F3", "A3", "B3", "Eb4"],
            "Pure Whole-Tone Parent W1 ({Db, Eb, F, G, A, B}) split: tritone F-B rubbed against augmented A & 9th Eb.",
        ),
        (
            "pannonica-lydian-rub",
            "Lydian Major-6th on 5th + #11 Split",
            "Pannonica",
            "Cmaj9#11",
            &["C2", "B2", "E3", "F#3", "A3", "D4"],
            "Root+M7 shell (C-B) under Barry's Major 6th on the 5th (G6: G-B-D-E) + F# passing diminished tension!",
        ),
        (
            "well-you-neednt-sideslip",
            "Chromatic Side-Slip Gb7#11 (D2 -> D0 Shift)",
            "Well You Needn't",
            "Gb7#11",
            &["Gb2", "E3", "Ab3", "Bb3", "C4"],
            "Half-step parent jump into Gb7b5 / Dom7b5 diminished (Tritone's Minor Db/Gm6 color + C #11).",
        ),
        (
            "epistrophy-sharp9-bite",
            "Angular D7#9 Simultaneous 3rd/#9 Clash",
            "Epistrophy",
            "D7#9",
            &["D2", "C3", "F3", "F#3", "A3"],
            "D7 root-7th shell under F (Dm6 / D°7) retained directly against F# (D7 major 3rd) — pure minor-2nd bite!",
        ),
        (
            "crepuscule-open-halo",
            "Abmaj7 Open-10th + Top M7 Shimmer",
            "Crepuscule with Nellie",
            "Abmaj7",
            &["Ab2", "Eb3", "C4", "F4", "G4", "Ab4"],
            "Stride open 10th (Ab-Eb-C) + Ab6 with G from G°7 retained one semitone below the top melody Ab4.",
        ),
        (
            "misterioso-split-sixth",
            "G13b9 Diminished Split-Sixth Shell",
            "Misterioso",
            "G13b9",
            &["G2", "F3", "Ab3", "B3", "E4"],
            "G-F shell supporting B°7 (Ab-B-F) + 1-note borrow E (13th — literally the E7 Brother tone!).",
        ),
    ];

    raw.into_iter()
        .map(|(id, title, tune, ctx, ps, insight)| {
            let parsed: Vec<Pitch> = ps.iter().map(|s| s.parse().expect("valid Monk pitch")).collect();
            let proof = explain_any_voicing(&parsed);
            MonkVoicingStudy {
                id: id.into(),
                title: title.into(),
                tune_inspiration: tune.into(),
                context_chord: ctx.into(),
                pitches: ps.iter().map(|s| (*s).into()).collect(),
                monk_insight: insight.into(),
                proof,
            }
        })
        .collect()
}
