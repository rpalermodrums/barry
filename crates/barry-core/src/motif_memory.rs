//! Long-Range Multi-Chorus `MotifMemory` Engine (Wave 4B.3).
//!
//! Extracts a 4–6 note thematic seed cell ([`MotifSeed`]) in Chorus 1 / Bar 0 and develops
//! it coherently across bars and choruses using five classic jazz motivic transformations:
//! - [`MotifTransform::ExactCallback`]
//! - [`MotifTransform::SixthDimTranspose`]
//! - [`MotifTransform::RhythmicDisplacement`]
//! - [`MotifTransform::MelodicInversion`]
//! - [`MotifTransform::ShoutDiminutionClimax`]
//!
//! Serializable via [`MotifState`] so stateless per-bar streaming (`generateJamBarSlice`)
//! maintains continuous long-range thematic storytelling without recomputing prior choruses.

use amadeus_core::{Chord, Pitch};
use serde::{Deserialize, Serialize};

use crate::sixth_dim::{map_chord_to_scales, SixthDimScale};

/// A compact 4–6 note thematic cell extracted from the opening statement of a solo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MotifSeed {
    /// Origin bar index (`0`-based) where this seed was stated.
    pub origin_bar: usize,
    /// Relative scale-step contour in Barry's 8-note 6th-Diminished scale (e.g. `[0, 2, 1, -1, 0]`).
    pub degree_offsets: Vec<i32>,
    /// Bar-relative beat onsets (`0.0..4.0`) of each motif note.
    pub onsets: Vec<f64>,
    /// Durations in beats of each motif note.
    pub durations: Vec<f64>,
    /// Human-readable original pitch names (e.g. `["G4", "Bb4", "A4", "F#4", "G4"]`).
    pub seed_notes: Vec<String>,
}

/// Classic jazz thematic development transformations over Barry's 6th-Diminished scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MotifTransform {
    /// Restate the thematic cell faithfully over the current harmony.
    ExactCallback,
    /// Transpose the cell cleanly along Barry's 8-note 6th-Diminished scale degrees.
    SixthDimTranspose,
    /// Shift the motif rhythmically by `+0.5` or `+1.0` beat (over-the-barline displacement).
    RhythmicDisplacement,
    /// Invert the melodic contour (`step -> -step`) around the chord's active guide tone.
    MelodicInversion,
    /// Double-time diminution (`0.5×` durations) ascending into a climax / 5-horn shout!
    ShoutDiminutionClimax,
}

impl MotifTransform {
    /// Concise badge label for studio HUD display.
    pub const fn label(self) -> &'static str {
        match self {
            Self::ExactCallback => "Exact Callback",
            Self::SixthDimTranspose => "6th-Dim Transpose",
            Self::RhythmicDisplacement => "Rhythmic Displacement",
            Self::MelodicInversion => "Melodic Inversion",
            Self::ShoutDiminutionClimax => "Shout Diminution Climax",
        }
    }
}

/// Live UI badge describing the active thematic callback occurring in the current bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MotifBadge {
    /// Original seed note names stated in Bar 0.
    pub seed_notes: Vec<String>,
    /// Developed note names sounding in the current bar.
    pub current_notes: Vec<String>,
    /// Transformation label (e.g. `"6th-Dim Transpose"`, `"Melodic Inversion"`).
    pub transform_label: String,
    /// Zero-based origin bar where the seed was born.
    pub origin_bar: usize,
    /// Concise musician-facing explanation of the thematic callback.
    pub description: String,
}

/// Serializable state carried bar-to-bar in streaming mode (`generateJamBarSlice`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MotifState {
    /// Active thematic seed cell extracted from Bar 0.
    pub seed: Option<MotifSeed>,
    /// Number of motivic callbacks emitted so far.
    pub development_count: u32,
    /// Most recent transform applied (prevents repeating identical transforms back-to-back).
    pub last_transform: Option<MotifTransform>,
}

