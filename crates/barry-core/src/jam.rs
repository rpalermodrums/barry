//! Continuous Multi-Song Comping, Conversational Soloing & Crate-Digging Sampler Engine.
//!
//! Generates bar-exact, voice-led, musically breathing choruses across all 10 built-in jazz
//! standards, 6 authentic comping styles, 5 solo/sampler modes (including an 8-pad MPC-style
//! crate-digging Sampler Chop mode), and all 12 keys — ready for gapless continuous playback.

use amadeus_core::{
    Chord, ChordQuality, Interval, Pitch, Rational, SpellingPreference, SymbolStyle, TimedEvent,
    Timeline,
};
use serde::{Deserialize, Serialize};

use crate::chart::parse_custom_chart;
use crate::ensemble::{apply_frontline_arrangement, harmonize_five_horn_supersax, FrontlineMode};
use crate::error::BarryError;
use crate::expressive::empirical_swing_ratio;
use crate::motif_memory::{step_motif_memory, MotifBadge, MotifState};
use crate::piano_masters::{
    beats_to_rational, generate_bass_master_bar, generate_piano_master_bar, BassFeelMode,
    PianoMasterStyle,
};
use crate::sixth_dim::{map_chord_to_scales, SixthDimScale, SpreadKind};
use crate::soloist::{improvise_barry_solo_with_taste, PhraseWindow, SoloStretch, SoloistStyle};
use crate::standards::{builtin_standards, lookup_standard, JazzStandard};
use crate::taste::{TasteCritique, TasteProfile};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompingStyle {
    SwingSyncopated,
    FourBeatPulse,
    RootlessFloat,
    BossaClave,
    BoomBapChops,
    OpenTenthRub,
    BalladRubato,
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
            "open-tenth" | "open-tenth-rub" | "nocturnal" | "rub" => Self::OpenTenthRub,
            "ballad-rubato" | "rubato" | "ballad" | "solo-ballad" | "solo-piano" | "evans-ballad" => {
                Self::BalladRubato
            }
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
            Self::BalladRubato => "Ballad & Rubato Solo Piano",
        }
    }

    pub fn default_swing(self) -> f64 {
        match self {
            Self::BossaClave => 0.50,
            Self::BalladRubato => 0.54,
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
            Self::OpenTenthRub | Self::BalladRubato => "brushes",
            _ => "swing",
        }
    }
}

/// Optional minor 6th-Diminished symmetry selector for minor chords across jam & concert engines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MinorSixthDimFlavor {
    /// Classic Barry Harris Minor 6th-Diminished (`1 2 b3 4 5 b6 6 7` = `m6 + vii°7`).
    #[default]
    ClassicMinor6,
    /// Jazz Melodic Minor 6th-Diminished (`1 2 b3 4 5 #5 6 7` = `m6 + #v°7`, ascending `#5`/`III+` color).
    MelodicMinor6,
    /// Harmonic Minor 6th-Diminished (`1 2 b3 4 5 b6 b7 7` = `m7 + vii°7`, dramatic `b6 + ♮7` gravity).
    HarmonicMinor6,
}

