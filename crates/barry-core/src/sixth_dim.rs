//! Barry Harris's Four Scales of Chords and the Chord-to-6th-Diminished Mapping Table
//! (Important Minor, Tritone's Minor, Major 6 on 5th, Relative Major, etc.).

use std::fmt;

use amadeus_core::{
    Alteration, Chord, ChordQuality, Interval, Pitch, Scale, ScaleSpec, SpelledPitchClass, Voicing,
};
use serde::{Deserialize, Serialize};

use crate::genesis::{four_brothers, DiminishedParent};

/// The canonical 8-note Scales of Chords in Barry Harris's harmonic method,
/// including full Melodic Minor and Harmonic Minor 6th-Diminished symmetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SixthDimKind {
    /// `1 2 3 4 5 b6 6 7` = `Maj6 + vii°7`
    Major6Dim,
    /// `1 2 b3 4 5 b6 6 7` = `Min6 + vii°7`
    Minor6Dim,
    /// `1 2 b3 4 5 #5 6 7` = `Min6 + #v°7` (Jazz Melodic Minor `#5` / `III+` / `m(maj7)` symmetry)
    MelodicMinor6Dim,
    /// `1 2 b3 4 5 b6 b7 7` = `Min7 + vii°7` (Harmonic Minor `b6 + ♮7` with `b7` tonic symmetry)
    HarmonicMinor6Dim,
    /// `1 2 3 4 5 b6 b7 7` = `Dom7 + vii°7`
    Dom7Dim,
    /// `1 2 3 4 b5 b6 b7 7` = `Dom7b5 + vii°7` (T6-symmetric)
    Dom7b5Dim,
}

impl SixthDimKind {
    /// All 6 Barry Harris 8-note Scale-of-Chords families.
    pub const fn all() -> [Self; 6] {
        [
            Self::Major6Dim,
            Self::Minor6Dim,
            Self::MelodicMinor6Dim,
            Self::HarmonicMinor6Dim,
            Self::Dom7Dim,
            Self::Dom7b5Dim,
        ]
    }

