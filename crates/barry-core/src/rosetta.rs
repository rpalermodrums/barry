//! The Barry Harris "Theory of Theories" Rosetta Stone (`rosetta`).
//!
//! Bridges the gap between Barry Harris's unified chromatic/diminished/6th-diminished framework
//! and the wider canon of Western music theory:
//!
//! 1. **Dual Genesis (`12 = 3×4 = 4×3`)**: Pairs Barry's 3 Diminished Parents (`D0, D1, D2`) with
//!    their exact mathematical dual — the **4 Augmented Parents (`A0..A3`)** living inside `WT0`/`WT1`,
//!    where lowering 1 note births **3 Major Triads a Major 3rd apart** (Coltrane's Three-Tonic Axis)
//!    and raising 1 note births **3 Minor Triads a Major 3rd apart** (Neo-Riemannian Hexatonic Poles)!
//! 2. **Double-Diminished Theorem (`D_a ∪ D_b`)**: Proves that the 3 octatonic ("half-whole / whole-half
//!    diminished") scales are simply the union of any 2 of Barry's 3 Diminished Parents (equivalently
//!    `Chromatic \ D_c`), containing 4 symmetric Major Triads + 4 symmetric Minor Triads!
//! 3. **Modal Rosetta Stone (14 Academic/Berklee Modes → Barry 6th-Dim)**: Replaces 14 disconnected
//!    chord-scale modes (Ionian, Dorian, Phrygian, Lydian, Mixolydian, Aeolian, Locrian, Locrian #2,
//!    Melodic Minor, Lydian Dominant, Altered/Super-Locrian, Phrygian Dominant, Half-Whole Dim,
//!    Whole-Tone) with exact Barry 6th-Diminished placements (`Maj6 on 5th`, `m6 on 5th`, `m6 on b3`,
//!    `m6 on b2`, `Dom7b5-Dim`, `D_a ∪ D_b`, `WT0/WT1`).
//! 4. **Classical Harmony Rosetta Stone (Bach / Chopin / Mozart → Barry)**: Proves in all 12 keys that
//!    French Augmented 6th (`Fr+6`) = `Dom7b5` (lower 2 opposite notes of a Diminished Parent),
//!    German Augmented 6th (`Ger+6`) = `bVI7` (lower 1 note), Italian Augmented 6th (`It+6`) = its
//!    3-note shell, Neapolitan `bII6` = 1-note borrow from `m6 on the 4th`, plus Common-Tone °7,
//!    Picardy/Plagal `iv6 → I6`, and Bach chorale `I → vii°6 → I6 → V7 → I` voice-leading!
//! 5. **Barry's 4 Essential Arpeggios ("Chords of the Scale")**: `on 1`, `on 3`, `on 5`, `on 7`
//!    (e.g. over `G7`: `G Maj`, `Bm7b5`, `Dm7`, `Fmaj7`) paired with `"Chord Up, Scale Down"`.
//! 6. **"Pretty Chords" Cross-Parent Pedal Waterfall**: Chopin / Bill Evans / Barry Harris oblique
//!    half-step voice-leading over a stationary tonic pedal (`I6 → Maj6/5 → iv6 → bVI6 → ct°7 → Fr+6 → V7b9 → I6`).
//! 7. **"Rhythm Before Notes" 4-Way Meter Lab**: Downbeat 8ths, Upbeat `"and"` displacement,
//!    3-against-8 Triplet Cycle, and 3-vs-4 Hemiola accenting on the exact same Barry line!

use amadeus_core::{
    Chord, PCSet, Pitch, Rational, SpelledPitchClass, SpellingPreference, TimedEvent, Timeline,
};
use serde::{Deserialize, Serialize};

use crate::genesis::{DiminishedParent, WholeToneFamily};
use crate::sixth_dim::{SixthDimKind, SixthDimScale};

// ============================================================================
// 1. DUAL GENESIS: AUGMENTED PARENTS (4 × 3) & DOUBLE-DIMINISHED (D_a ∪ D_b)
// ============================================================================

/// The 4 symmetric Augmented Triads (`12 = 4 × 3`) — the exact mathematical dual of
/// Barry's 3 Diminished Parents (`12 = 3 × 4`).
/// - `A0` (`{0, 4, 8}`) and `A2` (`{2, 6, 10}`) partition `WT0` (even whole-tone mother).
/// - `A1` (`{1, 5, 9}`) and `A3` (`{3, 7, 11}`) partition `WT1` (odd whole-tone father).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AugmentedParent {
    /// `{C, E, Ab}` (subset of `WT0`)
    A0,
    /// `{Db, F, A}` (subset of `WT1`)
    A1,
    /// `{D, Gb, Bb}` (subset of `WT0`)
    A2,
    /// `{Eb, G, B}` (subset of `WT1`)
    A3,
}

impl AugmentedParent {
    pub const ALL: [AugmentedParent; 4] = [Self::A0, Self::A1, Self::A2, Self::A3];

    pub const fn from_pc(pc: u8) -> Self {
        match pc % 4 {
            0 => Self::A0,
            1 => Self::A1,
            2 => Self::A2,
            _ => Self::A3,
        }
    }

    pub const fn base_pc(self) -> u8 {
        match self {
            Self::A0 => 0,
            Self::A1 => 1,
            Self::A2 => 2,
            Self::A3 => 3,
        }
    }

    pub const fn pcs(self) -> [u8; 3] {
        let b = self.base_pc();
        [b, (b + 4) % 12, (b + 8) % 12]
    }

    pub fn pcset(self) -> PCSet {
        let mut s = PCSet::EMPTY;
        for pc in self.pcs() {
            s = s.with_pc(pc);
        }
        s
    }

    /// Which of Barry's 2 Whole-Tone Parents (`W0` / `W1`) contains this Augmented Triad.
    pub const fn whole_tone_parent(self) -> WholeToneFamily {
        match self {
            Self::A0 | Self::A2 => WholeToneFamily::W0,
            Self::A1 | Self::A3 => WholeToneFamily::W1,
        }
    }

    pub fn label(self) -> String {
        let names: Vec<String> = self
            .pcs()
            .iter()
            .map(|&pc| SpelledPitchClass::from_chroma(pc, SpellingPreference::Flat).to_string())
            .collect();
        format!("{self:?} ({})", names.join("–"))
    }
}

