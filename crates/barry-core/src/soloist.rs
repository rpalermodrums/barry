//! Authentic Barry Harris Throughline, Over-the-Barline & Concept-Extension Soloist Engine (v4).
//!
//! Built from the ground up with:
//! 1. **Baked-In Continuous Harmonic Throughline**: traces a voice-led Guide-Tone skeleton
//!    (`3rd -> 7th -> 3rd -> 7th` moving by half-step or common tone) across the entire 12/16/32/36/64-bar
//!    form so every phrase rides an unbroken melodic thread.
//! 2. **Baked-In Over-the-Barline Phrasing**: phrases launch on authentic jazz upbeats, weave
//!    directly across barlines and 8-bar section seams (`A1 -> A2`, `A2 -> Bridge`, `Bridge -> Final A/C`)
//!    with harmonic anticipation, and finish with real 1.5–3.5 beat breathing rests for interactive comping.
//! 3. **Progressive Concept Extension (`SoloStretch`)**:
//!    - `Inside`: Core Barry 6th-diminished & guide-tone throughline phrasing.
//!    - `Develop`: Motif rhythmic displacement (`+1.5` beats), harmonic anticipation, Four Brothers
//!      diminished-parent chains, and sequential motif extension across ii–V–I.
//!    - `Stretch`: Full master concept extension — silky **16th-note Double-Time Flurries**,
//!      **3-against-4 Hemiola** rhythmic superimposition, **Upper-Structure Triad Pairs** (`D0/D1/D2`),
//!      and controlled **Chromatic Sideslipping (Outside -> Inside)** resolving magnetically back onto
//!      the guide-tone throughline at the barline!
//!    - `AutoBuild`: Naturally escalates across choruses (`Chorus 1 Theme/Inside -> Chorus 2 Develop -> Chorus 3+ Stretch`).

use amadeus_core::{
    Chord, ChordQuality, Pitch, Rational, SpelledPitchClass, SpellingPreference, Timeline,
};
use serde::{Deserialize, Serialize};

use crate::melody::BebopScaleFamily;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SoloistStyle {
    Lyrical,
    #[default]
    Bebop,
    BluesSoul,
}

impl SoloistStyle {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "lyrical" | "lounge" | "ballad" | "melodic" | "chill" => Self::Lyrical,
            "blues" | "soul" | "blues-soul" | "gospel" | "funk" => Self::BluesSoul,
            _ => Self::Bebop,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Lyrical => "Lyrical Singing Solo",
            Self::Bebop => "Barry Harris Bebop",
            Self::BluesSoul => "Blues & Soul Pocket",
        }
    }
}

/// Controls how far the soloist extends Barry Harris's core harmonic & rhythmic concepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SoloStretch {
    /// Escalates naturally across choruses (Ch 1 Inside -> Ch 2 Develop -> Ch 3+ Full Stretch).
    #[default]
    AutoBuild,
    /// Core Barry Harris throughline, over-the-barline phrasing & classic 6th-diminished vocabulary.
    Inside,
    /// Extends via motif displacement, harmonic anticipation, Four Brothers chains & Tritone's Minor.
    Develop,
    /// Full concept stretch: double-time 16th flurries, 3-vs-4 hemiola, upper-structure triad pairs & chromatic sideslipping!
    Stretch,
}