impl MinorSixthDimFlavor {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "melodic" | "melodic-minor" | "melodic-minor6" | "melmin6" => Self::MelodicMinor6,
            "harmonic" | "harmonic-minor" | "harmonic-minor6" | "harmmin6" => Self::HarmonicMinor6,
            _ => Self::ClassicMinor6,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SoloMode {
    CompOnly,
    LyricalSolo,
    BebopSolo,
    BluesSolo,
    LockedHands,
    TradingFours,
    SamplerChop,
}

/// Canonical 10-Channel Web MIDI Pro Mode channel assignment (`0`-indexed MIDI channels `0..=9`):
/// - `Ch1` (`0`): Upright Bass (`voice_index = 0`)
/// - `Ch2` (`1`): Piano / Rhodes Comp (`voice_index = 1..=4`, except SamplerChop -> `Ch9`)
/// - `Ch3` (`2`): Lead Horn 1 (`voice_index = 5`, except SamplerChop -> `Ch9`)
/// - `Ch4` (`3`): Counter / Harmony Horn 2 (`voice_index = 6`)
/// - `Ch5` (`4`): Horn 3 (`voice_index = 7`)
/// - `Ch6` (`5`): Horn 4 (`voice_index = 8`)
/// - `Ch7` (`6`): Baritone Sax / Horn 5 (`voice_index = 9`)
/// - `Ch8` (`7`): Guide-Tone Shell Pad (`voice_index = 10`)
/// - `Ch9` (`8`): MPC Sampler Chops (`voice_index = 11` or `SoloMode::SamplerChop` voices `>= 1`)
/// - `Ch10` (`9`): GM Jazz Drums (emitted by drum lane)
pub fn midi_channel_for_voice(voice_index: usize, solo_mode: SoloMode) -> u8 {
    if solo_mode == SoloMode::SamplerChop && voice_index >= 1 {
        return 8;
    }
    match voice_index {
        0 => 0,
        1..=4 => 1,
        5 => 2,
        6 => 3,
        7 => 4,
        8 => 5,
        9 => 6,
        10 => 7,
        _ => 8,
    }
}

impl SoloMode {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "comp" | "comp-only" | "backing" | "none" => Self::CompOnly,
            "lyrical" | "lyrical-solo" | "lounge" | "melodic" => Self::LyricalSolo,
            "blues" | "blues-solo" | "soul" | "blues-soul" => Self::BluesSolo,
            "locked" | "locked-hands" | "block" | "blocks" => Self::LockedHands,
            "trading" | "trading-fours" | "trading-4s" | "trade4" => Self::TradingFours,
            "sampler" | "sampler-chop" | "chop" | "chops" | "mpc" => Self::SamplerChop,
            _ => Self::BebopSolo,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CompOnly => "Comping Only (Practice Band)",
            Self::LyricalSolo => "Lyrical Singing Solo",
            Self::BebopSolo => "Barry Harris Bebop Solo",
            Self::BluesSolo => "Blues & Soul Solo",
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
    pub solo_stretch: SoloStretch,
    #[serde(default)]
    pub solo_taste: TasteProfile,
    #[serde(default)]
    pub frontline_mode: FrontlineMode,
    pub chorus_index: u32,
    pub seed: u64,
    pub transpose_semitones: i8,
    pub bpm_override: Option<f64>,
    pub swing_override: Option<f64>,
    pub bass_enabled: bool,
    pub comp_enabled: bool,
    pub solo_enabled: bool,
    /// Optional user-authored chord chart text (Real Book / iReal style). When present and non-empty,
    /// overrides `song_slug` so the full Barry engine plays the user's custom progression!
    #[serde(default)]
    pub custom_chart: Option<String>,
    /// Optional minor 6th-Diminished symmetry selector (`ClassicMinor6`, `MelodicMinor6`, `HarmonicMinor6`).
    #[serde(default)]
    pub minor_sixth_dim_flavor: MinorSixthDimFlavor,
    /// Optional idiomatic two-handed piano master comping dialect (Wave 4B.2).
    #[serde(default)]
    pub piano_master_style: Option<PianoMasterStyle>,
    /// Expressive upright bass time-feel mode (Wave 4B.2).
    #[serde(default)]
    pub bass_feel: BassFeelMode,
}

impl Default for JamRequest {
    fn default() -> Self {
        Self {
            song_slug: "autumn-leaves".into(),
            comp_style: CompingStyle::SwingSyncopated,
            solo_mode: SoloMode::BebopSolo,
            solo_stretch: SoloStretch::AutoBuild,
            solo_taste: TasteProfile::Storyteller,
            frontline_mode: FrontlineMode::SingleSoloist,
            chorus_index: 1,
            seed: 1,
            transpose_semitones: 0,
            bpm_override: None,
            swing_override: None,
            bass_enabled: true,
            comp_enabled: true,
            solo_enabled: true,
            custom_chart: None,
            minor_sixth_dim_flavor: MinorSixthDimFlavor::ClassicMinor6,
            piano_master_style: None,
            bass_feel: BassFeelMode::FourWalk,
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
    pub section_label: String,
    pub period_arc: String,
    pub comp_activity: String,
    pub extension_tag: String,
    pub throughline_preview: String,
    pub chord_symbol: String,
    pub scale_name: String,
    pub role_label: String,
    pub solo_device: String,
    pub solo_detail: String,
    pub lh_pitches: Vec<String>,
    pub rh_pitches: Vec<String>,
    pub solo_pitches: Vec<String>,
    pub counter_pitches: Vec<String>,
    pub pad_index: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressionBarInfo {
    pub bar_index: usize,
    pub section_label: String,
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
    pub solo_taste: TasteProfile,
    pub frontline_mode: FrontlineMode,
    pub ensemble_tag: String,
    pub motif_name: String,
    pub taste_critique: Option<TasteCritique>,
    pub chorus_index: u32,
    pub chorus_arc_label: String,
    pub extension_techniques: Vec<String>,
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
    /// Active multi-chorus thematic callback badge generated by `MotifMemory` (Wave 4B.3).
    #[serde(default)]
    pub active_motif_badge: Option<MotifBadge>,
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

#[inline]
fn pitch_midi(p: Pitch) -> i32 {
    p.semitones() as i32 + 12
}

fn transpose_pitch_clean(p: Pitch, semitones: i8) -> Pitch {
    if semitones == 0 {
        return p;
    }
    let m = (pitch_midi(p) + semitones as i32).clamp(24, 108) as u8;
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
    primary_scale_with_flavor(chord, MinorSixthDimFlavor::ClassicMinor6)
}

fn primary_scale_with_flavor(chord: &Chord, flavor: MinorSixthDimFlavor) -> SixthDimScale {
    if matches!(
        chord.quality,
        ChordQuality::Minor | ChordQuality::Minor7 | ChordQuality::Minor6 | ChordQuality::MinorMajor7
    ) {
        match flavor {
            MinorSixthDimFlavor::MelodicMinor6 => return SixthDimScale::melodic_minor6(chord.root),
            MinorSixthDimFlavor::HarmonicMinor6 => {
                return SixthDimScale::harmonic_minor6(chord.root)
            }
            MinorSixthDimFlavor::ClassicMinor6 => {}
        }
    }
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

/// Shift an ENTIRE voicing uniformly by whole octaves (`±12`) so its center sits near `target_center`
/// WITHOUT folding individual notes independently — preserving clean open Drop-2 / Drop-3 spacing!
fn shift_voicing_as_unit(pitches: &[Pitch], target_center: f64, max_top: i32) -> Vec<Pitch> {
    if pitches.is_empty() {
        return Vec::new();
    }
    let mut midis: Vec<i32> = pitches.iter().map(|&p| pitch_midi(p)).collect();
    midis.sort_unstable();
    midis.dedup();
    let avg = midis.iter().sum::<i32>() as f64 / midis.len() as f64;
    let mut oct_shift = ((target_center - avg) / 12.0).round() as i32 * 12;
    while midis.last().copied().unwrap_or(60) + oct_shift > max_top {
        oct_shift -= 12;
    }
    while midis.first().copied().unwrap_or(60) + oct_shift < 45 {
        oct_shift += 12;
    }
    midis
        .into_iter()
        .map(|m| pitch_from_midi_flat(m + oct_shift))
        .collect()
}

/// Remove unintended high clusters (minor 2nds anywhere, or major 2nds at the very top of a voicing)
/// so clean comping rings with open, crystal-clear jazz piano intervals!
fn decluster_clean_voicing(pitches: Vec<Pitch>) -> Vec<Pitch> {
    let mut midis: Vec<i32> = pitches.into_iter().map(pitch_midi).collect();
    midis.sort_unstable();
    midis.dedup();
    // 1. Never allow unintended 1-semitone minor-2nd clashes in clean voicings
    let mut clean: Vec<i32> = Vec::with_capacity(midis.len());
    for m in midis {
        if let Some(&prev) = clean.last() {
            if m - prev <= 1 {
                continue;
            }
        }
        clean.push(m);
    }
    // 2. Keep the top two voices open (>= 3 semitones apart — NO harsh high major-2nd cluster!)
    if clean.len() >= 3 {
        let top = clean[clean.len() - 1];
        let below = clean[clean.len() - 2];
        if top - below <= 2 {
            // Drop the inner note down an octave if room (classic Drop-2 opening!), else omit redundant tone
            let dropped = below - 12;
            clean.remove(clean.len() - 2);
            if dropped >= 47 && clean.iter().all(|&x| (x - dropped).abs() >= 2) {
                clean.push(dropped);
                clean.sort_unstable();
            }
        }
    }
    clean.into_iter().map(pitch_from_midi_flat).collect()
}

fn avg_midi(pitches: &[Pitch]) -> f64 {
    if pitches.is_empty() {
        return 57.0;
    }
    pitches.iter().map(|&p| pitch_midi(p) as f64).sum::<f64>() / pitches.len() as f64
}

fn section_label_for(slug: &str, bar_idx: usize, total_bars: usize) -> String {
    match slug {
        "autumn-leaves" => match bar_idx {
            0..=7 => "A1",
            8..=15 => "A2",
            16..=23 => "B",
            _ => "C",
        }
        .into(),
        "rhythm-changes" | "so-what-modal" => match bar_idx {
            0..=7 => "A1",
            8..=15 => "A2",
            16..=23 => "B Bridge",
            _ => "A3",
        }
        .into(),
        "all-the-things" => match bar_idx {
            0..=7 => "A1",
            8..=15 => "A2",
            16..=23 => "B Bridge",
            _ => "A3",
        }
        .into(),
        "cherokee-bridge" => match bar_idx {
            0..=15 => "A1",
            16..=31 => "A2",
            32..=47 => "B Bridge",
            _ => "A3",
        }
        .into(),
        "jazz-blues" | "minor-blues" => match bar_idx {
            0..=3 => "Blues I",
            4..=7 => "Blues IV",
            _ => "Turnaround",
        }
        .into(),
        _ => {
            if total_bars <= 16 {
                if bar_idx < 8 { "A" } else { "B" }.into()
            } else {
                format!("Sec {}", (bar_idx / 8) + 1)
            }
        }
    }
}

/// Build an open, crystal-clear, voice-led jazz comping voicing from Barry Harris's 6th-Diminished
/// scale — ZERO unintended high clusters! Momentary rubs appear ONLY on cadence accents in `OpenTenthRub`.
fn build_comp_voicing(
    chord: &Chord,
    scale: SixthDimScale,
    style: CompingStyle,
    step_offset: i32,
    has_solo: bool,
    allow_momentary_rub: bool,
) -> (Vec<Pitch>, Vec<Pitch>) {
    let root_pc = chord.root.chroma() as i32;
    let base_midi = 48 + root_pc;
    let target_center = if has_solo { 56.0 } else { 60.0 };
    let max_top = if has_solo { 66 } else { 71 };

    match style {
        CompingStyle::RootlessFloat => {
            // Spacious unfolded Drop-2 / Drop-3 Barry 6th-diminished voicing — velvety & open!
            let spread = if step_offset % 4 == 0 {
                SpreadKind::Drop2
            } else {
                SpreadKind::Drop3
            };
            let v = scale.chord_at(step_offset, spread, 3);
            let shifted = shift_voicing_as_unit(v.pitches(), target_center, max_top);
            let pitches = decluster_clean_voicing(shifted);
            let split = (pitches.len() / 2).max(1).min(pitches.len());
            (pitches[..split].to_vec(), pitches[split..].to_vec())
        }
        CompingStyle::OpenTenthRub | CompingStyle::BalladRubato => {
            // Wide open 10th LH + crisp open guide-tone/9th RH; momentary half-step halo ONLY on rare cadences!
            let root_m = if base_midi > 52 { base_midi - 12 } else { base_midi }; // C2..E3
            let guide_pcs: Vec<i32> = chord.guide_tones().iter().map(|g| g.chroma() as i32).collect();
            let third_pc = guide_pcs.first().copied().unwrap_or((root_pc + 4) % 12);
            let seventh_pc = guide_pcs.get(1).copied().unwrap_or((root_pc + 10) % 12);
            let mut tenth_m = root_m + ((third_pc - (root_m % 12)).rem_euclid(12)) + 12;
            if tenth_m - root_m > 17 {
                tenth_m -= 12;
            }
            let lh = vec![pitch_from_midi_flat(root_m), pitch_from_midi_flat(tenth_m)];

            // Clean open upper shell (7th + 9th/5th — >= 3 semitones apart!)
            let mut sev_m = 56 + ((seventh_pc - 8).rem_euclid(12));
            while sev_m < tenth_m + 3 {
                sev_m += 12;
            }
            let ninth_m = sev_m + 4; // open 3rd/4th above 7th
            let mut rh_midis = vec![sev_m.min(max_top - 3), ninth_m.min(max_top)];
            if allow_momentary_rub {
                // Rare momentary shimmering color on phrase cadences (~1 in 8 bars), NOT a constant shape!
                rh_midis.push((sev_m + 1).min(max_top - 2));
            }
            rh_midis.sort_unstable();
            rh_midis.dedup();
            let rh = rh_midis.into_iter().map(pitch_from_midi_flat).collect();
            (lh, rh)
        }
        CompingStyle::FourBeatPulse => {
            // Bouncy LH open 5th/shell + clean declustered RH 6th-diminished chord (declustered together!)
            let root_m = if base_midi > 52 { base_midi - 12 } else { base_midi };
            let fifth_m = root_m + 7;
            let v = scale.chord_at(step_offset, SpreadKind::Drop2, 3);
            let shifted = shift_voicing_as_unit(v.pitches(), target_center + 2.0, max_top);
            let mut combined = vec![pitch_from_midi_flat(root_m), pitch_from_midi_flat(fifth_m)];
            combined.extend(shifted);
            let clean = decluster_clean_voicing(combined);
            let split = 2.min(clean.len());
            (clean[..split].to_vec(), clean[split..].to_vec())
        }
        CompingStyle::BoomBapChops => {
            // Lush Neo-Soul / Dusty Rhodes Drop-2 voicing (clean open spacing, NO muddy upper cluster!)
            let v = scale.chord_at(step_offset, SpreadKind::Drop2, 3);
            let shifted = shift_voicing_as_unit(v.pitches(), target_center + 1.0, max_top + 2);
            let all = decluster_clean_voicing(shifted);
            let split = (all.len() / 2).max(1).min(all.len());
            (all[..split].to_vec(), all[split..].to_vec())
        }
        CompingStyle::BossaClave | CompingStyle::SwingSyncopated => {
            // Classic unfolded Barry Harris Drop-2 6th-Diminished comping — pure open jazz harmony!
            let v = scale.chord_at(step_offset, SpreadKind::Drop2, 3);
            let shifted = shift_voicing_as_unit(v.pitches(), target_center, max_top);
            let pitches = decluster_clean_voicing(shifted);
            let split = (pitches.len() / 2).max(1).min(pitches.len());
            (pitches[..split].to_vec(), pitches[split..].to_vec())
        }
    }
}

/// Fiery Post-Bop `"GO HARD"` comping voicings:
/// - **Dominants**: Punchy LH tritone guide-tone shell (`3rd + b7th`) underneath screaming **Barry Four-Dominants
///   Upper-Structure Major Triads** (`US bVI` `[b13, R, #9]` & `US bV` `[#11, b7, b9]` — Herbie / Chick / Trane energy!).
/// - **Minor / Major / Modal**: **McCoy Tyner stacked-fourth quartals** (`[m, m+5, m+10, m+15]`) with
///   chromatic `+1` semitone parallel planing on passing hits!
fn build_go_hard_comp_voicing(
    chord: &Chord,
    step_offset: i32,
    has_solo: bool,
) -> (Vec<Pitch>, Vec<Pitch>) {
    let root_pc = chord.root.chroma() as i32;
    let is_dom = matches!(
        chord.quality,
        ChordQuality::Dominant7
            | ChordQuality::Dominant7Alt
            | ChordQuality::Augmented7
            | ChordQuality::Dominant7Sus4
    );
    let max_top = if has_solo { 72 } else { 75 };

    if is_dom {
        // LH: crisp tritone guide-tone shell (3rd + b7th, or 4th + b7th for sus4)
        let third_pc = if chord.quality == ChordQuality::Dominant7Sus4 {
            (root_pc + 5) % 12
        } else {
            (root_pc + 4) % 12
        };
        let sev_pc = (root_pc + 10) % 12;
        let mut lh1 = 48 + third_pc;
        if lh1 > 56 { lh1 -= 12; }
        let mut lh2 = 48 + sev_pc;
        while lh2 <= lh1 + 2 { lh2 += 12; }
        while lh2 - lh1 > 10 { lh2 -= 12; }
        let (lh_lo, lh_hi) = if lh1 < lh2 { (lh1, lh2) } else { (lh2, lh1) };
        let lh = vec![pitch_from_midi_flat(lh_lo), pitch_from_midi_flat(lh_hi)];

        // RH: Upper-Structure Major Triad from Barry's Diminished Parent (Four Brothers!):
        // Even steps: US bVI (root + 8 -> b13, R, #9)
        // Odd steps:  US bV  (root + 6 -> #11, b7, b9 — tritone-sub polychord!)
        let us_root_pc = if step_offset.rem_euclid(2) == 0 {
            (root_pc + 8) % 12
        } else {
            (root_pc + 6) % 12
        };
        let mut r = 60 + us_root_pc;
        while r < lh_hi + 3 { r += 12; }
        while r + 7 > max_top { r -= 12; }
        if r < lh_hi + 2 { r = lh_hi + 3; }
        let rh = vec![
            pitch_from_midi_flat(r),
            pitch_from_midi_flat(r + 4),
            pitch_from_midi_flat(r + 7),
        ];
        (lh, rh)
    } else {
        // McCoy Tyner stacked-fourth quartal voicing (`P4 + P4 + P4`) with chromatic parallel planing!
        let anchor_iv: i32 = match chord.quality {
            ChordQuality::Major7 | ChordQuality::Major6 | ChordQuality::Major => 4, // Start on 3rd -> 3, 6, 9, 5
            ChordQuality::HalfDiminished7 | ChordQuality::Diminished7 => 3,         // Start on b3 -> b3, b6, b9, b5
            _ => 3, // Minor/Dorian -> b3, 11, b7, 9 (classic "So What" / McCoy stack!)
        };
        let plane_shift: i32 = if step_offset.rem_euclid(2) == 1 { 1 } else { 0 };
        let mut base = 48 + ((root_pc + anchor_iv) % 12) + plane_shift;
        if base > 55 { base -= 12; }
        if base + 15 > max_top { base -= 12; }
        if base < 44 { base += 12; }
        let lh = vec![pitch_from_midi_flat(base), pitch_from_midi_flat(base + 5)];
        let rh = vec![pitch_from_midi_flat(base + 10), pitch_from_midi_flat(base + 15)];
        (lh, rh)
    }
}

/// Choose the smoothest Barry 6th-Diminished tonic inversion (step 0, 2, 4, or 6)
/// minimizing actual voice-to-voice semitone motion from `prev_midis` (with smooth register anchor)!
fn choose_smooth_step(
    chord: &Chord,
    scale: SixthDimScale,
    style: CompingStyle,
    prev_midis: &[i32],
    prev_center: f64,
    has_solo: bool,
) -> (i32, Vec<i32>, f64) {
    let mut best_step = 0;
    let mut best_cost = f64::MAX;
    let mut best_center = prev_center;
    let mut best_midis = Vec::new();

    for cand in [0, 2, 4, 6] {
        let (lh, rh) = build_comp_voicing(chord, scale, style, cand, has_solo, false);
        let all: Vec<Pitch> = lh.into_iter().chain(rh).collect();
        let midis: Vec<i32> = all.iter().map(|&p| pitch_midi(p)).collect();
        let center = avg_midi(&all);
        // True voice-leading cost: sum of shortest voice moves + gentle center continuity!
        let vl_cost: f64 = if prev_midis.is_empty() {
            (center - prev_center).abs()
        } else {
            let move_sum: f64 = midis
                .iter()
                .map(|&m| {
                    prev_midis
                        .iter()
                        .map(|&pm| (m - pm).abs())
                        .min()
                        .unwrap_or(4) as f64
                })
                .sum();
            (move_sum / midis.len().max(1) as f64) * 2.2 + (center - prev_center).abs() * 0.65
        };
        if vl_cost < best_cost {
            best_cost = vl_cost;
            best_step = cand;
            best_center = center;
            best_midis = midis;
        }
    }
    (best_step, best_midis, best_center)
}

/// Generate an authentic Ray Brown / Paul Chambers walking, Bossa, or Boom-Bap upright bassline (`voice_index = 0`).
/// - Always uses the chord's true 5th (`b5` on `m7b5`/`dim7`, `#5` on `aug`, natural 5th otherwise — zero clashes!),
/// - Walks scalar & chordal arcs seamlessly across multi-bar spans,
/// - Locks subtle 2 & 4 pocket weight with the hi-hat chick and adds swung ghost skip-note pickups!
fn build_bassline(
    progression: &Timeline<Chord>,
    style: CompingStyle,
    rng: &mut u64,
) -> Vec<JamNote> {
    let mut notes = Vec::new();
    let spans = progression.events();
    let mut prev_midi = 40_i32; // E2 anchor
    let mut bar_counter = 0usize;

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
        if next_root_m > 51 {
            next_root_m -= 12;
        }
        let approach_m = if next_root_m > root_m {
            next_root_m - 1
        } else {
            next_root_m + 1
        };

        // True chord intervals (NEVER natural 5th over m7b5 or dim7!)
        let fifth_iv: i32 = match chord.quality {
            ChordQuality::HalfDiminished7 | ChordQuality::Diminished7 | ChordQuality::Diminished => 6,
            ChordQuality::Augmented | ChordQuality::Augmented7 => 8,
            _ => 7,
        };
        let third_iv: i32 = match chord.quality {
            ChordQuality::Minor
            | ChordQuality::Minor7
            | ChordQuality::Minor6
            | ChordQuality::MinorMajor7
            | ChordQuality::HalfDiminished7
            | ChordQuality::Diminished7
            | ChordQuality::Diminished => 3,
            _ => 4,
        };
        let seventh_iv: i32 = match chord.quality {
            ChordQuality::Major7 | ChordQuality::MinorMajor7 => 11,
            ChordQuality::Diminished7 => 9,
            _ => 10,
        };
        let second_iv: i32 = if chord.quality == ChordQuality::HalfDiminished7 { 1 } else { 2 };
        let fifth_m = if root_m + fifth_iv <= 53 {
            root_m + fifth_iv
        } else {
            root_m + fifth_iv - 12
        };
        let third_m = if root_m + third_iv <= 53 {
            root_m + third_iv
        } else {
            root_m + third_iv - 12
        };
        let second_m = (root_m + second_iv).clamp(34, 53);
        let fourth_m = (root_m + 5).clamp(34, 53);
        let sixth_m = (root_m + 9).clamp(34, 53);
        let low_sev_m = (root_m + seventh_iv - 12).clamp(34, 52);
        let low_six_m = (root_m + 9 - 12).clamp(34, 52);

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
                    prev_midi = approach_m;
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
                    prev_midi = approach_m;
                }
            }
            CompingStyle::OpenTenthRub | CompingStyle::BalladRubato => {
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
                    prev_midi = m;
                    b += 2;
                }
            }
            _ => {
                // Authentic Ray Brown / Paul Chambers 4-to-the-bar walking upright bass!
                // Mixes ascending scalar walks, descending scalar walks, and chordal arches,
                // walks continuously across multi-bar spans, weights 2 & 4 with the hi-hat,
                // and drops subtle swung ghost skip-notes on "and" of 4 every 4 bars!
                let walk_pick = (lcg_next(rng) % 4) as usize;
                let mut local_walk: Vec<i32> = Vec::with_capacity(span_beats as usize);
                if span_beats <= 2 {
                    local_walk.push(root_m);
                    if span_beats == 2 {
                        local_walk.push(approach_m);
                    }
                } else if span_beats == 4 {
                    match walk_pick {
                        // Ascending scalar: R -> 2 -> 3 -> approach
                        0 => local_walk.extend([root_m, second_m, third_m, approach_m]),
                        // Descending scalar (if room above E1): R -> low 7 -> low 6 -> approach
                        1 if root_m >= 41 => local_walk.extend([root_m, low_sev_m, low_six_m, approach_m]),
                        // Classic chordal climb: R -> 3 -> 5 -> approach
                        2 => local_walk.extend([root_m, third_m, fifth_m, approach_m]),
                        // Arch walk: R -> 5 -> 3 -> approach
                        _ => local_walk.extend([root_m, fifth_m, third_m, approach_m]),
                    }
                } else {
                    // Multi-bar continuous walking arch (e.g. 2-bar Gm6, 4-bar Blues, 8-bar So What Dm7!)
                    // Walks smoothly up & down the scale instead of repeating the same 4 notes!
                    let cycle = [
                        root_m,
                        second_m,
                        third_m,
                        fourth_m,
                        fifth_m,
                        sixth_m.min(53),
                        fifth_m,
                        third_m,
                        root_m,
                        low_sev_m,
                        low_six_m,
                        fifth_m.min(root_m + fifth_iv - 12).max(34),
                        third_m,
                        second_m,
                        fifth_m,
                        approach_m,
                    ];
                    for b in 0..span_beats {
                        if b == 0 {
                            local_walk.push(root_m);
                        } else if b + 1 == span_beats {
                            local_walk.push(approach_m);
                        } else {
                            let ci = ((b as usize) + (walk_pick * 4)) % cycle.len();
                            local_walk.push(cycle[ci]);
                        }
                    }
                }

                for (bi, &m) in local_walk.iter().enumerate() {
                    let pos = span.onset + Rational::from_int(bi as i64);
                    // Authentic jazz walking weight: strong grounded 1, juicy buoyant lift on 2 & 4!
                    let global_beat = (pos.to_f64().round() as usize) % 4;
                    let vel = match global_beat {
                        0 => 90,
                        1 => 93, // Beat 2 hi-hat lock!
                        2 => 86,
                        _ => 92, // Beat 4 hi-hat lock!
                    };
                    // Subtle Ray Brown swung skip-note ghost pickup on "and" of 4 every 4 bars!
                    let is_skip_bar = global_beat == 3 && (bar_counter % 4 == 3);
                    if is_skip_bar {
                        notes.push(JamNote {
                            onset: pos,
                            duration: Rational::new(48, 100).unwrap(),
                            pitch: pitch_from_midi_flat(m),
                            velocity: vel,
                            voice_index: 0,
                        });
                        // Soft ghosted skip note ("and" of 4) pulling into the next Beat 1!
                        let ghost_m = if (next_root_m - m).abs() <= 2 {
                            (m + if next_root_m >= m { 1 } else { -1 }).clamp(34, 53)
                        } else {
                            approach_m
                        };
                        notes.push(JamNote {
                            onset: pos + Rational::new(1, 2).unwrap(),
                            duration: Rational::new(44, 100).unwrap(),
                            pitch: pitch_from_midi_flat(ghost_m),
                            velocity: 68,
                            voice_index: 0,
                        });
                    } else {
                        notes.push(JamNote {
                            onset: pos,
                            duration: Rational::new(96, 100).unwrap(),
                            pitch: pitch_from_midi_flat(m),
                            velocity: vel,
                            voice_index: 0,
                        });
                    }
                    prev_midi = m;
                    if global_beat == 3 {
                        bar_counter += 1;
                    }
                }
            }
        }
    }
    notes
}

/// Fraction `[0.0, 1.0]` of beat range `[start_b, end_b]` where the soloist is actively speaking.
fn soloist_speaking_fraction(windows: &[PhraseWindow], start_b: f64, end_b: f64) -> f64 {
    let len = (end_b - start_b).max(0.01);
    let mut covered = 0.0_f64;
    for w in windows {
        let ov_s = start_b.max(w.start_beat);
        let ov_e = end_b.min(w.end_beat);
        if ov_e > ov_s {
            covered += ov_e - ov_s;
        }
    }
    (covered / len).clamp(0.0, 1.0)
}

/// Generate interactive, phrase-aware voice-led comping that LISTENS to the soloist:
/// - Ducks softly & leaves clean air while the soloist speaks (`vel 54–62`),
/// - Steps forward with Barry Harris 6th-diminished movement fills (`I6 → °7 → I6_inv`, `vel 68–76`)
///   whenever the soloist takes a breathing rest, and
/// - Locks a crisp syncopated `"and"-of-4` setup chord with the drummer at 8-bar period boundaries!
#[allow(clippy::too_many_arguments)]
fn build_comping_for_span(
    span: &TimedEvent<Chord>,
    next_span: Option<&TimedEvent<Chord>>,
    scale: SixthDimScale,
    style: CompingStyle,
    base_step: i32,
    rng: &mut u64,
    bar_idx: usize,
    total_bars: usize,
    has_solo: bool,
    go_hard: bool,
    anticipated_from_prev: bool,
    phrase_windows: &[PhraseWindow],
) -> (Vec<JamNote>, Vec<Pitch>, Vec<Pitch>, String, bool) {
    let mut notes = Vec::new();
    let span_beats = span.duration.to_f64().round() as i64;
    let span_start_b = span.onset.to_f64();
    let span_end_b = span.end().to_f64();
    let end_bar_1based = (span_end_b / 4.0).round() as usize;
    let is_period_setup = if total_bars == 12 {
        end_bar_1based > 0 && end_bar_1based.is_multiple_of(4)
    } else {
        end_bar_1based > 0 && end_bar_1based.is_multiple_of(8)
    };
    let momentary_rub = is_period_setup;
    let (first_lh, first_rh) = if go_hard {
        build_go_hard_comp_voicing(&span.value, base_step, has_solo)
    } else {
        build_comp_voicing(&span.value, scale, style, base_step, has_solo, momentary_rub)
    };

    let solo_cov = if has_solo {
        soloist_speaking_fraction(phrase_windows, span_start_b, span_end_b)
    } else {
        0.0
    };
    let in_solo_breath = has_solo && solo_cov < 0.35;
    let soloist_active = has_solo && solo_cov >= 0.35;

    // Interactive comping dynamics:
    // - GO HARD -> fiery McCoy Tyner / Herbie polychord drive (74–90)!
    // - Soloist actively speaking -> velvety cushion (54–62)
    // - Soloist breathing -> responsive conversational fill (68–76)
    // - Comp-only practice band -> confident full band presence (72–84)
    let (v_hi, v_lo): (u8, u8) = if go_hard {
        if soloist_active {
            (76, 66)
        } else {
            (90, 78)
        }
    } else if soloist_active {
        (62, 54)
    } else if in_solo_breath {
        (76, 68)
    } else {
        (82, 70)
    };

    // (onset_offset_eighths, dur_quarters_x4 [in 1/4-beat units!], step_delta, velocity, chromatic_slide, use_next_chord)
    let mut hits: Vec<(i64, i64, i32, u8, bool, bool)> = Vec::new();
    let pattern_pick = (lcg_next(rng) % 5) as usize;
    let mut did_fill = false;
    let mut did_setup = false;
    let mut did_anticipate_next = false;

    let mut b = 0_i64;
    while b < span_beats {
        let rem = span_beats - b;
        let off = b * 2;
        let bar_start_b = span_start_b + b as f64;
        let bar_end_b = bar_start_b + rem.min(4) as f64;
        let bar_cov = if has_solo {
            soloist_speaking_fraction(phrase_windows, bar_start_b, bar_end_b)
        } else {
            0.0
        };
        let bar_is_breath = has_solo && bar_cov < 0.32;
        let bar_is_active = has_solo && bar_cov >= 0.45;
        let is_last_bar_of_span = b + rem.min(4) >= span_beats;
        let is_last_bar_of_period = is_period_setup && is_last_bar_of_span;
        let skip_beat1 = b == 0 && anticipated_from_prev;

        if rem >= 4 {
            // On multi-bar static chords (2+ bars), gently breathe across Barry's 6th-diminished inversions!
            let bar_shift = (((b / 4) % 2) as i32) * 2;
            if bar_is_breath
                && matches!(
                    style,
                    CompingStyle::SwingSyncopated
                        | CompingStyle::RootlessFloat
                        | CompingStyle::OpenTenthRub
                )
            {
                // Interactive Barry 6th-Diminished Movement Fill inside the soloist's breathing rest!
                // Mix crisp staccato stab -> passing dim -> warm ringing I6 answer!
                did_fill = true;
                if !skip_beat1 {
                    hits.push((off + 1, 3, bar_shift, v_lo, false, false));
                }
                hits.push((off + 3, 2, bar_shift + 1, v_hi, false, false));
                hits.push((off + 5, 6, bar_shift + 2, v_hi.saturating_sub(2), false, false));
            } else {
                match style {
                    CompingStyle::SwingSyncopated => {
                        let pick = (pattern_pick + (b as usize / 4) + bar_idx) % 5;
                        if !go_hard && bar_is_active && pick == 4 && !is_last_bar_of_period && !skip_beat1 {
                            // Real jazz trio space: lay out completely for 1 bar while Bass + Drums + Soloist soar!
                        } else if skip_beat1 {
                            // Chord already entered on previous bar's "and of 4" — just a light crisp stab on "and of 2"!
                            if pick.is_multiple_of(2) {
                                hits.push((off + 3, 2, bar_shift + 1, v_lo, false, false));
                            }
                        } else if bar_is_active {
                            // Authentic Wynton Kelly / Red Garland syncopated comping:
                            // Mixes crisp staccato stabs (dur_16=2) with warm cushions (dur_16=8..10)!
                            match pick {
                                // Classic Charleston: warm Beat 1 + short crisp "and of 2" stab!
                                0 => {
                                    hits.push((off, 5, bar_shift, v_hi, false, false));
                                    hits.push((off + 3, 2, bar_shift + 1, v_lo, false, false));
                                }
                                // Floating Red Garland cushion on "and of 2" (no Beat 1 hammer!)
                                1 => {
                                    hits.push((off + 3, 8, bar_shift, v_hi, false, false));
                                }
                                // Upbeat "and of 1" staccato stab -> airy space!
                                2 => {
                                    hits.push((off + 1, 3, bar_shift, v_hi, false, false));
                                }
                                // Crisp Beat 2 & "and of 3" backbeat bounce!
                                _ => {
                                    hits.push((off + 2, 2, bar_shift, v_lo, false, false));
                                    hits.push((off + 5, 5, bar_shift + 1, v_hi, false, false));
                                }
                            }
                        } else {
                            match pick {
                                0 => {
                                    hits.push((off, 5, bar_shift, v_hi, false, false));
                                    hits.push((off + 3, 2, bar_shift + 1, v_lo, false, false));
                                }
                                1 => {
                                    hits.push((off + 1, 4, bar_shift, v_hi, false, false));
                                    hits.push((off + 5, 5, bar_shift + 1, v_lo, false, false));
                                }
                                2 => {
                                    hits.push((off, 7, bar_shift, v_hi, false, false));
                                    hits.push((off + 4, 2, bar_shift + 1, v_lo, false, false));
                                }
                                _ => {
                                    hits.push((off + 3, 8, bar_shift, v_hi, false, false));
                                }
                            }
                        }
                    }
                    CompingStyle::FourBeatPulse => {
                        hits.push((off, 3, bar_shift, v_hi, false, false));
                        hits.push((off + 2, 3, bar_shift + 1, v_lo, false, false));
                        hits.push((off + 4, 3, bar_shift + 2, v_hi.saturating_sub(2), false, false));
                        hits.push((off + 6, 3, bar_shift + 1, v_lo, false, false));
                    }
                    CompingStyle::RootlessFloat => {
                        // Velvety Bill Evans watercolor chords: either held pad or syncopated "and of 1" float
                        if skip_beat1 {
                            if (bar_idx + pattern_pick).is_multiple_of(2) {
                                hits.push((off + 4, 6, bar_shift + 2, v_lo, false, false));
                            }
                        } else if bar_is_active && (bar_idx + pattern_pick) % 4 == 3 && !is_last_bar_of_period {
                            // Airy 1-bar breath for bass + soloist!
                        } else if pattern_pick.is_multiple_of(2) {
                            hits.push((off, 12, bar_shift, v_hi.saturating_sub(3), false, false));
                        } else {
                            hits.push((off + 1, 7, bar_shift, v_hi.saturating_sub(3), false, false));
                            hits.push((off + 5, 6, bar_shift + 2, v_lo, false, false));
                        }
                    }
                    CompingStyle::BossaClave => {
                        if (bar_idx + (b as usize / 4)).is_multiple_of(2) {
                            hits.push((off, 5, bar_shift, v_hi, false, false));
                            hits.push((off + 3, 5, bar_shift + 1, v_lo, false, false));
                            hits.push((off + 6, 3, bar_shift, v_lo, false, false));
                        } else {
                            hits.push((off + 2, 5, bar_shift, v_hi, false, false));
                            hits.push((off + 5, 5, bar_shift + 1, v_lo, false, false));
                        }
                    }
                    CompingStyle::BoomBapChops => {
                        hits.push((off, 7, bar_shift, v_hi.saturating_add(6), false, false));
                        hits.push((off + 5, 5, bar_shift + 2, v_hi, true, false));
                    }
                    CompingStyle::OpenTenthRub => {
                        if !skip_beat1 {
                            hits.push((off, 11, bar_shift, v_hi, false, false));
                        }
                        if !bar_is_active && pattern_pick.is_multiple_of(2) {
                            hits.push((off + 6, 4, bar_shift + 1, v_lo, false, false));
                        }
                    }
                    CompingStyle::BalladRubato => {
                        // Bill Evans / Barry Harris solo-piano ballad:
                        // Wide open-10th LH stride bloom on Beat 1 + passing °7 inner-voice glide on Beat 3!
                        if !skip_beat1 {
                            hits.push((off, 10, bar_shift, v_hi.saturating_sub(4), false, false));
                        }
                        hits.push((off + 4, 7, bar_shift + 1, v_lo.saturating_sub(2), false, false));
                        if is_last_bar_of_period {
                            hits.push((off + 6, 4, bar_shift + 2, v_lo, false, false));
                        }
                    }
                }
            }

            // Authentic "and of 4" CHORD ANTICIPATION (or 8-bar section setup!):
            // Roughly 1 in 3 bars in Swing / Rootless, anticipate the NEXT bar's chord a half-beat
            // early on "and of 4" and tie it smoothly across Beat 1 — pure Wynton Kelly / Red Garland feel!
            let want_anticipate = is_last_bar_of_span
                && next_span.is_some()
                && matches!(style, CompingStyle::SwingSyncopated | CompingStyle::RootlessFloat)
                && (is_last_bar_of_period || ((bar_idx + pattern_pick) % 3 == 1));

            if want_anticipate && hits.iter().all(|h| h.0 != off + 7) {
                if let Some(last) = hits.last_mut() {
                    let max_16 = ((off + 7) - last.0) * 2;
                    if last.1 > max_16 {
                        last.1 = max_16.max(2);
                    }
                }
                let ant_dur_16 = if is_last_bar_of_period { 4 } else { 9 }; // Crisp setup kick OR lush tied anticipation!
                let ant_vel = if is_last_bar_of_period {
                    v_hi.saturating_add(7).min(88)
                } else {
                    v_hi.saturating_add(2).min(82)
                };
                hits.push((off + 7, ant_dur_16, 0, ant_vel, false, true));
                did_anticipate_next = !is_last_bar_of_period;
                if is_last_bar_of_period {
                    did_setup = true;
                }
            } else if is_last_bar_of_period
                && style != CompingStyle::BossaClave
                && hits.iter().all(|h| h.0 != off + 7)
            {
                if let Some(last) = hits.last_mut() {
                    let max_16 = ((off + 7) - last.0) * 2;
                    if last.1 > max_16 {
                        last.1 = max_16.max(2);
                    }
                }
                hits.push((off + 7, 2, 1, v_hi.saturating_add(6).min(88), false, false));
                did_setup = true;
            }
            b += 4;
        } else {
            // 2-beat harmonic rhythm (Rhythm Changes, Giant Steps, Turnarounds!)
            match style {
                CompingStyle::FourBeatPulse => {
                    hits.push((off, 3, 0, v_hi, false, false));
                    hits.push((off + 2, 3, 1, v_lo, false, false));
                }
                CompingStyle::BoomBapChops => {
                    hits.push((off, 7, 0, v_hi.saturating_add(6), bar_idx % 2 == 1, false));
                }
                _ => {
                    if !skip_beat1 {
                        hits.push((off, 5, 0, v_hi, false, false));
                    } else {
                        hits.push((off + 1, 4, 0, v_lo, false, false));
                    }
                }
            }
            if is_last_bar_of_period
                && style != CompingStyle::BossaClave
                && hits.iter().all(|h| h.0 != off + 3)
            {
                if let Some(last) = hits.last_mut() {
                    let max_16 = ((off + 3) - last.0) * 2;
                    if last.1 > max_16 {
                        last.1 = max_16.max(2);
                    }
                }
                hits.push((off + 3, 2, 1, v_hi.saturating_add(5).min(86), false, false));
                did_setup = true;
            }
            b += 2;
        }
    }

    for (hit_idx, (off_8, dur_16, step_d, vel, slide, use_next)) in hits.into_iter().enumerate() {
        let onset = span.onset + Rational::new(off_8, 2).unwrap();
        let dur = Rational::new(dur_16, 4).unwrap();
        let rub_here = momentary_rub && hit_idx == 0;
        let (lh, rh) = if go_hard {
            if use_next {
                if let Some(ns) = next_span {
                    build_go_hard_comp_voicing(&ns.value, base_step, has_solo)
                } else {
                    build_go_hard_comp_voicing(&span.value, base_step + step_d, has_solo)
                }
            } else {
                build_go_hard_comp_voicing(&span.value, base_step + step_d, has_solo)
            }
        } else if use_next {
            if let Some(ns) = next_span {
                let nsc = primary_scale(&ns.value);
                build_comp_voicing(&ns.value, nsc, style, base_step, has_solo, false)
            } else {
                build_comp_voicing(&span.value, scale, style, base_step + step_d, has_solo, rub_here)
            }
        } else {
            build_comp_voicing(&span.value, scale, style, base_step + step_d, has_solo, rub_here)
        };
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

    let comp_activity = if go_hard {
        if did_setup {
            "🔥 8-Bar Polychord & Quartal Band Kick!".into()
        } else if did_fill {
            "🔥 McCoy Quartal Planing & Polychord Fill!".into()
        } else if did_anticipate_next {
            "🔥 Upper-Structure Polychord Anticipation!".into()
        } else {
            "🔥 McCoy Quartal & Upper-Structure Comp Drive!".into()
        }
    } else if did_setup {
        "⚡ 8-Bar Section Setup · Band Kicks Together".into()
    } else if did_fill {
        "🎹 Comping Answering in Breath! (6th-Dim Fill)".into()
    } else if did_anticipate_next {
        "✨ Syncopated &4 Anticipation Across Barline".into()
    } else if !has_solo {
        "🎹 Open Drop-2 Rhythm Section Groove".into()
    } else if soloist_active {
        "🎷 Soloist Leading · Sparse Velvet Comp".into()
    } else {
        "🌬️ Open Pocket Conversation".into()
    };

    (notes, first_lh, first_rh, comp_activity, did_anticipate_next)
}

/// Build a clean, open 5-voice Barry Harris / Shearing locked-hands chord beneath `melody_pitch`
/// (melody doubled an octave below + 3 inner 6th-diminished tones, skipping any harsh 1-2 semitone top cluster!).
fn locked_hands_under_pitch(melody_pitch: Pitch, scale: SixthDimScale) -> Vec<Pitch> {
    let mel_m = pitch_midi(melody_pitch);
    let t_pcs = scale.tonic_chord().pcset();
    let d_pcs = scale.diminished_chord().pcset();
    let mel_in_tonic = t_pcs.contains((mel_m.rem_euclid(12)) as u8);
    let pool: Vec<i32> = ((mel_m - 12)..(mel_m - 2))
        .filter(|&m| {
            let pc = m.rem_euclid(12) as u8;
            if mel_in_tonic { t_pcs.contains(pc) } else { d_pcs.contains(pc) }
        })
        .collect();
    let mut inner: Vec<i32> = Vec::with_capacity(5);
    inner.push(mel_m);
    for m in pool.into_iter().rev() {
        // Maintain clean >= 2 semitone spacing inside the block and >= 3 semitones right under the melody!
        if inner.iter().all(|&x| (x - m).abs() >= 2) && (mel_m - m) >= 3 {
            inner.push(m);
            if inner.len() >= 4 {
                break;
            }
        }
    }
    inner.push(mel_m - 12);
    inner.sort_unstable();
    inner.dedup();
    inner.into_iter().map(pitch_from_midi_flat).collect()
}

/// Build 8 intentional, ultra-listenable crate-digging MPC sampler pads from the song's harmony:
/// each pad is a lush 2-beat/4-beat Rhodes 6th-diminished chord stab + deep pocket bass + singing top hook!
fn build_crate_dig_pads(
    progression: &Timeline<Chord>,
    progression_bars: &[ProgressionBarInfo],
    total_beats: f64,
    rng: &mut u64,
) -> Vec<SamplerPadInfo> {
    // Keep each MPC chop tight (2 or 4 beats) while sampling 8 evenly-spaced anchor points across the FULL form!
    let pad_beats: f64 = if total_beats >= 64.0 { 4.0 } else { 2.0 };
    let sample_stride = (total_beats / 8.0).max(2.0);
    let mut pads = Vec::with_capacity(8);
    let mut prev_midis: Vec<i32> = Vec::new();
    let mut prev_center = 58.0;

    for pad_i in 0..8_usize {
        let p_start = pad_i as f64 * sample_stride;
        let span = progression
            .events()
            .iter()
            .find(|e| p_start >= e.onset.to_f64() - 0.01 && p_start < e.end().to_f64() - 0.01)
            .or_else(|| progression.events().first())
            .unwrap();
        let chord = &span.value;
        let scale = primary_scale(chord);
        let (step, next_midis, center) =
            choose_smooth_step(chord, scale, CompingStyle::BoomBapChops, &prev_midis, prev_center, false);
        prev_midis = next_midis;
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
        let (lh, rh) = build_comp_voicing(chord, scale, CompingStyle::BoomBapChops, step, false, false);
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
        let mut m1 = pitch_midi(top1);
        while m1 < 69 { m1 += 12; }
        while m1 > 81 { m1 -= 12; }
        let mut m2 = pitch_midi(top2);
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
/// Supports both built-in standards (`req.song_slug`) and arbitrary user charts (`req.custom_chart`).
pub fn generate_jam_chorus(req: &JamRequest) -> Result<JamChorus, BarryError> {
    if let Some(ref raw) = req.custom_chart {
        if !raw.trim().is_empty() {
            let parsed = parse_custom_chart(raw)?;
            let std = parsed.to_jazz_standard();
            return generate_jam_chorus_for_standard(&std, req, Some(&parsed.section_by_bar));
        }
    }

    let std: JazzStandard = lookup_standard(&req.song_slug)
        .or_else(|| builtin_standards().into_iter().next())
        .ok_or_else(|| BarryError::InvalidHalfStepRule("no built-in standards".into()))?;
    generate_jam_chorus_for_standard(&std, req, None)
}

/// Generate a complete Barry Harris chorus for any [`JazzStandard`] (built-in or parsed from a custom chart).
pub fn generate_jam_chorus_for_standard(
    std: &JazzStandard,
    req: &JamRequest,
    custom_sections: Option<&[String]>,
) -> Result<JamChorus, BarryError> {
    let sec_for = |bar_idx: usize, total_bars: usize| -> String {
        if let Some(secs) = custom_sections {
            if let Some(s) = secs.get(bar_idx) {
                return s.clone();
            }
        }
        section_label_for(&std.slug, bar_idx, total_bars)
    };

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

    let (eff_stretch, default_arc_lbl) = req.solo_stretch.resolve_for_chorus(req.chorus_index);
    let go_hard = eff_stretch == SoloStretch::GoHard;

    // Style-aware natural groove tempo (relaxed & musical — with +7% post-bop fire in GO HARD!)
    let base_natural_bpm = match req.comp_style {
        CompingStyle::BoomBapChops => std.default_bpm.clamp(84.0, 94.0),
        CompingStyle::BalladRubato => (std.default_bpm * 0.48).clamp(62.0, 74.0),
        CompingStyle::OpenTenthRub => (std.default_bpm * 0.64).clamp(76.0, 108.0),
        CompingStyle::BossaClave => std.default_bpm.clamp(120.0, 136.0),
        CompingStyle::RootlessFloat => (std.default_bpm * 0.80).clamp(104.0, 140.0),
        _ => std.default_bpm.min(186.0),
    };
    let natural_bpm = if go_hard {
        (base_natural_bpm * 1.07).min(212.0)
    } else {
        base_natural_bpm
    };
    let bpm = req
        .bpm_override
        .filter(|v| v.is_finite())
        .unwrap_or(natural_bpm)
        .clamp(60.0, 260.0);
    let swing_ratio = req
        .swing_override
        .filter(|v| v.is_finite())
        .map(|s| s.clamp(0.50, 0.72))
        .unwrap_or_else(|| req.comp_style.default_swing());

    let mut rng = req
        .seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((req.chorus_index as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        ^ 0xD1B5_4A32_D192_ED03;

    // 1. Lead-sheet progression metadata (with authentic form section labels: A1 / A2 / B Bridge / A3 / C)
    //    Precompute `primary_scales` ONCE per progression span so comping, locked-hands & cues avoid
    //    redundant `map_chord_to_scales` allocations!
    let mut primary_scales: Vec<SixthDimScale> = Vec::with_capacity(progression.len());
    let mut progression_bars = Vec::with_capacity(progression.len());
    for ev in progression.events() {
        let sc = primary_scale_with_flavor(&ev.value, req.minor_sixth_dim_flavor);
        primary_scales.push(sc);
        let b_idx = (ev.onset.to_f64() / 4.0).floor() as usize;
        progression_bars.push(ProgressionBarInfo {
            bar_index: b_idx,
            section_label: sec_for(b_idx, total_bars),
            start_beat: ev.onset.to_f64(),
            duration_beats: ev.duration.to_f64(),
            chord_symbol: ev.value.format(SymbolStyle::Ascii),
            scale_name: format!("{} {}", sc.tonic, sc.kind.name()),
        });
    }

    // 2. Always build the 8 bespoke crate-digging MPC sampler pads for instant tap audition & chop flips!
    let sampler_pads = build_crate_dig_pads(&progression, &progression_bars, total_beats, &mut rng);

    // 3. If `SoloMode::SamplerChop`, sequence those 8 lush pads into an infectious crate-digging flip!
    if req.solo_mode == SoloMode::SamplerChop && !sampler_pads.is_empty() {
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
            let pad = &sampler_pads[(pad_id as usize) % sampler_pads.len()];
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
                section_label: format!("Chop {}", step_idx + 1),
                period_arc: if step_idx < 4 {
                    "MPC Chop A · Opening Loop".into()
                } else {
                    "MPC Chop B · Flip & Turnaround".into()
                },
                comp_activity: "🎛️ Dusty Rhodes MPC Chop · Boom-Bap Lock".into(),
                extension_tag: "🎛️ 8-Pad Crate-Dig Chop Flip".into(),
                throughline_preview: format!("MPC Pad {} · {}", pad_id + 1, pad.chord_symbol),
                chord_symbol: if tape_shift != 0 {
                    format!("{} (+{}st Flip)", pad.chord_symbol, tape_shift)
                } else {
                    pad.chord_symbol.clone()
                },
                scale_name: pad.scale_name.clone(),
                role_label: format!("MPC Flip · PAD {}", pad_id + 1),
                solo_device: if tape_shift != 0 {
                    format!("🎛️ PAD {} (+{}st Tape Flip)", pad_id + 1, tape_shift)
                } else {
                    format!("🎛️ PAD {} · 6th-Dim Chop", pad_id + 1)
                },
                solo_detail: format!("Sliced {} ({}) re-sequenced over Boom-Bap pocket.", pad.chord_symbol, pad.scale_name),
                lh_pitches: lh_p,
                rh_pitches: rh_p,
                solo_pitches: solo_p,
                counter_pitches: Vec::new(),
                pad_index: Some(pad_id),
            });
        }

        chopped_notes.sort_by(|a, b| a.onset.cmp(&b.onset));
        return Ok(JamChorus {
            song_slug: std.slug.clone(),
            song_title: std.title.clone(),
            key_label: key_name_transposed(&std.key_name, req.transpose_semitones),
            comp_style: req.comp_style,
            solo_mode: req.solo_mode,
            solo_taste: req.solo_taste,
            frontline_mode: req.frontline_mode,
            ensemble_tag: "🎛️ 8-Pad Crate-Dig Chop Flip".into(),
            motif_name: "MPC Chop Flip".into(),
            taste_critique: None,
            chorus_index: req.chorus_index,
            chorus_arc_label: "MPC Crate-Dig Flip · 8-Pad Sequence".into(),
            extension_techniques: vec!["🎛️ 8-Pad 6th-Dim MPC Chop Flip".into()],
            seed: req.seed,
            bpm: req
                .bpm_override
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(60.0, 260.0))
                .unwrap_or_else(|| bpm.clamp(84.0, 96.0)),
            swing_ratio: req
                .swing_override
                .filter(|v| v.is_finite())
                .map(|s| s.clamp(0.50, 0.72))
                .unwrap_or(0.60),
            groove_name: "boombap".into(),
            total_beats: final_total_beats,
            total_bars: (final_total_beats / 4.0).ceil() as usize,
            notes: chopped_notes,
            cues,
            progression_bars,
            sampler_pads,
            pad_sequence,
            active_motif_badge: None,
        });
    }

    // 4. Walking / Groove Upright Bassline
    let has_solo = req.solo_enabled && req.solo_mode != SoloMode::CompOnly;
    let mut all_notes: Vec<JamNote> = Vec::new();
    if req.bass_enabled {
        all_notes.extend(build_bassline(&progression, req.comp_style, &mut rng));
    }

    // 5. Generate Singing Head Melody OR Barry Harris Throughline & Concept-Extension Soloist FIRST
    //    so the comping pianist receives exact `phrase_windows` and listens/answers in real time!
    let solo_seed = req.seed.wrapping_add(req.chorus_index as u64 * 37 + 11);
    // (beat, pitch, device, detail, period_role, extension_tag)
    let mut solo_notes_for_cues: Vec<(f64, Pitch, String, String, String, String)> = Vec::new();
    let mut phrase_windows: Vec<PhraseWindow> = Vec::new();
    let mut solo_throughline: Vec<(f64, Pitch)> = Vec::new();
    let mut played_head = false;
    let mut chorus_arc_label = if req.solo_mode == SoloMode::CompOnly {
        "Practice Band · Interactive 6th-Diminished Rhythm Section".into()
    } else {
        default_arc_lbl
    };
    let mut extension_techniques: Vec<String> = Vec::new();
    let mut motif_name = String::from("Head Melody");
    let mut taste_critique: Option<TasteCritique> = None;
    let mut counter_voice_events: Vec<(f64, Pitch)> = Vec::new();
    let mut ensemble_tag = req.frontline_mode.label().to_string();

    if has_solo {
        let allow_head = matches!(req.solo_stretch, SoloStretch::AutoBuild | SoloStretch::Inside);
        if allow_head && req.chorus_index == 1 && req.solo_mode == SoloMode::LyricalSolo {
            if let Some(ref mel_tl) = std.melody {
                played_head = true;
                chorus_arc_label = "Chorus 1 · Head Melody Statement (Builds Into Extended Solo on Ch 2–3!)".into();
                extension_techniques.push("🎵 Theme Melody · Head Statement".into());
                let mut cur_win: Option<(f64, f64, String)> = None;
                for (mi, ev) in mel_tl.events().iter().enumerate() {
                    let p = transpose_pitch_clean(ev.value, req.transpose_semitones);
                    let vel = if mi.is_multiple_of(2) { 106 } else { 96 };
                    let beat = ev.onset.to_f64();
                    let end_b = ev.end().to_f64();
                    let bar_i = (beat / 4.0).floor() as usize;
                    let sec = sec_for(bar_i, total_bars);
                    let p_role = format!("{sec} · Head Theme Statement");

                    if let Some((ws, we, ref wr)) = cur_win {
                        if beat - we >= 1.5 {
                            phrase_windows.push(PhraseWindow {
                                start_beat: ws,
                                end_beat: we,
                                period_role: wr.clone(),
                            });
                            cur_win = Some((beat, end_b, p_role.clone()));
                        } else {
                            cur_win = Some((ws, we.max(end_b), wr.clone()));
                        }
                    } else {
                        cur_win = Some((beat, end_b, p_role.clone()));
                    }

                    if mi > 0 && ev.duration >= Rational::from_int(4) && mi.is_multiple_of(3) {
                        all_notes.push(JamNote {
                            onset: ev.onset - Rational::new(1, 8).unwrap(),
                            duration: Rational::new(1, 8).unwrap(),
                            pitch: transpose_pitch_clean(p, -1),
                            velocity: 78,
                            voice_index: 5,
                        });
                    }
                    solo_notes_for_cues.push((
                        beat,
                        p,
                        "🎵 Theme Melody · Head Statement".into(),
                        "Playing the full-form singing melody over interactive voice-led 6th-diminished comping.".into(),
                        p_role,
                        "🧵 Theme Statement".into(),
                    ));
                    all_notes.push(JamNote {
                        onset: ev.onset,
                        duration: ev.duration,
                        pitch: p,
                        velocity: vel,
                        voice_index: 5,
                    });
                }
                if let Some((ws, we, wr)) = cur_win {
                    phrase_windows.push(PhraseWindow {
                        start_beat: ws,
                        end_beat: we,
                        period_role: wr,
                    });
                }
            }
        }

        if !played_head {
            let soloist_style = match req.solo_mode {
                SoloMode::LyricalSolo => SoloistStyle::Lyrical,
                SoloMode::BluesSolo => SoloistStyle::BluesSoul,
                _ => SoloistStyle::Bebop,
            };
            let solo = improvise_barry_solo_with_taste(
                &progression,
                start_pitch,
                soloist_style,
                req.solo_stretch,
                req.solo_taste,
                req.chorus_index,
                solo_seed,
            );
            chorus_arc_label = solo.chorus_arc_label;
            extension_techniques = solo.extension_techniques;
            solo_throughline = solo.throughline_pitches;
            motif_name = solo.motif_name;
            taste_critique = solo.taste_critique;
            match req.solo_mode {
                SoloMode::LockedHands => {
                    phrase_windows = solo.phrase_windows;
                    for n in solo.notes {
                        let beat = n.onset.to_f64();
                        let evs = progression.events();
                        let sp_idx = evs
                            .partition_point(|c| c.onset <= n.onset)
                            .saturating_sub(1);
                        let sc = primary_scales
                            .get(sp_idx)
                            .copied()
                            .unwrap_or_else(|| primary_scale(&evs[0].value));
                        let ps = locked_hands_under_pitch(n.pitch, sc);
                        solo_notes_for_cues.push((
                            beat,
                            n.pitch,
                            format!("🎹 Locked-Hands · {}", n.device),
                            n.detail.clone(),
                            n.period_role.clone(),
                            n.extension_tag.clone(),
                        ));
                        for (vi, &p) in ps.iter().enumerate() {
                            all_notes.push(JamNote {
                                onset: n.onset,
                                duration: n.duration,
                                pitch: p,
                                velocity: if vi + 1 == ps.len() { n.velocity } else { 64 },
                                voice_index: if vi + 1 == ps.len() { 5 } else { 1 + (vi % 4) },
                            });
                        }
                    }
                }
                SoloMode::TradingFours => {
                    // Only keep phrase windows on the soloist's 4-bar turns so comping steps up on the rhythm 4s!
                    phrase_windows = solo
                        .phrase_windows
                        .into_iter()
                        .filter(|w| (((w.start_beat / 4.0).floor() as usize) / 4).is_multiple_of(2))
                        .collect();
                    for n in solo.notes {
                        let beat = n.onset.to_f64();
                        let bar = (beat / 4.0).floor() as usize;
                        if (bar / 4).is_multiple_of(2) {
                            solo_notes_for_cues.push((
                                beat,
                                n.pitch,
                                n.device.clone(),
                                n.detail.clone(),
                                n.period_role.clone(),
                                n.extension_tag.clone(),
                            ));
                            all_notes.push(JamNote {
                                onset: n.onset,
                                duration: n.duration,
                                pitch: n.pitch,
                                velocity: n.velocity,
                                voice_index: 5,
                            });
                        }
                    }
                }
                SoloMode::LyricalSolo | SoloMode::BebopSolo | SoloMode::BluesSolo => {
                    phrase_windows = solo.phrase_windows;
                    for n in solo.notes {
                        let beat = n.onset.to_f64();
                        solo_notes_for_cues.push((
                            beat,
                            n.pitch,
                            n.device.clone(),
                            n.detail.clone(),
                            n.period_role.clone(),
                            n.extension_tag.clone(),
                        ));
                        all_notes.push(JamNote {
                            onset: n.onset,
                            duration: n.duration,
                            pitch: n.pitch,
                            velocity: n.velocity,
                            voice_index: 5,
                        });
                    }
                }
                SoloMode::CompOnly | SoloMode::SamplerChop => {}
            }
        }

        // 5b. Multi-Voice Barry Frontline / Ensemble Arrangement (Counterpoint Duet, 2-Horn Barry Soli,
        //     3-Horn Supersax Shout, or Dual Soloists Horn Chase!)
        if req.frontline_mode.is_multi_voice() && req.solo_mode != SoloMode::LockedHands {
            let soloist_style = match req.solo_mode {
                SoloMode::LyricalSolo => SoloistStyle::Lyrical,
                SoloMode::BluesSolo => SoloistStyle::BluesSoul,
                _ => SoloistStyle::Bebop,
            };
            let (lead_notes, non_lead): (Vec<JamNote>, Vec<JamNote>) =
                all_notes.into_iter().partition(|n| n.voice_index == 5);
            let arranged = apply_frontline_arrangement(
                req.frontline_mode,
                lead_notes,
                &phrase_windows,
                &progression,
                start_pitch,
                soloist_style,
                req.solo_stretch,
                req.solo_taste,
                req.chorus_index,
                solo_seed,
            );
            all_notes = non_lead;
            all_notes.extend(arranged.notes);
            counter_voice_events = arranged.counter_voice_events;
            ensemble_tag = arranged.ensemble_tag;
        }
    }

    // 6. Interactive, Phrase-Aware Voice-Led Comping listening directly to `phrase_windows`
    //    with authentic "and of 4" chord anticipations, staccato Charleston stabs & breathing space!
    let mut span_voicings: Vec<(Vec<Pitch>, Vec<Pitch>, String)> = Vec::new();
    let mut prev_comp_midis: Vec<i32> = Vec::new();
    let mut prev_comp_center = 58.0; // Warm jazz piano sweet spot (Bb3)
    let mut anticipated_prev = false;
    let spans_slice = progression.events();
    for (s_idx, ev) in spans_slice.iter().enumerate() {
        let next_ev = if s_idx + 1 < spans_slice.len() {
            Some(&spans_slice[s_idx + 1])
        } else {
            None
        };
        let sc = primary_scales[s_idx];
        let bar_idx = (ev.onset.to_f64() / 4.0).floor() as usize;
        let (smooth_step, next_midis, next_center) = choose_smooth_step(
            &ev.value,
            sc,
            req.comp_style,
            &prev_comp_midis,
            prev_comp_center,
            has_solo,
        );
        prev_comp_midis = next_midis;
        prev_comp_center = next_center;

        let (comp_notes, lh, rh, comp_act, ant_next) = build_comping_for_span(
            ev,
            next_ev,
            sc,
            req.comp_style,
            smooth_step,
            &mut rng,
            bar_idx,
            total_bars,
            has_solo,
            go_hard,
            anticipated_prev,
            &phrase_windows,
        );
        anticipated_prev = ant_next;
        span_voicings.push((lh, rh, comp_act));
        if req.comp_enabled {
            let tuck: u8 = if has_solo && req.frontline_mode.is_multi_voice() { 6 } else { 0 };
            for mut cn in comp_notes {
                if tuck > 0 {
                    cn.velocity = cn.velocity.saturating_sub(tuck).max(46);
                }
                all_notes.push(cn);
            }
        }
    }

    // 7. Synchronized bar cues (Period Narrative Arc + Band Conversation + Throughline Target Preview!)
    if solo_throughline.is_empty() {
        for ev in progression.events() {
            let g_pc = ev
                .value
                .guide_tones()
                .first()
                .copied()
                .unwrap_or(ev.value.root)
                .chroma() as i32;
            solo_throughline.push((ev.onset.to_f64(), pitch_from_midi_flat(60 + g_pc)));
        }
    }
    solo_notes_for_cues.sort_by(|a, b| a.0.total_cmp(&b.0));
    counter_voice_events.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut solo_cursor = 0usize;
    let mut counter_cursor = 0usize;

    let mut cues: Vec<JamCue> = Vec::with_capacity(progression.len());
    let prog_events = progression.events();
    for (idx, ev) in prog_events.iter().enumerate() {
        let start_b = ev.onset.to_f64();
        let end_b = ev.end().to_f64();
        let bar_idx = (start_b / 4.0).floor() as usize;
        let sc = primary_scales[idx];
        let (lh, rh, comp_act) = &span_voicings[idx];
        // Live Forward-Motion Throughline preview: next 3 upcoming voice-led guide tones!
        let throughline_preview = (0..3)
            .filter_map(|k| {
                let ti = (idx + k) % solo_throughline.len().max(1);
                let (_, p) = solo_throughline.get(ti)?;
                let ch = &prog_events[(idx + k) % prog_events.len()].value;
                Some(format!("{} ({})", p, ch.format(SymbolStyle::Ascii)))
            })
            .collect::<Vec<_>>()
            .join(" → ");
        while solo_cursor < solo_notes_for_cues.len()
            && solo_notes_for_cues[solo_cursor].0 < start_b - 0.01
        {
            solo_cursor += 1;
        }
        let mut solo_end = solo_cursor;
        while solo_end < solo_notes_for_cues.len()
            && solo_notes_for_cues[solo_end].0 < end_b - 0.01
        {
            solo_end += 1;
        }
        let bar_solos = &solo_notes_for_cues[solo_cursor..solo_end];
        solo_cursor = solo_end;
        let solo_p: Vec<String> = bar_solos
            .iter()
            .take(5)
            .map(|(_, p, _, _, _, _)| p.to_string())
            .collect();

        while counter_cursor < counter_voice_events.len()
            && counter_voice_events[counter_cursor].0 < start_b - 0.01
        {
            counter_cursor += 1;
        }
        let mut counter_end = counter_cursor;
        while counter_end < counter_voice_events.len()
            && counter_voice_events[counter_end].0 < end_b - 0.01
        {
            counter_end += 1;
        }
        let counter_p: Vec<String> = counter_voice_events[counter_cursor..counter_end]
            .iter()
            .take(5)
            .map(|(_, p)| p.to_string())
            .collect();
        counter_cursor = counter_end;
        let sec_lbl = sec_for(bar_idx, total_bars);
        let period_arc = bar_solos
            .first()
            .map(|(_, _, _, _, pr, _)| pr.clone())
            .or_else(|| {
                phrase_windows
                    .iter()
                    .find(|w| start_b >= w.start_beat - 4.0 && start_b <= w.end_beat + 4.0)
                    .map(|w| w.period_role.clone())
            })
            .unwrap_or_else(|| format!("{sec_lbl} · Rhythm Section Groove"));
        let ext_tag = bar_solos
            .first()
            .map(|(_, _, _, _, _, et)| et.clone())
            .unwrap_or_else(|| {
                if req.solo_mode == SoloMode::CompOnly {
                    "🎹 Drop-2 6th-Dim Comping".into()
                } else {
                    "🌬️ Breathing Space · Comp Fill".into()
                }
            });
        let (solo_dev, solo_det) = bar_solos
            .first()
            .map(|(_, _, d, det, _, _)| (d.clone(), det.clone()))
            .unwrap_or_else(|| {
                if req.solo_mode == SoloMode::CompOnly {
                    (
                        "🎹 Open Drop-2 6th-Dim Comping".into(),
                        format!("Clean voice-led {} harmony gliding through passing diminished chords.", sc.kind.name()),
                    )
                } else {
                    (
                        "🌬️ Soloist Breath · Comping Answers!".into(),
                        "Soloist leaves breathing space while piano fills with Barry 6th-diminished movement.".into(),
                    )
                }
            });

        let role = if played_head {
            "Chorus 1 · Singing Head Melody"
        } else {
            match req.solo_mode {
                SoloMode::TradingFours => {
                    if (bar_idx / 4).is_multiple_of(2) {
                        "Trading 4s · Soloist"
                    } else {
                        "Trading 4s · Rhythm Comp"
                    }
                }
                SoloMode::CompOnly => "Comping Only",
                SoloMode::LyricalSolo => "Lyrical Solo",
                SoloMode::BebopSolo => "Barry Bebop Solo",
                SoloMode::BluesSolo => "Blues & Soul Solo",
                SoloMode::LockedHands => "Locked-Hands Solo",
                SoloMode::SamplerChop => "Sampler Chop",
            }
        };

        cues.push(JamCue {
            start_beat: start_b,
            end_beat: end_b,
            bar_index: bar_idx,
            section_label: sec_lbl,
            period_arc,
            comp_activity: comp_act.clone(),
            extension_tag: ext_tag,
            throughline_preview,
            chord_symbol: ev.value.format(SymbolStyle::Ascii),
            scale_name: format!("{} {}", sc.tonic, sc.kind.name()),
            role_label: role.into(),
            solo_device: solo_dev,
            solo_detail: solo_det,
            lh_pitches: lh.iter().map(|p| p.to_string()).collect(),
            rh_pitches: rh.iter().map(|p| p.to_string()).collect(),
            solo_pitches: solo_p,
            counter_pitches: counter_p,
            pad_index: None,
        });
    }

    // Wave 4B.2: Optional two-handed PianoMasterStyle & expressive BassFeelMode overrides
    if req.comp_enabled {
        if let Some(pm_style) = req.piano_master_style {
            all_notes.retain(|n| !(1..=4).contains(&n.voice_index));
            let evs = progression.events();
            let bar_count = (total_beats / 4.0).ceil().max(1.0) as usize;
            for b_idx in 0..bar_count {
                let bar_start = (b_idx as f64) * 4.0;
                let cur_ev = evs
                    .iter()
                    .find(|e| e.onset.to_f64() <= bar_start + 0.01 && (e.onset + e.duration).to_f64() > bar_start)
                    .or_else(|| evs.first());
                let nxt_ev = evs
                    .iter()
                    .find(|e| e.onset.to_f64() >= bar_start + 3.99);
                if let Some(ce) = cur_ev {
                    let bar_notes = generate_piano_master_bar(
                        &ce.value,
                        nxt_ev.map(|e| &e.value),
                        pm_style,
                        b_idx,
                        req.chorus_index,
                        req.seed,
                    );
                    for mn in bar_notes {
                        all_notes.push(JamNote {
                            onset: beats_to_rational(bar_start + mn.onset_beats),
                            duration: beats_to_rational(mn.duration_beats).max(Rational::new(1, 8).unwrap()),
                            pitch: mn.pitch,
                            velocity: mn.velocity,
                            voice_index: mn.voice_index,
                        });
                    }
                }
            }
        }
    }
    if req.bass_enabled && req.bass_feel != BassFeelMode::FourWalk {
        all_notes.retain(|n| n.voice_index != 0);
        let evs = progression.events();
        let bar_count = (total_beats / 4.0).ceil().max(1.0) as usize;
        for b_idx in 0..bar_count {
            let bar_start = (b_idx as f64) * 4.0;
            let cur_ev = evs
                .iter()
                .find(|e| e.onset.to_f64() <= bar_start + 0.01 && (e.onset + e.duration).to_f64() > bar_start)
                .or_else(|| evs.first());
            let nxt_ev = evs.iter().find(|e| e.onset.to_f64() >= bar_start + 3.99);
            if let Some(ce) = cur_ev {
                let bass_notes = generate_bass_master_bar(
                    &ce.value,
                    nxt_ev.map(|e| &e.value),
                    req.bass_feel,
                    b_idx,
                    req.chorus_index,
                    req.seed,
                );
                for mn in bass_notes {
                    all_notes.push(JamNote {
                        onset: beats_to_rational(bar_start + mn.onset_beats),
                        duration: beats_to_rational(mn.duration_beats).max(Rational::new(1, 8).unwrap()),
                        pitch: mn.pitch,
                        velocity: mn.velocity,
                        voice_index: 0,
                    });
                }
            }
        }
    }

    // Wave 4B.3: Long-range MotifMemory thematic callback badge for this chorus
    let mut motif_state = MotifState::default();
    let active_motif_badge = progression.events().first().and_then(|first_ev| {
        let _ = step_motif_memory(&mut motif_state, &first_ev.value, 0, 1, false, req.seed);
        let target_idx = ((req.chorus_index as usize) * 4) % progression.events().len().max(1);
        let target_chord = &progression.events()[target_idx].value;
        let is_shout = req.frontline_mode == FrontlineMode::FiveHornSupersax || req.chorus_index >= 4;
        step_motif_memory(
            &mut motif_state,
            target_chord,
            target_idx,
            req.chorus_index,
            is_shout,
            req.seed,
        )
        .map(|(_, badge)| badge)
    });

    all_notes.sort_by(|a, b| a.onset.cmp(&b.onset));

    Ok(JamChorus {
        song_slug: std.slug.clone(),
        song_title: std.title.clone(),
        key_label: key_name_transposed(&std.key_name, req.transpose_semitones),
        comp_style: req.comp_style,
        solo_mode: req.solo_mode,
        solo_taste: req.solo_taste,
        frontline_mode: req.frontline_mode,
        ensemble_tag,
        motif_name,
        taste_critique,
        chorus_index: req.chorus_index,
        chorus_arc_label,
        extension_techniques,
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
        active_motif_badge,
    })
}

/// Generate an expressive **Ballad & Rubato Solo Piano** chorus:
/// - Smooth sinusoidal phrase-arch rubato micro-timing (breathes gently around phrase boundaries)
/// - Lush open-10th left-hand arpeggio/stride spreads (`Root → 5th → 10th`)
/// - Barry Harris 5-voice Locked-Hands + Bill Evans inner-voice chromatic movement!
pub fn generate_ballad_rubato(req: &JamRequest) -> Result<JamChorus, BarryError> {
    let mut b_req = req.clone();
    b_req.comp_style = CompingStyle::BalladRubato;
    b_req.solo_mode = SoloMode::LockedHands;
    b_req.solo_taste = TasteProfile::Minimalist;
    b_req.frontline_mode = FrontlineMode::SingleSoloist;
    b_req.bass_enabled = true;
    b_req.comp_enabled = true;
    b_req.solo_enabled = true;
    if b_req.bpm_override.is_none() {
        b_req.bpm_override = Some(68.0);
    }

    let mut chorus = generate_jam_chorus(&b_req)?;
    chorus.chorus_arc_label =
        "Ballad & Rubato Solo Piano · Open-10th Stride, Bill Evans Inner Voices & Barry Locked-Hands".into();
    chorus.ensemble_tag = "🎹 Solo Piano (Ballad & Rubato)".into();
    if !chorus
        .extension_techniques
        .iter()
        .any(|t| t.contains("Rubato"))
    {
        chorus
            .extension_techniques
            .push("🌙 Rubato Tempo-Warp Phrase Arch & Open-10th Arpeggio Spread".into());
    }

    // Apply smooth, deterministic rubato micro-timing (rolled LH stride arpeggios + phrase-end ritardando)
    let r_roll = Rational::new(1, 24).unwrap(); // subtle 1/24-beat (~35ms at 68 BPM) piano roll
    let mut rolled_notes: Vec<JamNote> = Vec::with_capacity(chorus.notes.len() + 64);

    for mut n in chorus.notes {
        let b = n.onset.to_f64();
        let bar_pos = b.rem_euclid(16.0); // 4-bar phrase rubato breath
        // Gentle expressive push/pull around phrase midpoint & cadence (up to ±1/24 beat)
        let rubato_steps = if bar_pos >= 14.0 {
            1 // tender ritardando into phrase breath
        } else {
            0
        };
        let voice_roll = match n.voice_index {
            0 => 0,
            1 => 1,
            2 => 2,
            3 => 3,
            4 => 4,
            _ => 2,
        };
        let shift = Rational::from_int(voice_roll + rubato_steps) * r_roll;
        let shifted_onset = n.onset + shift;
        if shifted_onset.to_f64() < chorus.total_beats {
            n.onset = shifted_onset;
        }
        // Soften ballad velocity curve into intimate Bill Evans / Barry solo piano dynamics
        n.velocity = match n.voice_index {
            0 => n.velocity.clamp(58, 76),
            1..=4 => n.velocity.clamp(52, 74),
            _ => n.velocity.clamp(72, 98),
        };
        rolled_notes.push(n);
    }

    rolled_notes.sort_by(|a, b| a.onset.cmp(&b.onset));
    chorus.notes = rolled_notes;
    Ok(chorus)
}

// ============================================================================
// Multi-Chorus Narrative Concert Arc Engine
// (Intro -> Head -> Solo Build -> Trading 4s -> 5-Horn Supersax Shout -> Tag)
// ============================================================================

/// Structural section inside a full multi-chorus jazz concert performance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConcertSectionKind {
    Intro,
    Head,
    SoloBuild,
    TradingFours,
    FiveHornShout,
    TagEnding,
}

impl ConcertSectionKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Intro => "Intro",
            Self::Head => "Head",
            Self::SoloBuild => "Solo Build",
            Self::TradingFours => "Trading 4s",
            Self::FiveHornShout => "5-Horn Shout",
            Self::TagEnding => "Tag Ending",
        }
    }
}