/// One triad birthed by nudging a single note of an `AugmentedParent` by `-1` (Major) or `+1` (Minor).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AugmentedChildTriad {
    pub parent: AugmentedParent,
    pub moved_pc_from: u8,
    pub moved_pc_to: u8,
    pub direction: i8,
    pub root: SpelledPitchClass,
    pub is_major: bool,
    pub symbol: String,
    pub pitches: Vec<Pitch>,
}

/// Lower ANY 1 note `x` of an `AugmentedParent` `{x, x+4, x+8}` by a half-step (`x -> x-1`):
/// `x-1` becomes the Perfect 5th of a Major Triad rooted on `x+4` (`{x+4, x+8, x-1}`),
/// yielding **3 Major Triads a Major 3rd apart** (John Coltrane's *Giant Steps* Three-Tonic Cycle!).
pub fn augmented_three_majors(parent: AugmentedParent, octave: i16) -> Vec<AugmentedChildTriad> {
    let base = parent.pcs();
    (0..3)
        .map(|i| {
            let from = base[i];
            let to = (from + 11) % 12; // Lowered note becomes the Perfect 5th!
            let root_pc = (from + 4) % 12; // Exact Major Triad root (`{root, root+4, root+7}`)
            let root = SpelledPitchClass::from_chroma(root_pc, SpellingPreference::Flat);
            let r_m = (octave as i32 + 1) * 12 + root_pc as i32;
            let pitches = vec![midi_p(r_m), midi_p(r_m + 4), midi_p(r_m + 7)];
            AugmentedChildTriad {
                parent,
                moved_pc_from: from,
                moved_pc_to: to,
                direction: -1,
                root,
                is_major: true,
                symbol: format!("{root} Maj"),
                pitches,
            }
        })
        .collect()
}

/// Raise ANY 1 note of an `AugmentedParent` by a half-step (`+1`) → **3 Minor Triads a Major 3rd apart**
/// (Neo-Riemannian Hexatonic Poles!).
pub fn augmented_three_minors(parent: AugmentedParent, octave: i16) -> Vec<AugmentedChildTriad> {
    let base = parent.pcs();
    (0..3)
        .map(|i| {
            let from = base[i];
            let to = (from + 1) % 12; // Raise 1 note -> becomes the 5th of a Minor Triad (root = from + 6? wait: {from+1, from+4, from+8} -> root is from+4! Let's verify!)
            // Verify: base = {0, 4, 8}. Raise 0 -> 1 => {1, 4, 8} = {4, 8, 1}? No: 4->8 is M3, 8->1 is P4 -> C#m = {1, 4, 8}!
            // Wait: 1 to 4 = +3 (m3), 4 to 8 = +4 (M3) => Minor triad rooted on `to` (`1 = C#m` -> `{1, 4, 8}`)!
            let root = SpelledPitchClass::from_chroma(to, SpellingPreference::Flat);
            let r_m = (octave as i32 + 1) * 12 + to as i32;
            let pitches = vec![midi_p(r_m), midi_p(r_m + 3), midi_p(r_m + 7)];
            AugmentedChildTriad {
                parent,
                moved_pc_from: from,
                moved_pc_to: to,
                direction: 1,
                root,
                is_major: false,
                symbol: format!("{root}m"),
                pitches,
            }
        })
        .collect()
}

/// Barry Harris's **Double-Diminished Scale** (`D_a ∪ D_b`):
/// What textbooks call the "Half-Whole / Whole-Half Octatonic Scale" is simply TWO of Barry's
/// three Diminished Parents combined (leaving the 3rd Diminished Parent as the exact 4-note complement!).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoubleDiminishedScale {
    pub primary_parent: DiminishedParent,
    pub partner_parent: DiminishedParent,
    pub excluded_parent: DiminishedParent,
    pub pcs: Vec<u8>,
    pub major_triad_roots: Vec<SpelledPitchClass>,
    pub minor_triad_roots: Vec<SpelledPitchClass>,
    pub explanation: String,
}

/// Construct a Barry Double-Diminished (Octatonic) scale from two distinct Diminished Parents.
/// `primary_parent` holds the 4 dominant brother roots (e.g. `G-Bb-Db-E` = `D1`) and
/// `partner_parent` holds their shared parent diminished chord (e.g. `Ab-B-D-F` = `D2`),
/// yielding the exact 8-note `G` Half-Whole Diminished scale!
pub fn double_diminished_scale(
    primary_parent: DiminishedParent,
    partner_parent: DiminishedParent,
) -> DoubleDiminishedScale {
    let partner = if partner_parent == primary_parent {
        DiminishedParent::from_pc((primary_parent.pcs()[0] + 1) % 3)
    } else {
        partner_parent
    };
    let excluded = DiminishedParent::ALL
        .into_iter()
        .find(|&p| p != primary_parent && p != partner)
        .unwrap_or(DiminishedParent::D0);

    let mut set = PCSet::EMPTY;
    for pc in primary_parent.pcs() {
        set = set.with_pc(pc);
    }
    for pc in partner.pcs() {
        set = set.with_pc(pc);
    }
    let pcs: Vec<u8> = (0..12).filter(|&pc| set.contains(pc)).collect();

    // Every root inside `primary_parent` or `partner` whose Major or Minor triad lies wholly in `set`:
    let major_triad_roots: Vec<SpelledPitchClass> = pcs
        .iter()
        .copied()
        .filter(|&r| set.contains((r + 4) % 12) && set.contains((r + 7) % 12))
        .map(|r| SpelledPitchClass::from_chroma(r, SpellingPreference::Flat))
        .collect();
    let minor_triad_roots: Vec<SpelledPitchClass> = pcs
        .iter()
        .copied()
        .filter(|&r| set.contains((r + 3) % 12) && set.contains((r + 7) % 12))
        .map(|r| SpelledPitchClass::from_chroma(r, SpellingPreference::Flat))
        .collect();

    DoubleDiminishedScale {
        primary_parent,
        partner_parent: partner,
        excluded_parent: excluded,
        pcs,
        major_triad_roots,
        minor_triad_roots,
        explanation: format!(
            "Barry's Double-Diminished ({primary_parent} ∪ {partner}) = the 8-note octatonic universe excluding {excluded}. Contains 4 symmetric Major triads & 4 symmetric Minor triads!"
        ),
    }
}