    /// Parse a loose string identifier (`major6`, `minor6`, `melodic_minor6`, `harmonic_minor6`, `dom7`, `dom7b5`).
    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s
            .trim()
            .to_ascii_lowercase()
            .replace(['-', ' '], "_")
            .as_str()
        {
            "major6" | "maj6" | "major_6th_diminished" | "major6dim" => Some(Self::Major6Dim),
            "minor6" | "min6" | "minor_6th_diminished" | "minor6dim" => Some(Self::Minor6Dim),
            "melodic_minor6"
            | "melodic_minor"
            | "melmin6"
            | "melodic_minor_6th_diminished"
            | "melodicminor6dim" => Some(Self::MelodicMinor6Dim),
            "harmonic_minor6"
            | "harmonic_minor"
            | "harmmin6"
            | "harmonic_minor_6th_diminished"
            | "harmonicminor6dim" => Some(Self::HarmonicMinor6Dim),
            "dom7" | "dominant7" | "dominant_7th_diminished" | "dom7dim" => Some(Self::Dom7Dim),
            "dom7b5" | "7b5" | "dominant_7b5_diminished" | "dom7b5dim" => Some(Self::Dom7b5Dim),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SixthDimKind::Major6Dim => "major_6th_diminished",
            SixthDimKind::Minor6Dim => "minor_6th_diminished",
            SixthDimKind::MelodicMinor6Dim => "melodic_minor_6th_diminished",
            SixthDimKind::HarmonicMinor6Dim => "harmonic_minor_6th_diminished",
            SixthDimKind::Dom7Dim => "dominant_7th_diminished",
            SixthDimKind::Dom7b5Dim => "dominant_7b5_diminished",
        }
    }

    pub fn intervals(self) -> Vec<Interval> {
        use Interval as I;
        match self {
            SixthDimKind::Major6Dim => vec![
                I::P1, I::MAJOR_2, I::MAJOR_3, I::P4, I::P5, I::MINOR_6, I::MAJOR_6, I::MAJOR_7,
            ],
            SixthDimKind::Minor6Dim => vec![
                I::P1, I::MAJOR_2, I::MINOR_3, I::P4, I::P5, I::MINOR_6, I::MAJOR_6, I::MAJOR_7,
            ],
            SixthDimKind::MelodicMinor6Dim => vec![
                I::P1, I::MAJOR_2, I::MINOR_3, I::P4, I::P5, I::AUG_5, I::MAJOR_6, I::MAJOR_7,
            ],
            SixthDimKind::HarmonicMinor6Dim => vec![
                I::P1, I::MAJOR_2, I::MINOR_3, I::P4, I::P5, I::MINOR_6, I::MINOR_7, I::MAJOR_7,
            ],
            SixthDimKind::Dom7Dim => vec![
                I::P1, I::MAJOR_2, I::MAJOR_3, I::P4, I::P5, I::MINOR_6, I::MINOR_7, I::MAJOR_7,
            ],
            SixthDimKind::Dom7b5Dim => vec![
                I::P1, I::MAJOR_2, I::MAJOR_3, I::P4, I::DIM_5, I::MINOR_6, I::MINOR_7, I::MAJOR_7,
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DegreeRole {
    Tonic,
    Diminished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SpreadKind {
    Close,
    #[default]
    Drop2,
    Drop3,
    Drop24,
}

/// One of Barry Harris's four 8-note Scales of Chords rooted on a spelled tonic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SixthDimScale {
    pub tonic: SpelledPitchClass,
    pub kind: SixthDimKind,
}

impl SixthDimScale {
    pub const fn new(tonic: SpelledPitchClass, kind: SixthDimKind) -> Self {
        Self { tonic, kind }
    }

    pub const fn major6(tonic: SpelledPitchClass) -> Self {
        Self::new(tonic, SixthDimKind::Major6Dim)
    }

    pub const fn minor6(tonic: SpelledPitchClass) -> Self {
        Self::new(tonic, SixthDimKind::Minor6Dim)
    }

    pub const fn melodic_minor6(tonic: SpelledPitchClass) -> Self {
        Self::new(tonic, SixthDimKind::MelodicMinor6Dim)
    }

    pub const fn harmonic_minor6(tonic: SpelledPitchClass) -> Self {
        Self::new(tonic, SixthDimKind::HarmonicMinor6Dim)
    }

    pub const fn dom7(tonic: SpelledPitchClass) -> Self {
        Self::new(tonic, SixthDimKind::Dom7Dim)
    }

    pub const fn dom7b5(tonic: SpelledPitchClass) -> Self {
        Self::new(tonic, SixthDimKind::Dom7b5Dim)
    }

    /// Convert to a standard `amadeus_core::Scale` preserving exact enharmonic spelling.
    pub fn as_scale(self) -> Scale {
        Scale::new(
            self.tonic,
            ScaleSpec::new(self.kind.name(), &[], self.kind.intervals()),
        )
    }

    /// The primary 4-note tonic chord (`6`, `m6`, `m7`, `7`, or `7b5`).
    pub fn tonic_chord(self) -> Chord {
        match self.kind {
            SixthDimKind::Major6Dim => Chord::new(self.tonic, ChordQuality::Major6),
            SixthDimKind::Minor6Dim | SixthDimKind::MelodicMinor6Dim => {
                Chord::new(self.tonic, ChordQuality::Minor6)
            }
            SixthDimKind::HarmonicMinor6Dim => Chord::new(self.tonic, ChordQuality::Minor7),
            SixthDimKind::Dom7Dim => Chord::new(self.tonic, ChordQuality::Dominant7),
            SixthDimKind::Dom7b5Dim => {
                let mut c = Chord::new(self.tonic, ChordQuality::Dominant7);
                c.alterations.insert(Alteration::Flat5);
                c
            }
        }
    }

    /// The paired passing diminished 7th chord (`vii°7`, disjoint from the tonic chord).
    pub fn diminished_chord(self) -> Chord {
        let leading_tone = self.tonic.transpose(Interval::MAJOR_7).simplify();
        Chord::new(leading_tone, ChordQuality::Diminished7)
    }

    pub fn passing_dim_parent(self) -> DiminishedParent {
        DiminishedParent::from_pc((self.tonic.chroma() + 11) % 12)
    }

    /// Even scale steps (`0, 2, 4, 6`) belong to the tonic chord; odd steps (`1, 3, 5, 7`) belong to the diminished chord.
    pub const fn degree_role(index: i32) -> DegreeRole {
        if index.rem_euclid(2) == 0 {
            DegreeRole::Tonic
        } else {
            DegreeRole::Diminished
        }
    }

    /// Spelled pitch at arbitrary signed 8-note scale step index `step` relative to `base_octave`.
    pub fn pitch_at_step(self, step: i32, base_octave: i16) -> Pitch {
        let ivs = self.kind.intervals();
        let oct_shift = step.div_euclid(8) as i16;
        let idx = step.rem_euclid(8) as usize;
        let base = self.tonic.in_octave(base_octave + oct_shift);
        base + ivs[idx]
    }

    /// Locate a pitch's signed scale-step index relative to `base_octave` (exact or enharmonic pitch-class match).
    pub fn step_of_pitch(self, pitch: Pitch, base_octave: i16) -> Option<i32> {
        let scale_pcs: Vec<u8> = self
            .as_scale()
            .pitch_classes()
            .into_iter()
            .map(SpelledPitchClass::chroma)
            .collect();
        let idx = scale_pcs.iter().position(|&c| c == pitch.chroma())? as i32;
        let approx_oct = (pitch.semitones() - self.tonic.in_octave(base_octave).semitones())
            .div_euclid(12) as i32;
        for cand_oct in (approx_oct - 1)..=(approx_oct + 1) {
            let step = cand_oct * 8 + idx;
            if self.pitch_at_step(step, base_octave).is_enharmonic(pitch) {
                return Some(step);
            }
        }
        None
    }

    /// Build the harmonized 4-voice chord at `scale_step` (`[s, s+2, s+4, s+6]`) in the requested spread.
    pub fn chord_at(self, scale_step: i32, spread: SpreadKind, base_octave: i16) -> Voicing {
        let close = Voicing::new(vec![
            self.pitch_at_step(scale_step, base_octave),
            self.pitch_at_step(scale_step + 2, base_octave),
            self.pitch_at_step(scale_step + 4, base_octave),
            self.pitch_at_step(scale_step + 6, base_octave),
        ])
        .expect("4 distinct scale steps form a valid voicing");
        match spread {
            SpreadKind::Close => close,
            SpreadKind::Drop2 => close.drop2().unwrap(),
            SpreadKind::Drop3 => close.drop3().unwrap(),
            SpreadKind::Drop24 => close.drop24().unwrap(),
        }
    }

    /// Build the complete 9-chord ascending scale-of-chords cycle (`step 0..=8`, alternating Tonic <-> Dim7).
    pub fn harmonized_cycle(self, spread: SpreadKind, base_octave: i16) -> Vec<Voicing> {
        (0..=8)
            .map(|s| self.chord_at(s, spread, base_octave))
            .collect()
    }
}

impl fmt::Display for SixthDimScale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.tonic, self.kind.name())
    }
}

