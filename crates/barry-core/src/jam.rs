//! Continuous Multi-Song Comping, Improvisation & Crate-Digging Sampler Engine.
//!
//! Generates bar-exact, seed-varied choruses across all 10 built-in jazz standards,
//! 6 authentic comping styles, 5 solo/sampler modes (including an 8-pad MPC-style
//! beat-locked Sampler Chop mode), and all 12 keys — ready for gapless continuous playback.

use amadeus_core::{
    Chord, Interval, Meter, Pitch, Rational, SpellingPreference, SymbolStyle, TimedEvent, Timeline,
};
use serde::{Deserialize, Serialize};

use crate::error::BarryError;
use crate::sixth_dim::{map_chord_to_scales, SixthDimScale, SpreadKind};
use crate::solo_piano::harmonize_line_locked_hands;
use crate::standards::{builtin_standards, lookup_standard, JazzStandard};
use crate::workshop::generate_phrased_bebop_line;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompingStyle {
    SwingSyncopated,
    FourBeatPulse,
    RootlessFloat,
    BossaClave,
    BoomBapChops,
    OpenTenthRub,
}

impl CompingStyle {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "four-beat" | "four-beat-pulse" | "4beat" | "garner" => Self::FourBeatPulse,
            "rootless" | "rootless-float" | "evans" | "quartal" => Self::RootlessFloat,
            "bossa" | "bossa-clave" | "latin" => Self::BossaClave,
            "boombap" | "boom-bap" | "boom-bap-chops" | "lofi" | "lo-fi" | "chops" => {
                Self::BoomBapChops
            }
            "open-tenth" | "open-tenth-rub" | "nocturnal" | "rub" | "ballad" => Self::OpenTenthRub,
            _ => Self::SwingSyncopated,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SwingSyncopated => "Swing Upbeat Comp",
            Self::FourBeatPulse => "4-to-the-Bar Pulse",
            Self::RootlessFloat => "Rootless Watercolor",
            Self::BossaClave => "Bossa Nova Clave",
            Self::BoomBapChops => "Dusty Boom-Bap Chops",
            Self::OpenTenthRub => "Open-10th Halo",
        }
    }

    pub fn default_swing(self) -> f64 {
        match self {
            Self::BossaClave => 0.50,
            Self::OpenTenthRub => 0.56,
            Self::BoomBapChops => 0.60,
            Self::RootlessFloat => 0.60,
            Self::FourBeatPulse => 0.62,
            Self::SwingSyncopated => 0.63,
        }
    }

    pub fn default_groove_name(self) -> &'static str {
        match self {
            Self::BossaClave => "bossa",
            Self::BoomBapChops => "boombap",
            Self::OpenTenthRub => "brushes",
            _ => "swing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SoloMode {
    CompOnly,
    BebopSolo,
    LockedHands,
    TradingFours,
    SamplerChop,
}