// ============================================================================
// 2. MODAL & CLASSICAL ROSETTA STONE (14 BERKLEE MODES + 7 CLASSICAL CHORDS!)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModalRosettaEntry {
    pub id: String,
    pub textbook_mode: String,
    pub example_chord: String,
    pub barry_formula: String,
    pub barry_scale_name: String,
    pub barry_scale_tonic: SpelledPitchClass,
    pub barry_scale_kind: Option<SixthDimKind>,
    /// 0-based chord tones/scale degrees in semitones above `root` for the textbook mode.
    pub mode_intervals: Vec<u8>,
    /// Actual sounding pitches for instant ear audition (LH root shell + RH Barry 6th-dim voicing).
    pub demo_lh: Vec<Pitch>,
    pub demo_rh: Vec<Pitch>,
    pub demo_scale_pitches: Vec<Pitch>,
    pub insight: String,
}

fn midi_p(m: i32) -> Pitch {
    Pitch::from_midi(m.clamp(36, 96) as u8, SpellingPreference::Flat)
        .unwrap_or_else(|_| "C4".parse().unwrap())
}

fn spc_from_offset(root: SpelledPitchClass, semitones: u8) -> SpelledPitchClass {
    SpelledPitchClass::from_chroma((root.chroma() + semitones) % 12, SpellingPreference::Flat)
}

/// Complete 14-Mode Academic/Berklee → Barry Harris Rosetta Stone for ANY root!
/// Proves that all 14 textbook modes collapse into Barry's 4 Scales of Chords + 3 Diminished Parents!
pub fn modal_rosetta_catalog(root: SpelledPitchClass) -> Vec<ModalRosettaEntry> {
    let r = root.chroma() as i32;
    let lh_root = 48 + r; // C3..B3

    struct Spec {
        id: &'static str,
        mode: &'static str,
        chord_suffix: &'static str,
        formula: &'static str,
        tonic_off: u8,
        kind: Option<SixthDimKind>,
        intervals: &'static [u8],
        rh_offsets: &'static [i32],
        insight: &'static str,
    }

    let specs = [
        Spec {
            id: "ionian",
            mode: "Ionian (Major)",
            chord_suffix: "maj7",
            formula: "Major 6th-Diminished on the Root (1)",
            tonic_off: 0,
            kind: Some(SixthDimKind::Major6Dim),
            intervals: &[0, 2, 4, 5, 7, 9, 11],
            rh_offsets: &[4, 7, 9, 12],
            insight: "No static Major scale: pair I6 with vii°7 so every melody note moves smoothly in chords!",
        },
        Spec {
            id: "lydian",
            mode: "Lydian (#11)",
            chord_suffix: "maj7#11",
            formula: "Major 6th-Diminished on the 5th (G6-Dim over C)",
            tonic_off: 7,
            kind: Some(SixthDimKind::Major6Dim),
            intervals: &[0, 2, 4, 6, 7, 9, 11],
            rh_offsets: &[4, 7, 11, 14, 18],
            insight: "Playing Maj6-Dim a 5th up naturally gives Maj7, 9, 13 & #11 — instant Bill Evans Lydian shimmer without a separate mode!",
        },
        Spec {
            id: "dorian",
            mode: "Dorian (Minor 7)",
            chord_suffix: "m7",
            formula: "Major 6th-Diminished on the b3rd (or Minor 6th-Dim on Root)",
            tonic_off: 3,
            kind: Some(SixthDimKind::Major6Dim),
            intervals: &[0, 2, 3, 5, 7, 9, 10],
            rh_offsets: &[3, 7, 10, 14],
            insight: "Every minor 7th IS a Major 6th from its b3rd (Dm7 = F6)! Move freely in F Maj6-Dim or D Minor 6-Dim.",
        },
        Spec {
            id: "phrygian",
            mode: "Phrygian (m7b9)",
            chord_suffix: "m7b9",
            formula: "Major 6th-Diminished on the b6th (or Minor 6th-Dim on b2)",
            tonic_off: 8,
            kind: Some(SixthDimKind::Major6Dim),
            intervals: &[0, 1, 3, 5, 7, 8, 10],
            rh_offsets: &[3, 7, 10, 13],
            insight: "Spanish/Flamenco Phrygian is simply the b6 Major 6th-Diminished scale anchored over the minor root!",
        },
        Spec {
            id: "mixolydian",
            mode: "Mixolydian (Dom 7)",
            chord_suffix: "7",
            formula: "Minor 6th-Diminished on the 5th (Important Minor) or Dom7-Dim on Root",
            tonic_off: 7,
            kind: Some(SixthDimKind::Minor6Dim),
            intervals: &[0, 2, 4, 5, 7, 9, 10],
            rh_offsets: &[4, 9, 10, 14],
            insight: "Barry's 'Important Minor': playing Dm6 (D–F–A–B) over G bass gives a complete, soulful G9 without ever thinking 'Mixolydian'!",
        },
        Spec {
            id: "aeolian",
            mode: "Aeolian (Natural Minor)",
            chord_suffix: "m7b6",
            formula: "Major 6th-Diminished on the b3rd (Relative Major)",
            tonic_off: 3,
            kind: Some(SixthDimKind::Major6Dim),
            intervals: &[0, 2, 3, 5, 7, 8, 10],
            rh_offsets: &[3, 7, 8, 12],
            insight: "Natural minor's b6 is literally the passing diminished tone inside its relative Major 6th-Diminished scale!",
        },
        Spec {
            id: "locrian",
            mode: "Locrian (Half-Dim m7b5)",
            chord_suffix: "m7b5",
            formula: "Minor 6th-Diminished on the b3rd (Fm6-Dim over Dm7b5!)",
            tonic_off: 3,
            kind: Some(SixthDimKind::Minor6Dim),
            intervals: &[0, 1, 3, 5, 6, 8, 10],
            rh_offsets: &[3, 6, 10, 12],
            insight: "Forget 'Locrian'! Dm7b5 (D–F–Ab–C) IS an inverted F Minor 6th chord (F–Ab–C–D) — move right inside Fm6-Dim!",
        },
        Spec {
            id: "locrian-nat2",
            mode: "Locrian #2 (m7b5 add9)",
            chord_suffix: "m7b5(9)",
            formula: "Minor 6th-Diminished on the b3rd (F–Ab–C–D + E = natural 9!)",
            tonic_off: 3,
            kind: Some(SixthDimKind::Minor6Dim),
            intervals: &[0, 2, 3, 5, 6, 8, 10],
            rh_offsets: &[3, 6, 10, 14],
            insight: "The major 7th of Fm6-Dim IS E natural — the exact sweet #2 (natural 9) of Dm7b5! Barry gives you Locrian #2 automatically!",
        },
        Spec {
            id: "melodic-minor",
            mode: "Melodic Minor (m(maj7))",
            chord_suffix: "m(maj7)",
            formula: "Minor 6th-Diminished on the Root (1–2–b3–4–5–b6–6–7)",
            tonic_off: 0,
            kind: Some(SixthDimKind::Minor6Dim),
            intervals: &[0, 2, 3, 5, 7, 9, 11],
            rh_offsets: &[3, 7, 9, 11],
            insight: "Barry's Minor 6th-Diminished scale literally IS Jazz Melodic Minor plus the b6 passing diminished chord!",
        },
        Spec {
            id: "lydian-dominant",
            mode: "Lydian Dominant (7#11)",
            chord_suffix: "7#11",
            formula: "Dominant 7b5-Diminished on Root (Two Tritones!) or m6 on 5th + Maj6 on 2nd",
            tonic_off: 0,
            kind: Some(SixthDimKind::Dom7b5Dim),
            intervals: &[0, 2, 4, 6, 7, 9, 10],
            rh_offsets: &[4, 6, 10, 14],
            insight: "Barry's 4th Scale of Chords (Dom7b5-Dim) lowers two opposite notes of a Diminished Parent — giving pure Lydian Dominant #11!",
        },
        Spec {
            id: "altered",
            mode: "Altered / Super-Locrian (7alt)",
            chord_suffix: "7alt",
            formula: "Tritone's Minor: Minor 6th-Diminished on the b2nd (Abm6-Dim over G7!)",
            tonic_off: 1,
            kind: Some(SixthDimKind::Minor6Dim),
            intervals: &[0, 1, 3, 4, 6, 8, 10],
            rh_offsets: &[4, 8, 10, 13, 15],
            insight: "Barry's legendary shortcut: Abm6 (Ab–B–Eb–F) over G bass delivers b9, 3rd, b13 & b7 — the entire Altered scale in one familiar m6!",
        },
        Spec {
            id: "phrygian-dominant",
            mode: "Phrygian Dominant (5th Mode Harmonic Minor)",
            chord_suffix: "7b9b13",
            formula: "Minor 6th-Diminished on the 4th (Cm6-Dim over G7!)",
            tonic_off: 5,
            kind: Some(SixthDimKind::Minor6Dim),
            intervals: &[0, 1, 4, 5, 7, 8, 10],
            rh_offsets: &[4, 8, 10, 13],
            insight: "Playing the home Minor 6th-Diminished scale (Cm6-Dim) early over V7 (G7) yields b9, natural 3, 5, b13 & b7 — instant Phrygian Dominant!",
        },
        Spec {
            id: "half-whole-dim",
            mode: "Half-Whole Diminished (Octatonic)",
            chord_suffix: "7b9#11",
            formula: "Double-Diminished Union (Four Brothers Roots ∪ Parent °7)",
            tonic_off: 0,
            kind: None,
            intervals: &[0, 1, 3, 4, 6, 7, 9, 10],
            rh_offsets: &[4, 9, 10, 13, 15],
            insight: "Not a synthetic scale at all: simply combine the 4 Brother Dominant roots with their Parent °7 (`D_a ∪ D_b`)!",
        },
        Spec {
            id: "whole-tone",
            mode: "Whole-Tone (7#5b5)",
            chord_suffix: "7#5",
            formula: "One of Barry's 2 Mother/Father Whole-Tone Parents (WT0 or WT1)",
            tonic_off: 0,
            kind: None,
            intervals: &[0, 2, 4, 6, 8, 10],
            rh_offsets: &[4, 8, 10, 14],
            insight: "The very first split of Barry's Chromatic Genesis (`12 = 6 + 6`) — pure dreamy Monk / Debussy floating symmetry!",
        },
    ];

    specs
        .into_iter()
        .map(|s| {
            let b_tonic = spc_from_offset(root, s.tonic_off);
            let b_scale_name = match s.kind {
                Some(k) => format!("{b_tonic} {}", k.name()),
                None if s.id == "half-whole-dim" => {
                    let p1 = DiminishedParent::from_pc(root.chroma());
                    let p2 = DiminishedParent::from_pc((root.chroma() + 1) % 12);
                    format!("Double-Diminished ({p1} ∪ {p2})")
                }
                None => {
                    let wt = if root.chroma().is_multiple_of(2) { "WT0" } else { "WT1" };
                    format!("Whole-Tone Parent ({wt})")
                }
            };
            let demo_lh = vec![midi_p(lh_root - 12), midi_p(lh_root)];
            let demo_rh: Vec<Pitch> = s.rh_offsets.iter().map(|&iv| midi_p(lh_root + iv)).collect();
            let demo_scale_pitches: Vec<Pitch> = s
                .intervals
                .iter()
                .map(|&iv| midi_p(60 + r + iv as i32))
                .chain(std::iter::once(midi_p(72 + r)))
                .collect();

            ModalRosettaEntry {
                id: s.id.into(),
                textbook_mode: s.mode.into(),
                example_chord: format!("{root}{}", s.chord_suffix),
                barry_formula: s.formula.into(),
                barry_scale_name: b_scale_name,
                barry_scale_tonic: b_tonic,
                barry_scale_kind: s.kind,
                mode_intervals: s.intervals.to_vec(),
                demo_lh,
                demo_rh,
                demo_scale_pitches,
                insight: s.insight.into(),
            }
        })
        .collect()
}

