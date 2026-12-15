//! Jazz Piano Voicing Dictionary & Voice-Led Progression Engine (`@tonaljs/voicing` + Barry 6th-Dim).
//!
//! Combines canonical jazz piano voicing vocabularies (Bill Evans Rootless A/B with automatic
//! falling-5th alternation, Bud Powell Shells, So-What Quartals, Kenny Barron Min11, Upper-Structure
//! Triads) with Barry Harris's 6th-Diminished Drop-2/Drop-3 cycles — preserving exact `amadeus`
//! $SL_2(\mathbb{Z})$ enharmonic spelling and minimizing $L_1$ voice-leading across progressions.

use amadeus_core::{
    analyze_voice_leading, Chord, ChordQuality, Interval, Pitch, Rational, SymbolStyle, Timeline,
    Voicing,
};
use serde::{Deserialize, Serialize};

use crate::sixth_dim::{map_chord_to_scales, SpreadKind};

/// Canonical jazz keyboard & arranging voicing styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum JazzVoicingStyle {
    /// Bill Evans Rootless Type A (`3 - 5 - 7 - 9`).
    RootlessA,
    /// Bill Evans Rootless Type B (`7 - 9 - 3 - 5`).
    RootlessB,
    /// Automatic minimal-$L_1$ Bill Evans `A ↔ B` alternation (classic `ii–V–I` smooth motion).
    #[default]
    RootlessAutoAB,
    /// Bud Powell 3-note shells (`1 - 3 - 7` / `1 - 7 - 3`).
    BudPowellShell,
    /// Bill Evans "So What" 5-voice quartal (`1 - 4 - b7 - b3 - 5` on minor; quartal stacks on maj/dom).
    SoWhatQuartal,
    /// Kenny Barron open-5ths 6-voice minor-11 (`1 - 5 - 9 - b3 - b7 - 11`, adapted for maj/dom).
    KennyBarronMin11,
    /// Barry Harris 6th-Diminished Drop-2 (voice-led across all 8 inversions of the chord's 6th-dim scale).
    BarrySixthDimDrop2,
    /// Barry Harris 6th-Diminished Drop-3 (voice-led across all 8 inversions of the chord's 6th-dim scale).
    BarrySixthDimDrop3,
    /// Upper-Structure Triad over tritone/guide-tone shell (`US II`, `US bVI`, `US #IV` on Dominants).
    UpperStructureTriad,
}

impl JazzVoicingStyle {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "rootless-a" | "a" | "evans-a" => Self::RootlessA,
            "rootless-b" | "b" | "evans-b" => Self::RootlessB,
            "rootless" | "rootless-ab" | "rootless-auto" | "evans" | "auto-ab" => {
                Self::RootlessAutoAB
            }
            "shell" | "shells" | "bud" | "bud-powell" | "bud-powell-shell" => Self::BudPowellShell,
            "so-what" | "sowhat" | "quartal" | "so-what-quartal" => Self::SoWhatQuartal,
            "kenny" | "barron" | "kenny-barron" | "min11" | "kenny-barron-min11" => {
                Self::KennyBarronMin11
            }
            "drop2" | "barry-drop2" | "barry-6th-dim-drop2" | "sixth-dim-drop2" => {
                Self::BarrySixthDimDrop2
            }
            "drop3" | "barry-drop3" | "barry-6th-dim-drop3" | "sixth-dim-drop3" => {
                Self::BarrySixthDimDrop3
            }
            "upper-structure" | "ust" | "upper-structure-triad" | "triad" => {
                Self::UpperStructureTriad
            }
            _ => Self::RootlessAutoAB,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::RootlessA => "Rootless A (3-5-7-9)",
            Self::RootlessB => "Rootless B (7-9-3-5)",
            Self::RootlessAutoAB => "Rootless Auto A/B",
            Self::BudPowellShell => "Bud Powell Shell (1-3-7)",
            Self::SoWhatQuartal => "So-What Quartal (1-4-b7-b3-5)",
            Self::KennyBarronMin11 => "Kenny Barron Min11 (Open 5ths)",
            Self::BarrySixthDimDrop2 => "Barry 6th-Dim Drop-2",
            Self::BarrySixthDimDrop3 => "Barry 6th-Dim Drop-3",
            Self::UpperStructureTriad => "Upper-Structure Triad",
        }
    }
}