/// One realized note emitted by developing a [`MotifSeed`] over a target chord.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevelopedMotifNote {
    /// Bar-relative onset in beats (`0.0..3.95`).
    pub onset_beats: f64,
    /// Note duration in beats.
    pub duration_beats: f64,
    /// Spelled pitch.
    pub pitch: Pitch,
    /// MIDI velocity (`1..=127`).
    pub velocity: u8,
}

fn primary_scale_for(chord: &Chord) -> SixthDimScale {
    map_chord_to_scales(chord)
        .into_iter()
        .next()
        .map(|m| m.scale)
        .unwrap_or_else(|| SixthDimScale::major6(chord.root))
}

/// Extract a deterministic 5-note thematic [`MotifSeed`] for Chorus 1 / Bar 0 over `opening_chord`.
pub fn extract_motif_seed(opening_chord: &Chord, seed: u64) -> MotifSeed {
    let scale = primary_scale_for(opening_chord);
    let patterns: &[(&[i32], &[f64], &[f64])] = &[
        (&[0, 2, 3, 1, 0], &[0.0, 0.5, 1.0, 1.5, 2.0], &[0.45, 0.45, 0.45, 0.45, 1.0]),
        (&[2, 1, 0, -1, 2], &[0.5, 1.0, 1.5, 2.0, 2.5], &[0.45, 0.45, 0.45, 0.45, 0.9]),
        (&[0, 1, 2, 4, 2], &[0.0, 0.5, 1.0, 2.0, 2.5], &[0.45, 0.45, 0.85, 0.45, 0.9]),
        (&[4, 2, 1, 0, -2, 0], &[0.0, 0.5, 1.0, 1.5, 2.0, 2.5], &[0.45, 0.45, 0.45, 0.45, 0.45, 0.9]),
    ];
    let (offsets, onsets, durs) = patterns[(seed as usize) % patterns.len()];
    let seed_notes: Vec<String> = offsets
        .iter()
        .map(|&deg| scale.pitch_at_step(deg + 2, 4).to_string())
        .collect();

    MotifSeed {
        origin_bar: 0,
        degree_offsets: offsets.to_vec(),
        onsets: onsets.to_vec(),
        durations: durs.to_vec(),
        seed_notes,
    }
}

/// Choose the narrative [`MotifTransform`] appropriate for the current bar and chorus index.
pub fn choose_motif_transform(bar_index: usize, chorus_index: u32, is_shout: bool) -> MotifTransform {
    if is_shout || chorus_index >= 4 {
        return MotifTransform::ShoutDiminutionClimax;
    }
    match (bar_index / 4 + chorus_index as usize) % 5 {
        0 => MotifTransform::ExactCallback,
        1 => MotifTransform::SixthDimTranspose,
        2 => MotifTransform::RhythmicDisplacement,
        3 => MotifTransform::MelodicInversion,
        _ => MotifTransform::ShoutDiminutionClimax,
    }
}