/// Classical harmony structure explained strictly through Barry Harris's Diminished Parents & 6th-Diminished moves.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassicalRosettaEntry {
    pub id: String,
    pub classical_name: String,
    pub composer_reference: String,
    pub key_label: String,
    pub barry_derivation: String,
    pub parent_dim: DiminishedParent,
    /// Step-by-step audible harmonic cadence (`(label, lh_pitches, rh_pitches)`).
    pub cadence_steps: Vec<(String, Vec<Pitch>, Vec<Pitch>)>,
    /// Pitch-classes of the signature chromatic chord itself (verified algebraically in proofs!).
    pub signature_pcs: Vec<u8>,
    pub insight: String,
}

/// Complete 7-Entry Classical Harmony → Barry Harris Rosetta Stone in ANY key `tonic`!
/// Proves that Augmented 6th chords (`Fr+6`, `Ger+6`, `It+6`), Neapolitan `bII6`, Common-Tone °7,
/// Modal Plagal Borrowing (`iv6 → I6`), and Bach Chorale voice-leading are native Barry moves!
pub fn classical_rosetta_catalog(tonic: SpelledPitchClass) -> Vec<ClassicalRosettaEntry> {
    let t = tonic.chroma() as i32;
    let base = 48 + t; // C3..B3
    let key_label = format!("{tonic} Major");

    // Parent Diminished containing `b6`? Wait:
    // In C (`t = 0`):
    // - `Fr+6` = {Ab(8), C(0), D(2), F#(6)} -> exact `Ab7b5` / `D7b5`!
    //   Parent Dim7 = `D0` ({0, 3, 6, 9} = C-Eb-Gb-A): lower 2 opposite notes Eb->D(2) and A->Ab(8) => {0, 2, 6, 8}!!
    // - `Ger+6` = {Ab(8), C(0), Eb(3), F#(6)} -> exact `Ab7` (tritone sub of D7 = V/V)!
    //   Parent Dim7 = `D0` ({0, 3, 6, 9}): lower 1 note A->Ab(8) => {0, 3, 6, 8}!!
    // - `It+6` = {Ab(8), C(0), F#(6)} -> exact 3-note shell of `Ger+6` / `Ab7`!
    let d_aug6 = DiminishedParent::from_pc(tonic.chroma());
    let d_v = DiminishedParent::from_pc((tonic.chroma() + 11) % 12);
    let d_ct = DiminishedParent::from_pc(tonic.chroma());

    let p = |off: i32| midi_p(base + off);
    let pc = |off: i32| ((t + off).rem_euclid(12)) as u8;

    vec![
        ClassicalRosettaEntry {
            id: "fr-aug6".into(),
            classical_name: "French Augmented 6th (Fr+6 → V)".into(),
            composer_reference: "Mozart · Beethoven · Debussy".into(),
            key_label: key_label.clone(),
            barry_derivation: format!(
                "Lower 2 OPPOSITE notes of {d_aug6} → Barry's Dom7b5 (Two Tritones: bVI7b5 / II7b5)!"
            ),
            parent_dim: d_aug6,
            cadence_steps: vec![
                (format!("{tonic}6 (Home)"), vec![p(0), p(7)], vec![p(12), p(16), p(19), p(21)]),
                (format!("Fr+6 = {}7b5 (Lower 2 Opposite!)", spc_from_offset(tonic, 8)), vec![p(-4), p(8)], vec![p(12), p(14), p(18), p(20)]),
                (format!("{} (V Triad / Cadential 6/4)", spc_from_offset(tonic, 7)), vec![p(-5), p(7)], vec![p(11), p(14), p(19), p(23)]),
                (format!("{tonic}6 (Resolved!)"), vec![p(0), p(7)], vec![p(12), p(16), p(19), p(21)]),
            ],
            signature_pcs: vec![pc(8), pc(0), pc(2), pc(6)],
            insight: "Classical textbooks treat Fr+6 as a mysterious altered predominant. In Barry's Q4 Hypercube, it's simply lowering 2 opposite notes of a Diminished 7th — literally Dom7b5!".into(),
        },
        ClassicalRosettaEntry {
            id: "ger-aug6".into(),
            classical_name: "German Augmented 6th (Ger+6 → V)".into(),
            composer_reference: "Beethoven · Chopin · Brahms".into(),
            key_label: key_label.clone(),
            barry_derivation: format!(
                "Lower 1 note of {d_aug6} → bVI7 (Exact Jazz Tritone Sub of V/V)!"
            ),
            parent_dim: d_aug6,
            cadence_steps: vec![
                (format!("{tonic}6 (Home)"), vec![p(0), p(7)], vec![p(12), p(16), p(19), p(21)]),
                (format!("Ger+6 = {}7 (Lower 1 Note!)", spc_from_offset(tonic, 8)), vec![p(-4), p(8)], vec![p(12), p(15), p(18), p(20)]),
                (format!("{tonic}6/4 → {}7", spc_from_offset(tonic, 7)), vec![p(-5), p(7)], vec![p(12), p(16), p(19), p(24)]),
                (format!("{}7 → {tonic}6", spc_from_offset(tonic, 7)), vec![p(0), p(7)], vec![p(12), p(16), p(19), p(21)]),
            ],
            signature_pcs: vec![pc(8), pc(0), pc(3), pc(6)],
            insight: "Beethoven's thunderous German Augmented 6th IS literally a Dominant 7th built a half-step above V — the exact same Tritone Sub Charlie Parker used 150 years later!".into(),
        },
        ClassicalRosettaEntry {
            id: "it-aug6".into(),
            classical_name: "Italian Augmented 6th (It+6 → V)".into(),
            composer_reference: "Haydn · Mozart · Schubert".into(),
            key_label: key_label.clone(),
            barry_derivation: format!(
                "3-note Tritone + Lowered-Root Shell of {d_aug6} (b6, 1, #4 expanding outward to Octave V)!"
            ),
            parent_dim: d_aug6,
            cadence_steps: vec![
                (format!("{tonic}6"), vec![p(0)], vec![p(12), p(16), p(19), p(21)]),
                ("It+6 (3-Note Shell of bVI7)".into(), vec![p(-4)], vec![p(12), p(18), p(20)]),
                (format!("{} (Outward Half-Step Wedge!)", spc_from_offset(tonic, 7)), vec![p(-5)], vec![p(11), p(14), p(19)]),
                (format!("{tonic}6"), vec![p(0)], vec![p(12), p(16), p(19), p(21)]),
            ],
            signature_pcs: vec![pc(8), pc(0), pc(6)],
            insight: "It+6 is the naked 3-note Barry guide-tone shell of Ger+6: the b6 falls a half-step to 5 while #4 rises a half-step to 5 — pure contrary-motion magnetism!".into(),
        },
        ClassicalRosettaEntry {
            id: "neapolitan".into(),
            classical_name: "Neapolitan Sixth (bII6 → V7 → I)".into(),
            composer_reference: "Beethoven Moonlight Sonata · Chopin".into(),
            key_label: key_label.clone(),
            barry_derivation: format!(
                "1-Note Borrow inside Barry's Minor 6th on the 4th ({}m6: nudge 5th → b6 / Db)!",
                spc_from_offset(tonic, 5)
            ),
            parent_dim: d_v,
            cadence_steps: vec![
                (format!("{}m6 (Barry m6 on 4th)", spc_from_offset(tonic, 5)), vec![p(5)], vec![p(12), p(14), p(17), p(20)]),
                (format!("Neapolitan {}6 (1-Note Nudge!)", spc_from_offset(tonic, 1)), vec![p(5)], vec![p(13), p(17), p(20), p(25)]),
                (format!("{}7b9 ({d_v} Parent)", spc_from_offset(tonic, 7)), vec![p(-5)], vec![p(11), p(14), p(17), p(20)]),
                (format!("{tonic}6 (Home)"), vec![p(0)], vec![p(12), p(16), p(19), p(21)]),
            ],
            signature_pcs: vec![pc(1), pc(5), pc(8)],
            insight: "Beethoven's heart-wrenching Neapolitan bII6 lives just ONE single semitone away from Barry's Minor 6th on the 4th (iv6)!".into(),
        },
        ClassicalRosettaEntry {
            id: "ct-dim".into(),
            classical_name: "Common-Tone Diminished (ct°7 ↔ I6)".into(),
            composer_reference: "Chopin Nocturnes · Tchaikovsky · Duke Ellington".into(),
            key_label: key_label.clone(),
            barry_derivation: format!(
                "Hold Tonic Root & glide 3 inner voices by half-step into {d_ct} ({tonic}°7) and back!"
            ),
            parent_dim: d_ct,
            cadence_steps: vec![
                (format!("{tonic}6"), vec![p(0)], vec![p(12), p(16), p(19), p(21)]),
                (format!("{tonic}°7 ({d_ct} Common-Tone Shimmer)"), vec![p(0)], vec![p(12), p(15), p(18), p(21)]),
                (format!("{tonic}6 (Voice-Led Return)"), vec![p(0)], vec![p(12), p(16), p(19), p(21)]),
            ],
            signature_pcs: vec![pc(0), pc(3), pc(6), pc(9)],
            insight: "Hold C and A from C6 while E→Eb and G→Gb slip one half-step into C°7, then breathe right back — Chopin & Ellington's exact secret!".into(),
        },
        ClassicalRosettaEntry {
            id: "plagal-iv6".into(),
            classical_name: "Minor Plagal / Modal Interchange (IV6 → iv6 → I6)".into(),
            composer_reference: "Schubert · Brahms · Gospel · Bill Evans".into(),
            key_label: key_label.clone(),
            barry_derivation: format!(
                "Barry's Canon #2: Major 6th on 4th → Minor 6th on 4th ({}m6) → {tonic}6 (1 finger falls: A→Ab→G)!",
                spc_from_offset(tonic, 5)
            ),
            parent_dim: d_v,
            cadence_steps: vec![
                (format!("{}6 (IV6 Sunny)", spc_from_offset(tonic, 5)), vec![p(5)], vec![p(14), p(17), p(21), p(24)]),
                (format!("{}m6 (Barry m6 on 4th!)", spc_from_offset(tonic, 5)), vec![p(5)], vec![p(14), p(17), p(20), p(24)]),
                (format!("{tonic}6 (Warm Home)"), vec![p(0)], vec![p(12), p(16), p(19), p(21)]),
            ],
            signature_pcs: vec![pc(5), pc(8), pc(0), pc(2)],
            insight: "Classical 'modal mixture' (borrowing iv from parallel minor) IS literally Barry's Minor 6th on the 4th — sharing B°7's Ab→G pull straight home!".into(),
        },
        ClassicalRosettaEntry {
            id: "bach-chorale".into(),
            classical_name: "Bach Chorale Scale-Step Passing (I → vii°6 → I6 → ii6 → V7 → I)".into(),
            composer_reference: "J.S. Bach · 371 Chorales".into(),
            key_label: key_label.clone(),
            barry_derivation: format!(
                "Literally walking UP Barry's {tonic} Major 6th-Diminished scale (I6 → °7 → I6_inv → °7) in contrary motion!"
            ),
            parent_dim: d_v,
            cadence_steps: vec![
                (format!("{tonic}6 (Step 0)"), vec![p(0)], vec![p(12), p(16), p(19), p(21)]),
                (format!("{}°7 (Step 1 · Bach Passing vii°)", spc_from_offset(tonic, 11)), vec![p(2)], vec![p(11), p(14), p(17), p(20)]),
                (format!("{tonic}6/3 (Step 2 · First Inversion)"), vec![p(4)], vec![p(12), p(16), p(19), p(21)]),
                (format!("{}°7 → {}7 (Step 3 · Dominant Pull)", spc_from_offset(tonic, 11), spc_from_offset(tonic, 7)), vec![p(5)], vec![p(11), p(14), p(17), p(20)]),
                (format!("{tonic}6 (Home Cadence)"), vec![p(0)], vec![p(12), p(16), p(19), p(21)]),
            ],
            signature_pcs: vec![pc(11), pc(2), pc(5), pc(8)],
            insight: "Barry famously said Bach would have loved his class: Baroque figured-bass passing chords ARE the 6th-Diminished Scale of Chords in motion!".into(),
        },
    ]
}

