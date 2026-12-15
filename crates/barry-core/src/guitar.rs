//! Alan Kingstone Barry Harris Guitar Fretboard Solver (`Drop-2`, `Drop-3`, `Drop-2+4`).
//!
//! Walks all 8 alternating inversions (`Tonic ↔ Passing °7`) of any Barry Harris 6th-Diminished
//! Scale of Chords up a standard 6-string guitar neck (`E2 A2 D3 G3 B3 E4`, frets `0..=17`) on
//! canonical adjacent/skip string sets, scoring fret-span ergonomics and jazz playability.

use amadeus_core::{Chord, Pitch, SpelledPitchClass, SpellingPreference, SymbolStyle};
use serde::{Deserialize, Serialize};

use crate::error::BarryError;
use crate::sixth_dim::{map_chord_to_scales, DegreeRole, SixthDimKind, SixthDimScale, SpreadKind};

/// Standard guitar open-string MIDI pitches from String 6 (Low E2) to String 1 (High E4).
pub const GUITAR_OPEN_MIDI: [i32; 6] = [40, 45, 50, 55, 59, 64];

/// Maximum playable fret considered by the Alan Kingstone neck walker.
pub const MAX_GUITAR_FRET: u8 = 17;

/// Canonical Alan Kingstone Barry Harris guitar drop-voicing families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum GuitarDropType {
    #[default]
    Drop2,
    Drop3,
    Drop24,
}

impl GuitarDropType {
    pub fn from_str_loose(s: &str) -> Self {
        match s
            .trim()
            .to_ascii_lowercase()
            .replace([' ', '_', '+'], "-")
            .as_str()
        {
            "drop3" | "drop-3" | "3" => Self::Drop3,
            "drop24" | "drop-24" | "drop-2-4" | "drop2-4" | "24" | "2-4" => Self::Drop24,
            _ => Self::Drop2,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Drop2 => "drop2",
            Self::Drop3 => "drop3",
            Self::Drop24 => "drop2+4",
        }
    }

    pub const fn spread_kind(self) -> SpreadKind {
        match self {
            Self::Drop2 => SpreadKind::Drop2,
            Self::Drop3 => SpreadKind::Drop3,
            Self::Drop24 => SpreadKind::Drop24,
        }
    }

    pub const fn default_string_set(self) -> GuitarStringSet {
        match self {
            Self::Drop2 => GuitarStringSet::S4321,
            Self::Drop3 => GuitarStringSet::S5321,
            Self::Drop24 => GuitarStringSet::S5421,
        }
    }
}

/// Supported 4-string subsets on a 6-string guitar (`6`=Low E .. `1`=High E).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GuitarStringSet {
    /// Drop-2 low set: strings 6-5-4-3 (`[0, 1, 2, 3]`)
    S6543,
    /// Drop-2 middle set: strings 5-4-3-2 (`[1, 2, 3, 4]`)
    S5432,
    /// Drop-2 top set: strings 4-3-2-1 (`[2, 3, 4, 5]`)
    S4321,
    /// Drop-3 low set (skips string 5): strings 6-4-3-2 (`[0, 2, 3, 4]`)
    S6432,
    /// Drop-3 top set (skips string 4): strings 5-3-2-1 (`[1, 3, 4, 5]`)
    S5321,
    /// Drop-2+4 low set (skips string 4): strings 6-5-3-2 (`[0, 1, 3, 4]`)
    S6532,
    /// Drop-2+4 top set (skips string 3): strings 5-4-2-1 (`[1, 2, 4, 5]`)
    S5421,
}

impl GuitarStringSet {
    pub fn from_str_for_drop(s: Option<&str>, drop_type: GuitarDropType) -> Self {
        let Some(raw) = s else {
            return drop_type.default_string_set();
        };
        let cleaned: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
        match cleaned.as_str() {
            "6543" => Self::S6543,
            "5432" => Self::S5432,
            "4321" => Self::S4321,
            "6432" => Self::S6432,
            "5321" => Self::S5321,
            "6532" => Self::S6532,
            "5421" => Self::S5421,
            _ => drop_type.default_string_set(),
        }
    }

    /// Zero-based indices into `GUITAR_OPEN_MIDI` (`0 = String 6 Low E .. 5 = String 1 High E`).
    pub const fn indices(self) -> [usize; 4] {
        match self {
            Self::S6543 => [0, 1, 2, 3],
            Self::S5432 => [1, 2, 3, 4],
            Self::S4321 => [2, 3, 4, 5],
            Self::S6432 => [0, 2, 3, 4],
            Self::S5321 => [1, 3, 4, 5],
            Self::S6532 => [0, 1, 3, 4],
            Self::S5421 => [1, 2, 4, 5],
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::S6543 => "6543",
            Self::S5432 => "5432",
            Self::S4321 => "4321",
            Self::S6432 => "6432",
            Self::S5321 => "5321",
            Self::S6532 => "6532",
            Self::S5421 => "5421",
        }
    }
}