/// One time-stamped section marker inside a [`ConcertArrangement`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConcertSection {
    pub kind: ConcertSectionKind,
    pub label: String,
    pub start_beat: f64,
    pub end_beat: f64,
    pub start_bar: usize,
    pub bar_count: usize,
    pub chorus_index: u32,
    /// Relative dynamic/harmonic intensity (`0.0..=1.0`, peaking at `1.0` on the 5-Horn Shout).
    pub intensity: f64,
    pub frontline_mode: FrontlineMode,
    pub solo_mode: SoloMode,
}

/// Complete cohesive multi-chorus concert arrangement ready for playback, MIDI, or MusicXML export.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConcertArrangement {
    pub song_slug: String,
    pub song_title: String,
    pub key_label: String,
    pub bpm: f64,
    pub swing_ratio: f64,
    pub groove_name: String,
    pub total_beats: f64,
    pub total_bars: usize,
    pub sections: Vec<ConcertSection>,
    pub notes: Vec<JamNote>,
    pub cues: Vec<JamCue>,
    pub progression_bars: Vec<ProgressionBarInfo>,
}

/// Generate a complete 6-section cohesive jazz concert arc:
/// **Intro (4 bars) → Head (Chorus 1) → Solo Build (Chorus 2) → Trading 4s (Chorus 3) →
/// 5-Horn Supersax Shout Chorus (Chorus 4) → Tag Ending (4 bars)**!
pub fn generate_concert_arrangement(req: &JamRequest) -> Result<ConcertArrangement, BarryError> {
    // Chorus 1: Head Statement
    let mut head_req = req.clone();
    head_req.chorus_index = 1;
    head_req.solo_mode = SoloMode::LyricalSolo;
    head_req.solo_stretch = SoloStretch::Inside;
    head_req.solo_taste = TasteProfile::Storyteller;
    head_req.frontline_mode = FrontlineMode::SingleSoloist;
    let head = generate_jam_chorus(&head_req)?;

    // Chorus 2: Escalating Bebop Solo Build
    let mut solo_req = req.clone();
    solo_req.chorus_index = 2;
    solo_req.solo_mode = SoloMode::BebopSolo;
    solo_req.solo_stretch = SoloStretch::Develop;
    solo_req.solo_taste = TasteProfile::Storyteller;
    solo_req.frontline_mode = FrontlineMode::CounterpointDuet;
    solo_req.seed = req.seed.wrapping_add(101);
    let solo_build = generate_jam_chorus(&solo_req)?;

    // Chorus 3: Interactive Trading 4s (Soloist <-> Rhythm Section)
    let mut trade_req = req.clone();
    trade_req.chorus_index = 3;
    trade_req.solo_mode = SoloMode::TradingFours;
    trade_req.solo_stretch = SoloStretch::Stretch;
    trade_req.solo_taste = TasteProfile::Architect;
    trade_req.frontline_mode = FrontlineMode::SingleSoloist;
    trade_req.seed = req.seed.wrapping_add(202);
    let trades = generate_jam_chorus(&trade_req)?;

    // Chorus 4: Blazing 5-Horn Supersax Shout Chorus (Peak Intensity!)
    let mut shout_req = req.clone();
    shout_req.chorus_index = 4;
    shout_req.solo_mode = SoloMode::BebopSolo;
    shout_req.solo_stretch = SoloStretch::GoHard;
    shout_req.solo_taste = TasteProfile::Virtuoso;
    shout_req.frontline_mode = FrontlineMode::FiveHornSupersax;
    shout_req.seed = req.seed.wrapping_add(303);
    let shout = generate_jam_chorus(&shout_req)?;

    let mut all_notes: Vec<JamNote> = Vec::new();
    let mut all_cues: Vec<JamCue> = Vec::new();
    let mut sections: Vec<ConcertSection> = Vec::new();

    let mut cursor_beats = 0.0_f64;
    let mut cursor_bars = 0usize;

    // 1. INTRO (4 bars = 16 beats): Soft rhythm-section turnaround vamp drawn from final 4 bars of Head
    let intro_beats = 16.0_f64.min(head.total_beats.max(4.0));
    let intro_bars = (intro_beats / 4.0).round().max(1.0) as usize;
    let intro_src_start = (head.total_beats - intro_beats).max(0.0);
    let intro_shift_rat = Rational::new(-(intro_src_start * 4.0).round() as i64, 4).unwrap();
    for n in &head.notes {
        let b = n.onset.to_f64();
        if b >= intro_src_start - 0.01 && b < head.total_beats && n.voice_index <= 4 {
            all_notes.push(JamNote {
                onset: n.onset + intro_shift_rat,
                duration: n.duration,
                pitch: n.pitch,
                velocity: n.velocity.saturating_sub(14).max(46),
                voice_index: n.voice_index,
            });
        }
    }
    for c in &head.cues {
        if c.start_beat >= intro_src_start - 0.01 {
            let mut cc = c.clone();
            cc.start_beat = (cc.start_beat - intro_src_start).max(0.0);
            cc.end_beat = (cc.end_beat - intro_src_start).max(cc.start_beat + 1.0);
            cc.bar_index = (cc.start_beat / 4.0).floor() as usize;
            cc.section_label = "Intro".into();
            cc.period_arc = "Concert Intro · 4-Bar Turnaround Vamp".into();
            cc.solo_device = "🎹 Trio Intro Vamp".into();
            all_cues.push(cc);
        }
    }
    sections.push(ConcertSection {
        kind: ConcertSectionKind::Intro,
        label: "Intro · 4-Bar Trio Vamp".into(),
        start_beat: cursor_beats,
        end_beat: cursor_beats + intro_beats,
        start_bar: cursor_bars,
        bar_count: intro_bars,
        chorus_index: 0,
        intensity: 0.35,
        frontline_mode: FrontlineMode::SingleSoloist,
        solo_mode: SoloMode::CompOnly,
    });
    cursor_beats += intro_beats;
    cursor_bars += intro_bars;

    // 2–5. Append the 4 full choruses (Head -> Solo Build -> Trading 4s -> 5-Horn Shout)
    let stages: [(ConcertSectionKind, &str, f64, i16, &JamChorus); 4] = [
        (ConcertSectionKind::Head, "Head · Singing Theme Statement", 0.58, -4, &head),
        (ConcertSectionKind::SoloBuild, "Solo Build · Counterpoint Duet", 0.74, 0, &solo_build),
        (ConcertSectionKind::TradingFours, "Trading 4s · Soloist ↔ Band", 0.86, 3, &trades),
        (ConcertSectionKind::FiveHornShout, "5-Horn Supersax Shout Chorus!", 1.00, 7, &shout),
    ];

    for (kind, lbl, intensity, vel_lift, ch) in stages {
        let off_rat = Rational::new((cursor_beats * 4.0).round() as i64, 4).unwrap();
        for n in &ch.notes {
            let v = ((n.velocity as i16) + vel_lift).clamp(44, 126) as u8;
            all_notes.push(JamNote {
                onset: n.onset + off_rat,
                duration: n.duration,
                pitch: n.pitch,
                velocity: v,
                voice_index: n.voice_index,
            });
        }
        for c in &ch.cues {
            let mut cc = c.clone();
            cc.start_beat += cursor_beats;
            cc.end_beat += cursor_beats;
            cc.bar_index += cursor_bars;
            cc.section_label = format!("{} · {}", kind.label(), cc.section_label);
            all_cues.push(cc);
        }
        sections.push(ConcertSection {
            kind,
            label: lbl.into(),
            start_beat: cursor_beats,
            end_beat: cursor_beats + ch.total_beats,
            start_bar: cursor_bars,
            bar_count: ch.total_bars,
            chorus_index: ch.chorus_index,
            intensity,
            frontline_mode: ch.frontline_mode,
            solo_mode: ch.solo_mode,
        });
        cursor_beats += ch.total_beats;
        cursor_bars += ch.total_bars;
    }

    // 6. TAG ENDING (4 bars = 16 beats): 3-bar turnaround echo + warm held final tonic 6/9 cadence!
    let tag_beats = 16.0_f64.min(head.total_beats.max(4.0));
    let tag_bars = (tag_beats / 4.0).round().max(1.0) as usize;
    let tag_src_start = (head.total_beats - tag_beats).max(0.0);
    let tag_off_rat =
        Rational::new(((cursor_beats - tag_src_start) * 4.0).round() as i64, 4).unwrap();
    for n in &head.notes {
        let b = n.onset.to_f64();
        if b >= tag_src_start - 0.01 && b < head.total_beats {
            let rel = b - tag_src_start;
            let fade = if rel >= tag_beats - 4.0 { 10 } else { 4 };
            all_notes.push(JamNote {
                onset: n.onset + tag_off_rat,
                duration: if rel >= tag_beats - 4.0 {
                    Rational::from_int(4)
                } else {
                    n.duration
                },
                pitch: n.pitch,
                velocity: n.velocity.saturating_sub(fade).max(48),
                voice_index: n.voice_index,
            });
        }
    }
    for c in &head.cues {
        if c.start_beat >= tag_src_start - 0.01 {
            let mut cc = c.clone();
            cc.start_beat = cursor_beats + (cc.start_beat - tag_src_start).max(0.0);
            cc.end_beat = cursor_beats + (cc.end_beat - tag_src_start).max(1.0);
            cc.bar_index = (cc.start_beat / 4.0).floor() as usize;
            cc.section_label = "Tag Ending".into();
            cc.period_arc = "Concert Tag · Final Cadence & Release".into();
            cc.solo_device = "✨ Concert Tag Ending".into();
            all_cues.push(cc);
        }
    }
    sections.push(ConcertSection {
        kind: ConcertSectionKind::TagEnding,
        label: "Tag Ending · Final Cadence".into(),
        start_beat: cursor_beats,
        end_beat: cursor_beats + tag_beats,
        start_bar: cursor_bars,
        bar_count: tag_bars,
        chorus_index: 5,
        intensity: 0.45,
        frontline_mode: FrontlineMode::TwoHornSoli,
        solo_mode: SoloMode::LyricalSolo,
    });
    cursor_beats += tag_beats;
    cursor_bars += tag_bars;

    all_notes.sort_by(|a, b| a.onset.cmp(&b.onset));

    Ok(ConcertArrangement {
        song_slug: head.song_slug,
        song_title: head.song_title,
        key_label: head.key_label,
        bpm: head.bpm,
        swing_ratio: head.swing_ratio,
        groove_name: head.groove_name,
        total_beats: cursor_beats,
        total_bars: cursor_bars,
        sections,
        notes: all_notes,
        cues: all_cues,
        progression_bars: head.progression_bars,
    })
}