// ============================================================================
// 3. BARRY'S 4 ESSENTIAL ARPEGGIOS ("CHORDS OF THE SCALE" + CHORD UP, SCALE DOWN!)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EssentialArpeggio {
    pub degree: u8,
    pub degree_label: String,
    pub chord_symbol: String,
    pub role_insight: String,
    pub chord_up_pitches: Vec<Pitch>,
    pub scale_down_pitches: Vec<Pitch>,
}

/// Barry Harris's **4 Essential 4-Note Chords** ("skip every other note") built on degrees `1, 3, 5, 7`
/// of any Dominant, Major, or Minor scale — each paired with `"Chord Up, Scale Down"`!
/// Example on `G7`: `G Maj7/G7` (on 1), `Bm7b5` (on 3), `Dm7` (on 5), `Fmaj7` (on b7)!
pub fn essential_scale_arpeggios(root: SpelledPitchClass, family: &str) -> Vec<EssentialArpeggio> {
    let fam = family.trim().to_ascii_lowercase();
    let r = root.chroma() as i32;
    let base = 60 + r;

    // 7-note scale intervals for Dominant (Mixolydian), Major (Ionian), or Minor (Dorian)
    type EssentialDegSpec = (u8, &'static str, &'static str, &'static str);
    let (scale_ivs, deg_specs): ([i32; 7], [EssentialDegSpec; 4]) = match fam.as_str() {
        "major" | "maj" | "maj7" | "ionian" => (
            [0, 2, 4, 5, 7, 9, 11],
            [
                (1, "Chord on the 1st", "maj7", "Home tonic 4-note chord (1–3–5–7)"),
                (3, "Chord on the 3rd", "m7", "Rootless Maj9 shimmer (3–5–7–9) — pure Bill Evans!"),
                (5, "Chord on the 5th", "maj7", "Upper Maj13 / Lydian lift (5–7–9–#11/11)"),
                (7, "Chord on the 7th", "m7b5", "Magnetic leading-tone tension pulling back to 1!"),
            ],
        ),
        "minor" | "min" | "m7" | "dorian" => (
            [0, 2, 3, 5, 7, 9, 10],
            [
                (1, "Chord on the 1st", "m7", "Home minor 7th (1–b3–5–b7)"),
                (3, "Chord on the b3rd", "maj7", "Relative Major 7th / m9 color (b3–5–b7–9)!"),
                (5, "Chord on the 5th", "m7", "Soaring m11 stack (5–b7–9–11) — pure Miles/McCoy!"),
                (7, "Chord on the b7th", "maj7", "Lydian/Dorian 13th color (b7–9–11–13)"),
            ],
        ),
        _ => (
            // Classic Barry Dominant System (G7 -> G7, Bm7b5, Dm7, Fmaj7!)
            [0, 2, 4, 5, 7, 9, 10],
            [
                (1, "Chord on the 1st", "7", "Core Dominant 7th arpeggio (1–3–5–b7)"),
                (3, "Chord on the 3rd", "m7b5", "Barry's 'Half-Dim on the 3rd' (3–5–b7–9 = instant 9th!)"),
                (5, "Chord on the 5th", "m7", "Barry's 'Important Minor on the 5th' (5–b7–9–11 = G11!)"),
                (7, "Chord on the b7th", "maj7", "Barry's 'Maj7 on the b7th' (b7–9–11–13 = lush G13sus!)"),
            ],
        ),
    };

    let scale_degree_midi = |idx: usize| -> i32 {
        let oct = (idx / 7) as i32;
        base + oct * 12 + scale_ivs[idx % 7]
    };

    deg_specs
        .into_iter()
        .map(|(deg, deg_lbl, qual, insight)| {
            let start_idx = (deg - 1) as usize;
            let deg_spc = spc_from_offset(root, scale_ivs[start_idx] as u8);
            // Chord Up: 4 notes skipping every other scale step (`0, +2, +4, +6`)
            let up_idxs = [start_idx, start_idx + 2, start_idx + 4, start_idx + 6];
            let chord_up_pitches: Vec<Pitch> = up_idxs.iter().map(|&i| midi_p(scale_degree_midi(i))).collect();
            // Scale Down: step smoothly down 5 diatonic notes from the top of the arpeggio!
            let top_i = start_idx + 6;
            let scale_down_pitches: Vec<Pitch> = (1..=5)
                .map(|k| midi_p(scale_degree_midi(top_i.saturating_sub(k))))
                .collect();

            EssentialArpeggio {
                degree: deg,
                degree_label: deg_lbl.into(),
                chord_symbol: format!("{deg_spc}{qual}"),
                role_insight: insight.into(),
                chord_up_pitches,
                scale_down_pitches,
            }
        })
        .collect()
}

// ============================================================================
// 4. BARRY'S "PRETTY CHORDS" CROSS-PARENT PEDAL WATERFALL (CHOPIN / BILL EVANS!)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrettyChordStep {
    pub step_index: usize,
    pub label: String,
    pub barry_move: String,
    pub lh_pitches: Vec<Pitch>,
    pub rh_pitches: Vec<Pitch>,
    pub moved_voices_hint: String,
}