impl SoloStretch {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "inside" | "core" | "classic" | "level1" | "1" => Self::Inside,
            "develop" | "displace" | "extend" | "level2" | "2" => Self::Develop,
            "stretch" | "outside" | "double-time" | "max" | "level3" | "3" => Self::Stretch,
            _ => Self::AutoBuild,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AutoBuild => "Auto-Build Across Choruses",
            Self::Inside => "Inside · Core Barry Throughline",
            Self::Develop => "Develop · Displace & 4 Brothers",
            Self::Stretch => "Stretch · Double-Time, Hemiola & Outside",
        }
    }

    /// Resolve effective stretch level & chorus narrative label for a given `chorus_index` (1-based).
    pub fn resolve_for_chorus(self, chorus_index: u32) -> (SoloStretch, String) {
        match self {
            Self::AutoBuild => match chorus_index {
                0 | 1 => (
                    Self::Inside,
                    "Chorus 1 · Throughline Statement & Over-the-Barline Phrasing".into(),
                ),
                2 => (
                    Self::Develop,
                    "Chorus 2 · Motif Displacement, Anticipation & 4 Brothers".into(),
                ),
                3 => (
                    Self::Stretch,
                    "Chorus 3 · Double-Time 16ths, 3-vs-4 Hemiola & Outside Stretch".into(),
                ),
                n => (
                    Self::Stretch,
                    format!("Chorus {n} · Peak Concept Extension & Home Cadence"),
                ),
            },
            Self::Inside => (
                Self::Inside,
                "Inside · Core Barry Throughline & Over-the-Barline Phrasing".into(),
            ),
            Self::Develop => (
                Self::Develop,
                "Develop · Displaced Motifs, Anticipation & Four Brothers".into(),
            ),
            Self::Stretch => (
                Self::Stretch,
                "Stretch · Double-Time 16ths, 3-vs-4 Hemiola & Outside Sideslip".into(),
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoloistNote {
    pub onset: Rational,
    pub duration: Rational,
    pub pitch: Pitch,
    pub velocity: u8,
    pub device: String,
    pub detail: String,
    pub period_role: String,
    pub extension_tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhraseWindow {
    pub start_beat: f64,
    pub end_beat: f64,
    pub period_role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoloistChorus {
    pub style: SoloistStyle,
    pub effective_stretch: SoloStretch,
    pub chorus_arc_label: String,
    pub notes: Vec<SoloistNote>,
    /// Active speaking windows `(start_beat, end_beat)` so the comping pianist knows EXACTLY when the soloist breathes!
    pub phrase_windows: Vec<PhraseWindow>,
    /// Continuous voice-led guide-tone throughline `(start_beat, guide_pitch)` spanning the form.
    pub throughline_pitches: Vec<(f64, Pitch)>,
    pub over_barline_phrase_count: usize,
    pub double_time_note_count: usize,
    pub devices_used: Vec<String>,
    pub extension_techniques: Vec<String>,
    pub downbeat_chord_tone_ratio: f64,
    pub barline_resolution_rate: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExtensionMode {
    CoreThroughline,
    MotifDisplaced,
    HarmonicAnticipation,
    FourBrothersChain,
    UpperStructureTriads,
    Hemiola3v4,
    DoubleTimeFlurry,
    ChromaticSideslip,
}

impl ExtensionMode {
    fn tag(self) -> &'static str {
        match self {
            Self::CoreThroughline => "🧵 Guide-Tone Throughline",
            Self::MotifDisplaced => "🔁 Motif Displaced (+1.5b Across Barline)",
            Self::HarmonicAnticipation => "⏭ Harmonic Anticipation (Over Barline)",
            Self::FourBrothersChain => "🎨 Four Brothers Diminished Chain",
            Self::UpperStructureTriads => "✨ Upper-Structure Triad Pair",
            Self::Hemiola3v4 => "📐 3-vs-4 Hemiola Superimposition",
            Self::DoubleTimeFlurry => "⚡ Double-Time 16th Flurry",
            Self::ChromaticSideslip => "🌀 Chromatic Sideslip (Outside → Inside)",
        }
    }
}

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

fn midi_to_pitch(m: i32) -> Pitch {
    Pitch::from_midi(m.clamp(48, 96) as u8, SpellingPreference::Flat)
        .unwrap_or_else(|_| "C5".parse().unwrap())
}

fn pc_name(pc: i32) -> String {
    SpelledPitchClass::from_chroma(pc.rem_euclid(12) as u8, SpellingPreference::Flat).to_string()
}

fn is_dominant(q: ChordQuality) -> bool {
    matches!(
        q,
        ChordQuality::Dominant7
            | ChordQuality::Dominant7Alt
            | ChordQuality::Augmented7
            | ChordQuality::Dominant7Sus4
            | ChordQuality::Dominant7Sus2
    )
}

fn chord_at_beat(progression: &Timeline<Chord>, beat: f64) -> &Chord {
    let spans = progression.events();
    let total = progression.total_duration().to_f64().max(1.0);
    let wrapped = beat.rem_euclid(total);
    for ev in spans {
        if wrapped >= ev.onset.to_f64() - 1e-4 && wrapped < ev.end().to_f64() - 1e-4 {
            return &ev.value;
        }
    }
    &spans[0].value
}

/// If the next chord change occurs within `lookahead_beats`, return that upcoming chord
/// so harmonic anticipation can lean into it across the barline!
fn upcoming_chord_within(
    progression: &Timeline<Chord>,
    beat: f64,
    lookahead_beats: f64,
) -> Option<&Chord> {
    let spans = progression.events();
    for (idx, ev) in spans.iter().enumerate() {
        let s = ev.onset.to_f64();
        let e = ev.end().to_f64();
        if beat >= s - 1e-4 && beat < e - 1e-4 {
            if e - beat <= lookahead_beats + 1e-4 && e - beat > 0.05 {
                let nxt = &spans[(idx + 1) % spans.len()].value;
                if nxt.root != ev.value.root || nxt.quality != ev.value.quality {
                    return Some(nxt);
                }
            }
            break;
        }
    }
    None
}

fn barry_pools(chord: &Chord, lo: i32, hi: i32) -> (Vec<i32>, Vec<i32>) {
    let family = BebopScaleFamily::from_chord(chord);
    let base_scale = family.base_scale(chord.root);
    let scale_pcs: Vec<u8> = base_scale
        .pitch_classes()
        .into_iter()
        .map(|p| p.chroma())
        .collect();
    let mut scale_midis: Vec<i32> = (lo..=hi)
        .filter(|m| scale_pcs.contains(&((m.rem_euclid(12)) as u8)))
        .collect();

    let mut chord_pcs: Vec<u8> = chord.pitch_classes().into_iter().map(|p| p.chroma()).collect();
    let sixth_pc = (chord.root.chroma() + 9) % 12;
    if !is_dominant(chord.quality) && !chord_pcs.contains(&sixth_pc) {
        chord_pcs.push(sixth_pc);
    }
    let mut chord_midis: Vec<i32> = (lo..=hi)
        .filter(|m| chord_pcs.contains(&((m.rem_euclid(12)) as u8)))
        .collect();

    if scale_midis.is_empty() {
        scale_midis = (lo..=hi).step_by(2).collect();
    }
    if chord_midis.is_empty() {
        chord_midis = scale_midis.clone();
    }
    (scale_midis, chord_midis)
}

fn pick_guide_target(chord: &Chord, ref_midi: i32, lo: i32, hi: i32) -> i32 {
    let pcset = chord.pcset();
    let guides: Vec<u8> = chord.guide_tones().into_iter().map(|g| g.chroma()).collect();
    let third_pc = guides.first().copied();
    let seventh_pc = guides.get(1).copied();
    let sixth_pc = (chord.root.chroma() + 9) % 12;

    let mut best_m = ref_midi.clamp(lo, hi);
    let mut best_score = 10_000_i32;

    for m in lo..=hi {
        let pc = (m.rem_euclid(12)) as u8;
        let role_bonus = if Some(pc) == third_pc {
            0
        } else if Some(pc) == seventh_pc {
            1
        } else if pcset.contains(pc) && pc != chord.root.chroma() {
            3
        } else if !is_dominant(chord.quality) && pc == sixth_pc {
            4
        } else if pc == chord.root.chroma() {
            6
        } else {
            continue;
        };
        let dist = (m - ref_midi).abs();
        let score = dist * 2 + role_bonus;
        if score < best_score {
            best_score = score;
            best_m = m;
        }
    }
    best_m
}

/// Trace a continuous, voice-led Guide-Tone Throughline (`3rd -> 7th -> 3rd -> 7th`)
/// spanning every chord span of the full standard!
fn build_guide_throughline(progression: &Timeline<Chord>, start_midi: i32) -> Vec<(f64, f64, i32)> {
    let mut out = Vec::with_capacity(progression.len());
    let mut cur = start_midi.clamp(67, 76);
    for ev in progression.events() {
        let g = pick_guide_target(&ev.value, cur, 64, 79);
        // Gentle centering if the descending 7th->3rd chain drifts too low
        let adjusted = if g < 66 {
            pick_guide_target(&ev.value, g + 5, 67, 78)
        } else {
            g
        };
        out.push((ev.onset.to_f64(), ev.end().to_f64(), adjusted));
        cur = adjusted;
    }
    out
}

/// Retrieve the active guide-tone throughline pitch at `beat`, lifted smoothly into `[reg_lo, reg_hi]`.
fn throughline_at(throughline: &[(f64, f64, i32)], beat: f64, reg_lo: i32, reg_hi: i32) -> i32 {
    let base = throughline
        .iter()
        .find(|&&(s, e, _)| beat >= s - 1e-4 && beat < e - 1e-4)
        .or_else(|| throughline.first())
        .map(|&(_, _, m)| m)
        .unwrap_or((reg_lo + reg_hi) / 2);
    let mut m = base;
    while m < reg_lo {
        m += 12;
    }
    while m > reg_hi {
        m -= 12;
    }
    m.clamp(reg_lo, reg_hi)
}

fn step_in_pool(pool: &[i32], cur_midi: i32, delta: i32) -> i32 {
    if pool.is_empty() {
        return cur_midi;
    }
    let idx = pool
        .iter()
        .enumerate()
        .min_by_key(|(_, &m)| (m - cur_midi).abs())
        .map(|(i, _)| i as i32)
        .unwrap_or(0);
    let next = (idx + delta).clamp(0, pool.len() as i32 - 1) as usize;
    pool[next]
}

/// Build an extended Barry Harris color pitch pool for a given `ExtensionMode` over `chord`:
/// - `FourBrothersChain`: the dominant's Diminished Parent + its 4 Brother roots (`r, r+3, r+6, r+9`)
/// - `UpperStructureTriads`: pair of adjacent major triads floating cleanly above the chord (`bII + bVI` on dom7, `V + VI` / `II + III` on maj/min)
/// - `ChromaticSideslip`: `+1` semitone outside-shifted chord/scale pool (resolved cleanly on barlines!)
fn extension_pool(chord: &Chord, ext: ExtensionMode, lo: i32, hi: i32) -> Option<Vec<i32>> {
    let r = chord.root.chroma() as i32;
    match ext {
        ExtensionMode::FourBrothersChain => {
            // Barry's 4 Brothers share ONE Diminished Parent (`r+1, r+4, r+7, r+10`) plus the 4 brother roots (`r, r+3, r+6, r+9`)
            // -> exact symmetric octatonic/diminished-family arpeggio pool!
            let pcs = [
                (r + 1) % 12,
                (r + 3) % 12,
                (r + 4) % 12,
                (r + 6) % 12,
                (r + 7) % 12,
                (r + 9) % 12,
                (r + 10) % 12,
            ];
            Some(
                (lo..=hi)
                    .filter(|m| pcs.contains(&m.rem_euclid(12)))
                    .collect(),
            )
        }
        ExtensionMode::UpperStructureTriads => {
            // Pair of shimmering upper-structure major triads from Barry's cross-parent lattice!
            let (t1, t2) = if is_dominant(chord.quality) {
                // bII major (b9, 11, b13) + bVI major (b13, 1, #9) over Dom7!
                ((r + 1) % 12, (r + 8) % 12)
            } else if matches!(
                chord.quality,
                ChordQuality::Minor7 | ChordQuality::Minor6 | ChordQuality::Minor | ChordQuality::MinorMajor7
            ) {
                // bIII major + IV major triad pair (soaring Dorian/Minor6 pentatonic lift!)
                ((r + 3) % 12, (r + 5) % 12)
            } else {
                // V major + II major triad pair (Lydian/Major-6th bright upper-structure shimmer!)
                ((r + 7) % 12, (r + 2) % 12)
            };
            let pcs = [
                t1,
                (t1 + 4) % 12,
                (t1 + 7) % 12,
                t2,
                (t2 + 4) % 12,
                (t2 + 7) % 12,
            ];
            Some(
                (lo..=hi)
                    .filter(|m| pcs.contains(&m.rem_euclid(12)))
                    .collect(),
            )
        }
        ExtensionMode::ChromaticSideslip => {
            // Shift the chord's Barry scale +1 semitone UP for unmistakable controlled outside tension!
            let (base_scale, _) = barry_pools(chord, lo - 1, hi - 1);
            Some(
                base_scale
                    .into_iter()
                    .map(|m| (m + 1).clamp(lo, hi))
                    .collect(),
            )
        }
        _ => None,
    }
}

/// Choose a Barry Harris pitch smoothly connecting `cur_midi` toward `target_midi` over `chord`,
/// honoring Tritone's Minor (`bII m6`), Extension Pools, Ascending `#5`, and Descending Half-Step Rules!
fn next_barry_step(
    chord: &Chord,
    cur_midi: i32,
    target_midi: i32,
    prefer_tritone: bool,
    ext: ExtensionMode,
    in_outside_window: bool,
    lo: i32,
    hi: i32,
) -> i32 {
    let (scale_pool, chord_pool) = barry_pools(chord, lo, hi);
    let diff = target_midi - cur_midi;

    // 1. Active Concept-Extension harmonic pool (Four Brothers, Upper-Structure Triad Pairs, or Sideslip!)
    if matches!(
        ext,
        ExtensionMode::FourBrothersChain | ExtensionMode::UpperStructureTriads
    ) || (ext == ExtensionMode::ChromaticSideslip && in_outside_window)
    {
        if let Some(pool) = extension_pool(chord, ext, lo, hi) {
            if !pool.is_empty() {
                let dir = if diff >= 0 { 1 } else { -1 };
                let step = if ext == ExtensionMode::UpperStructureTriads && diff.abs() > 3 {
                    dir * 2
                } else {
                    dir
                };
                return step_in_pool(&pool, cur_midi, step);
            }
        }
    }

    // 2. Barry's Tritone's Minor (`bII m6`) on dominants in high-tension passages
    if prefer_tritone && is_dominant(chord.quality) {
        let r = chord.root.chroma() as i32;
        let b2_pcs = [
            (r + 1) % 12,
            (r + 3) % 12,
            (r + 4) % 12,
            (r + 8) % 12,
            (r + 10) % 12,
        ];
        let color_pool: Vec<i32> = (lo..=hi)
            .filter(|m| b2_pcs.contains(&m.rem_euclid(12)))
            .collect();
        if !color_pool.is_empty() {
            return step_in_pool(&color_pool, cur_midi, if diff >= 0 { 1 } else { -1 });
        }
    }

    // 3. Classic Barry Chords Up / Scales Down + Extra-Note #5 / Half-Step Rule
    if diff.abs() <= 1 {
        step_in_pool(
            &scale_pool,
            cur_midi,
            if cur_midi < (lo + hi) / 2 { 1 } else { -1 },
        )
    } else if diff > 4 {
        step_in_pool(&chord_pool, cur_midi, 1)
    } else if diff > 0 {
        let fifth_pc = (chord.root.chroma() as i32 + 7) % 12;
        let next_diat = step_in_pool(&scale_pool, cur_midi, 1);
        if cur_midi.rem_euclid(12) == fifth_pc && next_diat - cur_midi == 2 {
            cur_midi + 1
        } else {
            next_diat
        }
    } else if diff < -4 {
        step_in_pool(&scale_pool, cur_midi, -1)
    } else {
        let root_pc = chord.root.chroma() as i32;
        let hs_pc = if is_dominant(chord.quality) {
            root_pc
        } else {
            (root_pc + 9) % 12
        };
        let next_diat = step_in_pool(&scale_pool, cur_midi, -1);
        if cur_midi.rem_euclid(12) == hs_pc && cur_midi - next_diat == 2 {
            cur_midi - 1
        } else {
            next_diat
        }
    }
}

/// Reusable rhythmic/contour motif established in Period 1 and developed/displaced across the form!
#[derive(Clone)]
struct MotifSeed {
    /// Relative durations in 1/2-beat units (8th notes)
    dur_eighths: Vec<i64>,
    /// Relative contour steps (`+1/-1` scale, `+2/-2` chord leap, `-3` Barry Octave-Drop Pivot)
    contour: Vec<i32>,
    /// Beat pickup offset inside bar (in 8th notes: `2` = beat 2, `3` = "and" of 2, `5` = "and" of 3)
    pickup_eighths: i64,
}

fn choose_opening_motif(style: SoloistStyle, rng: &mut u64) -> MotifSeed {
    let pick = (lcg(rng) % 3) as usize;
    match style {
        SoloistStyle::Lyrical => match pick {
            // Singing pickup crossing barline onto a sustained guide-tone throughline note!
            0 => MotifSeed {
                dur_eighths: vec![1, 2, 1, 3, 2, 1, 3],
                contour: vec![0, 1, 1, -1, -1, 1, 0],
                pickup_eighths: 5,
            },
            1 => MotifSeed {
                dur_eighths: vec![1, 2, 1, 1, 4, 2],
                contour: vec![0, 2, -1, -1, -1, 0],
                pickup_eighths: 3,
            },
            _ => MotifSeed {
                dur_eighths: vec![1, 1, 2, 3, 1, 3],
                contour: vec![0, 1, 1, -1, -1, 0],
                pickup_eighths: 5,
            },
        },
        SoloistStyle::BluesSoul => match pick {
            0 => MotifSeed {
                dur_eighths: vec![1, 2, 1, 1, 3, 1, 3],
                contour: vec![0, 2, 1, -1, -2, 1, 0],
                pickup_eighths: 5,
            },
            1 => MotifSeed {
                dur_eighths: vec![2, 1, 1, 3, 2, 2],
                contour: vec![0, 1, -1, 2, -1, 0],
                pickup_eighths: 3,
            },
            _ => MotifSeed {
                dur_eighths: vec![1, 1, 2, 1, 3, 1, 2],
                contour: vec![0, 1, 1, -1, -1, 1, 0],
                pickup_eighths: 5,
            },
        },
        SoloistStyle::Bebop => match pick {
            // Classic Bud/Barry upbeat launch sweeping across the barline with Pivot -> Scale -> Target!
            0 => MotifSeed {
                dur_eighths: vec![1, 1, 1, 1, 1, 1, 2, 1, 1, 3],
                contour: vec![0, -3, 1, 1, 1, -1, -1, 2, -1, 0],
                pickup_eighths: 5,
            },
            1 => MotifSeed {
                dur_eighths: vec![1, 1, 1, 1, 1, 1, 1, 2, 1, 2],
                contour: vec![0, 2, 2, -1, -1, -1, -1, 1, -1, 0],
                pickup_eighths: 3,
            },
            _ => MotifSeed {
                dur_eighths: vec![1, 1, 2, 1, 1, 1, 1, 1, 1, 3],
                contour: vec![0, 1, 1, -1, -1, -1, 1, 1, -1, 0],
                pickup_eighths: 5,
            },
        },
    }
}

/// Realize a single multi-bar, over-the-barline phrase starting at `start_q8` (in eighth-notes),
/// anchored to the continuous guide-tone `throughline`, with optional Double-Time 16th Flurries,
/// 3-vs-4 Hemiola accents, Harmonic Anticipation, Four Brothers / Upper-Structure Triad Pairs,
/// or Chromatic Sideslipping!
#[allow(clippy::too_many_arguments)]
fn realize_phrase(
    progression: &Timeline<Chord>,
    throughline: &[(f64, f64, i32)],
    start_q8: i64,
    max_end_q8: i64,
    durs_8: &[i64],
    contour: &[i32],
    cur_midi: &mut i32,
    reg_lo: i32,
    reg_hi: i32,
    style: SoloistStyle,
    ext: ExtensionMode,
    use_triplet_peak: bool,
    use_tritone_color: bool,
    use_enclosure_end: bool,
    device: &str,
    detail: &str,
    period_role: &str,
    out_notes: &mut Vec<SoloistNote>,
    barline_checks: &mut usize,
    barline_hits: &mut usize,
    double_time_count: &mut usize,
) -> i64 {
    let r1_8 = Rational::new(1, 8).unwrap();
    let r1_4 = Rational::new(1, 4).unwrap();
    let r1_3 = Rational::new(1, 3).unwrap();
    let r1_2 = Rational::new(1, 2).unwrap();

    let mut pos_8 = start_q8;
    let n_steps = durs_8.len().min(contour.len());
    if n_steps == 0 || pos_8 >= max_end_q8 {
        return pos_8;
    }

    // Aim the entire phrase toward the continuous Guide-Tone Throughline at the phrase's cadence beat!
    let total_phrase_8: i64 = durs_8.iter().take(n_steps).sum();
    let planned_end_8 = (start_q8 + total_phrase_8 - durs_8[n_steps - 1]).min(max_end_q8 - 1);
    let planned_end_beat = planned_end_8 as f64 * 0.5;
    let landing_chord = chord_at_beat(progression, planned_end_beat);
    let tl_end = throughline_at(throughline, planned_end_beat, reg_lo, reg_hi);
    let landing_target = pick_guide_target(landing_chord, tl_end, reg_lo, reg_hi);

    // Entry pitch connects smoothly from `cur_midi` toward the starting beat's guide-tone throughline!
    let start_beat = pos_8 as f64 * 0.5;
    let start_chord = if ext == ExtensionMode::HarmonicAnticipation {
        upcoming_chord_within(progression, start_beat, 1.5)
            .unwrap_or_else(|| chord_at_beat(progression, start_beat))
    } else {
        chord_at_beat(progression, start_beat)
    };
    let tl_start = throughline_at(throughline, start_beat, reg_lo, reg_hi);
    let blended_start = ((*cur_midi * 2 + tl_start) / 3).clamp(reg_lo, reg_hi);
    *cur_midi = pick_guide_target(start_chord, blended_start, reg_lo, reg_hi);

    let peak_idx = n_steps / 2;
    let ext_tag = ext.tag();
    let mut emitted_dt = false;

    for i in 0..n_steps {
        if pos_8 >= max_end_q8 {
            break;
        }
        let d8 = durs_8[i].min(max_end_q8 - pos_8).max(1);
        let beat = pos_8 as f64 * 0.5;
        let actual_chord = chord_at_beat(progression, beat);
        // For Harmonic Anticipation, enter the NEXT bar's chord 1 beat early (never corrupting Beat 1 itself!)
        let harm_chord = if ext == ExtensionMode::HarmonicAnticipation && pos_8 % 8 != 0 {
            upcoming_chord_within(progression, beat, 1.0).unwrap_or(actual_chord)
        } else {
            actual_chord
        };

        let (scale_pool, chord_pool) = barry_pools(harm_chord, reg_lo, reg_hi);
        let is_bar_downbeat = pos_8 % 8 == 0;
        let is_last = i + 1 == n_steps || pos_8 + d8 >= max_end_q8;

        // Controlled outside window for Chromatic Sideslip: strictly interior notes (never Beat 1 or landing!)
        let in_outside_window = ext == ExtensionMode::ChromaticSideslip
            && !is_bar_downbeat
            && !is_last
            && i >= 1
            && i + 2 < n_steps;

        // Compute target pitch guided by the continuous throughline!
        let tl_here = throughline_at(throughline, beat, reg_lo, reg_hi);
        let raw_next_m = if i == 0 {
            *cur_midi
        } else if is_last {
            // Always resolve squarely onto the ACTUAL chord's guide-tone throughline at this beat!
            pick_guide_target(actual_chord, tl_here, reg_lo, reg_hi)
        } else if is_bar_downbeat {
            // Crossing a barline mid-phrase! Snap squarely onto the new chord's voice-led throughline guide tone!
            let guide_anchor = ((*cur_midi + tl_here) / 2).clamp(reg_lo, reg_hi);
            pick_guide_target(actual_chord, guide_anchor, reg_lo, reg_hi)
        } else if use_enclosure_end && n_steps >= 4 && i + 3 == n_steps {
            // 3-note surround: diatonic above landing target
            step_in_pool(&scale_pool, landing_target + 2, 0).clamp(reg_lo, reg_hi)
        } else if use_enclosure_end && n_steps >= 4 && i + 2 == n_steps {
            // Chromatic half-step below landing target -> pulls magnetically into final note!
            (landing_target - 1).clamp(reg_lo, reg_hi)
        } else {
            let c = contour[i];
            if c == -3 && *cur_midi >= reg_lo + 7 {
                // Authentic Barry Octave-Drop Pivot (max 9 semitones so line stays vocal & connected!)
                step_in_pool(&chord_pool, *cur_midi, -3)
                    .max(*cur_midi - 9)
                    .max(reg_lo)
            } else if c.abs() >= 2 {
                step_in_pool(&chord_pool, *cur_midi, c.signum())
            } else if c == 0 {
                *cur_midi
            } else {
                let desired = if c > 0 {
                    (*cur_midi + 2).min(reg_hi)
                } else {
                    (*cur_midi - 2).max(reg_lo)
                };
                let blended = if i + 3 >= n_steps {
                    landing_target
                } else {
                    desired
                };
                next_barry_step(
                    harm_chord,
                    *cur_midi,
                    blended,
                    use_tritone_color,
                    ext,
                    in_outside_window,
                    reg_lo,
                    reg_hi,
                )
            }
        };

        // Keep every melodic leap vocal & connected (<= 10 semitones except true barline target)!
        let mut clamped_m = raw_next_m.clamp(reg_lo, reg_hi);
        if !is_bar_downbeat && !is_last && (clamped_m - *cur_midi).abs() > 10 {
            let dir = (clamped_m - *cur_midi).signum();
            clamped_m = (*cur_midi + dir * 7).clamp(reg_lo, reg_hi);
            clamped_m = step_in_pool(&scale_pool, clamped_m, 0);
        }

        if is_bar_downbeat {
            *barline_checks += 1;
            let pc = clamped_m.rem_euclid(12) as u8;
            let sixth = (actual_chord.root.chroma() + 9) % 12;
            if actual_chord.pcset().contains(pc) || (!is_dominant(actual_chord.quality) && pc == sixth) {
                *barline_hits += 1;
            }
        }

        // Expressive human phrase arch + 3-vs-4 Hemiola cross-barline accents!
        let progress = (i as f64) / (n_steps.max(2) - 1) as f64;
        let arch = (progress * std::f64::consts::PI).sin();
        let accent_boost = if ext == ExtensionMode::Hemiola3v4 {
            // Accent every 3rd eighth-note (3-against-4 hemiola groove across the barline!)
            if (pos_8 - start_q8) % 3 == 0 {
                12.0
            } else {
                -7.0
            }
        } else if pos_8 % 2 == 0 {
            5.0
        } else {
            -4.0
        };
        let vel = (82.0 + 22.0 * arch + accent_boost).round().clamp(70.0, 118.0) as u8;

        // ---------------------------------------------------------------------
        // DOUBLE-TIME 16TH-NOTE FLURRY (in `DoubleTimeFlurry` mode at peak!)
        // Emits a silky 4-to-8-note 1/4-beat cascade climbing up chord tones & cascading
        // smoothly down Barry's scale right toward the next throughline guide tone!
        // ---------------------------------------------------------------------
        if ext == ExtensionMode::DoubleTimeFlurry
            && !emitted_dt
            && !is_last
            && i >= 1
            && i + 1 < n_steps
            && d8 >= 2
        {
            emitted_dt = true;
            let n_16ths = (d8 * 2).min(8) as usize; // 4, 6, or 8 silky 16th notes!
            let base_on = Rational::new(pos_8, 2).unwrap();
            let mut dt_m = clamped_m;
            let dt_peak = n_16ths / 2;
            for k in 0..n_16ths {
                let sub_on = base_on + Rational::from_int(k as i64) * r1_4;
                let sub_chord = chord_at_beat(progression, sub_on.to_f64());
                let (s_pool, c_pool) = barry_pools(sub_chord, reg_lo, reg_hi);
                if k > 0 {
                    dt_m = if k <= dt_peak {
                        // Chords Up on the ascent!
                        step_in_pool(&c_pool, dt_m, 1).min(reg_hi)
                    } else {
                        // Barry Scale Down toward landing target!
                        next_barry_step(
                            sub_chord,
                            dt_m,
                            landing_target,
                            use_tritone_color,
                            ExtensionMode::CoreThroughline,
                            false,
                            reg_lo,
                            reg_hi,
                        )
                    };
                    // Guarantee clean vocal spacing inside double-time run
                    if (dt_m - *cur_midi).abs() > 7 {
                        dt_m = step_in_pool(&s_pool, *cur_midi, (dt_m - *cur_midi).signum());
                    }
                }
                let sub_vel = (vel as i32 + if k == dt_peak { 8 } else if k % 2 == 0 { 2 } else { -5 })
                    .clamp(74, 118) as u8;
                out_notes.push(SoloistNote {
                    onset: sub_on,
                    duration: r1_4,
                    pitch: midi_to_pitch(dt_m),
                    velocity: sub_vel,
                    device: device.into(),
                    detail: detail.into(),
                    period_role: period_role.into(),
                    extension_tag: ext_tag.into(),
                });
                *cur_midi = dt_m;
                *double_time_count += 1;
            }
            pos_8 += d8;
            continue;
        }

        // Authentic 1-beat Barry Triplet Ornament right at the phrase peak (un-swung exact 1/3 beats!)
        if use_triplet_peak && i == peak_idx && d8 == 2 && pos_8 % 2 == 0 {
            let on = Rational::new(pos_8, 2).unwrap();
            let upper = step_in_pool(&scale_pool, clamped_m, 1).clamp(reg_lo, reg_hi);
            for (tk, tm) in [clamped_m, upper, clamped_m].into_iter().enumerate() {
                out_notes.push(SoloistNote {
                    onset: on + Rational::from_int(tk as i64) * r1_3,
                    duration: r1_3,
                    pitch: midi_to_pitch(tm),
                    velocity: vel.saturating_sub(if tk == 1 { 6 } else { 0 }),
                    device: device.into(),
                    detail: detail.into(),
                    period_role: period_role.into(),
                    extension_tag: ext_tag.into(),
                });
            }
            *cur_midi = clamped_m;
            pos_8 += d8;
            continue;
        }

        // Tasteful blues/lyrical chromatic grace scoop on held singing landings
        let grace = (style == SoloistStyle::BluesSoul || (style == SoloistStyle::Lyrical && is_last))
            && d8 >= 2
            && (i == 0 || is_last)
            && pos_8 >= 1
            && (pos_8 as f64 * 0.5 - start_beat) >= 0.25;
        let onset = Rational::new(pos_8, 2).unwrap();
        if grace {
            out_notes.push(SoloistNote {
                onset: onset - r1_8,
                duration: r1_8,
                pitch: midi_to_pitch(clamped_m - 1),
                velocity: vel.saturating_sub(20),
                device: device.into(),
                detail: detail.into(),
                period_role: period_role.into(),
                extension_tag: ext_tag.into(),
            });
        }

        let dur = if d8 == 1 {
            r1_2 * Rational::new(92, 100).unwrap()
        } else {
            Rational::new(d8, 2).unwrap()
        };

        out_notes.push(SoloistNote {
            onset,
            duration: dur,
            pitch: midi_to_pitch(clamped_m),
            velocity: vel,
            device: device.into(),
            detail: detail.into(),
            period_role: period_role.into(),
            extension_tag: ext_tag.into(),
        });
        *cur_midi = clamped_m;
        pos_8 += d8;
    }

    pos_8
}

/// Compose a complete, throughline-anchored, over-the-barline Barry Harris solo (default `Develop` level).
pub fn improvise_barry_solo(
    progression: &Timeline<Chord>,
    start_pitch: Pitch,
    style: SoloistStyle,
    seed: u64,
) -> SoloistChorus {
    improvise_barry_solo_extended(progression, start_pitch, style, SoloStretch::Develop, 2, seed)
}

/// Compose a complete, throughline-anchored, over-the-barline Barry Harris solo with explicit
/// Concept-Extension level (`SoloStretch`) and multi-chorus narrative escalation (`chorus_index`)!
pub fn improvise_barry_solo_extended(
    progression: &Timeline<Chord>,
    start_pitch: Pitch,
    style: SoloistStyle,
    stretch: SoloStretch,
    chorus_index: u32,
    seed: u64,
) -> SoloistChorus {
    let (eff_stretch, chorus_arc_label) = stretch.resolve_for_chorus(chorus_index);
    let spans = progression.events();
    if spans.is_empty() {
        return SoloistChorus {
            style,
            effective_stretch: eff_stretch,
            chorus_arc_label,
            notes: Vec::new(),
            phrase_windows: Vec::new(),
            throughline_pitches: Vec::new(),
            over_barline_phrase_count: 0,
            double_time_note_count: 0,
            devices_used: Vec::new(),
            extension_techniques: Vec::new(),
            downbeat_chord_tone_ratio: 1.0,
            barline_resolution_rate: 1.0,
        };
    }

    let total_beats = progression.total_duration().to_f64();
    let total_bars = (total_beats / 4.0).round() as usize;
    let total_q8 = (total_beats * 2.0).round() as i64;

    let mut rng = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((chorus_index as u64).wrapping_mul(0x94D0_49BB_1331_11EB))
        .wrapping_add(0xBF58_476D_1CE4_E5B9);

    let start_midi = (start_pitch.semitones() as i32 + 12).clamp(69, 77);
    let throughline = build_guide_throughline(progression, start_midi);
    let throughline_pitches: Vec<(f64, Pitch)> = throughline
        .iter()
        .map(|&(s, _, m)| (s, midi_to_pitch(m)))
        .collect();

    let motif = choose_opening_motif(style, &mut rng);
    let mut cur_midi = throughline_at(&throughline, 0.0, 67, 78);

    let mut notes: Vec<SoloistNote> = Vec::new();
    let mut phrase_windows: Vec<PhraseWindow> = Vec::new();
    let mut devices_used: Vec<String> = Vec::new();
    let mut extension_techniques: Vec<String> = Vec::new();
    let mut barline_checks = 0usize;
    let mut barline_hits = 0usize;
    let mut double_time_note_count = 0usize;

    let mut record_ext = |ext: ExtensionMode| {
        let t = ext.tag().to_string();
        if !extension_techniques.contains(&t) {
            extension_techniques.push(t);
        }
    };

    // Monotonic timeline cursor so over-the-barline section bridges NEVER collide with the next period!
    let mut cursor_q8: i64 = 0;

    // 12-bar Blues: 3 x 4-bar Periods; 16/32/36/64-bar Standards: 8-bar Periods!
    let period_bars: usize = if total_bars == 12 { 4 } else { 8 };
    let num_periods = (total_bars + period_bars - 1) / period_bars;

    let breath_8: i64 = match (style, eff_stretch) {
        (SoloistStyle::Lyrical, _) => 6,       // 3 full beats of air for interactive comping
        (SoloistStyle::BluesSoul, _) => 5,     // 2.5 beats soulful pocket space
        (SoloistStyle::Bebop, SoloStretch::Stretch) => 4, // 2 beats crisp breath between blazing arcs
        (SoloistStyle::Bebop, _) => 4,
    };

    for p_idx in 0..num_periods {
        let p_start_bar = p_idx * period_bars;
        let p_end_bar = ((p_idx + 1) * period_bars).min(total_bars);
        let p_len_bars = p_end_bar.saturating_sub(p_start_bar);
        if p_len_bars == 0 {
            break;
        }
        let p_start_8 = (p_start_bar as i64) * 8;
        let p_end_8 = (p_end_bar as i64) * 8;
        let has_next_period = p_idx + 1 < num_periods;

        // Chorus-level dramatic register arc (lifted cleanly on Stretch choruses!)
        let stretch_lift: i32 = match eff_stretch {
            SoloStretch::Stretch => 3,
            SoloStretch::Develop => 1,
            _ => 0,
        };
        let (period_role, reg_lo, reg_hi) = if num_periods == 3 {
            match p_idx {
                0 => ("Blues I · Throughline Call", 66, 78 + stretch_lift),
                1 => ("Blues IV · Displaced Extension", 69, 82 + stretch_lift),
                _ => ("Blues Turnaround · Peak & Cadence", 70, 84 + stretch_lift),
            }
        } else if num_periods == 2 {
            match p_idx {
                0 => ("Section A · Throughline Statement", 66, 78 + stretch_lift),
                _ => ("Section B · Extension & Cadence", 70, 84 + stretch_lift),
            }
        } else {
            match p_idx {
                0 => ("A1 · Opening Throughline Statement", 66, 78 + stretch_lift),
                1 => ("A2 · Motif Displacement & Development", 68, 81 + stretch_lift),
                2 => ("B Bridge · Upper-Register Concept Stretch", 71, 85 + stretch_lift),
                _ => ("Final A/C · Climax & Home Cadence", 68, 84 + stretch_lift),
            }
        };

        // ---------------------------------------------------------------------
        // SUB-PHRASE 1: ANTECEDENT (Cross-Barline Pickup -> Throughline Spine!)
        // In `Develop` / `Stretch`, Period 1+ displaces the opening motif across the barline!
        // ---------------------------------------------------------------------
        let desired_pickup = if p_idx == 0 {
            motif.pickup_eighths
        } else if eff_stretch != SoloStretch::Inside {
            // Rhythmic displacement: shift entry by +3 eighth-notes (+1.5 beats) across the barline!
            (motif.pickup_eighths + 3) % 7 + 1
        } else {
            motif.pickup_eighths
        };
        let ph1_start = (p_start_8 + desired_pickup).max(cursor_q8 + breath_8);
        if ph1_start + 4 >= total_q8 {
            break;
        }

        // Choose concept-extension mode for Sub-phrase 1 based on `eff_stretch` & form position!
        let (durs1, cont1, ext1, dev1, det1, trip1, trit1, enc1): (
            Vec<i64>,
            Vec<i32>,
            ExtensionMode,
            &str,
            &str,
            bool,
            bool,
            bool,
        ) = match (eff_stretch, p_idx) {
            // Period 0: Establish the guide-tone throughline & opening motif!
            (_, 0) => (
                motif.dur_eighths.clone(),
                motif.contour.clone(),
                ExtensionMode::CoreThroughline,
                "🧵 Throughline Motif · Over-the-Barline",
                "Establishes the singing motif over the continuous 3rd–7th guide-tone throughline, sweeping across the barline.",
                false,
                false,
                true,
            ),
            // Period 1 (A2 / Blues IV): Develop & Displace the Motif across the barline!
            (SoloStretch::Inside, 1) => {
                let mut d = motif.dur_eighths.clone();
                let mut c = motif.contour.clone();
                d.extend([1, 1, 3]);
                c.extend([1, -1, 0]);
                (
                    d,
                    c,
                    ExtensionMode::CoreThroughline,
                    "🔁 Motif Callback & Extension",
                    "Echoes Period 1's motif along the moving guide-tone throughline with a smooth Barry cadence.",
                    style == SoloistStyle::Bebop,
                    false,
                    true,
                )
            }
            (SoloStretch::Develop, 1) => {
                let mut d = motif.dur_eighths.clone();
                let mut c = motif.contour.clone();
                d.extend([1, 1, 1, 3]);
                c.extend([2, -1, -1, 0]);
                (
                    d,
                    c,
                    ExtensionMode::MotifDisplaced,
                    "🔁 Displaced Motif (+1.5b) · 6th-Dim Answer",
                    "Shifts the opening motif 1.5 beats across the barline and sequences it along the harmonic throughline!",
                    true,
                    false,
                    true,
                )
            }
            (SoloStretch::Stretch, 1) => (
                vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 3],
                vec![0, 1, 1, -1, 1, 1, -1, 1, 1, -1, -1, 0],
                ExtensionMode::Hemiola3v4,
                "📐 3-vs-4 Hemiola Across the Barline",
                "Superimposes accented 3-eighth-note groupings over 4/4 time—pulling tension across barlines before snapping back onto Beat 1!",
                false,
                true,
                true,
            ),
            // Period 2 (Bridge / Blues Turnaround): Concept Peak!
            (SoloStretch::Inside, 2) => (
                vec![1, 1, 2, 1, 1, 1, 1, 1, 3],
                vec![0, 2, 1, -1, -1, 2, -1, -1, 0],
                ExtensionMode::CoreThroughline,
                "🏔️ Bridge Lift · Tritone's Minor (bII m6)",
                "Lifts the guide-tone throughline into the upper register using Barry's Tritone's Minor over dominant tension.",
                true,
                true,
                true,
            ),
            (SoloStretch::Develop, 2) => (
                vec![1, 1, 1, 1, 2, 1, 1, 1, 1, 3],
                vec![0, 2, 1, 1, -1, -1, 2, -1, -1, 0],
                ExtensionMode::FourBrothersChain,
                "🎨 Four Brothers Diminished Chain",
                "Weaves arpeggios across Barry's Four Brothers (one Diminished Parent!) soaring into the bridge peak!",
                true,
                true,
                true,
            ),
            (SoloStretch::Stretch, 2) => (
                vec![1, 1, 2, 4, 1, 1, 1, 1, 3],
                vec![0, 1, 2, 1, -1, -1, -1, 1, 0],
                ExtensionMode::DoubleTimeFlurry,
                "⚡ Double-Time 16th Flurry · Bridge Climax",
                "Launches a silky 16th-note double-time Barry cascade (Chords Up, Scales Down) soaring over the bridge into Beat 1!",
                false,
                true,
                true,
            ),
            // Final A/C (Period 3+): Climax, Chromatic Sideslip / Upper-Structure Triads -> Home!
            (SoloStretch::Stretch, _) => {
                let use_slip = (lcg(&mut rng) % 2) == 0;
                if use_slip {
                    (
                        vec![1, 1, 1, 1, 1, 1, 1, 1, 3],
                        vec![0, 1, 1, -1, 1, -1, -1, -1, 0],
                        ExtensionMode::ChromaticSideslip,
                        "🌀 Chromatic Sideslip (+1st Outside → Inside)",
                        "Slips a full motif up a half-step outside the harmony, then snaps magnetically back onto the guide-tone throughline!",
                        false,
                        true,
                        true,
                    )
                } else {
                    (
                        vec![1, 1, 2, 1, 1, 2, 1, 1, 3],
                        vec![0, 2, 2, -1, 2, -1, -1, -1, 0],
                        ExtensionMode::UpperStructureTriads,
                        "✨ Upper-Structure Triad Pairs (D0/D1/D2)",
                        "Floats bright adjacent major triad pairs from Barry's cross-parent lattice above the changes before resolving home!",
                        false,
                        true,
                        true,
                    )
                }
            }
            (SoloStretch::Develop, _) => (
                vec![1, 1, 1, 1, 2, 1, 1, 1, 3],
                vec![0, -3, 1, 1, -1, -1, -1, 1, 0],
                ExtensionMode::UpperStructureTriads,
                "✨ Upper-Structure Triads → 5–4–3–2 Home",
                "Combines upper-structure triad colors with Barry's Octave-Drop Pivot and 5–4–3–2 home cadence!",
                true,
                true,
                true,
            ),
            _ => (
                vec![1, 1, 1, 1, 2, 1, 1, 3],
                vec![0, 2, -1, -1, -1, -1, 1, 0],
                ExtensionMode::CoreThroughline,
                "🏠 5–4–3–2 Home Cadence",
                "Brings the guide-tone throughline home cleanly via Barry's 5–4–3–2 scale cadence!",
                false,
                false,
                true,
            ),
        };

        devices_used.push(dev1.into());
        record_ext(ext1);
        // Allow Sub-phrase 1 to breathe comfortably inside the period (or cross barlines freely!)
        let ph1_cap = (p_end_8 + 2).min(total_q8);
        let end1 = realize_phrase(
            progression,
            &throughline,
            ph1_start,
            ph1_cap,
            &durs1,
            &cont1,
            &mut cur_midi,
            reg_lo,
            reg_hi,
            style,
            ext1,
            trip1,
            trit1,
            enc1,
            dev1,
            det1,
            period_role,
            &mut notes,
            &mut barline_checks,
            &mut barline_hits,
            &mut double_time_note_count,
        );
        cursor_q8 = end1;
        phrase_windows.push(PhraseWindow {
            start_beat: ph1_start as f64 * 0.5,
            end_beat: end1 as f64 * 0.5,
            period_role: period_role.into(),
        });

        // ---------------------------------------------------------------------
        // SUB-PHRASE 2: OVER-THE-BARLINE SECTION BRIDGE / CONSEQUENT ANSWER!
        // Launches AFTER a real 2–3 beat breathing rest, and intentionally sweeps RIGHT OVER
        // the 8-bar section boundary (e.g. Bar 8 -> Bar 9 Beat 1, Bar 16 -> Bar 17 Beat 1)
        // using Harmonic Anticipation or Extended Barry Devices!
        // ---------------------------------------------------------------------
        let ph2_start = end1 + breath_8;
        // Let the closing sentence bridge +2 to +4 eighth-notes INTO the next 8-bar section!
        let bridge_overshoot: i64 = if has_next_period { 4 } else { 0 };
        let ph2_cap = (p_end_8 + bridge_overshoot).min(total_q8);

        if ph2_start + 5 <= ph2_cap && p_len_bars >= 4 {
            let (d2, c2, ext2, dev2, det2, trip2): (
                Vec<i64>,
                Vec<i32>,
                ExtensionMode,
                &str,
                &str,
                bool,
            ) = if has_next_period {
                match (eff_stretch, p_idx % 3) {
                    (SoloStretch::Stretch, 0) => (
                        vec![1, 1, 2, 4, 1, 1, 3],
                        vec![0, 1, 2, -1, -1, 1, 0],
                        ExtensionMode::DoubleTimeFlurry,
                        "⚡ Over-the-Barline Double-Time Section Bridge",
                        "Launches a double-time 16th-note pickup across the 8-bar section seam, landing dead-on Beat 1 of the next section!",
                        false,
                    ),
                    (SoloStretch::Stretch, 1) => (
                        vec![1, 1, 1, 1, 1, 1, 1, 1, 3],
                        vec![0, 1, 1, -1, 1, -1, -1, 1, 0],
                        ExtensionMode::ChromaticSideslip,
                        "🌀 Sideslip Bridge Over Section Barline",
                        "Builds outside half-step tension across Bar 8/16 and resolves straight into the next section's guide tone!",
                        false,
                    ),
                    (SoloStretch::Develop, 1) => (
                        vec![1, 1, 1, 1, 2, 1, 1, 3],
                        vec![0, 2, 1, -1, -1, -1, 1, 0],
                        ExtensionMode::FourBrothersChain,
                        "🎨 4 Brothers Bridge Across Section Seam",
                        "Connects across the 8-bar turnaround using Barry's Four Brothers diminished family right into the next section!",
                        true,
                    ),
                    _ => (
                        match style {
                            SoloistStyle::Lyrical => vec![1, 2, 1, 2, 1, 3],
                            SoloistStyle::BluesSoul => vec![1, 1, 2, 1, 1, 3],
                            SoloistStyle::Bebop => vec![1, 1, 1, 1, 2, 1, 1, 3],
                        },
                        match style {
                            SoloistStyle::Lyrical => vec![0, 1, 1, -1, -1, 0],
                            SoloistStyle::BluesSoul => vec![0, 2, -1, -1, 1, 0],
                            SoloistStyle::Bebop => vec![0, -3, 1, 1, -1, -1, 1, 0],
                        },
                        ExtensionMode::HarmonicAnticipation,
                        "⏭ Over-the-Barline Anticipation Bridge",
                        "Anticipates the next 8-bar section's harmony before the barline—gluing sections together seamlessly!",
                        style == SoloistStyle::Bebop,
                    ),
                }
            } else {
                // Final Period Consequent: definitive home cadence (with extra stretch flourish if Stretch!)
                if eff_stretch == SoloStretch::Stretch && style != SoloistStyle::Lyrical {
                    (
                        vec![1, 1, 2, 4, 1, 1, 4],
                        vec![0, 2, 1, -1, -1, -1, 0],
                        ExtensionMode::DoubleTimeFlurry,
                        "⚡ Final Double-Time Coda → Home Guide Tone",
                        "Triumphant double-time Barry cascade resolving squarely onto the tonic guide-tone throughline!",
                        false,
                    )
                } else {
                    (
                        vec![1, 2, 1, 1, 1, 4],
                        vec![0, 1, -1, -1, -1, 0],
                        ExtensionMode::CoreThroughline,
                        "🗣️ Consequent Answer & Home Resolution",
                        "Answers the final phrase with a singing Barry cadence and room for the trio to ring home.",
                        false,
                    )
                }
            };

            devices_used.push(dev2.into());
            record_ext(ext2);
            let end2 = realize_phrase(
                progression,
                &throughline,
                ph2_start,
                ph2_cap,
                &d2,
                &c2,
                &mut cur_midi,
                reg_lo,
                reg_hi,
                style,
                ext2,
                trip2,
                p_idx > 0,
                true,
                dev2,
                det2,
                period_role,
                &mut notes,
                &mut barline_checks,
                &mut barline_hits,
                &mut double_time_note_count,
            );
            cursor_q8 = end2;
            phrase_windows.push(PhraseWindow {
                start_beat: ph2_start as f64 * 0.5,
                end_beat: end2 as f64 * 0.5,
                period_role: period_role.into(),
            });
        }
    }

    notes.sort_by(|a, b| a.onset.cmp(&b.onset));

    // Count how many phrases genuinely sweep across at least one 4-beat barline!
    let over_barline_phrase_count = phrase_windows
        .iter()
        .filter(|w| (w.start_beat / 4.0).floor() < ((w.end_beat - 0.05).max(w.start_beat) / 4.0).floor())
        .count();

    let mut downbeats = 0usize;
    let mut chord_hits = 0usize;
    for n in &notes {
        let b = n.onset.to_f64();
        if b.fract().abs() < 0.02 {
            let chord = chord_at_beat(progression, b);
            downbeats += 1;
            let pc = n.pitch.chroma();
            let sixth = (chord.root.chroma() + 9) % 12;
            if chord.pcset().contains(pc) || (!is_dominant(chord.quality) && pc == sixth) {
                chord_hits += 1;
            }
        }
    }

    let downbeat_ratio = if downbeats == 0 {
        1.0
    } else {
        chord_hits as f64 / downbeats as f64
    };
    let resolution_rate = if barline_checks == 0 {
        1.0
    } else {
        barline_hits as f64 / barline_checks as f64
    };

    // Suppress unused helper warning cleanly
    let _ = pc_name(0);

    SoloistChorus {
        style,
        effective_stretch: eff_stretch,
        chorus_arc_label,
        notes,
        phrase_windows,
        throughline_pitches,
        over_barline_phrase_count,
        double_time_note_count,
        devices_used,
        extension_techniques,
        downbeat_chord_tone_ratio: downbeat_ratio,
        barline_resolution_rate: resolution_rate,
    }
}