impl From<SixthDimScale> for Scale {
    fn from(s: SixthDimScale) -> Self {
        s.as_scale()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MappingRole {
    TonicMajor6,
    Major6On5th,
    RelativeMajor6OnB3,
    TonicMinor6,
    MelodicMinor6,
    HarmonicMinor6,
    Minor6OnB3HalfDim,
    ImportantMinorOn5th,
    TritonesMinorOnB2,
    Major6OnB7Sus,
    DirectDom7,
    DirectDom7b5,
    BrotherSubstitution,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScaleMapping {
    pub scale: SixthDimScale,
    pub role: MappingRole,
    pub rationale: String,
}

/// Barry Harris's "Important Minor": Minor 6th Diminished built on the 5th of a Dominant 7th chord
/// (e.g., over `G7` -> `Dm6 Dim`; over `C7` -> `Gm6 Dim`).
pub fn important_minor(dom7: &Chord) -> SixthDimScale {
    let fifth = dom7.root.transpose(Interval::P5).simplify();
    SixthDimScale::minor6(fifth)
}

/// Barry Harris's "Tritone's Minor": Minor 6th Diminished built on the b2 of a Dominant 7th chord
/// (= the 5th of its tritone substitute; yields the full Altered + 13 palette!).
pub fn tritones_minor(dom7: &Chord) -> SixthDimScale {
    let b2 = dom7.root.transpose(Interval::MINOR_2).simplify();
    SixthDimScale::minor6(b2)
}

/// Map any lead-sheet `Chord` to its ranked canonical Barry Harris 6th-diminished scales.
pub fn map_chord_to_scales(chord: &Chord) -> Vec<ScaleMapping> {
    let r = chord.root;
    let mut out = Vec::new();

    match chord.quality {
        ChordQuality::Major | ChordQuality::Major6 | ChordQuality::Major7 => {
            out.push(ScaleMapping {
                scale: SixthDimScale::major6(r),
                role: MappingRole::TonicMajor6,
                rationale: "Major 6th Diminished on root (1-note borrow gives Maj7)".into(),
            });
            out.push(ScaleMapping {
                scale: SixthDimScale::major6(r.transpose(Interval::P5).simplify()),
                role: MappingRole::Major6On5th,
                rationale: "Major 6th Diminished on 5th (rootless Maj9 / Lydian #11 color)".into(),
            });
        }
        ChordQuality::Minor | ChordQuality::Minor7 => {
            out.push(ScaleMapping {
                scale: SixthDimScale::major6(r.transpose(Interval::MINOR_3).simplify()),
                role: MappingRole::RelativeMajor6OnB3,
                rationale: "Major 6th Diminished on b3 (exact m7 pitch classes)".into(),
            });
            out.push(ScaleMapping {
                scale: SixthDimScale::minor6(r),
                role: MappingRole::TonicMinor6,
                rationale: "Minor 6th Diminished on root (Dorian / melodic minor color)".into(),
            });
            out.push(ScaleMapping {
                scale: SixthDimScale::harmonic_minor6(r),
                role: MappingRole::HarmonicMinor6,
                rationale: "Harmonic Minor 6th-Dim (`m7 + vii°7`): dramatic b6 + leading-tone ♮7 gravity".into(),
            });
        }
        ChordQuality::Minor6 | ChordQuality::MinorMajor7 => {
            out.push(ScaleMapping {
                scale: SixthDimScale::minor6(r),
                role: MappingRole::TonicMinor6,
                rationale: "Minor 6th Diminished on root (1-note borrow gives m(maj7))".into(),
            });
            out.push(ScaleMapping {
                scale: SixthDimScale::melodic_minor6(r),
                role: MappingRole::MelodicMinor6,
                rationale: "Melodic Minor 6th-Dim (`m6 + #v°7`): ascending Jazz Minor #5 / III+ symmetry".into(),
            });
            out.push(ScaleMapping {
                scale: SixthDimScale::harmonic_minor6(r),
                role: MappingRole::HarmonicMinor6,
                rationale: "Harmonic Minor 6th-Dim (`m7 + vii°7`): classical b6 + ♮7 cadence color".into(),
            });
        }
        ChordQuality::HalfDiminished7 | ChordQuality::Diminished => {
            out.push(ScaleMapping {
                scale: SixthDimScale::minor6(r.transpose(Interval::MINOR_3).simplify()),
                role: MappingRole::Minor6OnB3HalfDim,
                rationale: "Minor 6th Diminished on b3 (exact m7b5 tones + Locrian nat2)".into(),
            });
        }
        ChordQuality::Dominant7Alt => {
            out.push(ScaleMapping {
                scale: tritones_minor(chord),
                role: MappingRole::TritonesMinorOnB2,
                rationale: "Tritone's Minor (m6 dim on b2): full altered tensions (b9, #9, #11, b13)".into(),
            });
            out.push(ScaleMapping {
                scale: SixthDimScale::dom7b5(r),
                role: MappingRole::DirectDom7b5,
                rationale: "Symmetric Dominant 7b5 Diminished on root".into(),
            });
        }
        ChordQuality::Dominant7Sus4 | ChordQuality::Dominant7Sus2 | ChordQuality::Sus4 => {
            out.push(ScaleMapping {
                scale: SixthDimScale::major6(r.transpose(Interval::MINOR_7).simplify()),
                role: MappingRole::Major6OnB7Sus,
                rationale: "Major 6th Diminished on b7 (rootless 9sus4/13sus4)".into(),
            });
            out.push(ScaleMapping {
                scale: important_minor(chord),
                role: MappingRole::ImportantMinorOn5th,
                rationale: "Important Minor (m6 dim on 5th)".into(),
            });
        }
        ChordQuality::Dominant7 | ChordQuality::Augmented7 => {
            if chord.alterations.contains(&Alteration::Flat5)
                || chord.alterations.contains(&Alteration::Sharp11)
            {
                out.push(ScaleMapping {
                    scale: SixthDimScale::dom7b5(r),
                    role: MappingRole::DirectDom7b5,
                    rationale: "Dominant 7b5 Diminished (tritone-symmetric)".into(),
                });
            }
            out.push(ScaleMapping {
                scale: important_minor(chord),
                role: MappingRole::ImportantMinorOn5th,
                rationale: "Important Minor (m6 dim on 5th): rootless Dom9/13 + Lydian Dom passing".into(),
            });
            out.push(ScaleMapping {
                scale: SixthDimScale::dom7(r),
                role: MappingRole::DirectDom7,
                rationale: "Direct Dominant 7th Diminished on root".into(),
            });
            out.push(ScaleMapping {
                scale: tritones_minor(chord),
                role: MappingRole::TritonesMinorOnB2,
                rationale: "Tritone's Minor (m6 dim on b2): altered dominant resolution".into(),
            });
            if let Some(brothers) = four_brothers(chord) {
                for b in brothers {
                    if !b.root.is_enharmonic(r) {
                        out.push(ScaleMapping {
                            scale: important_minor(&b),
                            role: MappingRole::BrotherSubstitution,
                            rationale: format!("Four-Brothers sibling substitution via {b}"),
                        });
                    }
                }
            }
        }
        _ => {
            out.push(ScaleMapping {
                scale: SixthDimScale::major6(r),
                role: MappingRole::TonicMajor6,
                rationale: "Fallback Major 6th Diminished on root".into(),
            });
        }
    }

    out
}