/// Generate Barry Harris's famous **"Pretty Chords" Cross-Parent Pedal Waterfall** over ANY tonic:
/// Holds the stationary tonic pedal in the bass while gliding 1–2 inner voices at a time through
/// `I6 → Maj6 on 5th (Lydian) → ct°7 → ii7/I → iv6 (Barry m6 on 4th) → bVI6 → V7b9/I → I6`!
pub fn pretty_chord_waterfall(tonic: SpelledPitchClass) -> Vec<PrettyChordStep> {
    let t = tonic.chroma() as i32;
    let ped = 48 + t; // C3..B3
    let p = |off: i32| midi_p(ped + off);
    let lh = vec![midi_p(ped - 12), midi_p(ped)];

    let steps: [(&str, &str, [i32; 4], &str); 8] = [
        (
            "1. Warm Home (I6)",
            "C Major 6th-Diminished tonic anchor",
            [12, 16, 19, 21], // C4 E4 G4 A4
            "Anchor voicing: clean open 6th",
        ),
        (
            "2. Maj6 on 5th (Lydian Halo)",
            "Nudge 2 voices up a step (C→B, A→B? C→D, G→G, E→E, A→B -> B-D-E-G)",
            [11, 14, 16, 19], // B3 D4 E4 G4 = G6/C = Cmaj9!
            "C→B (-1), A→G (-2), E stays, D enters!",
        ),
        (
            "3. Common-Tone °7 (Chopin Shimmer)",
            "Slip 2 voices by half-step into D0 (C°7)",
            [12, 15, 18, 21], // C4 Eb4 Gb4 A4
            "B→C (+1), D→Eb (+1), E→Gb (+2), G→A (+2) — C°7 shimmer!",
        ),
        (
            "4. Floating ii7 / Tonic Pedal",
            "Lift 2 voices cleanly into ii7 over pedal",
            [12, 14, 17, 21], // C4 D4 F4 A4 = Dm7/C
            "Eb→D (-1), Gb→F (-1) — instant half-step release!",
        ),
        (
            "5. Minor 6th on the 4th (Gospel Heart)",
            "Lower ONE single finger (A → Ab) → Barry's iv6!",
            [12, 14, 17, 20], // C4 D4 F4 Ab4 = Fm6/C!
            "JUST 1 FINGER: A→Ab (-1) turns Dm7 into heart-melting Fm6!",
        ),
        (
            "6. Borrowed bVI Maj7 (Romantic Color)",
            "Nudge ONE single finger (D → Eb) → Abmaj7/C!",
            [12, 15, 17, 20], // C4 Eb4 F4 Ab4 = Ab6/C!
            "JUST 1 FINGER: D→Eb (+1) opens into lush Ab6 over C pedal!",
        ),
        (
            "7. Dominant 7b9 Suspension (B°7/C)",
            "Nudge C→B & Eb→D into V7b9 magnetic pull",
            [11, 14, 17, 20], // B3 D4 F4 Ab4 = G7b9/C
            "C→B (-1), Eb→D (-1) — pure diminished pull home!",
        ),
        (
            "8. Breathing Home (I6 Resolved!)",
            "Every voice glides 1 tiny step into glowing tonic I6!",
            [12, 16, 19, 21], // C4 E4 G4 A4
            "B→C (+1), D→E (+2), F→G (+2), Ab→A (+1) — home!",
        ),
    ];

    steps
        .into_iter()
        .enumerate()
        .map(|(i, (lbl, mv, rh_offs, hint))| PrettyChordStep {
            step_index: i,
            label: lbl.into(),
            barry_move: mv.into(),
            lh_pitches: lh.clone(),
            rh_pitches: rh_offs.iter().map(|&o| p(o)).collect(),
            moved_voices_hint: hint.into(),
        })
        .collect()
}