// ============================================================================
// Wave 4A: Sub-millisecond 6-Bus Beat-Lookahead Bar-Slice Symbolic Streamer
// ============================================================================

/// A single sample-ready note event routed to one of the 6 `amadeus-worklet` v2 buses.
///
/// Bus assignments match the shared v2 contract verbatim:
/// - `0`: Suitcase Rhodes EP
/// - `1`: Grand Piano
/// - `2`: Plucked Upright Bass
/// - `3`: Brush & Ride Jazz Drums (`36` kick, `38`/`40` snare/brush, `42`/`44` hi-hat, `51`/`59` ride)
/// - `4`: Warm Hollowbody Guitar
/// - `5`: Brass/Reed Formant (5-Horn Supersax / Frontline Soloist)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BarSliceEvent {
    /// Target `amadeus-worklet` v2 bus (`0..=5`).
    pub bus: u8,
    /// MIDI pitch number (`0..=127`; drum note number on Bus `3`).
    pub midi: u8,
    /// Frequency in Hz (exact `440 * 2^((midi-69)/12)` for pitched buses; drum MIDI tag on Bus `3`).
    pub hz: f64,
    /// MIDI velocity (`1..=127`).
    pub velocity: u8,
    /// Bar-relative swung onset in beats (`0.0..4.0`).
    pub onset_beats: f64,
    /// Duration in beats (`> 0.0`).
    pub duration_beats: f64,
    /// Semantic role tag (`"rhodes-pad"`, `"evans-rootless"`, `"bass-walk-1"`, `"ride"`, `"guitar-drop2"`, `"motif-lead"`, `"supersax-horn"`).
    pub role: String,
}