/// A single voice-led chord slice with exact spelled pitches, guide tones, $L_1$ cost & Barry hint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoicedChordSlice {
    pub onset: Rational,
    pub duration: Rational,
    pub chord_symbol: String,
    pub style_used: String,
    pub pitches: Vec<Pitch>,
    pub guide_tones: Vec<Pitch>,
    pub vl_l1_from_prev: u32,
    pub barry_scale_hint: String,
}

fn chord_intervals_rootless_a(q: ChordQuality) -> Vec<Interval> {
    use Interval as I;
    match q {
        ChordQuality::Minor | ChordQuality::Minor7 => {
            vec![I::MINOR_3, I::P5, I::MINOR_7, I::P8 + I::MAJOR_2]
        }
        ChordQuality::Minor6 => vec![I::MINOR_3, I::P5, I::MAJOR_6, I::P8 + I::MAJOR_2],
        ChordQuality::MinorMajor7 => vec![I::MINOR_3, I::P5, I::MAJOR_7, I::P8 + I::MAJOR_2],
        ChordQuality::HalfDiminished7 | ChordQuality::Diminished => {
            vec![I::MINOR_3, I::DIM_5, I::MINOR_7, I::P8 + I::MAJOR_2]
        }
        ChordQuality::Diminished7 => {
            vec![I::MINOR_3, I::DIM_5, I::MAJOR_6, I::P8 + I::MAJOR_2]
        }
        ChordQuality::Dominant7 | ChordQuality::Augmented7 => {
            vec![I::MAJOR_3, I::P5, I::MINOR_7, I::P8 + I::MAJOR_2]
        }
        ChordQuality::Dominant7Alt => {
            vec![I::MAJOR_3, I::MINOR_6, I::MINOR_7, I::P8 + I::MINOR_2]
        }
        ChordQuality::Dominant7Sus4 | ChordQuality::Dominant7Sus2 | ChordQuality::Sus4 => {
            vec![I::P4, I::P5, I::MINOR_7, I::P8 + I::MAJOR_2]
        }
        ChordQuality::Major6 => vec![I::MAJOR_3, I::P5, I::MAJOR_6, I::P8 + I::MAJOR_2],
        _ => vec![I::MAJOR_3, I::P5, I::MAJOR_7, I::P8 + I::MAJOR_2],
    }
}

fn chord_intervals_rootless_b(q: ChordQuality) -> Vec<Interval> {
    use Interval as I;
    match q {
        ChordQuality::Minor | ChordQuality::Minor7 => {
            vec![I::MINOR_7, I::P8 + I::MAJOR_2, I::P8 + I::MINOR_3, I::P8 + I::P5]
        }
        ChordQuality::Minor6 => {
            vec![I::MAJOR_6, I::P8 + I::MAJOR_2, I::P8 + I::MINOR_3, I::P8 + I::P5]
        }
        ChordQuality::MinorMajor7 => {
            vec![I::MAJOR_7, I::P8 + I::MAJOR_2, I::P8 + I::MINOR_3, I::P8 + I::P5]
        }
        ChordQuality::HalfDiminished7 | ChordQuality::Diminished => {
            vec![I::MINOR_7, I::P8 + I::MAJOR_2, I::P8 + I::MINOR_3, I::P8 + I::DIM_5]
        }
        ChordQuality::Diminished7 => {
            vec![I::MAJOR_6, I::P8 + I::MAJOR_2, I::P8 + I::MINOR_3, I::P8 + I::DIM_5]
        }
        ChordQuality::Dominant7 | ChordQuality::Augmented7 => {
            vec![I::MINOR_7, I::P8 + I::MAJOR_2, I::P8 + I::MAJOR_3, I::P8 + I::P5]
        }
        ChordQuality::Dominant7Alt => {
            vec![I::MINOR_7, I::P8 + I::MINOR_2, I::P8 + I::MAJOR_3, I::P8 + I::MINOR_6]
        }
        ChordQuality::Dominant7Sus4 | ChordQuality::Dominant7Sus2 | ChordQuality::Sus4 => {
            vec![I::MINOR_7, I::P8 + I::MAJOR_2, I::P8 + I::P4, I::P8 + I::P5]
        }
        ChordQuality::Major6 => {
            vec![I::MAJOR_6, I::P8 + I::MAJOR_2, I::P8 + I::MAJOR_3, I::P8 + I::P5]
        }
        _ => vec![I::MAJOR_7, I::P8 + I::MAJOR_2, I::P8 + I::MAJOR_3, I::P8 + I::P5],
    }
}

