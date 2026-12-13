//! Combinatorial 1-, 2-, and 3-note borrowing inside Barry Harris's 8-note scales,
//! plus analytical chord-as-borrow decomposition.

use amadeus_core::{detect_chords, Chord, PCSet, Rational, TimedEvent, Timeline, Voicing};
use serde::{Deserialize, Serialize};

use crate::error::BarryError;
use crate::sixth_dim::{DegreeRole, SixthDimScale, SpreadKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StepDir {
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BorrowedVoicing {
    pub voicing: Voicing,
    pub borrow_count: u8,
    pub moved_voices: Vec<usize>,
    pub detected_symbol: Option<String>,
}

/// Analytical decomposition of a 4-note pitch-class set inside a `SixthDimScale`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BorrowExplanation {
    /// Closer parent chord (`Tonic` if >= 2 tones in tonic, else `Diminished`).
    pub base_role: DegreeRole,
    /// Minimal borrow distance (`0, 1, or 2`) from the closer parent (`base_role`).
    pub borrow_count: u8,
    /// Exact number of tones (`0..=4`) drawn from the passing diminished chord (distance from Tonic).
    pub borrowed_from_dim_count: u8,
    pub tonic_pcs: PCSet,
    pub diminished_pcs: PCSet,
    pub scale_name: String,
}

/// Borrow `voice_indices` from the complementary chord inside `scale` by stepping each selected voice ±1 scale step.
pub fn borrow(
    voicing: &Voicing,
    scale: &SixthDimScale,
    voice_indices: &[usize],
    step_dir: StepDir,
) -> Result<BorrowedVoicing, BarryError> {
    let base_oct = voicing.bottom().octave() - 1;
    let delta = match step_dir {
        StepDir::Up => 1,
        StepDir::Down => -1,
    };
    let mut new_pitches = voicing.pitches().to_vec();
    for &idx in voice_indices {
        if idx >= new_pitches.len() {
            return Err(BarryError::InvalidMovement(format!(
                "voice index {idx} out of bounds for {}-voice chord",
                new_pitches.len()
            )));
        }
        let cur = new_pitches[idx];
        let step = scale.step_of_pitch(cur, base_oct).ok_or_else(|| {
            BarryError::InvalidMovement(format!("pitch {cur} is not in {scale}"))
        })?;
        new_pitches[idx] = scale.pitch_at_step(step + delta, base_oct);
    }
    let out_v = Voicing::new(new_pitches)?;
    let detected = detect_chords(out_v.pitches(), true)
        .into_iter()
        .next()
        .map(|m| m.chord.to_string());
    Ok(BorrowedVoicing {
        voicing: out_v,
        borrow_count: voice_indices.len() as u8,
        moved_voices: voice_indices.to_vec(),
        detected_symbol: detected,
    })
}

/// Enumerate all distinct `count`-note borrows (`count in 1..=3`) of `voicing` inside `scale`.
pub fn all_borrows(
    voicing: &Voicing,
    scale: &SixthDimScale,
    count: u8,
) -> Vec<BorrowedVoicing> {
    let n = voicing.len();
    let k = count as usize;
    if k == 0 || k > 3 || k >= n {
        return Vec::new();
    }
    let mut combos = Vec::new();
    fn gen_combos(n: usize, start: usize, k: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if k == 0 {
            out.push(cur.clone());
            return;
        }
        for i in start..=(n - k) {
            cur.push(i);
            gen_combos(n, i + 1, k - 1, cur, out);
            cur.pop();
        }
    }
    gen_combos(n, 0, k, &mut Vec::new(), &mut combos);

    let mut results = Vec::new();
    for indices in combos {
        for dir in [StepDir::Up, StepDir::Down] {
            if let Ok(bv) = borrow(voicing, scale, &indices, dir) {
                if bv.voicing.len() == n && !results.iter().any(|r: &BorrowedVoicing| r.voicing == bv.voicing) {
                    results.push(bv);
                }
            }
        }
    }
    results
}

/// Explain any 4-note pitch-class set within `scale` as `0..=3` notes borrowed between the tonic chord and diminished chord.
pub fn explain_as_borrow(pcs: PCSet, scale: &SixthDimScale) -> Option<BorrowExplanation> {
    let scale_pcs = scale.as_scale().pcset();
    if pcs.len() != 4 || !pcs.is_subset_of(scale_pcs) {
        return None;
    }
    let t_pcs = scale.tonic_chord().pcset();
    let d_pcs = scale.diminished_chord().pcset();
    let in_t = pcs & t_pcs;
    let in_d = pcs & d_pcs;
    let (base_role, borrow_count) = if in_t.len() >= in_d.len() {
        (DegreeRole::Tonic, in_d.len() as u8)
    } else {
        (DegreeRole::Diminished, in_t.len() as u8)
    };
    Some(BorrowExplanation {
        base_role,
        borrow_count,
        borrowed_from_dim_count: in_d.len() as u8,
        tonic_pcs: in_t,
        diminished_pcs: in_d,
        scale_name: scale.to_string(),
    })
}

/// Expand a static chord into a 4-beat horizontal Barry Harris movement phrase
/// (Tonic -> 1-note borrow -> Passing Dim7 -> Next Tonic inversion).
pub fn expand_static_chord(
    _chord: &Chord,
    scale: &SixthDimScale,
    spread: SpreadKind,
    base_octave: i16,
) -> Timeline<Voicing> {
    let v0 = scale.chord_at(0, spread, base_octave);
    let v1 = borrow(&v0, scale, &[v0.len() - 1], StepDir::Up)
        .map(|b| b.voicing)
        .unwrap_or_else(|_| scale.chord_at(1, spread, base_octave));
    let v2 = scale.chord_at(1, spread, base_octave);
    let v3 = scale.chord_at(2, spread, base_octave);
    Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::ONE, v0),
        TimedEvent::new(Rational::from_int(1), Rational::ONE, v1),
        TimedEvent::new(Rational::from_int(2), Rational::ONE, v2),
        TimedEvent::new(Rational::from_int(3), Rational::ONE, v3),
    ])
}
