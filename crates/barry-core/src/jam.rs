//! Continuous Multi-Song Comping, Conversational Soloing & Crate-Digging Sampler Engine.
//!
//! Generates bar-exact, voice-led, musically breathing choruses across all 10 built-in jazz
//! standards, 6 authentic comping styles, 5 solo/sampler modes (including an 8-pad MPC-style
//! crate-digging Sampler Chop mode), and all 12 keys — ready for gapless continuous playback.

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
            Self::BebopSolo => "Singing Jazz Solo + Comp",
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
    /// `0` = Walking/Groove Bass, `1..=4` = Comping Voices, `5` = Singing Lead / Solo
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

fn fold_into_register(pitches: &[Pitch], low: i32, high: i32) -> Vec<Pitch> {
    let mut out: Vec<Pitch> = pitches
        .iter()
        .map(|&p| {
            let mut m = p.semitones() as i32;
            while m < low {
                m += 12;
            }
            while m > high {
                m -= 12;
            }
            pitch_from_midi_flat(m)
        })
        .collect();
    out.sort_by_key(|p| p.semitones());
    out.dedup_by_key(|p| p.semitones());
    out
}

fn avg_midi(pitches: &[Pitch]) -> f64 {
    if pitches.is_empty() {
        return 58.0;
    }
    pitches.iter().map(|p| p.semitones() as f64).sum::<f64>() / pitches.len() as f64
}

/// Build an idiomatic, voice-led jazz comping voicing tucked warmly in the golden comping pocket
/// so it supports a soloist without muddying the melody register.
fn build_comp_voicing(
    chord: &Chord,
    scale: SixthDimScale,
    style: CompingStyle,
    step_offset: i32,
    has_solo: bool,
) -> (Vec<Pitch>, Vec<Pitch>) {
    let root_pc = chord.root.chroma() as i32;
    let base_midi = 48 + root_pc; // C3..B3
    // Keep comping right under the soloist (`E3..F4`) when soloing; open up slightly when CompOnly!
    let (lo, hi) = if has_solo { (51, 66) } else { (50, 70) };

    match style {
        CompingStyle::RootlessFloat => {
            let v = scale.chord_at(step_offset, SpreadKind::Drop2, 3);
            let pitches = fold_into_register(v.pitches(), lo, hi);
            let split = (pitches.len() / 2).max(1).min(pitches.len());
            (pitches[..split].to_vec(), pitches[split..].to_vec())
        }
        CompingStyle::OpenTenthRub => {
            // Warm open 10th/7th LH + gentle upper shimmer RH
            let root_m = if base_midi > 52 { base_midi - 12 } else { base_midi }; // C2..E3
            let guide_pcs: Vec<i32> = chord.guide_tones().iter().map(|g| g.chroma() as i32).collect();
            let third_pc = guide_pcs.first().copied().unwrap_or((root_pc + 4) % 12);
            let seventh_pc = guide_pcs.get(1).copied().unwrap_or((root_pc + 10) % 12);
            let mut tenth_m = root_m + ((third_pc - (root_m % 12)).rem_euclid(12)) + 12;
            if tenth_m - root_m > 17 {
                tenth_m -= 12;
            }
            let lh = vec![pitch_from_midi_flat(root_m), pitch_from_midi_flat(tenth_m)];

            let v = scale.chord_at(step_offset, SpreadKind::Close, 4);
            let mut rh: Vec<Pitch> = fold_into_register(v.pitches(), 58, 70).into_iter().take(2).collect();
            let mut sev_m = 60 + seventh_pc;
            while sev_m > 69 {
                sev_m -= 12;
            }
            rh.push(pitch_from_midi_flat(sev_m));
            rh.sort_by_key(|p| p.semitones());
            rh.dedup_by_key(|p| p.semitones());
            (lh, rh)
        }
        CompingStyle::FourBeatPulse => {
            let root_m = if base_midi > 53 { base_midi - 12 } else { base_midi };
            let fifth_m = root_m + 7;
            let lh = vec![pitch_from_midi_flat(root_m), pitch_from_midi_flat(fifth_m)];
            let v = scale.chord_at(step_offset, SpreadKind::Close, 3);
            let rh = fold_into_register(v.pitches(), 55, 68);
            (lh, rh)
        }
        CompingStyle::BoomBapChops => {
            // Lush Neo-Soul / Dusty Rhodes Drop-2 + warm 9th color tone
            let v = scale.chord_at(step_offset, SpreadKind::Drop2, 3);
            let mut all = fold_into_register(v.pitches(), 50, 68);
            let mut ninth_m = 60 + ((root_pc + 2) % 12);
            if ninth_m < 64 {
                ninth_m += 12;
            }
            if ninth_m <= 74 {
                all.push(pitch_from_midi_flat(ninth_m));
            }
            all.sort_by_key(|p| p.semitones());
            all.dedup_by_key(|p| p.semitones());
            let split = (all.len() / 2).max(1).min(all.len());
            (all[..split].to_vec(), all[split..].to_vec())
        }
        CompingStyle::BossaClave | CompingStyle::SwingSyncopated => {
            let v = scale.chord_at(step_offset, SpreadKind::Drop2, 3);
            let pitches = fold_into_register(v.pitches(), lo, hi);
            let split = (pitches.len() / 2).max(1).min(pitches.len());
            (pitches[..split].to_vec(), pitches[split..].to_vec())
        }
    }
}