fn build_from_intervals(chord: &Chord, intervals: &[Interval], center_midi: u8) -> Voicing {
    let mut best: Option<(i32, Voicing)> = None;
    for oct in 1..=5_i16 {
        let base = chord.root.in_octave(oct);
        let pitches: Vec<Pitch> = intervals.iter().map(|&iv| base + iv).collect();
        if let Ok(v) = Voicing::new(pitches) {
            let mid_sum: i32 = v
                .pitches()
                .iter()
                .map(|p| p.semitones() as i32 + 12)
                .sum();
            let avg = mid_sum / v.len().max(1) as i32;
            let err = (avg - center_midi as i32).abs();
            if best.as_ref().is_none_or(|(be, _)| err < *be) {
                best = Some((err, v));
            }
        }
    }
    best.map(|(_, v)| v)
        .unwrap_or_else(|| Voicing::new(chord.default_voicing(3)).unwrap())
}

fn style_candidates(
    chord: &Chord,
    style: JazzVoicingStyle,
    low_midi: u8,
    high_midi: u8,
) -> Vec<(String, Voicing)> {
    use Interval as I;
    let mut cands: Vec<(String, Voicing)> = Vec::new();
    let mut push_octaves = |label: &str, ivs: &[Interval]| {
        for oct in 1..=5_i16 {
            let base = chord.root.in_octave(oct);
            let ps: Vec<Pitch> = ivs.iter().map(|&iv| base + iv).collect();
            if let Ok(v) = Voicing::new(ps) {
                let lo = v.bottom().semitones() as i32 + 12;
                let hi = v.top().semitones() as i32 + 12;
                if lo >= low_midi as i32 - 3 && hi <= high_midi as i32 + 4 {
                    cands.push((label.to_string(), v));
                }
            }
        }
    };

    match style {
        JazzVoicingStyle::RootlessA => {
            push_octaves("Rootless A", &chord_intervals_rootless_a(chord.quality));
        }
        JazzVoicingStyle::RootlessB => {
            push_octaves("Rootless B", &chord_intervals_rootless_b(chord.quality));
        }
        JazzVoicingStyle::RootlessAutoAB => {
            push_octaves("Rootless A", &chord_intervals_rootless_a(chord.quality));
            push_octaves("Rootless B", &chord_intervals_rootless_b(chord.quality));
        }
        JazzVoicingStyle::BudPowellShell => {
            let third = match chord.quality {
                ChordQuality::Minor
                | ChordQuality::Minor7
                | ChordQuality::Minor6
                | ChordQuality::MinorMajor7
                | ChordQuality::HalfDiminished7
                | ChordQuality::Diminished
                | ChordQuality::Diminished7 => I::MINOR_3,
                ChordQuality::Dominant7Sus4 | ChordQuality::Sus4 => I::P4,
                _ => I::MAJOR_3,
            };
            let seventh = match chord.quality {
                ChordQuality::Major | ChordQuality::Major7 | ChordQuality::MinorMajor7 => I::MAJOR_7,
                ChordQuality::Major6 | ChordQuality::Minor6 | ChordQuality::Diminished7 => I::MAJOR_6,
                _ => I::MINOR_7,
            };
            push_octaves("Bud Shell (1-3-7)", &[I::P1, third, seventh]);
            push_octaves("Bud Shell (1-7-3)", &[I::P1, seventh, I::P8 + third]);
        }
        JazzVoicingStyle::SoWhatQuartal => {
            let ivs = match chord.quality {
                ChordQuality::Major | ChordQuality::Major6 | ChordQuality::Major7 => vec![
                    I::MAJOR_3,
                    I::MAJOR_6,
                    I::P8 + I::MAJOR_2,
                    I::P8 + I::P5,
                    I::P8 + I::MAJOR_7,
                ],
                ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4 => {
                    vec![
                        I::MINOR_7,
                        I::P8 + I::MAJOR_3,
                        I::P8 + I::MAJOR_6,
                        I::P8 + I::P8 + I::MAJOR_2,
                        I::P8 + I::P8 + I::P5,
                    ]
                }
                _ => vec![
                    I::P1,
                    I::P4,
                    I::MINOR_7,
                    I::P8 + I::MINOR_3,
                    I::P8 + I::P5,
                ],
            };
            push_octaves("So-What Quartal", &ivs);
        }
        JazzVoicingStyle::KennyBarronMin11 => {
            let ivs = match chord.quality {
                ChordQuality::Major | ChordQuality::Major6 | ChordQuality::Major7 => vec![
                    I::P1,
                    I::P5,
                    I::P8 + I::MAJOR_2,
                    I::P8 + I::MAJOR_3,
                    I::P8 + I::MAJOR_7,
                    I::P8 + I::P8 + I::MAJOR_6,
                ],
                ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4 => {
                    vec![
                        I::P1,
                        I::P5,
                        I::P8 + I::MAJOR_2,
                        I::P8 + I::MAJOR_3,
                        I::P8 + I::MINOR_7,
                        I::P8 + I::P8 + I::MAJOR_6,
                    ]
                }
                _ => vec![
                    I::P1,
                    I::P5,
                    I::P8 + I::MAJOR_2,
                    I::P8 + I::MINOR_3,
                    I::P8 + I::MINOR_7,
                    I::P8 + I::P8 + I::P4,
                ],
            };
            push_octaves("Kenny Barron Min11", &ivs);
        }
        JazzVoicingStyle::BarrySixthDimDrop2 | JazzVoicingStyle::BarrySixthDimDrop3 => {
            let spread = if style == JazzVoicingStyle::BarrySixthDimDrop2 {
                SpreadKind::Drop2
            } else {
                SpreadKind::Drop3
            };
            let label = style.label();
            if let Some(m) = map_chord_to_scales(chord).first() {
                for oct in 2..=4_i16 {
                    for step in [0, 2, 4, 6] {
                        let v = m.scale.chord_at(step, spread, oct);
                        let lo = v.bottom().semitones() as i32 + 12;
                        let hi = v.top().semitones() as i32 + 12;
                        if lo >= low_midi as i32 - 3 && hi <= high_midi as i32 + 4 {
                            cands.push((label.to_string(), v));
                        }
                    }
                }
            }
        }
        JazzVoicingStyle::UpperStructureTriad => {
            match chord.quality {
                ChordQuality::Dominant7Alt => {
                    // Tritone shell (3, b7) + US bVI major triad (b13, 1, #9)
                    push_octaves(
                        "UST bVI (Alt)",
                        &[
                            I::MAJOR_3,
                            I::MINOR_7,
                            I::P8 + I::MINOR_6,
                            I::P8 + I::P8,
                            I::P8 + I::P8 + I::MINOR_3,
                        ],
                    );
                    push_octaves(
                        "UST #IV (Tritone)",
                        &[
                            I::MINOR_7,
                            I::P8 + I::MAJOR_3,
                            I::P8 + I::DIM_5,
                            I::P8 + I::MINOR_7,
                            I::P8 + I::P8 + I::MINOR_2,
                        ],
                    );
                }
                ChordQuality::Dominant7 | ChordQuality::Augmented7 | ChordQuality::Dominant7Sus4 => {
                    // Tritone shell + US II major triad (9, #11, 13) or US VI major triad (13, b9, 3)
                    push_octaves(
                        "UST II (Lydian Dom)",
                        &[
                            I::MAJOR_3,
                            I::MINOR_7,
                            I::P8 + I::MAJOR_2,
                            I::P8 + I::AUG_4,
                            I::P8 + I::MAJOR_6,
                        ],
                    );
                    push_octaves(
                        "UST VI (13b9)",
                        &[
                            I::MINOR_7,
                            I::P8 + I::MAJOR_3,
                            I::P8 + I::MAJOR_6,
                            I::P8 + I::P8 + I::MINOR_2,
                            I::P8 + I::P8 + I::MAJOR_3,
                        ],
                    );
                }
                _ => {
                    // Non-dominant: guide-tone shell + upper chord triad
                    push_octaves("UST Guide+Triad", &chord_intervals_rootless_a(chord.quality));
                }
            }
        }
    }

    if cands.is_empty() {
        let center = ((low_midi as u16 + high_midi as u16) / 2) as u8;
        cands.push((style.label().to_string(), voice_chord_style(chord, style, center)));
    }
    cands
}