/// Complete `<0.5 ms` per-bar symbolic slice emitted for sub-10ms 6-bus worklet streaming.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JamBarSlice {
    /// Zero-based bar index within the current chorus (`0..total_bars`).
    pub bar_index: u32,
    /// Total bar count of the active song/chart.
    pub total_bars: u32,
    /// Active chorus number (`1`-based).
    pub chorus_index: u32,
    /// Effective tempo in BPM.
    pub bpm: f64,
    /// Active chord symbol for this bar.
    pub chord_symbol: String,
    /// Active section label (e.g. `"A1"`, `"Bridge (B)"`, `"Shout Chorus"`).
    pub section_label: String,
    /// Active adaptive/empirical swing ratio (`0.50..=0.72`).
    pub swing_ratio: f64,
    /// Sample-ready events across all 6 `amadeus-worklet` v2 buses.
    pub events: Vec<BarSliceEvent>,
    /// Updated [`MotifState`] carried into the next streaming bar slice.
    pub motif_state: MotifState,
    /// Optional serialized JSON string of `motif_state` populated by WASM/CLI adapters.
    #[serde(default)]
    pub motif_state_json: String,
    /// Active thematic callback badge if `MotifMemory` triggered in this bar.
    pub active_motif_badge: Option<MotifBadge>,
}