/// One playable 4-note guitar grip in the 8-chord Barry Harris Scale-of-Chords neck walk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuitarBarryGrip {
    /// Step index `0..8` (`0,2,4,6` = Tonic chord inversions; `1,3,5,7` = Passing `°7` inversions).
    pub inversion: usize,
    pub is_diminished: bool,
    pub label: String,
    /// Six-string fret map `[String 6 Low E, String 5 A, String 4 D, String 3 G, String 2 B, String 1 High E]`.
    pub frets: [Option<u8>; 6],
    pub midi_notes: Vec<u8>,
    pub note_names: Vec<String>,
    pub roles: Vec<String>,
    pub min_fret: u8,
    pub max_fret: u8,
    pub span: u8,
    pub playability_score: f64,
}

/// Full 8-inversion Alan Kingstone Barry Harris fretboard study for a chord & string set.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuitarBarryStudy {
    pub chord: String,
    pub family: String,
    pub scale_name: String,
    pub drop_type: String,
    pub string_set: String,
    pub voicings: Vec<GuitarBarryGrip>,
}

fn degree_role_label(tonic_chroma: u8, pc: u8, is_dim: bool) -> String {
    let iv = (pc + 12 - tonic_chroma) % 12;
    if is_dim {
        match iv {
            2 => "2/9 (°7)".into(),
            5 => "4/11 (°7)".into(),
            8 => "b6/#5 (°7)".into(),
            11 => "7 (°7)".into(),
            _ => "°7".into(),
        }
    } else {
        match iv {
            0 => "1".into(),
            3 => "b3".into(),
            4 => "3".into(),
            6 => "b5".into(),
            7 => "5".into(),
            9 => "6".into(),
            10 => "b7".into(),
            11 => "7".into(),
            _ => format!("+{iv}"),
        }
    }
}

fn score_grip(frets: &[Option<u8>; 6], target_center_fret: f64) -> (u8, u8, u8, f64) {
    let non_open: Vec<u8> = frets.iter().filter_map(|&f| f).filter(|&f| f > 0).collect();
    let all_played: Vec<u8> = frets.iter().filter_map(|&f| f).collect();
    let min_fret = all_played.iter().copied().min().unwrap_or(0);
    let max_fret = all_played.iter().copied().max().unwrap_or(0);
    let span = if non_open.is_empty() {
        0
    } else {
        let lo = non_open.iter().copied().min().unwrap_or(0);
        let hi = non_open.iter().copied().max().unwrap_or(0);
        hi.saturating_sub(lo)
    };

    // Ergonomic jazz guitar scoring (100 = compact <=3 fret grip in neck sweet spot 2..12)
    let mut score = 100.0_f64;
    if span > 3 {
        score -= ((span - 3) as f64) * 10.0;
    }
    if span > 4 {
        score -= ((span - 4) as f64) * 14.0;
    }
    if max_fret > 14 {
        score -= ((max_fret - 14) as f64) * 4.5;
    }
    let avg_fret = if non_open.is_empty() {
        0.0
    } else {
        non_open.iter().map(|&f| f as f64).sum::<f64>() / non_open.len() as f64
    };
    score -= (avg_fret - target_center_fret).abs() * 0.9;
    (min_fret, max_fret, span, score.clamp(15.0, 100.0))
}

fn parse_chord_and_scale(chord_symbol: &str) -> Result<(Chord, SixthDimScale), BarryError> {
    let raw = chord_symbol.trim();
    if raw.is_empty() {
        return Err(BarryError::InvalidHalfStepRule("empty chord symbol".into()));
    }
    // Support explicit melodic/harmonic minor hints like "Cm(mel)" or "Cm(harm)"
    let lower = raw.to_ascii_lowercase();
    if lower.contains("harm") {
        let root_part = raw.split([' ', '(']).next().unwrap_or("Cm7");
        let ch: Chord = root_part.parse().unwrap_or_else(|_| {
            Chord::new(SpelledPitchClass::C, amadeus_core::ChordQuality::Minor7)
        });
        return Ok((ch.clone(), SixthDimScale::harmonic_minor6(ch.root)));
    }
    if lower.contains("mel") {
        let root_part = raw.split([' ', '(']).next().unwrap_or("Cm6");
        let ch: Chord = root_part.parse().unwrap_or_else(|_| {
            Chord::new(SpelledPitchClass::C, amadeus_core::ChordQuality::Minor6)
        });
        return Ok((ch.clone(), SixthDimScale::melodic_minor6(ch.root)));
    }

    let chord: Chord = raw.parse()?;
    let scale = map_chord_to_scales(&chord)
        .into_iter()
        .next()
        .map(|m| m.scale)
        .unwrap_or_else(|| SixthDimScale::new(chord.root, SixthDimKind::Major6Dim));
    Ok((chord, scale))
}