// ============================================================================
// 5. BARRY'S "RHYTHM BEFORE NOTES" 4-WAY METER LAB
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RhythmLabMode {
    /// Straight/swung eighth-notes starting strictly on Beat 1 (chord tones locked on beats 1, 2, 3, 4).
    DownbeatEighths,
    /// Shifted +1 eighth-note onto Beat 1& ("starting on the 'and'") — flips metric parity!
    UpbeatDisplaced,
    /// Same 8-note Barry 6th-Diminished scale played in continuous eighth-note triplets (`3` against `8`!).
    TripletCycle3v8,
    /// Same 8-note line with every 3rd eighth-note accented (`3-vs-4` cross-barline hemiola!).
    Hemiola3v4,
}

impl RhythmLabMode {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "upbeat" | "and" | "displaced" | "upbeat-displaced" => Self::UpbeatDisplaced,
            "triplet" | "triplets" | "3v8" | "triplet-cycle" => Self::TripletCycle3v8,
            "hemiola" | "3v4" | "hemiola-3v4" => Self::Hemiola3v4,
            _ => Self::DownbeatEighths,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DownbeatEighths => "1. Downbeat 8ths (Chord Tones on 1–2–3–4)",
            Self::UpbeatDisplaced => "2. Upbeat '&' Displacement (Barry Syncopation!)",
            Self::TripletCycle3v8 => "3. 3-Against-8 Triplet Cycle (Odd Over Even!)",
            Self::Hemiola3v4 => "4. 3-vs-4 Hemiola Accenting Across Barlines!",
        }
    }
}