/// Develop the stored [`MotifSeed`] over `chord` using `transform`, returning both the
/// playable notes and a rich [`MotifBadge`] for live HUD display.
pub fn develop_motif_over_chord(
    seed: &MotifSeed,
    chord: &Chord,
    transform: MotifTransform,
    bar_index: usize,
) -> (Vec<DevelopedMotifNote>, MotifBadge) {
    let scale = primary_scale_for(chord);
    let mut notes = Vec::with_capacity(seed.degree_offsets.len());
    let mut current_names = Vec::with_capacity(seed.degree_offsets.len());

    let (base_shift, invert, time_scale, beat_shift, base_oct, vel_boost): (i32, bool, f64, f64, i16, i16) =
        match transform {
            MotifTransform::ExactCallback => (2, false, 1.0, 0.0, 4, 0),
            MotifTransform::SixthDimTranspose => (4 + ((bar_index % 3) as i32), false, 1.0, 0.0, 4, 4),
            MotifTransform::RhythmicDisplacement => (2, false, 1.0, 0.5, 4, 3),
            MotifTransform::MelodicInversion => (4, true, 1.0, 0.0, 4, 2),
            MotifTransform::ShoutDiminutionClimax => (6, false, 0.5, 0.0, 5, 14),
        };

    for i in 0..seed.degree_offsets.len() {
        let raw_deg = seed.degree_offsets[i];
        let deg = if invert { -raw_deg } else { raw_deg } + base_shift;
        let p = scale.pitch_at_step(deg, base_oct);
        let onset = (seed.onsets[i] * time_scale + beat_shift).min(3.65);
        let dur = (seed.durations[i] * time_scale).clamp(0.2, 1.25);
        let vel = (92 + vel_boost + if i % 2 == 1 { 5 } else { 0 }).clamp(60, 122) as u8;
        current_names.push(p.to_string());
        notes.push(DevelopedMotifNote {
            onset_beats: (onset * 1000.0).round() / 1000.0,
            duration_beats: (dur * 1000.0).round() / 1000.0,
            pitch: p,
            velocity: vel,
        });
    }

    let description = match transform {
        MotifTransform::ExactCallback => format!(
            "Bar {} recalls the Bar {} thematic seed directly over {}.",
            bar_index + 1,
            seed.origin_bar + 1,
            chord
        ),
        MotifTransform::SixthDimTranspose => format!(
            "Transposed up Barry's {} {} ladder to fit {}.",
            scale.tonic,
            scale.kind.name(),
            chord
        ),
        MotifTransform::RhythmicDisplacement => format!(
            "Displaced the Bar {} motif across the upbeat (+0.5 beat) over {}.",
            seed.origin_bar + 1,
            chord
        ),
        MotifTransform::MelodicInversion => format!(
            "Mirror-inverted the Bar {} seed contour over {} guide tones.",
            seed.origin_bar + 1,
            chord
        ),
        MotifTransform::ShoutDiminutionClimax => format!(
            "Double-time diminution climax (2× speed, upper register) over {}!",
            chord
        ),
    };

    let badge = MotifBadge {
        seed_notes: seed.seed_notes.clone(),
        current_notes: current_names,
        transform_label: transform.label().to_string(),
        origin_bar: seed.origin_bar,
        description,
    };

    (notes, badge)
}

/// Stateful per-bar step used by `generate_jam_bar_slice` and multi-chorus arrangements.
///
/// Seeds `MotifState` on Bar 0 (or if empty) and emits a thematic callback on narrative
/// landmark bars (`0, 4, 8, 12, ...`, every 4th bar, or shout bars).
pub fn step_motif_memory(
    state: &mut MotifState,
    chord: &Chord,
    bar_index: usize,
    chorus_index: u32,
    is_shout: bool,
    seed: u64,
) -> Option<(Vec<DevelopedMotifNote>, MotifBadge)> {
    if state.seed.is_none() {
        let extracted = extract_motif_seed(chord, seed);
        state.seed = Some(extracted);
    }

    // Develop the motif on bar 0 (statement) and every 4-bar phrase landmark (plus shout bars)
    let is_callback_bar = bar_index.is_multiple_of(4) || is_shout;
    if !is_callback_bar {
        return None;
    }

    let motif_seed = state.seed.as_ref()?.clone();
    let transform = if bar_index == 0 && chorus_index <= 1 && !is_shout {
        MotifTransform::ExactCallback
    } else {
        let candidate = choose_motif_transform(bar_index, chorus_index, is_shout);
        if state.last_transform == Some(candidate) && !is_shout {
            match candidate {
                MotifTransform::ExactCallback => MotifTransform::SixthDimTranspose,
                MotifTransform::SixthDimTranspose => MotifTransform::RhythmicDisplacement,
                MotifTransform::RhythmicDisplacement => MotifTransform::MelodicInversion,
                MotifTransform::MelodicInversion => MotifTransform::ShoutDiminutionClimax,
                MotifTransform::ShoutDiminutionClimax => MotifTransform::ExactCallback,
            }
        } else {
            candidate
        }
    };

    let (notes, badge) = develop_motif_over_chord(&motif_seed, chord, transform, bar_index);
    state.development_count += 1;
    state.last_transform = Some(transform);
    Some((notes, badge))
}