/// Build a single jazz piano voicing for `chord` in `style` centered around `center_midi`
/// with exact `amadeus` enharmonic pitch spelling.
pub fn voice_chord_style(chord: &Chord, style: JazzVoicingStyle, center_midi: u8) -> Voicing {
    use Interval as I;
    match style {
        JazzVoicingStyle::RootlessA | JazzVoicingStyle::RootlessAutoAB => {
            build_from_intervals(chord, &chord_intervals_rootless_a(chord.quality), center_midi)
        }
        JazzVoicingStyle::RootlessB => {
            build_from_intervals(chord, &chord_intervals_rootless_b(chord.quality), center_midi)
        }
        JazzVoicingStyle::BudPowellShell => {
            let third = match chord.quality {
                ChordQuality::Minor
                | ChordQuality::Minor7
                | ChordQuality::Minor6
                | ChordQuality::MinorMajor7
                | ChordQuality::HalfDiminished7
                | ChordQuality::Diminished
                | ChordQuality::Diminished7 => I::MINOR_3,
                ChordQuality::Dominant7Sus4 | ChordQuality::Sus4 => I::P4,
                _ => I::MAJOR_3,
            };
            let seventh = match chord.quality {
                ChordQuality::Major | ChordQuality::Major7 | ChordQuality::MinorMajor7 => I::MAJOR_7,
                ChordQuality::Major6 | ChordQuality::Minor6 | ChordQuality::Diminished7 => I::MAJOR_6,
                _ => I::MINOR_7,
            };
            build_from_intervals(chord, &[I::P1, third, seventh], center_midi)
        }
        JazzVoicingStyle::SoWhatQuartal => {
            let ivs = match chord.quality {
                ChordQuality::Major | ChordQuality::Major6 | ChordQuality::Major7 => vec![
                    I::MAJOR_3,
                    I::MAJOR_6,
                    I::P8 + I::MAJOR_2,
                    I::P8 + I::P5,
                    I::P8 + I::MAJOR_7,
                ],
                _ => vec![
                    I::P1,
                    I::P4,
                    I::MINOR_7,
                    I::P8 + I::MINOR_3,
                    I::P8 + I::P5,
                ],
            };
            build_from_intervals(chord, &ivs, center_midi)
        }
        JazzVoicingStyle::KennyBarronMin11 => {
            let ivs = match chord.quality {
                ChordQuality::Major | ChordQuality::Major6 | ChordQuality::Major7 => vec![
                    I::P1,
                    I::P5,
                    I::P8 + I::MAJOR_2,
                    I::P8 + I::MAJOR_3,
                    I::P8 + I::MAJOR_7,
                    I::P8 + I::P8 + I::MAJOR_6,
                ],
                _ => vec![
                    I::P1,
                    I::P5,
                    I::P8 + I::MAJOR_2,
                    I::P8 + I::MINOR_3,
                    I::P8 + I::MINOR_7,
                    I::P8 + I::P8 + I::P4,
                ],
            };
            build_from_intervals(chord, &ivs, center_midi)
        }
        JazzVoicingStyle::BarrySixthDimDrop2 | JazzVoicingStyle::BarrySixthDimDrop3 => {
            let spread = if style == JazzVoicingStyle::BarrySixthDimDrop2 {
                SpreadKind::Drop2
            } else {
                SpreadKind::Drop3
            };
            if let Some(m) = map_chord_to_scales(chord).first() {
                let mut best: Option<(i32, Voicing)> = None;
                for oct in 2..=4_i16 {
                    for step in [0, 2, 4, 6] {
                        let v = m.scale.chord_at(step, spread, oct);
                        let avg = v
                            .pitches()
                            .iter()
                            .map(|p| p.semitones() as i32 + 12)
                            .sum::<i32>()
                            / v.len().max(1) as i32;
                        let err = (avg - center_midi as i32).abs();
                        if best.as_ref().is_none_or(|(be, _)| err < *be) {
                            best = Some((err, v));
                        }
                    }
                }
                if let Some((_, v)) = best {
                    return v;
                }
            }
            Voicing::new(chord.default_voicing(3)).unwrap()
        }
        JazzVoicingStyle::UpperStructureTriad => {
            let ivs = match chord.quality {
                ChordQuality::Dominant7Alt => vec![
                    I::MAJOR_3,
                    I::MINOR_7,
                    I::P8 + I::MINOR_6,
                    I::P8 + I::P8,
                    I::P8 + I::P8 + I::MINOR_3,
                ],
                ChordQuality::Dominant7 | ChordQuality::Augmented7 | ChordQuality::Dominant7Sus4 => {
                    vec![
                        I::MAJOR_3,
                        I::MINOR_7,
                        I::P8 + I::MAJOR_2,
                        I::P8 + I::AUG_4,
                        I::P8 + I::MAJOR_6,
                    ]
                }
                _ => chord_intervals_rootless_a(chord.quality),
            };
            build_from_intervals(chord, &ivs, center_midi)
        }
    }
}