/// Generate a 2-bar (or 3-bar for Triplet Cycle) playable `Timeline<(Pitch, u8)>` demonstrating
/// Barry Harris's **"Rhythm Before Notes"** principle on the exact same 6th-Diminished scale line!
pub fn rhythm_before_notes_demo(
    tonic: SpelledPitchClass,
    kind: SixthDimKind,
    mode: RhythmLabMode,
) -> Timeline<(Pitch, u8)> {
    let sc = SixthDimScale::new(tonic, kind);
    // Build a classic 1-octave ascending + descending 6th-diminished phrase (16 notes)
    let mut pitches: Vec<Pitch> = (0..=8).map(|s| sc.pitch_at_step(s, 4)).collect();
    for s in (0..8).rev() {
        pitches.push(sc.pitch_at_step(s, 4));
    }

    let r1_2 = Rational::new(1, 2).unwrap();
    let r1_3 = Rational::new(1, 3).unwrap();
    let mut events = Vec::new();

    match mode {
        RhythmLabMode::DownbeatEighths => {
            for (i, p) in pitches.into_iter().take(16).enumerate() {
                let vel = if i % 2 == 0 { 102 } else { 84 };
                events.push(TimedEvent::new(Rational::from_int(i as i64) * r1_2, r1_2, (p, vel)));
            }
        }
        RhythmLabMode::UpbeatDisplaced => {
            // Starts on Beat 1& (`+0.5` beat) — upbeats carry the bebop "DAT" snap!
            for (i, p) in pitches.into_iter().take(15).enumerate() {
                let vel = if i % 2 == 0 { 106 } else { 82 };
                events.push(TimedEvent::new(
                    Rational::from_int(i as i64 + 1) * r1_2,
                    r1_2,
                    (p, vel),
                ));
            }
        }
        RhythmLabMode::TripletCycle3v8 => {
            // Plays the 8-note 6th-diminished scale in continuous eighth-note triplets (`1/3` beat each)
            // across 24 notes (8 beats = 2 bars), cycling every 3 octaves/groupings!
            for i in 0..24_usize {
                let step = if i < 12 { (i as i32) % 9 } else { (23 - i) as i32 % 9 };
                let p = sc.pitch_at_step(step, 4);
                let vel = if i % 3 == 0 { 108 } else { 82 };
                events.push(TimedEvent::new(Rational::from_int(i as i64) * r1_3, r1_3, (p, vel)));
            }
        }
        RhythmLabMode::Hemiola3v4 => {
            // Accents every 3rd eighth-note (`1, 2&, 4, 1&, 3, 4&`) across 2 bars of 4/4!
            for (i, p) in pitches.into_iter().take(16).enumerate() {
                let vel = if i % 3 == 0 { 114 } else { 72 };
                events.push(TimedEvent::new(Rational::from_int(i as i64) * r1_2, r1_2, (p, vel)));
            }
        }
    }

    Timeline::from_events(events)
}

/// Quick convenience wrapper: explain any `Chord` via the best matching `ModalRosettaEntry`!
pub fn explain_chord_via_rosetta(chord: &Chord) -> ModalRosettaEntry {
    let cat = modal_rosetta_catalog(chord.root);
    let pick_id = match chord.quality {
        amadeus_core::ChordQuality::Major7 | amadeus_core::ChordQuality::Major6 | amadeus_core::ChordQuality::Major => "ionian",
        amadeus_core::ChordQuality::Minor7 | amadeus_core::ChordQuality::Minor => "dorian",
        amadeus_core::ChordQuality::Minor6 | amadeus_core::ChordQuality::MinorMajor7 => "melodic-minor",
        amadeus_core::ChordQuality::HalfDiminished7 => "locrian-nat2",
        amadeus_core::ChordQuality::Dominant7Alt => "altered",
        amadeus_core::ChordQuality::Augmented7 => "whole-tone",
        amadeus_core::ChordQuality::Dominant7 => "mixolydian",
        _ => "half-whole-dim",
    };
    cat.into_iter()
        .find(|e| e.id == pick_id)
        .unwrap_or_else(|| modal_rosetta_catalog(chord.root).remove(0))
}