/// Choose the smoothest Barry 6th-Diminished tonic inversion (step 0, 2, 4, or 6)
/// closest in pitch center to the previous chord — eliminating jarring random jumps!
fn choose_smooth_step(
    chord: &Chord,
    scale: SixthDimScale,
    style: CompingStyle,
    prev_center: f64,
    has_solo: bool,
) -> (i32, f64) {
    let mut best_step = 0;
    let mut best_dist = f64::MAX;
    let mut best_center = prev_center;

    for cand in [0, 2, 4, 6] {
        let (lh, rh) = build_comp_voicing(chord, scale, style, cand, has_solo);
        let all: Vec<Pitch> = lh.into_iter().chain(rh).collect();
        let center = avg_midi(&all);
        let dist = (center - prev_center).abs();
        if dist < best_dist {
            best_dist = dist;
            best_step = cand;
            best_center = center;
        }
    }
    (best_step, best_center)
}

/// Generate a warm, pocket-locked walking / bossa / boom-bap upright bassline (`voice_index = 0`).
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

        // Keep acoustic upright bass warm and clear in E1..G3 (34..52)
        let mut root_m = 36 + root_pc;
        if (root_m - prev_midi).abs() > 7 && root_m + 12 <= 51 {
            root_m += 12;
        }
        if root_m > 51 {
            root_m -= 12;
        }
        let mut next_root_m = 36 + next_root_pc;
        if (next_root_m - root_m).abs() > 7 && next_root_m + 12 <= 51 {
            next_root_m += 12;
        }
        let approach_m = if next_root_m > root_m {
            next_root_m - 1
        } else {
            next_root_m + 1
        };
        let fifth_m = if root_m + 7 <= 52 { root_m + 7 } else { root_m - 5 };
        let third_pc = chord
            .guide_tones()
            .first()
            .map(|g| g.chroma() as i32)
            .unwrap_or((root_pc + 4) % 12);
        let mut third_m = 36 + third_pc;
        if (third_m - root_m).abs() > 6 && third_m + 12 <= 52 {
            third_m += 12;
        }

        let span_beats = span.duration.to_f64().round() as i64;
        match style {
            CompingStyle::BossaClave => {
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
                let mut b = 0_i64;
                while b < span_beats {
                    let rem = span_beats - b;
                    let base_on = span.onset + Rational::from_int(b);
                    if rem >= 4 {
                        notes.push(JamNote {
                            onset: base_on,
                            duration: Rational::new(3, 2).unwrap(),
                            pitch: pitch_from_midi_flat(root_m),
                            velocity: 96,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(3, 2).unwrap(),
                            duration: Rational::from_int(1),
                            pitch: pitch_from_midi_flat(fifth_m),
                            velocity: 82,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(5, 2).unwrap(),
                            duration: Rational::from_int(1),
                            pitch: pitch_from_midi_flat(third_m),
                            velocity: 84,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(7, 2).unwrap(),
                            duration: Rational::new(1, 2).unwrap(),
                            pitch: pitch_from_midi_flat(approach_m),
                            velocity: 76,
                            voice_index: 0,
                        });
                        b += 4;
                    } else {
                        notes.push(JamNote {
                            onset: base_on,
                            duration: Rational::new(3, 2).unwrap(),
                            pitch: pitch_from_midi_flat(root_m),
                            velocity: 94,
                            voice_index: 0,
                        });
                        notes.push(JamNote {
                            onset: base_on + Rational::new(3, 2).unwrap(),
                            duration: Rational::new(1, 2).unwrap(),
                            pitch: pitch_from_midi_flat(approach_m),
                            velocity: 78,
                            voice_index: 0,
                        });
                        b += 2;
                    }
                }
            }
            CompingStyle::OpenTenthRub => {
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
                        velocity: 84,
                        voice_index: 0,
                    });
                    b += 2;
                }
            }
            _ => {
                // Classic 4-to-the-bar swinging walking upright bass with legato quarter-note pulse!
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
                    } else if root_m + 2 <= 51 {
                        root_m + 2
                    } else {
                        root_m - 2
                    };
                    let vel = if b % 2 == 0 { 92 } else { 84 };
                    notes.push(JamNote {
                        onset: pos,
                        duration: Rational::new(95, 100).unwrap(),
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

/// Generate breathing, voice-led comping for one chord span — leaving real musical space!
fn build_comping_for_span(
    span: &TimedEvent<Chord>,
    scale: SixthDimScale,
    style: CompingStyle,
    base_step: i32,
    rng: &mut u64,
    bar_idx: usize,
    has_solo: bool,
) -> (Vec<JamNote>, Vec<Pitch>, Vec<Pitch>) {
    let mut notes = Vec::new();
    let span_beats = span.duration.to_f64().round() as i64;
    let (first_lh, first_rh) = build_comp_voicing(&span.value, scale, style, base_step, has_solo);

    // Subtle supportive comping velocity so piano/Rhodes stays velvety under the soloist!
    let v_hi: u8 = if has_solo { 70 } else { 82 };
    let v_lo: u8 = if has_solo { 58 } else { 70 };

    // (onset_offset_eighths, dur_eighths, step_delta, velocity, chromatic_slide)
    let mut hits: Vec<(i64, i64, i32, u8, bool)> = Vec::new();
    let pattern_pick = (lcg_next(rng) % 4) as usize;

    let mut b = 0_i64;
    while b < span_beats {
        let rem = span_beats - b;
        let off = b * 2;
        if rem >= 4 {
            match style {
                CompingStyle::SwingSyncopated => match pattern_pick {
                    // Classic Charleston: Beat 1 + "and" of 2, then BREATHE on beats 3-4!
                    0 => {
                        hits.push((off + 0, 3, 0, v_hi, false));
                        hits.push((off + 3, 2, 1, v_lo, false));
                    }
                    // Smooth upbeat conversation: "and" of 1 + "and" of 4 push!
                    1 => {
                        hits.push((off + 1, 3, 0, v_hi, false));
                        hits.push((off + 7, 1, 1, v_lo, false));
                    }
                    // Wynton Kelly pocket: Beat 1 (held) + crisp passing dim on Beat 3
                    2 => {
                        hits.push((off + 0, 4, 0, v_hi, false));
                        hits.push((off + 4, 2, 1, v_lo, false));
                    }
                    // Airy jazz space: single warm chord on "and" of 2!
                    _ => {
                        hits.push((off + 3, 4, 0, v_hi, false));
                    }
                },
                CompingStyle::FourBeatPulse => {
                    // Bouncy 1-2-3-4 left-hand pulse climbing gently through 6th-diminished!
                    hits.push((off + 0, 2, 0, v_hi, false));
                    hits.push((off + 2, 2, 1, v_lo, false));
                    hits.push((off + 4, 2, 2, v_hi.saturating_sub(2), false));
                    hits.push((off + 6, 2, 1, v_lo, false));
                }
                CompingStyle::RootlessFloat => {
                    // Velvety watercolor chords with generous sustain & space
                    if pattern_pick % 2 == 0 {
                        hits.push((off + 0, 6, 0, v_hi.saturating_sub(4), false));
                    } else {
                        hits.push((off + 0, 4, 0, v_hi.saturating_sub(4), false));
                        hits.push((off + 5, 3, 2, v_lo, false));
                    }
                }
                CompingStyle::BossaClave => {
                    // Silky 3-2 Bossa Clave rhythm
                    if (bar_idx + (b as usize / 4)) % 2 == 0 {
                        hits.push((off + 0, 3, 0, v_hi, false));
                        hits.push((off + 3, 3, 1, v_lo, false));
                        hits.push((off + 6, 2, 0, v_lo, false));
                    } else {
                        hits.push((off + 2, 3, 0, v_hi, false));
                        hits.push((off + 5, 3, 1, v_lo, false));
                    }
                }
                CompingStyle::BoomBapChops => {
                    // Lush Neo-Soul / Dusty Rhodes chords with half-step chromatic slide-in!
                    hits.push((off + 0, 4, 0, v_hi + 8, false));
                    hits.push((off + 5, 3, 2, v_hi, true));
                }
                CompingStyle::OpenTenthRub => {
                    // Spacious nocturnal open-10th + delicate shimmer answer
                    hits.push((off + 0, 6, 0, v_hi, false));
                    if pattern_pick % 2 == 0 {
                        hits.push((off + 6, 2, 1, v_lo, false));
                    }
                }
            }
            b += 4;
        } else {
            // 2-beat harmonic rhythm (Rhythm Changes, Giant Steps, Turnarounds!)
            match style {
                CompingStyle::FourBeatPulse => {
                    hits.push((off + 0, 2, 0, v_hi, false));
                    hits.push((off + 2, 2, 1, v_lo, false));
                }
                CompingStyle::BoomBapChops => {
                    hits.push((off + 0, 4, 0, v_hi + 6, bar_idx % 2 == 1));
                }
                _ => {
                    hits.push((off + 0, 3, 0, v_hi, false));
                }
            }
            b += 2;
        }
    }

    for (off_8, dur_8, step_d, vel, slide) in hits {
        let onset = span.onset + Rational::new(off_8, 2).unwrap();
        let dur = Rational::new(dur_8, 2).unwrap();
        let (lh, rh) = build_comp_voicing(&span.value, scale, style, base_step + step_d, has_solo);
        let mut combined: Vec<Pitch> = lh.into_iter().chain(rh).collect();
        if slide {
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

/// Shape a Barry Harris bebop line into conversational, singing 2-bar call-and-response jazz phrases
/// with genuine breathing rests, sustained target chord tones, expressive velocity arches, and blues grace scoops!
fn shape_singing_solo(
    raw_events: &[TimedEvent<crate::melody::AnnotatedPitch>],
    rng: &mut u64,
    allow_grace_scoops: bool,
) -> (Vec<JamNote>, Vec<(f64, Pitch)>) {
    let mut notes = Vec::new();
    let mut cue_notes = Vec::new();

    // Group into 8-beat (2-bar) conversational windows so every phrase breathes cleanly!
    let mut idx = 0;
    while idx < raw_events.len() {
        let ev = &raw_events[idx];
        let beat = ev.onset.to_f64();
        let in_two_bar = beat.rem_euclid(8.0);
        let phrase_idx = (beat / 8.0).floor() as usize;

        // Every 2-bar phrase: play smoothly across beats 0..5.5, sustain the landing note at ~5.5,
        // and BREATHE (silence!) during beats 6.0..7.5 so the listener hears real phrasing!
        // Alternate phrase lengths slightly (5.0 vs 6.0 beats) for human asymmetry!
        let breath_start = if phrase_idx % 2 == 0 { 5.0 } else { 6.0 };
        if in_two_bar > breath_start && in_two_bar < 7.5 {
            idx += 1;
            continue;
        }

        // Keep singing lead squarely above the comping pocket (`G4..E6`, MIDI 67..86)
        let mut m = ev.value.pitch.semitones() as i32;
        while m < 65 {
            m += 12;
        }
        while m > 86 {
            m -= 12;
        }
        let pitch = pitch_from_midi_flat(m);

        // Check if this is the landing note right before a breathing rest
        let is_phrase_landing = in_two_bar >= breath_start - 0.5 && in_two_bar <= breath_start;
        let dur = if is_phrase_landing {
            // Sing and hold the landing tone warmly!
            Rational::new(3, 2).unwrap()
        } else if ev.duration == Rational::new(1, 2).unwrap() {
            // Natural swing legato eighth
            Rational::new(9, 20).unwrap()
        } else {
            ev.duration
        };

        // Expressive phrase dynamic arch: gentle bloom in middle, warm taper at phrase end
        let arch = ((in_two_bar / breath_start.max(1.0)) * std::f64::consts::PI).sin().max(0.0);
        let is_downbeat = beat.fract().abs() < 0.02;
        let base_vel = 86.0 + 18.0 * arch + if is_downbeat { 6.0 } else { -4.0 };
        let vel = base_vel.round().clamp(76.0, 114.0) as u8;

        // Tasteful 32nd-note chromatic/blues grace scoop into ~20% of downbeat targets!
        if allow_grace_scoops && is_downbeat && (lcg_next(rng) % 5 == 0) && beat >= 0.25 {
            notes.push(JamNote {
                onset: ev.onset - Rational::new(1, 8).unwrap(),
                duration: Rational::new(1, 8).unwrap(),
                pitch: pitch_from_midi_flat(m - 1),
                velocity: vel.saturating_sub(18),
                voice_index: 5,
            });
        }

        cue_notes.push((beat, pitch));
        notes.push(JamNote {
            onset: ev.onset,
            duration: dur,
            pitch,
            velocity: vel,
            voice_index: 5,
        });
        idx += 1;
    }

    (notes, cue_notes)
}

/// Build 8 intentional, ultra-listenable crate-digging MPC sampler pads from the song's harmony:
/// each pad is a lush 2-beat/4-beat Rhodes 6th-diminished chord stab + deep pocket bass + singing top hook!
fn build_crate_dig_pads(
    progression: &Timeline<Chord>,
    progression_bars: &[ProgressionBarInfo],
    total_beats: f64,
    rng: &mut u64,
) -> Vec<SamplerPadInfo> {
    let pad_beats = ((total_beats / 8.0).max(2.0) * 2.0).round() / 2.0;
    let mut pads = Vec::with_capacity(8);
    let mut prev_center = 58.0;

    for pad_i in 0..8_usize {
        let p_start = pad_i as f64 * pad_beats;
        let span = progression
            .events()
            .iter()
            .find(|e| p_start >= e.onset.to_f64() - 0.01 && p_start < e.end().to_f64() - 0.01)
            .or_else(|| progression.events().first())
            .unwrap();
        let chord = &span.value;
        let scale = primary_scale(chord);
        let (step, center) = choose_smooth_step(chord, scale, CompingStyle::BoomBapChops, prev_center, false);
        prev_center = center;

        let mut pad_notes = Vec::new();
        let root_pc = chord.root.chroma() as i32;
        let bass_m = if 36 + root_pc > 49 { 24 + root_pc } else { 36 + root_pc };
        let fifth_m = bass_m + 7;

        // 1. Deep pocket bass hit on beat 0 + subtle syncopated pickup
        pad_notes.push(JamNote {
            onset: Rational::ZERO,
            duration: Rational::new(3, 2).unwrap(),
            pitch: pitch_from_midi_flat(bass_m),
            velocity: 98,
            voice_index: 0,
        });
        if pad_beats >= 2.0 {
            pad_notes.push(JamNote {
                onset: Rational::new(3, 2).unwrap(),
                duration: Rational::new(1, 2).unwrap(),
                pitch: pitch_from_midi_flat(fifth_m.min(52)),
                velocity: 80,
                voice_index: 0,
            });
        }

        // 2. Lush 5-note Rhodes 6th-diminished/9th chord stab (with chromatic slide on alternating pads!)
        let (lh, rh) = build_comp_voicing(chord, scale, CompingStyle::BoomBapChops, step, false);
        let chord_pitches: Vec<Pitch> = lh.into_iter().chain(rh).collect();
        let chord_dur = Rational::new((pad_beats * 3.0).round().max(3.0) as i64, 4).unwrap();
        for (vi, &p) in chord_pitches.iter().enumerate() {
            pad_notes.push(JamNote {
                onset: Rational::ZERO,
                duration: chord_dur,
                pitch: p,
                velocity: 84,
                voice_index: 1 + (vi % 4),
            });
        }

        // 3. Singing 2-note top jazz-record melody hook from the Barry 6th-diminished scale!
        let hook_deg = ((pad_i as i32 * 2) + (lcg_next(rng) % 3) as i32 * 2) % 8;
        let top1 = scale.pitch_at_step(hook_deg, 5);
        let top2 = scale.pitch_at_step(hook_deg + 2, 5);
        let mut m1 = top1.semitones() as i32;
        while m1 < 69 { m1 += 12; }
        while m1 > 81 { m1 -= 12; }
        let mut m2 = top2.semitones() as i32;
        while m2 < 69 { m2 += 12; }
        while m2 > 83 { m2 -= 12; }

        // Optional graceful lower-neighbor scoop into hook note 1
        pad_notes.push(JamNote {
            onset: Rational::ZERO,
            duration: Rational::new(1, 1).unwrap(),
            pitch: pitch_from_midi_flat(m1),
            velocity: 98,
            voice_index: 5,
        });
        if pad_beats >= 2.0 {
            pad_notes.push(JamNote {
                onset: Rational::new(1, 1).unwrap(),
                duration: Rational::new(3, 4).unwrap(),
                pitch: pitch_from_midi_flat(m2),
                velocity: 90,
                voice_index: 5,
            });
        }

        let bar_meta = progression_bars
            .iter()
            .find(|b| p_start >= b.start_beat - 0.01 && p_start < b.start_beat + b.duration_beats - 0.01)
            .or_else(|| progression_bars.first());

        pads.push(SamplerPadInfo {
            pad_index: pad_i as u8,
            chord_symbol: bar_meta
                .map(|b| b.chord_symbol.clone())
                .unwrap_or_else(|| chord.format(SymbolStyle::Ascii)),
            scale_name: format!("{} {}", scale.tonic, scale.kind.name()),
            label: format!(
                "PAD {} · {}",
                pad_i + 1,
                bar_meta.map(|b| b.chord_symbol.as_str()).unwrap_or("Chop")
            ),
            notes: pad_notes,
            duration_beats: pad_beats,
        });
    }
    pads
}

/// Generate a complete, bar-exact, voice-led, musically breathing Barry Harris chorus (or 8-pad Sampler Chop!).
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

    // Style-aware natural groove tempo (relaxed & musical — never frantically rushed!)
    let natural_bpm = match req.comp_style {
        CompingStyle::BoomBapChops => std.default_bpm.clamp(84.0, 94.0),
        CompingStyle::OpenTenthRub => (std.default_bpm * 0.64).clamp(76.0, 108.0),
        CompingStyle::BossaClave => std.default_bpm.clamp(120.0, 136.0),
        CompingStyle::RootlessFloat => (std.default_bpm * 0.80).clamp(104.0, 140.0),
        _ => std.default_bpm.min(186.0),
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

    // 2. Always build the 8 bespoke crate-digging MPC sampler pads for instant tap audition & chop flips!
    let sampler_pads = build_crate_dig_pads(&progression, &progression_bars, total_beats, &mut rng);

    // 3. If `SoloMode::SamplerChop`, sequence those 8 lush pads into an infectious crate-digging flip!
    if req.solo_mode == SoloMode::SamplerChop {
        let patterns: [[u8; 8]; 5] = [
            [0, 0, 2, 1, 4, 4, 6, 5],
            [0, 1, 0, 3, 4, 5, 2, 7],
            [2, 3, 0, 1, 6, 7, 4, 5],
            [0, 2, 1, 3, 4, 6, 5, 7],
            [0, 1, 2, 0, 4, 5, 6, 3],
        ];
        let pat = patterns[(lcg_next(&mut rng) as usize) % patterns.len()];
        let pad_sequence = pat.to_vec();
        let pad_beats_q = sampler_pads[0].duration_beats;
        let final_total_beats = pad_beats_q * 8.0;

        let mut chopped_notes: Vec<JamNote> = Vec::new();
        let mut cues: Vec<JamCue> = Vec::new();

        for (step_idx, &pad_id) in pat.iter().enumerate() {
            let slot_start_beats = step_idx as f64 * pad_beats_q;
            let slot_start_rat = Rational::new((slot_start_beats * 4.0).round() as i64, 4).unwrap();
            let pad = &sampler_pads[pad_id as usize];
            // Subtle Dilla-style +2 semitone tape flip on the final turnaround chop half the time
            let tape_shift: i8 = if step_idx == 7 && (req.seed % 2 == 1) { 2 } else { 0 };

            let mut lh_p = Vec::new();
            let mut rh_p = Vec::new();
            let mut solo_p = Vec::new();

            for n in &pad.notes {
                if !req.bass_enabled && n.voice_index == 0 { continue; }
                if !req.comp_enabled && (1..=4).contains(&n.voice_index) { continue; }
                if !req.solo_enabled && n.voice_index == 5 { continue; }
                let p = transpose_pitch_clean(n.pitch, tape_shift);
                if n.voice_index == 0 {
                    if lh_p.len() < 2 { lh_p.push(p.to_string()); }
                } else if n.voice_index == 5 {
                    if solo_p.len() < 3 { solo_p.push(p.to_string()); }
                } else if rh_p.len() < 5 {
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
            bpm: req.bpm_override.unwrap_or(bpm.clamp(84.0, 96.0)),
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

    // 4. Walking / Groove Upright Bassline
    let has_solo = req.solo_enabled && req.solo_mode != SoloMode::CompOnly;
    let mut all_notes: Vec<JamNote> = Vec::new();
    if req.bass_enabled {
        all_notes.extend(build_bassline(&progression, req.comp_style, &mut rng));
    }

    // 5. Smooth Voice-Led Comping across every chord span!
    let mut span_voicings: Vec<(Vec<Pitch>, Vec<Pitch>)> = Vec::new();
    let mut prev_comp_center = 58.0; // Warm jazz piano sweet spot (Bb3)
    for ev in progression.events() {
        let sc = primary_scale(&ev.value);
        let bar_idx = (ev.onset.to_f64() / 4.0).floor() as usize;
        let (smooth_step, next_center) =
            choose_smooth_step(&ev.value, sc, req.comp_style, prev_comp_center, has_solo);
        prev_comp_center = next_center;

        let (comp_notes, lh, rh) = build_comping_for_span(
            ev,
            sc,
            req.comp_style,
            smooth_step,
            &mut rng,
            bar_idx,
            has_solo,
        );
        span_voicings.push((lh, rh));
        if req.comp_enabled {
            all_notes.extend(comp_notes);
        }
    }

    // 6. Singing Head Melody (Chorus 1 when available) OR Conversational Phrased Barry Solo!
    let solo_seed = req.seed.wrapping_add(req.chorus_index as u64 * 37 + 11);
    let mut solo_notes_for_cues: Vec<(f64, Pitch)> = Vec::new();
    let mut played_head = false;

    if has_solo {
        if req.chorus_index == 1 && req.solo_mode == SoloMode::BebopSolo {
            if let Some(ref mel_tl) = std.melody {
                // Play the iconic singing head melody on Chorus 1 with warm jazz phrasing!
                played_head = true;
                for (mi, ev) in mel_tl.events().iter().enumerate() {
                    let p = transpose_pitch_clean(ev.value, req.transpose_semitones);
                    let vel = if mi % 2 == 0 { 106 } else { 96 };
                    let beat = ev.onset.to_f64();
                    // Gentle jazz pickup scoop on occasional long notes
                    if mi > 0 && ev.duration >= Rational::from_int(4) && mi % 3 == 0 {
                        all_notes.push(JamNote {
                            onset: ev.onset - Rational::new(1, 8).unwrap(),
                            duration: Rational::new(1, 8).unwrap(),
                            pitch: transpose_pitch_clean(p, -1),
                            velocity: 78,
                            voice_index: 5,
                        });
                    }
                    solo_notes_for_cues.push((beat, p));
                    all_notes.push(JamNote {
                        onset: ev.onset,
                        duration: ev.duration,
                        pitch: p,
                        velocity: vel,
                        voice_index: 5,
                    });
                }
            }
        }

        if !played_head {
            if let Ok(line) = generate_phrased_bebop_line(&progression, Meter::COMMON, start_pitch, solo_seed) {
                match req.solo_mode {
                    SoloMode::LockedHands => {
                        let blocks = harmonize_line_locked_hands(&line, &progression);
                        for ev in blocks.events() {
                            let beat = ev.onset.to_f64();
                            // Let locked-hands breathe on beats 6.5..7.5 of every 2nd bar too!
                            let in_two = beat.rem_euclid(8.0);
                            if in_two > 6.0 && in_two < 7.5 {
                                continue;
                            }
                            let ps = ev.value.pitches();
                            if let Some(&top) = ps.last() {
                                solo_notes_for_cues.push((beat, top));
                            }
                            for (vi, &p) in ps.iter().enumerate() {
                                all_notes.push(JamNote {
                                    onset: ev.onset,
                                    duration: ev.duration,
                                    pitch: p,
                                    velocity: if vi + 1 == ps.len() { 102 } else { 70 },
                                    voice_index: if vi + 1 == ps.len() { 5 } else { 1 + (vi % 4) },
                                });
                            }
                        }
                    }
                    SoloMode::TradingFours => {
                        let (shaped, cues_p) = shape_singing_solo(line.timeline.events(), &mut rng, true);
                        for n in shaped {
                            let bar = (n.onset.to_f64() / 4.0).floor() as usize;
                            if (bar / 4) % 2 == 0 {
                                all_notes.push(n);
                            }
                        }
                        for (b, p) in cues_p {
                            let bar = (b / 4.0).floor() as usize;
                            if (bar / 4) % 2 == 0 {
                                solo_notes_for_cues.push((b, p));
                            }
                        }
                    }
                    SoloMode::BebopSolo => {
                        let (shaped, cues_p) = shape_singing_solo(line.timeline.events(), &mut rng, true);
                        all_notes.extend(shaped);
                        solo_notes_for_cues.extend(cues_p);
                    }
                    SoloMode::CompOnly | SoloMode::SamplerChop => {}
                }
            }
        }
    }

    // 7. Synchronized bar cues
    let mut cues: Vec<JamCue> = Vec::new();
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

        let role = if played_head {
            "Chorus 1 · Singing Head Melody"
        } else {
            match req.solo_mode {
                SoloMode::TradingFours => {
                    if (bar_idx / 4) % 2 == 0 {
                        "Trading 4s · Soloist"
                    } else {
                        "Trading 4s · Rhythm Comp"
                    }
                }
                SoloMode::CompOnly => "Comping Only",
                SoloMode::LockedHands => "Locked-Hands Solo",
                SoloMode::BebopSolo => "Conversational Jazz Solo",
                SoloMode::SamplerChop => "Sampler Chop",
            }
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
        pad_sequence: Vec::new(),
    })
}