fn midi_to_hz(midi: u8) -> f64 {
    let hz = 440.0 * 2.0_f64.powf((f64::from(midi) - 69.0) / 12.0);
    (hz * 100.0).round() / 100.0
}

fn swing_bar_beat(beat: f64, swing_ratio: f64) -> f64 {
    let base = beat.floor();
    let frac = (beat - base).clamp(0.0, 0.999_999);
    let warped = if frac <= 0.5 {
        (frac / 0.5) * swing_ratio
    } else {
        swing_ratio + ((frac - 0.5) / 0.5) * (1.0 - swing_ratio)
    };
    ((base + warped) * 1000.0).round() / 1000.0
}

/// Generate a single 4-beat streaming bar slice (`<0.5 ms`) across all 6 `amadeus-worklet` v2 buses!
///
/// Designed for a 150 ms Web Audio beat-lookahead scheduler: changing tempo, style, key,
/// piano master, bass feel, or chart takes effect instantaneously on the very next bar
/// (or mid-bar via `clearSchedule`!) without ever rendering an entire 32-bar chorus.
pub fn generate_jam_bar_slice(
    req: &JamRequest,
    bar_index: u32,
    motif_state_in: Option<&MotifState>,
) -> Result<JamBarSlice, BarryError> {
    let std = if let Some(ref raw_chart) = req.custom_chart {
        if !raw_chart.trim().is_empty() {
            parse_custom_chart(raw_chart)?.to_jazz_standard()
        } else {
            lookup_standard(&req.song_slug).unwrap_or_else(|| builtin_standards().remove(0))
        }
    } else {
        lookup_standard(&req.song_slug).unwrap_or_else(|| builtin_standards().remove(0))
    };

    let raw_events = std.progression.events();
    let total_beats = std.progression.total_duration().to_f64().max(4.0);
    let total_bars = (total_beats / 4.0).ceil().max(1.0) as u32;
    let bar_in_chorus = bar_index % total_bars;
    let chorus_num = req.chorus_index.max(1) + (bar_index / total_bars);
    let bar_start = f64::from(bar_in_chorus) * 4.0;

    // Transpose helper
    let shift_iv = Interval::from_generic_and_semitones(0, i16::from(req.transpose_semitones))
        .unwrap_or(Interval::P1);
    let transpose_chord = |c: &Chord| -> Chord {
        if req.transpose_semitones == 0 {
            c.clone()
        } else {
            let mut copy = c.clone();
            copy.root = copy.root.transpose(shift_iv).simplify();
            copy
        }
    };

    let cur_ev = raw_events
        .iter()
        .find(|e| {
            let s = e.onset.to_f64();
            let end = (e.onset + e.duration).to_f64();
            s <= bar_start + 0.01 && end > bar_start + 0.01
        })
        .or_else(|| raw_events.first())
        .ok_or_else(|| BarryError::InvalidHalfStepRule("Empty progression".into()))?;
    let next_ev = raw_events
        .iter()
        .find(|e| e.onset.to_f64() >= bar_start + 3.99)
        .or_else(|| raw_events.first());

    let chord = transpose_chord(&cur_ev.value);
    let next_chord = next_ev.map(|e| transpose_chord(&e.value));

    let bpm = req
        .bpm_override
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(50.0, 320.0))
        .unwrap_or(std.default_bpm);
    let swing_ratio = req
        .swing_override
        .filter(|v| v.is_finite() && *v >= 0.50)
        .map(|s| s.clamp(0.50, 0.72))
        .unwrap_or_else(|| empirical_swing_ratio(bpm));

    let section_label = if chorus_num >= 4 || req.frontline_mode == FrontlineMode::FiveHornSupersax {
        "Shout Chorus".to_string()
    } else if bar_in_chorus >= (total_bars / 2) && bar_in_chorus < (total_bars * 3 / 4) {
        "Bridge (B)".to_string()
    } else if bar_in_chorus >= (total_bars * 3 / 4) {
        "Final A".to_string()
    } else {
        "Section A".to_string()
    };

    let mut events: Vec<BarSliceEvent> = Vec::with_capacity(48);

    // 1. Bus 2 — Upright Bass (`BassFeelMode`)
    if req.bass_enabled {
        let bass_notes = generate_bass_master_bar(
            &chord,
            next_chord.as_ref(),
            req.bass_feel,
            bar_in_chorus as usize,
            chorus_num,
            req.seed,
        );
        for bn in bass_notes {
            let midi = bn.pitch.midi().unwrap_or(40).clamp(28, 64);
            events.push(BarSliceEvent {
                bus: 2,
                midi,
                hz: midi_to_hz(midi),
                velocity: bn.velocity,
                onset_beats: swing_bar_beat(bn.onset_beats, swing_ratio),
                duration_beats: bn.duration_beats,
                role: bn.role.to_string(),
            });
        }
    }

    // 2. Bus 1 (Grand Piano) + Bus 0 (Suitcase Rhodes EP) + Bus 4 (Hollowbody Guitar)
    if req.comp_enabled {
        let pm_style = req.piano_master_style.unwrap_or(match req.comp_style {
            CompingStyle::RootlessFloat => PianoMasterStyle::BillEvansConversational,
            CompingStyle::FourBeatPulse => PianoMasterStyle::RedGarlandBlockLock,
            CompingStyle::BalladRubato | CompingStyle::OpenTenthRub => {
                PianoMasterStyle::BarryScaleOfChords
            }
            _ => PianoMasterStyle::BillEvansConversational,
        });
        let piano_notes = generate_piano_master_bar(
            &chord,
            next_chord.as_ref(),
            pm_style,
            bar_in_chorus as usize,
            chorus_num,
            req.seed,
        );
        for pn in piano_notes {
            let midi = pn.pitch.midi().unwrap_or(60).clamp(36, 96);
            events.push(BarSliceEvent {
                bus: 1,
                midi,
                hz: midi_to_hz(midi),
                velocity: pn.velocity,
                onset_beats: swing_bar_beat(pn.onset_beats, swing_ratio),
                duration_beats: pn.duration_beats,
                role: pn.role.to_string(),
            });
        }

        // Bus 0 — Suitcase Rhodes warm guide-tone stereo pad (gentle sustained harmony bed)
        let scale = map_chord_to_scales(&chord)
            .into_iter()
            .next()
            .map(|m| m.scale)
            .unwrap_or_else(|| SixthDimScale::major6(chord.root));
        let rhodes_v = scale.chord_at(0, SpreadKind::Drop2, 4);
        for &p in rhodes_v.pitches().iter().take(4) {
            let midi = p.midi().unwrap_or(60).clamp(48, 84);
            events.push(BarSliceEvent {
                bus: 0,
                midi,
                hz: midi_to_hz(midi),
                velocity: 54,
                onset_beats: 0.0,
                duration_beats: 3.6,
                role: "rhodes-bed".to_string(),
            });
        }

        // Bus 4 — Warm Hollowbody Guitar (Freddie Green / Alan Kingstone 6th-Dim Drop-2 comp)
        let g_step_a = ((bar_in_chorus % 2) * 2) as i32;
        let g_step_b = g_step_a + 1;
        for (beat, step, vel, role) in [
            (0.0, g_step_a, 62u8, "guitar-drop2-1"),
            (2.0, g_step_b, 56u8, "guitar-drop2-pass"),
            (3.0, g_step_a + 2, 60u8, "guitar-drop2-inv"),
        ] {
            let gv = scale.chord_at(step, SpreadKind::Drop2, 3);
            for &p in gv.pitches().iter().take(4) {
                let midi = p.midi().unwrap_or(55).clamp(45, 76);
                events.push(BarSliceEvent {
                    bus: 4,
                    midi,
                    hz: midi_to_hz(midi),
                    velocity: vel,
                    onset_beats: swing_bar_beat(beat, swing_ratio),
                    duration_beats: 0.85,
                    role: role.to_string(),
                });
            }
        }
    }

    // 3. Bus 3 — Brush & Ride Jazz Drums (36=kick, 38/40=snare/brush, 42/44=hi-hat, 51/59=ride)
    {
        let ride_note: u8 = if bar_in_chorus.is_multiple_of(4) { 59 } else { 51 };
        let drum_hits: &[(f64, u8, u8, &str)] = &[
            (0.0, ride_note, 86, "drum-ride"),
            (0.0, 36, 72, "drum-kick-feather"),
            (1.0, 51, 82, "drum-ride"),
            (1.0, 44, 78, "drum-hihat-2"),
            (1.5, 51, 68, "drum-ride-skip"),
            (2.0, 51, 84, "drum-ride"),
            (2.5, 38, 52, "drum-snare-comp"),
            (3.0, 51, 82, "drum-ride"),
            (3.0, 44, 80, "drum-hihat-4"),
            (3.5, 51, 70, "drum-ride-skip"),
        ];
        for &(beat, d_midi, vel, role) in drum_hits {
            events.push(BarSliceEvent {
                bus: 3,
                midi: d_midi,
                hz: f64::from(d_midi),
                velocity: vel,
                onset_beats: swing_bar_beat(beat, swing_ratio),
                duration_beats: 0.25,
                role: role.to_string(),
            });
        }
    }

    // 4. Bus 5 — Frontline Soloist / MotifMemory / 5-Horn Supersax Brass!
    let mut motif_state: MotifState = motif_state_in.cloned().unwrap_or_default();

    let is_shout =
        req.frontline_mode == FrontlineMode::FiveHornSupersax || chorus_num >= 4;
    let mut active_motif_badge: Option<MotifBadge> = None;

    if req.solo_enabled && req.solo_mode != SoloMode::CompOnly {
        let lead_notes: Vec<(f64, f64, Pitch, u8, &'static str)> =
            if let Some((developed, badge)) = step_motif_memory(
                &mut motif_state,
                &chord,
                bar_in_chorus as usize,
                chorus_num,
                is_shout,
                req.seed,
            ) {
                active_motif_badge = Some(badge);
                developed
                    .into_iter()
                    .map(|dn| {
                        (
                            dn.onset_beats,
                            dn.duration_beats,
                            dn.pitch,
                            dn.velocity,
                            "motif-lead",
                        )
                    })
                    .collect()
            } else {
                // Fast Barry 6th-Dim bebop line cell for non-landmark bars
                let scale = map_chord_to_scales(&chord)
                    .into_iter()
                    .next()
                    .map(|m| m.scale)
                    .unwrap_or_else(|| SixthDimScale::major6(chord.root));
                let start_deg = (((bar_in_chorus as u64 + req.seed) % 5) as i32) + 2;
                let dir: i32 = if bar_in_chorus.is_multiple_of(2) { 1 } else { -1 };
                [0.0, 0.5, 1.0, 1.5, 2.0, 2.5]
                    .iter()
                    .enumerate()
                    .map(|(i, &b)| {
                        let p = scale.pitch_at_step(start_deg + dir * (i as i32), 4);
                        let vel = if i % 2 == 1 { 96 } else { 86 };
                        (b, 0.45, p, vel, "bebop-lead")
                    })
                    .collect()
            };

        for (onset, dur, pitch, vel, role) in lead_notes {
            let sw_onset = swing_bar_beat(onset, swing_ratio);
            if is_shout {
                // Harmonize lead pitch into 5-Horn Supersax block soli on Bus 5!
                let horns = harmonize_five_horn_supersax(pitch, &chord);
                for (hi, hp) in horns.iter().enumerate() {
                    let m = hp.midi().unwrap_or(67).clamp(40, 92);
                    events.push(BarSliceEvent {
                        bus: 5,
                        midi: m,
                        hz: midi_to_hz(m),
                        velocity: vel.saturating_sub((hi as u8) * 3).max(60),
                        onset_beats: sw_onset,
                        duration_beats: dur,
                        role: if hi == 0 {
                            format!("{role}-supersax-lead")
                        } else {
                            "supersax-horn".to_string()
                        },
                    });
                }
            } else {
                let m = pitch.midi().unwrap_or(67).clamp(48, 92);
                events.push(BarSliceEvent {
                    bus: 5,
                    midi: m,
                    hz: midi_to_hz(m),
                    velocity: vel,
                    onset_beats: sw_onset,
                    duration_beats: dur,
                    role: role.to_string(),
                });
            }
        }
    }

    events.sort_by(|a, b| {
        a.onset_beats
            .partial_cmp(&b.onset_beats)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.bus.cmp(&b.bus))
    });

    Ok(JamBarSlice {
        bar_index: bar_in_chorus,
        total_bars,
        chorus_index: chorus_num,
        bpm,
        chord_symbol: chord.to_string(),
        section_label,
        swing_ratio,
        events,
        motif_state,
        motif_state_json: String::new(),
        active_motif_badge,
    })
}