/// Minimal-$L_1$ Viterbi dynamic-programming voice-leading across `progression` using `style`,
/// automatically alternating Bill Evans `RootlessA ↔ RootlessB` on falling-5th `ii–V–I` motion
/// while respecting the `[low_midi, high_midi]` register window and avoiding low-interval muddiness!
pub fn voice_lead_progression_style(
    progression: &Timeline<Chord>,
    style: JazzVoicingStyle,
    low_midi: u8,
    high_midi: u8,
) -> Vec<VoicedChordSlice> {
    let evs = progression.events();
    if evs.is_empty() {
        return Vec::new();
    }
    let lo = low_midi.min(high_midi.saturating_sub(12)).max(36);
    let hi = high_midi.max(lo + 12).min(96);
    let target_center = (lo as f64 + hi as f64) * 0.5;

    let per_step: Vec<Vec<(String, Voicing)>> = evs
        .iter()
        .map(|ev| style_candidates(&ev.value, style, lo, hi))
        .collect();

    let n = per_step.len();
    let mut dp: Vec<Vec<f64>> = Vec::with_capacity(n);
    let mut back: Vec<Vec<usize>> = Vec::with_capacity(n);

    let unary = |v: &Voicing, label: &str, step_idx: usize| -> f64 {
        let midis: Vec<i32> = v.pitches().iter().map(|p| p.semitones() as i32 + 12).collect();
        let avg = midis.iter().sum::<i32>() as f64 / midis.len().max(1) as f64;
        let mut cost = (avg - target_center).abs() * 0.35;
        // Low-interval-limit clarity guard: penalize thirds/seconds below E3 (52)
        if midis.len() >= 2 && midis[0] < 50 && (midis[1] - midis[0]) <= 4 {
            cost += 14.0;
        }
        // Slight preference to open RootlessAutoAB cleanly on Type A when centered well
        if step_idx == 0 && style == JazzVoicingStyle::RootlessAutoAB && label == "Rootless A" {
            cost -= 0.4;
        }
        cost
    };

    dp.push(
        per_step[0]
            .iter()
            .map(|(lbl, v)| unary(v, lbl, 0))
            .collect(),
    );
    back.push(vec![0; per_step[0].len()]);

    for t in 1..n {
        let m = per_step[t].len();
        let mut cur_dp = vec![f64::INFINITY; m];
        let mut cur_back = vec![0usize; m];
        for j in 0..m {
            let (ref lbl_j, ref vj) = per_step[t][j];
            let u = unary(vj, lbl_j, t);
            for i in 0..per_step[t - 1].len() {
                let (ref lbl_i, ref vi) = per_step[t - 1][i];
                let vl = analyze_voice_leading(vi, vj);
                // Reward smooth L1 motion & automatic A <-> B alternation on root motion
                let alt_bonus = if style == JazzVoicingStyle::RootlessAutoAB && lbl_i != lbl_j {
                    -0.3
                } else {
                    0.0
                };
                let tot = dp[t - 1][i] + u + (vl.l1_semitones as f64) + (vl.max_leap as f64) * 0.25 + alt_bonus;
                if tot < cur_dp[j] {
                    cur_dp[j] = tot;
                    cur_back[j] = i;
                }
            }
        }
        dp.push(cur_dp);
        back.push(cur_back);
    }

    let mut chosen = vec![0usize; n];
    let mut best_last = 0usize;
    let mut best_val = f64::INFINITY;
    for (j, &val) in dp[n - 1].iter().enumerate() {
        if val < best_val {
            best_val = val;
            best_last = j;
        }
    }
    chosen[n - 1] = best_last;
    for t in (1..n).rev() {
        chosen[t - 1] = back[t][chosen[t]];
    }

    let mut out = Vec::with_capacity(n);
    for t in 0..n {
        let ev = &evs[t];
        let (ref lbl, ref v) = per_step[t][chosen[t]];
        let vl_l1 = if t > 0 {
            analyze_voice_leading(&per_step[t - 1][chosen[t - 1]].1, v).l1_semitones
        } else {
            0
        };
        let guide_pcs: Vec<u8> = ev.value.guide_tones().iter().map(|g| g.chroma()).collect();
        let guide_tones: Vec<Pitch> = v
            .pitches()
            .iter()
            .copied()
            .filter(|p| guide_pcs.contains(&p.chroma()))
            .collect();
        let barry_scale_hint = map_chord_to_scales(&ev.value)
            .first()
            .map(|m| format!("{} {}", m.scale.tonic, m.scale.kind.name()))
            .unwrap_or_else(|| format!("{} major_6th_diminished", ev.value.root));

        out.push(VoicedChordSlice {
            onset: ev.onset,
            duration: ev.duration,
            chord_symbol: ev.value.format(SymbolStyle::Ascii),
            style_used: lbl.clone(),
            pitches: v.pitches().to_vec(),
            guide_tones,
            vl_l1_from_prev: vl_l1,
            barry_scale_hint,
        });
    }
    out
}