impl SoloMode {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "comp" | "comp-only" | "backing" | "none" => Self::CompOnly,
            "locked" | "locked-hands" | "block" | "blocks" => Self::LockedHands,
            "trading" | "trading-fours" | "trading-4s" | "trade4" => Self::TradingFours,
            "sampler" | "sampler-chop" | "chop" | "chops" | "mpc" => Self::SamplerChop,
            _ => Self::BebopSolo,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CompOnly => "Comping Only (Practice Band)",
            Self::BebopSolo => "Phrased Bebop Solo + Comp",
            Self::LockedHands => "5-Voice Locked-Hands Solo",
            Self::TradingFours => "Trading 4s (Solo ↔ Rhythm)",
            Self::SamplerChop => "8-Pad MPC Sample Chop",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JamRequest {
    pub song_slug: String,
    pub comp_style: CompingStyle,
    pub solo_mode: SoloMode,
    pub chorus_index: u32,
    pub seed: u64,
    pub transpose_semitones: i8,
    pub bpm_override: Option<f64>,
    pub bass_enabled: bool,
    pub comp_enabled: bool,
    pub solo_enabled: bool,
}

impl Default for JamRequest {
    fn default() -> Self {
        Self {
            song_slug: "autumn-leaves".into(),
            comp_style: CompingStyle::SwingSyncopated,
            solo_mode: SoloMode::BebopSolo,
            chorus_index: 1,
            seed: 1,
            transpose_semitones: 0,
            bpm_override: None,
            bass_enabled: true,
            comp_enabled: true,
            solo_enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JamNote {
    pub onset: Rational,
    pub duration: Rational,
    pub pitch: Pitch,
    pub velocity: u8,
    /// `0` = Walking/Groove Bass, `1..=4` = Comping Voices, `5` = Solo / Block Lead
    pub voice_index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JamCue {
    pub start_beat: f64,
    pub end_beat: f64,
    pub bar_index: usize,
    pub chord_symbol: String,
    pub scale_name: String,
    pub role_label: String,
    pub lh_pitches: Vec<String>,
    pub rh_pitches: Vec<String>,
    pub solo_pitches: Vec<String>,
    pub pad_index: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressionBarInfo {
    pub bar_index: usize,
    pub start_beat: f64,
    pub duration_beats: f64,
    pub chord_symbol: String,
    pub scale_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplerPadInfo {
    pub pad_index: u8,
    pub chord_symbol: String,
    pub scale_name: String,
    pub label: String,
    pub notes: Vec<JamNote>,
    pub duration_beats: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JamChorus {
    pub song_slug: String,
    pub song_title: String,
    pub key_label: String,
    pub comp_style: CompingStyle,
    pub solo_mode: SoloMode,
    pub chorus_index: u32,
    pub seed: u64,
    pub bpm: f64,
    pub swing_ratio: f64,
    pub groove_name: String,
    pub total_beats: f64,
    pub total_bars: usize,
    pub notes: Vec<JamNote>,
    pub cues: Vec<JamCue>,
    pub progression_bars: Vec<ProgressionBarInfo>,
    pub sampler_pads: Vec<SamplerPadInfo>,
    pub pad_sequence: Vec<u8>,
}

fn transpose_interval(semitones: i8) -> Interval {
    let clamped = semitones.clamp(-12, 12);
    let m = clamped.rem_euclid(12);
    let oct_shift = (clamped - m) / 12;
    let base = match m {
        0 => Interval::P1,
        1 => Interval::MINOR_2,
        2 => Interval::MAJOR_2,
        3 => Interval::MINOR_3,
        4 => Interval::MAJOR_3,
        5 => Interval::P4,
        6 => Interval::DIM_5,
        7 => Interval::P5,
        8 => Interval::MINOR_6,
        9 => Interval::MAJOR_6,
        10 => Interval::MINOR_7,
        _ => Interval::MAJOR_7,
    };
    if oct_shift < 0 {
        base - Interval::P8
    } else if oct_shift > 0 {
        base + Interval::P8
    } else {
        base
    }
}

fn transpose_pitch_clean(p: Pitch, semitones: i8) -> Pitch {
    if semitones == 0 {
        return p;
    }
    let m = (p.semitones() as i32 + semitones as i32).clamp(24, 108) as u8;
    Pitch::from_midi(m, SpellingPreference::Flat).unwrap_or(p)
}

fn key_name_transposed(orig: &str, semitones: i8) -> String {
    if semitones == 0 {
        return orig.to_string();
    }
    let sign = if semitones > 0 { "+" } else { "" };
    format!("{orig} ({sign}{semitones} st)")
}

fn lcg_next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

fn primary_scale(chord: &Chord) -> SixthDimScale {
    map_chord_to_scales(chord)
        .into_iter()
        .next()
        .map(|m| m.scale)
        .unwrap_or_else(|| SixthDimScale::major6(chord.root))
}

fn pitch_from_midi_flat(m: i32) -> Pitch {
    Pitch::from_midi(m.clamp(24, 108) as u8, SpellingPreference::Flat)
        .unwrap_or_else(|_| "C4".parse().unwrap())
}

/// Build an idiomatic 4-note comping voicing inside the piano mid-register (C3..A4)
/// derived strictly from Barry Harris's 6th-Diminished scale and golden-age jazz voicings.
fn build_comp_voicing(
    chord: &Chord,
    scale: SixthDimScale,
    style: CompingStyle,
    step_offset: i32,
) -> (Vec<Pitch>, Vec<Pitch>) {
    let root_pc = chord.root.chroma() as i32;
    let base_midi = 48 + root_pc; // C3..B3

    match style {
        CompingStyle::RootlessFloat => {
            // Smooth 4-note rootless Type A/B or quartal voicing from the 6th-diminished scale
            let v = scale.chord_at(step_offset, SpreadKind::Drop2, 3);
            let mut pitches: Vec<Pitch> = v
                .pitches()
                .iter()
                .map(|&p| {
                    let mut m = p.semitones() as i32;
                    while m < 52 {
                        m += 12;
                    }
                    while m > 74 {
                        m -= 12;
                    }
                    pitch_from_midi_flat(m)
                })
                .collect();
            pitches.sort_by_key(|p| p.semitones());
            pitches.dedup_by_key(|p| p.semitones());
            let split = pitches.len() / 2;
            (pitches[..split].to_vec(), pitches[split..].to_vec())
        }
        CompingStyle::OpenTenthRub => {
            // Wide open 10th/7th in LH + shimmering retained-borrow upper rub in RH
            let root_m = if base_midi > 53 { base_midi - 12 } else { base_midi }; // C2..F3
            let guide_pcs: Vec<i32> = chord
                .guide_tones()
                .iter()
                .map(|g| g.chroma() as i32)
                .collect();
            let third_pc = guide_pcs.first().copied().unwrap_or((root_pc + 4) % 12);
            let seventh_pc = guide_pcs.get(1).copied().unwrap_or((root_pc + 10) % 12);
            let mut tenth_m = root_m + ((third_pc - (root_m % 12)).rem_euclid(12)) + 12;
            if tenth_m - root_m > 17 {
                tenth_m -= 12;
            }
            let lh = vec![pitch_from_midi_flat(root_m), pitch_from_midi_flat(tenth_m)];

            // RH: 7th + 6th/diminished neighbor creating gentle next-door halo
            let v = scale.chord_at(step_offset, SpreadKind::Close, 4);
            let mut rh: Vec<Pitch> = v.pitches().iter().copied().take(2).collect();
            let mut sev_m = 60 + seventh_pc;
            while sev_m < 62 {
                sev_m += 12;
            }
            rh.push(pitch_from_midi_flat(sev_m));
            rh.sort_by_key(|p| p.semitones());
            rh.dedup_by_key(|p| p.semitones());
            (lh, rh)
        }
        CompingStyle::FourBeatPulse => {
            // Strumming left-hand shell + tight right-hand 6th-diminished block
            let root_m = if base_midi > 55 { base_midi - 12 } else { base_midi };
            let fifth_m = root_m + 7;
            let lh = vec![pitch_from_midi_flat(root_m), pitch_from_midi_flat(fifth_m)];
            let v = scale.chord_at(step_offset, SpreadKind::Close, 4);
            let rh = v.pitches().to_vec();
            (lh, rh)
        }
        CompingStyle::BoomBapChops => {
            // Lush Neo-Soul / Dusty Rhodes 5-note Drop-2 + 9th/6th voicing
            let v = scale.chord_at(step_offset, SpreadKind::Drop2, 3);
            let mut all: Vec<Pitch> = v
                .pitches()
                .iter()
                .map(|&p| {
                    let mut m = p.semitones() as i32;
                    while m < 50 {
                        m += 12;
                    }
                    while m > 76 {
                        m -= 12;
                    }
                    pitch_from_midi_flat(m)
                })
                .collect();
            // Add warm 9th color tone on top
            let ninth_m = 60 + ((root_pc + 2) % 12) + 12;
            all.push(pitch_from_midi_flat(ninth_m.min(79)));
            all.sort_by_key(|p| p.semitones());
            all.dedup_by_key(|p| p.semitones());
            let split = (all.len() / 2).max(1);
            (all[..split].to_vec(), all[split..].to_vec())
        }
        CompingStyle::BossaClave | CompingStyle::SwingSyncopated => {
            // Classic Barry Harris small 6th-diminished Drop-2/Close comping in sweet mid register
            let spread = if step_offset % 2 == 0 {
                SpreadKind::Drop2
            } else {
                SpreadKind::Close
            };
            let v = scale.chord_at(step_offset, spread, 3);
            let mut pitches: Vec<Pitch> = v
                .pitches()
                .iter()
                .map(|&p| {
                    let mut m = p.semitones() as i32;
                    while m < 50 {
                        m += 12;
                    }
                    while m > 74 {
                        m -= 12;
                    }
                    pitch_from_midi_flat(m)
                })
                .collect();
            pitches.sort_by_key(|p| p.semitones());
            pitches.dedup_by_key(|p| p.semitones());
            let split = (pitches.len() / 2).max(1);
            (pitches[..split].to_vec(), pitches[split..].to_vec())
        }
    }
}

/// Generate an authentic walking / bossa / boom-bap upright bassline (`voice_index = 0`).
fn build_bassline(
    progression: &Timeline<Chord>,
    style: CompingStyle,
    rng: &mut u64,
) -> Vec<JamNote> {
    let mut notes = Vec::new();
    let spans = progression.events();
    let mut prev_midi = 40_i32; // E2 anchor

    for (idx, span) in spans.iter().enumerate() {
        let chord = &span.value;
        let next_chord = &spans[(idx + 1) % spans.len()].value;
        let root_pc = chord.root.chroma() as i32;
        let next_root_pc = next_chord.root.chroma() as i32;

        // Keep upright bass smoothly in E1..G3 (33..52)
        let mut root_m = 36 + root_pc;
        if (root_m - prev_midi).abs() > 7 && root_m + 12 <= 52 {
            root_m += 12;
        }
        if root_m > 52 {
            root_m -= 12;
        }
        let mut next_root_m = 36 + next_root_pc;
        if (next_root_m - root_m).abs() > 7 && next_root_m + 12 <= 52 {
            next_root_m += 12;
        }
        let approach_m = if next_root_m > root_m {
            next_root_m - 1
        } else {
            next_root_m + 1
        };
        let fifth_m = if root_m + 7 <= 53 { root_m + 7 } else { root_m - 5 };
        let third_pc = chord
            .guide_tones()
            .first()
            .map(|g| g.chroma() as i32)
            .unwrap_or((root_pc + 4) % 12);
        let mut third_m = 36 + third_pc;
        if (third_m - root_m).abs() > 6 && third_m + 12 <= 53 {
            third_m += 12;
        }

        let span_beats = span.duration.to_f64().round() as i64;
        match style {
            CompingStyle::BossaClave => {
                // Classic Bossa 2-feel: dotted-quarter root -> eighth 5th -> quarter 5th -> eighth approach
                let mut b = 0_i64;
                while b < span_beats {
                    let rem = span_beats - b;
                    let base_on = span.onset + Rational::from_int(b);
                    if rem >= 4 {
                        notes.push(JamNote {
                            onset: base_on,
                            duration: Rational::new(3, 2).unwrap(),
                            pitch: pitch_from_midi_flat(root_m),
                            velocity: 92,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(3, 2).unwrap(),
                            duration: Rational::new(1, 2).unwrap(),
                            pitch: pitch_from_midi_flat(fifth_m),
                            velocity: 78,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::from_int(2),
                            duration: Rational::new(3, 2).unwrap(),
                            pitch: pitch_from_midi_flat(fifth_m),
                            velocity: 84,
                            voice_index: 0,
                        });
                        let pick = if b + 4 >= span_beats { approach_m } else { root_m };
                        notes.push(JamNote {
                            onset: base_on + Rational::new(7, 2).unwrap(),
                            duration: Rational::new(1, 2).unwrap(),
                            pitch: pitch_from_midi_flat(pick),
                            velocity: 74,
                            voice_index: 0,
                        });
                        b += 4;
                    } else {
                        notes.push(JamNote {
                            onset: base_on,
                            duration: Rational::new(3, 2).unwrap(),
                            pitch: pitch_from_midi_flat(root_m),
                            velocity: 90,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(3, 2).unwrap(),
                            duration: Rational::new(1, 2).unwrap(),
                            pitch: pitch_from_midi_flat(approach_m),
                            velocity: 76,
                            voice_index: 0,
                        });
                        b += 2;
                    }
                }
            }
            CompingStyle::BoomBapChops => {
                // Deep warm pocket bass matching boom-bap kick
                let mut b = 0_i64;
                while b < span_beats {
                    let rem = span_beats - b;
                    let base_on = span.onset + Rational::from_int(b);
                    if rem >= 4 {
                        notes.push(JamNote {
                            onset: base_on,
                            duration: Rational::new(3, 2).unwrap(),
                            pitch: pitch_from_midi_flat(root_m),
                            velocity: 98,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(3, 2).unwrap(),
                            duration: Rational::from_int(1),
                            pitch: pitch_from_midi_flat(fifth_m),
                            velocity: 84,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(5, 2).unwrap(),
                            duration: Rational::from_int(1),
                            pitch: pitch_from_midi_flat(third_m),
                            velocity: 86,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(7, 2).unwrap(),
                            duration: Rational::new(1, 2).unwrap(),
                            pitch: pitch_from_midi_flat(approach_m),
                            velocity: 78,
                            voice_index: 0,
                        });
                        b += 4;
                    } else {
                        notes.push(JamNote {
                            onset: base_on,
                            duration: Rational::new(3, 2).unwrap(),
                            pitch: pitch_from_midi_flat(root_m),
                            velocity: 96,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(3, 2).unwrap(),
                            duration: Rational::new(1, 2).unwrap(),
                            pitch: pitch_from_midi_flat(approach_m),
                            velocity: 80,
                            voice_index: 0,
                        });
                        b += 2;
                    }
                }
            }
            CompingStyle::OpenTenthRub => {
                // Spacious ballad/nocturnal half-note upright bass
                let mut b = 0_i64;
                while b < span_beats {
                    let base_on = span.onset + Rational::from_int(b);
                    let m = if b == 0 {
                        root_m
                    } else if b + 2 >= span_beats {
                        approach_m
                    } else {
                        fifth_m
                    };
                    notes.push(JamNote {
                        onset: base_on,
                        duration: Rational::from_int(2.min(span_beats - b)),
                        pitch: pitch_from_midi_flat(m),
                        velocity: 82,
                        voice_index: 0,
                    });
                    b += 2;
                }
            }
            _ => {
                // Classic 4-to-the-bar swinging walking upright bass!
                let flip = (lcg_next(rng) & 1) == 0;
                for b in 0..span_beats {
                    let pos = span.onset + Rational::from_int(b);
                    let m = if b == 0 {
                        root_m
                    } else if b + 1 == span_beats {
                        approach_m
                    } else if b % 4 == 1 {
                        if flip { third_m } else { fifth_m }
                    } else if b % 4 == 2 {
                        if flip { fifth_m } else { third_m }
                    } else {
                        let step = if root_m + 2 <= 52 { root_m + 2 } else { root_m - 2 };
                        step
                    };
                    let vel = if b % 2 == 0 { 92 } else { 84 };
                    notes.push(JamNote {
                        onset: pos,
                        duration: Rational::new(9, 10).unwrap(),
                        pitch: pitch_from_midi_flat(m),
                        velocity: vel,
                        voice_index: 0,
                    });
                    prev_midi = m;
                }
            }
        }
    }
    notes
}

/// Generate rhythmic comping hits for one chord span in the selected style,
/// using Barry Harris's alternating 6th-Diminished inversions (step 0 -> passing dim step +1 -> step +2)!
fn build_comping_for_span(
    span: &TimedEvent<Chord>,
    scale: SixthDimScale,
    style: CompingStyle,
    rng: &mut u64,
    bar_idx: usize,
) -> (Vec<JamNote>, Vec<Pitch>, Vec<Pitch>) {
    let mut notes = Vec::new();
    let span_beats = span.duration.to_f64().round() as i64;
    let base_step = ((lcg_next(rng) % 4) as i32) * 2; // Even degree = Tonic 6th chord!

    let (first_lh, first_rh) = build_comp_voicing(&span.value, scale, style, base_step);

    // Build rhythmic hits as (onset_offset_eighths, dur_eighths, step_delta, velocity, chromatic_approach)
    let mut hits: Vec<(i64, i64, i32, u8, bool)> = Vec::new();
    let pattern_pick = (lcg_next(rng) % 3) as usize;

    let mut b = 0_i64;
    while b < span_beats {
        let rem = span_beats - b;
        let off = b * 2;
        if rem >= 4 {
            match style {
                CompingStyle::SwingSyncopated => match pattern_pick {
                    // Charleston: Beat 1 (dotted quarter) + "and" of 2 (passing dim!) + "and" of 4
                    0 => {
                        hits.push((off + 0, 3, 0, 82, false));
                        hits.push((off + 3, 2, 1, 74, false));
                        hits.push((off + 7, 1, 2, 76, false));
                    }
                    // Upbeat bounce: "and" of 1 + Beat 3 (passing dim!) + "and" of 4
                    1 => {
                        hits.push((off + 1, 2, 0, 80, false));
                        hits.push((off + 4, 2, 1, 74, false));
                        hits.push((off + 7, 1, 0, 78, false));
                    }
                    // Sparse conversational Red Garland / Wynton Kelly punch
                    _ => {
                        hits.push((off + 0, 2, 0, 82, false));
                        hits.push((off + 3, 3, 2, 78, false));
                        hits.push((off + 6, 2, 1, 72, false));
                    }
                },
                CompingStyle::FourBeatPulse => {
                    // 1 - 2 - 3 - 4 infectious steady chord pulse climbing through the 6th-dim scale!
                    hits.push((off + 0, 2, 0, 84, false));
                    hits.push((off + 2, 2, 1, 76, false));
                    hits.push((off + 4, 2, 2, 82, false));
                    hits.push((off + 6, 2, 1, 75, false));
                }
                CompingStyle::RootlessFloat => {
                    // Lush floating watercolor voicings with breathing space
                    if pattern_pick == 0 {
                        hits.push((off + 0, 5, 0, 74, false));
                        hits.push((off + 5, 3, 2, 70, false));
                    } else {
                        hits.push((off + 1, 4, 0, 74, false));
                        hits.push((off + 6, 2, 1, 68, false));
                    }
                }
                CompingStyle::BossaClave => {
                    // Authentic 3-2 Bossa Clave rhythm across alternating bars!
                    if (bar_idx + (b as usize / 4)) % 2 == 0 {
                        hits.push((off + 0, 3, 0, 78, false));
                        hits.push((off + 3, 3, 1, 74, false));
                        hits.push((off + 6, 2, 2, 76, false));
                    } else {
                        hits.push((off + 2, 3, 0, 78, false));
                        hits.push((off + 5, 3, 1, 74, false));
                    }
                }
                CompingStyle::BoomBapChops => {
                    // Dusty crate-digging Rhodes chops with half-step chromatic slide approach!
                    hits.push((off + 0, 3, 0, 88, false));
                    hits.push((off + 3, 2, 1, 76, true)); // chromatic slide-in chop!
                    hits.push((off + 5, 3, 2, 82, false));
                }
                CompingStyle::OpenTenthRub => {
                    // Spacious nocturnal open-10th + subtle syncopated halo answer
                    hits.push((off + 0, 5, 0, 78, false));
                    hits.push((off + 5, 3, 1, 70, false));
                }
            }
            b += 4;
        } else {
            // 2-beat harmonic rhythm (e.g., Rhythm Changes / Giant Steps / Turnarounds!)
            match style {
                CompingStyle::FourBeatPulse => {
                    hits.push((off + 0, 2, 0, 84, false));
                    hits.push((off + 2, 2, 1, 76, false));
                }
                CompingStyle::BoomBapChops => {
                    hits.push((off + 0, 3, 0, 86, false));
                    hits.push((off + 3, 1, 1, 74, true));
                }
                _ => {
                    hits.push((off + 0, 3, 0, 80, false));
                    if pattern_pick != 2 {
                        hits.push((off + 3, 1, 1, 72, false));
                    }
                }
            }
            b += 2;
        }
    }

    for (off_8, dur_8, step_d, vel, slide) in hits {
        let onset = span.onset + Rational::new(off_8, 2).unwrap();
        let dur = Rational::new(dur_8, 2).unwrap();
        let (lh, rh) = build_comp_voicing(&span.value, scale, style, base_step + step_d);
        let mut combined: Vec<Pitch> = lh.into_iter().chain(rh).collect();
        if slide {
            // Quick 16th-note chromatic approach underneath the chop (classic Neo-Soul / Barry dim slide!)
            let pre_on = (onset - Rational::new(1, 4).unwrap()).max(span.onset);
            if pre_on < onset {
                for (vi, &p) in combined.iter().enumerate() {
                    notes.push(JamNote {
                        onset: pre_on,
                        duration: Rational::new(1, 4).unwrap(),
                        pitch: transpose_pitch_clean(p, -1),
                        velocity: vel.saturating_sub(18),
                        voice_index: 1 + (vi % 4),
                    });
                }
            }
        }
        combined.sort_by_key(|p| p.semitones());
        for (vi, p) in combined.into_iter().enumerate() {
            notes.push(JamNote {
                onset,
                duration: dur,
                pitch: p,
                velocity: vel,
                voice_index: 1 + (vi % 4),
            });
        }
    }

    (notes, first_lh, first_rh)
}

/// Generate a complete, bar-exact, freshly improvised Barry Harris chorus (or 8-pad Sampler Chop!).
pub fn generate_jam_chorus(req: &JamRequest) -> Result<JamChorus, BarryError> {
    let std: JazzStandard = lookup_standard(&req.song_slug)
        .or_else(|| builtin_standards().into_iter().next())
        .ok_or_else(|| BarryError::InvalidHalfStepRule("no built-in standards".into()))?;

    let shift_iv = transpose_interval(req.transpose_semitones);
    let transposed_events: Vec<TimedEvent<Chord>> = std
        .progression
        .events()
        .iter()
        .map(|ev| TimedEvent::new(ev.onset, ev.duration, ev.value.transpose(shift_iv)))
        .collect();
    let progression = Timeline::from_events(transposed_events);
    let start_pitch = transpose_pitch_clean(std.start_solo_pitch, req.transpose_semitones);

    let total_beats = progression.total_duration().to_f64();
    let total_bars = (total_beats / 4.0).ceil() as usize;

    // Style-aware natural tempo unless overridden
    let natural_bpm = match req.comp_style {
        CompingStyle::BoomBapChops => std.default_bpm.clamp(84.0, 96.0),
        CompingStyle::OpenTenthRub => (std.default_bpm * 0.68).clamp(78.0, 112.0),
        CompingStyle::BossaClave => std.default_bpm.clamp(124.0, 142.0),
        CompingStyle::RootlessFloat => (std.default_bpm * 0.86).clamp(108.0, 150.0),
        _ => std.default_bpm,
    };
    let bpm = req.bpm_override.unwrap_or(natural_bpm).clamp(60.0, 260.0);
    let swing_ratio = req.comp_style.default_swing();

    let mut rng = req
        .seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((req.chorus_index as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        ^ 0xD1B5_4A32_D192_ED03;

    // 1. Lead-sheet progression metadata
    let mut progression_bars = Vec::new();
    for ev in progression.events() {
        let sc = primary_scale(&ev.value);
        progression_bars.push(ProgressionBarInfo {
            bar_index: (ev.onset.to_f64() / 4.0).floor() as usize,
            start_beat: ev.onset.to_f64(),
            duration_beats: ev.duration.to_f64(),
            chord_symbol: ev.value.format(SymbolStyle::Ascii),
            scale_name: format!("{} {}", sc.tonic, sc.kind.name()),
        });
    }

    // 2. Bassline
    let mut all_notes: Vec<JamNote> = Vec::new();
    if req.bass_enabled {
        all_notes.extend(build_bassline(&progression, req.comp_style, &mut rng));
    }

    // 3. Rhythmic Comping across every chord span
    let mut span_voicings: Vec<(Vec<Pitch>, Vec<Pitch>)> = Vec::new();
    for ev in progression.events() {
        let sc = primary_scale(&ev.value);
        let bar_idx = (ev.onset.to_f64() / 4.0).floor() as usize;
        let (comp_notes, lh, rh) =
            build_comping_for_span(ev, sc, req.comp_style, &mut rng, bar_idx);
        span_voicings.push((lh, rh));
        if req.comp_enabled {
            all_notes.extend(comp_notes);
        }
    }

    // 4. Improvised Solo / Locked-Hands / Trading 4s (freshly seeded every chorus!)
    let solo_seed = req.seed.wrapping_add(req.chorus_index as u64 * 37 + 11);
    let need_solo_notes = req.solo_enabled
        && matches!(
            req.solo_mode,
            SoloMode::BebopSolo
                | SoloMode::LockedHands
                | SoloMode::TradingFours
                | SoloMode::SamplerChop
        );
    let mut solo_notes_for_cues: Vec<(f64, Pitch)> = Vec::new();

    if need_solo_notes {
        if let Ok(line) = generate_phrased_bebop_line(&progression, Meter::COMMON, start_pitch, solo_seed) {
            match req.solo_mode {
                SoloMode::LockedHands => {
                    let blocks = harmonize_line_locked_hands(&line, &progression);
                    for ev in blocks.events() {
                        let ps = ev.value.pitches();
                        if let Some(&top) = ps.last() {
                            solo_notes_for_cues.push((ev.onset.to_f64(), top));
                        }
                        for (vi, &p) in ps.iter().enumerate() {
                            all_notes.push(JamNote {
                                onset: ev.onset,
                                duration: ev.duration,
                                pitch: p,
                                velocity: if vi + 1 == ps.len() { 104 } else { 80 },
                                voice_index: if vi + 1 == ps.len() { 5 } else { 1 + (vi % 4) },
                            });
                        }
                    }
                }
                SoloMode::TradingFours => {
                    // Bars 0..4: Solo! Bars 4..8: Exposed Comping/Rhythm! Bars 8..12: Solo!
                    for ev in line.timeline.events() {
                        let bar = (ev.onset.to_f64() / 4.0).floor() as usize;
                        if (bar / 4) % 2 == 0 {
                            solo_notes_for_cues.push((ev.onset.to_f64(), ev.value.pitch));
                            all_notes.push(JamNote {
                                onset: ev.onset,
                                duration: ev.duration,
                                pitch: ev.value.pitch,
                                velocity: if ev.onset.to_f64().fract().abs() < 0.01 { 104 } else { 90 },
                                voice_index: 5,
                            });
                        }
                    }
                }
                SoloMode::BebopSolo | SoloMode::SamplerChop => {
                    for ev in line.timeline.events() {
                        solo_notes_for_cues.push((ev.onset.to_f64(), ev.value.pitch));
                        all_notes.push(JamNote {
                            onset: ev.onset,
                            duration: ev.duration,
                            pitch: ev.value.pitch,
                            velocity: if ev.onset.to_f64().fract().abs() < 0.01 { 104 } else { 90 },
                            voice_index: 5,
                        });
                    }
                }
                SoloMode::CompOnly => {}
            }
        }
    }

    // 5. Build 8-Pad Crate-Digging Sampler Slices (ALWAYS available for instant pad audition,
    //    and actively re-sequenced when `SoloMode::SamplerChop` is chosen!)
    let pad_beats = (total_beats / 8.0).max(2.0);
    let pad_beats_q = (pad_beats * 2.0).round() / 2.0; // snap to half-beat grid
    let mut sampler_pads: Vec<SamplerPadInfo> = Vec::with_capacity(8);

    for pad_i in 0..8_usize {
        let p_start = pad_i as f64 * pad_beats_q;
        let p_end = p_start + pad_beats_q;
        let matching_bar = progression_bars
            .iter()
            .find(|b| p_start >= b.start_beat - 0.01 && p_start < b.start_beat + b.duration_beats - 0.01)
            .or_else(|| progression_bars.first());

        let mut pad_notes = Vec::new();
        for n in &all_notes {
            let on_f = n.onset.to_f64();
            if on_f >= p_start - 0.01 && on_f < p_end - 0.01 {
                let rel_beats = (on_f - p_start).max(0.0);
                let rel_8 = (rel_beats * 4.0).round() as i64;
                let max_rem_beats = (p_end - on_f).max(0.25);
                let clipped_dur_beats = n.duration.to_f64().min(max_rem_beats);
                let dur_4 = (clipped_dur_beats * 4.0).round().max(1.0) as i64;
                pad_notes.push(JamNote {
                    onset: Rational::new(rel_8, 4).unwrap(),
                    duration: Rational::new(dur_4, 4).unwrap(),
                    pitch: n.pitch,
                    velocity: n.velocity,
                    voice_index: n.voice_index,
                });
            }
        }
        sampler_pads.push(SamplerPadInfo {
            pad_index: pad_i as u8,
            chord_symbol: matching_bar
                .map(|b| b.chord_symbol.clone())
                .unwrap_or_else(|| "C6".into()),
            scale_name: matching_bar
                .map(|b| b.scale_name.clone())
                .unwrap_or_else(|| "C major_6th_diminished".into()),
            label: format!(
                "PAD {} · {}",
                pad_i + 1,
                matching_bar.map(|b| b.chord_symbol.as_str()).unwrap_or("Chop")
            ),
            notes: pad_notes,
            duration_beats: pad_beats_q,
        });
    }

    // 6. If `SoloMode::SamplerChop`, replace the linear timeline with an infectious 8-step
    //    crate-digging MPC flip sequence (with subtle tape-transpose on the turnaround chop!)
    let mut pad_sequence: Vec<u8> = Vec::new();
    let mut cues: Vec<JamCue> = Vec::new();

    if req.solo_mode == SoloMode::SamplerChop {
        let patterns: [[u8; 8]; 5] = [
            [0, 1, 0, 3, 4, 5, 2, 7],
            [0, 0, 2, 1, 4, 4, 6, 5],
            [2, 3, 0, 1, 6, 7, 4, 5],
            [0, 2, 1, 3, 4, 6, 5, 7],
            [0, 1, 2, 0, 4, 5, 6, 3],
        ];
        let pat = patterns[(lcg_next(&mut rng) as usize) % patterns.len()];
        pad_sequence = pat.to_vec();

        let mut chopped_notes: Vec<JamNote> = Vec::new();
        let final_total_beats = pad_beats_q * 8.0;

        for (step_idx, &pad_id) in pat.iter().enumerate() {
            let slot_start_beats = step_idx as f64 * pad_beats_q;
            let slot_start_rat = Rational::new((slot_start_beats * 4.0).round() as i64, 4).unwrap();
            let pad = &sampler_pads[pad_id as usize];
            // Subtle Dilla-style +2 semitone tape flip on the final turnaround chop (step 7) half the time!
            let tape_shift: i8 = if step_idx == 7 && (req.seed % 2 == 1) { 2 } else { 0 };

            let mut lh_p = Vec::new();
            let mut rh_p = Vec::new();
            let mut solo_p = Vec::new();

            for n in &pad.notes {
                let p = transpose_pitch_clean(n.pitch, tape_shift);
                if n.voice_index == 0 {
                    if lh_p.len() < 2 {
                        lh_p.push(p.to_string());
                    }
                } else if n.voice_index == 5 {
                    if solo_p.len() < 4 {
                        solo_p.push(p.to_string());
                    }
                } else if rh_p.len() < 4 {
                    rh_p.push(p.to_string());
                }
                chopped_notes.push(JamNote {
                    onset: slot_start_rat + n.onset,
                    duration: n.duration,
                    pitch: p,
                    velocity: n.velocity,
                    voice_index: n.voice_index,
                });
            }

            cues.push(JamCue {
                start_beat: slot_start_beats,
                end_beat: slot_start_beats + pad_beats_q,
                bar_index: (slot_start_beats / 4.0).floor() as usize,
                chord_symbol: if tape_shift != 0 {
                    format!("{} (+{}st Flip)", pad.chord_symbol, tape_shift)
                } else {
                    pad.chord_symbol.clone()
                },
                scale_name: pad.scale_name.clone(),
                role_label: format!("MPC Flip · PAD {}", pad_id + 1),
                lh_pitches: lh_p,
                rh_pitches: rh_p,
                solo_pitches: solo_p,
                pad_index: Some(pad_id),
            });
        }

        chopped_notes.sort_by(|a, b| a.onset.cmp(&b.onset));
        return Ok(JamChorus {
            song_slug: std.slug,
            song_title: std.title,
            key_label: key_name_transposed(&std.key_name, req.transpose_semitones),
            comp_style: req.comp_style,
            solo_mode: req.solo_mode,
            chorus_index: req.chorus_index,
            seed: req.seed,
            bpm: req.bpm_override.unwrap_or(bpm.clamp(84.0, 108.0)),
            swing_ratio: 0.60,
            groove_name: "boombap".into(),
            total_beats: final_total_beats,
            total_bars: (final_total_beats / 4.0).ceil() as usize,
            notes: chopped_notes,
            cues,
            progression_bars,
            sampler_pads,
            pad_sequence,
        });
    }

    // Standard linear chorus cues (one cue per chord span, enriched with live solo pitches!)
    for (idx, ev) in progression.events().iter().enumerate() {
        let start_b = ev.onset.to_f64();
        let end_b = ev.end().to_f64();
        let bar_idx = (start_b / 4.0).floor() as usize;
        let sc = primary_scale(&ev.value);
        let (lh, rh) = &span_voicings[idx];
        let solo_p: Vec<String> = solo_notes_for_cues
            .iter()
            .filter(|(t, _)| *t >= start_b - 0.01 && *t < end_b - 0.01)
            .map(|(_, p)| p.to_string())
            .take(5)
            .collect();

        let role = match req.solo_mode {
            SoloMode::TradingFours => {
                if (bar_idx / 4) % 2 == 0 {
                    "Trading 4s · Soloist"
                } else {
                    "Trading 4s · Rhythm Comp"
                }
            }
            SoloMode::CompOnly => "Comping Only",
            SoloMode::LockedHands => "Locked-Hands Solo",
            SoloMode::BebopSolo => "Bebop Solo + Comp",
            SoloMode::SamplerChop => "Sampler Chop",
        };

        cues.push(JamCue {
            start_beat: start_b,
            end_beat: end_b,
            bar_index: bar_idx,
            chord_symbol: ev.value.format(SymbolStyle::Ascii),
            scale_name: format!("{} {}", sc.tonic, sc.kind.name()),
            role_label: role.into(),
            lh_pitches: lh.iter().map(|p| p.to_string()).collect(),
            rh_pitches: rh.iter().map(|p| p.to_string()).collect(),
            solo_pitches: solo_p,
            pad_index: None,
        });
    }

    all_notes.sort_by(|a, b| a.onset.cmp(&b.onset));

    Ok(JamChorus {
        song_slug: std.slug,
        song_title: std.title,
        key_label: key_name_transposed(&std.key_name, req.transpose_semitones),
        comp_style: req.comp_style,
        solo_mode: req.solo_mode,
        chorus_index: req.chorus_index,
        seed: req.seed,
        bpm,
        swing_ratio,
        groove_name: req.comp_style.default_groove_name().into(),
        total_beats,
        total_bars,
        notes: all_notes,
        cues,
        progression_bars,
        sampler_pads,
        pad_sequence,
    })
}