/// Solve all 8 inversions (`0..8`, alternating `Tonic ↔ Passing °7`) of a Barry Harris
/// 6th-Diminished Scale of Chords on a 6-string guitar neck (`Drop-2`, `Drop-3`, `Drop-2+4`).
pub fn solve_barry_guitar_voicings(
    chord_symbol: &str,
    drop_type: GuitarDropType,
    string_set: GuitarStringSet,
) -> Result<GuitarBarryStudy, BarryError> {
    let (chord, scale) = parse_chord_and_scale(chord_symbol)?;
    let spread = drop_type.spread_kind();
    let s_idxs = string_set.indices();
    let tonic_label = scale.tonic_chord().format(SymbolStyle::Ascii);
    let dim_label = scale.diminished_chord().format(SymbolStyle::Ascii);

    let mut voicings = Vec::with_capacity(8);
    let mut prev_avg_fret = 3.0_f64;

    type GripCandidate = (
        [Option<u8>; 6],
        Vec<u8>,
        Vec<String>,
        Vec<String>,
        u8,
        u8,
        u8,
        f64,
        f64,
    );

    for inv in 0..8usize {
        let is_dim = SixthDimScale::degree_role(inv as i32) == DegreeRole::Diminished;
        // Search octaves 2..=5 for the best playable 4-string grip ascending smoothly up the neck
        let mut best_cand: Option<GripCandidate> = None;

        for base_oct in 2..=5i16 {
            let v = scale.chord_at(inv as i32, spread, base_oct);
            let mut pitches: Vec<Pitch> = v.pitches().to_vec();
            pitches.sort_by_key(|p| p.semitones());
            if pitches.len() != 4 {
                continue;
            }

            // Try 0, -12, +12 octave shifts to keep grip within frets 0..=MAX_GUITAR_FRET
            for oct_shift in [-12i32, 0, 12] {
                let mut frets: [Option<u8>; 6] = [None; 6];
                let mut midis = Vec::with_capacity(4);
                let mut names = Vec::with_capacity(4);
                let mut roles = Vec::with_capacity(4);
                let mut valid = true;

                for (voice_i, &p) in pitches.iter().enumerate() {
                    let s_idx = s_idxs[voice_i];
                    let Some(raw_m) = p.midi() else {
                        valid = false;
                        break;
                    };
                    let m = raw_m as i32 + oct_shift;
                    let fret = m - GUITAR_OPEN_MIDI[s_idx];
                    if fret < 0 || fret > MAX_GUITAR_FRET as i32 {
                        valid = false;
                        break;
                    }
                    frets[s_idx] = Some(fret as u8);
                    midis.push(m as u8);
                    let spelled = if oct_shift == 0 {
                        p
                    } else {
                        Pitch::from_midi(m as u8, SpellingPreference::Flat).unwrap_or(p)
                    };
                    names.push(spelled.to_string());
                    roles.push(degree_role_label(scale.tonic.chroma(), p.chroma(), is_dim));
                }

                if !valid {
                    continue;
                }

                let target_center = (prev_avg_fret + if inv == 0 { 0.0 } else { 1.4 }).min(13.0);
                let (min_f, max_f, span, mut score) = score_grip(&frets, target_center);
                let avg_f = frets
                    .iter()
                    .filter_map(|&f| f)
                    .map(|f| f as f64)
                    .sum::<f64>()
                    / 4.0;
                // Gentle preference for ascending neck progression after inv 0
                if inv > 0 && avg_f < prev_avg_fret - 1.5 {
                    score -= 6.0;
                }
                if best_cand
                    .as_ref()
                    .is_none_or(|b| score > b.7)
                {
                    best_cand = Some((frets, midis, names, roles, min_f, max_f, span, score, avg_f));
                }
            }
        }

        if let Some((frets, midi_notes, note_names, roles, min_fret, max_fret, span, playability_score, avg_f)) =
            best_cand
        {
            prev_avg_fret = avg_f;
            let label = if is_dim {
                format!("Step {} · {} (Passing °7)", inv + 1, dim_label)
            } else {
                format!("Step {} · {} (Tonic Inv {})", inv + 1, tonic_label, (inv / 2) + 1)
            };
            voicings.push(GuitarBarryGrip {
                inversion: inv,
                is_diminished: is_dim,
                label,
                frets,
                midi_notes,
                note_names,
                roles,
                min_fret,
                max_fret,
                span,
                playability_score: (playability_score * 10.0).round() / 10.0,
            });
        }
    }

    Ok(GuitarBarryStudy {
        chord: chord.format(SymbolStyle::Ascii),
        family: scale.kind.name().into(),
        scale_name: format!("{} {}", scale.tonic, scale.kind.name()),
        drop_type: drop_type.as_str().into(),
        string_set: string_set.as_str().into(),
        voicings,
    })
}
