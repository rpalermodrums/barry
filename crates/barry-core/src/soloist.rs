//! Master Barry Harris Jazz Soloist Architect (v5):
//! Forward Motion, Backwards-Targeted Bebop Cells, True Articulation & Thematic Composition.
//!
//! Synthesizes four foundational pillars of master-level jazz improvisation:
//! 1. **Barry Harris Workshop Language**: "Chords Up, Scales Down", true Octave-Drop Pivot
//!    Arpeggios (`R -> [3, 5, 7] down an octave`), Parent Diminished Arpeggios on dominants
//!    (`3–5–b7–b9 -> resolve`), Tritone's Minor (`bII m6`), Four Brothers Diminished Chains,
//!    Upper-Structure Triad Pairs (`D0/D1/D2`), Ascending `#5` Extra-Note, Descending Half-Step
//!    Rules, and `5–4–3–2` cadences.
//! 2. **Hal Galper's *Forward Motion***: Beat 1 is treated as the **destination**, never the
//!    starting box. Phrases launch on upbeats, sweep across barlines & 8-bar section seams, and
//!    shape their final 2–3 notes **backwards** from the exact target guide tone `T`!
//! 3. **Bert Ligon's *Linear Harmony* & Thematic Composition**: Continuous voice-led Guide-Tone
//!    Throughline (`3rd <-> 7th`), `1–2–3–5` digital cells, `Cry Me a River` altered cells,
//!    spacious singable opening riffs (Wynton Kelly / Sonny Rollins) that get **recalled** in
//!    A2 and Final A/C for unmistakable thematic unity.
//! 4. **Authentic Bebop Articulation ("Doo-DAT" + Ghost Notes)**: Flips stiff downbeat accents
//!    into genuine jazz phrasing—accenting **upbeats** (`+8..+10` vel, `105%` legato slur into
//!    the downbeat), **ghosting** weak chromatic passing tones (`-15` vel), popping syncopated
//!    peaks crisp staccato (`60%` dur), and relaxing lyrical sustained landings.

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
    /// Core Barry Harris throughline, backwards-targeted enclosures & classic 6th-diminished language.
    Inside,
    /// Extends via motif displacement, harmonic anticipation, Four Brothers chains & Tritone's Minor.
    Develop,
    /// Full concept stretch: double-time 16th flurries, 3-vs-4 hemiola, upper-structure triad pairs & chromatic sideslipping!
    Stretch,
    /// Extreme risk-taking ("GO HARD"): Coltrane Major-3rd axis (D0→D1→D2), Woody Shaw outside quartals,
    /// 12-note Sheets of Sound 16th cascades, deep multi-bar sideslipping & McCoy Tyner polychord comping!
    GoHard,
}

impl SoloStretch {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "inside" | "core" | "classic" | "level1" | "1" => Self::Inside,
            "develop" | "displace" | "extend" | "level2" | "2" => Self::Develop,
            "stretch" | "outside" | "double-time" | "level3" | "3" => Self::Stretch,
            "go-hard" | "gohard" | "hard" | "extreme" | "wild" | "max" | "level4" | "4" => Self::GoHard,
            _ => Self::AutoBuild,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AutoBuild => "Auto-Build Across Choruses",
            Self::Inside => "Inside · Core Barry Throughline",
            Self::Develop => "Develop · Displace & 4 Brothers",
            Self::Stretch => "Stretch · Double-Time, Hemiola & Outside",
            Self::GoHard => "🔥 GO HARD · Coltrane Axis, Quartals & Sheets of Sound",
        }
    }

    /// Resolve effective stretch level & chorus narrative label for a given `chorus_index` (1-based).
    pub fn resolve_for_chorus(self, chorus_index: u32) -> (SoloStretch, String) {
        match self {
            Self::AutoBuild => match chorus_index {
                0 | 1 => (
                    Self::Inside,
                    "Chorus 1 · Singing Riff, Throughline & Over-the-Barline Phrasing".into(),
                ),
                2 => (
                    Self::Develop,
                    "Chorus 2 · Displaced Motif, Dim7-on-Dom & Four Brothers".into(),
                ),
                3 => (
                    Self::Stretch,
                    "Chorus 3 · Double-Time 16ths, 3-vs-4 Hemiola & Outside Stretch".into(),
                ),
                n => (
                    Self::GoHard,
                    format!("Chorus {n} · 🔥 GO HARD — Coltrane Axis, Quartals & Sheets of Sound!"),
                ),
            },
            Self::Inside => (
                Self::Inside,
                "Inside · Core Barry Throughline & Forward-Motion Enclosures".into(),
            ),
            Self::Develop => (
                Self::Develop,
                "Develop · Displaced Motifs, Anticipation & Four Brothers".into(),
            ),
            Self::Stretch => (
                Self::Stretch,
                "Stretch · Double-Time 16ths, 3-vs-4 Hemiola & Outside Sideslip".into(),
            ),
            Self::GoHard => (
                Self::GoHard,
                "🔥 GO HARD · Coltrane Major-3rd Axis, Woody Shaw Quartals, Sheets of Sound & Polychords!".into(),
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
    /// Coltrane Major-3rd Axis (`R -> R+4 -> R+8` jumping across all 3 Diminished Parents D0→D1→D2!)
    ColtraneAxis,
    /// Woody Shaw / McCoy Tyner stacked-4th angular outside pentatonic (`+1st` shifted fourths!)
    QuartalOutside,
    /// Blazing 8–12 note Coltrane / Barry Sheets-of-Sound 16th-note cascade!
    SheetsOfSound,
}

impl ExtensionMode {
    fn tag(self) -> &'static str {
        match self {
            Self::CoreThroughline => "🧵 Forward-Motion Throughline",
            Self::MotifDisplaced => "🔁 Motif Displaced (+1.5b Across Barline)",
            Self::HarmonicAnticipation => "⏭ Harmonic Anticipation (Over Barline)",
            Self::FourBrothersChain => "🎨 Four Brothers Diminished Chain",
            Self::UpperStructureTriads => "✨ Upper-Structure Triad Pair",
            Self::Hemiola3v4 => "📐 3-vs-4 Hemiola Superimposition",
            Self::DoubleTimeFlurry => "⚡ Double-Time 16th Flurry",
            Self::ChromaticSideslip => "🌀 Chromatic Sideslip (Outside → Inside)",
            Self::ColtraneAxis => "🔥 Coltrane Major-3rd Axis (D0→D1→D2)",
            Self::QuartalOutside => "🔥 Woody Shaw Quartals (+1st Outside)",
            Self::SheetsOfSound => "🔥 Sheets of Sound (12-Note 16th Cascade)",
        }
    }
}

/// Idiomatic jazz melodic cell builders — authentic language instead of blind random steps!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CellKind {
    /// Spacious, memorable Wynton Kelly / Sonny Rollins rhythmic riff (recalled in Final A/C!)
    VocalRiff,
    /// Bert Ligon / Coltrane `1–2–3–5` or `3–5–6–7` digital pattern sequenced across changes
    Digital1235,
    /// Authentic Barry Harris Octave-Drop Pivot Arpeggio (`R -> [3-12, 5-12, 7-12]` climbing back up!)
    TruePivotArp,
    /// Barry Harris Parent Diminished 7th on Dominant (`3–5–b7–b9 -> resolve` into Beat 1!)
    DimOnDom,
    /// Classic Bird / Bud / Barry `Cry Me a River` altered dominant cell (`13–5–#9–b9 -> 3/5`)
    CryMeARiver,
    /// Barry's golden rule: arpeggio UP (`Chords Up`) -> Barry triplet / `#5` -> half-step scale DOWN
    ChordsUpScalesDown,
    /// Wynton Kelly / Red Garland blues-bebop gospel vocal cell (`b3->♮3->5->6->5`, `b7->6->5->b5->4->b3`)
    BluesBebop,
    /// Woody Shaw / McCoy Tyner wide stacked-fourth angular cell (`R -> 4 -> b7 -> b3 -> 5 -> 9`)
    QuartalAngular,
    /// Coltrane / Barry 3-Parent Symmetric Augmented Hexatonic (`R -> b3 -> 3 -> 5 -> #5 -> 7`)
    AugmentedSym,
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

fn is_minor_chord(q: ChordQuality) -> bool {
    matches!(
        q,
        ChordQuality::Minor7
            | ChordQuality::Minor6
            | ChordQuality::Minor
            | ChordQuality::MinorMajor7
            | ChordQuality::HalfDiminished7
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

fn build_guide_throughline(progression: &Timeline<Chord>, start_midi: i32) -> Vec<(f64, f64, i32)> {
    let mut out = Vec::with_capacity(progression.len());
    let mut cur = start_midi.clamp(67, 76);
    for ev in progression.events() {
        let g = pick_guide_target(&ev.value, cur, 64, 79);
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

fn nearest_pc_midi(pc: i32, ref_midi: i32, lo: i32, hi: i32) -> i32 {
    let target_pc = pc.rem_euclid(12);
    let mut best = ref_midi.clamp(lo, hi);
    let mut best_d = 999;
    for m in lo..=hi {
        if m.rem_euclid(12) == target_pc {
            let d = (m - ref_midi).abs();
            if d < best_d {
                best_d = d;
                best = m;
            }
        }
    }
    best
}

/// Realize an idiomatic jazz/Barry melodic cell (`CellKind`) of exact pitch offsets anchored
/// cleanly near `cur_midi` over `chord` — real jazz vocabulary instead of blind random steps!
fn build_idiomatic_cell(
    kind: CellKind,
    chord: &Chord,
    cur_midi: i32,
    lo: i32,
    hi: i32,
) -> Vec<i32> {
    let r = chord.root.chroma() as i32;
    let third_iv = if is_minor_chord(chord.quality) { 3 } else { 4 };
    let fifth_iv = if chord.quality == ChordQuality::HalfDiminished7 { 6 } else { 7 };
    let seventh_iv = if is_dominant(chord.quality) || is_minor_chord(chord.quality) { 10 } else { 11 };

    let base_root = nearest_pc_midi(r, cur_midi, lo, hi);
    let shift_near = |offsets: &[i32]| -> Vec<i32> {
        let mut raw: Vec<i32> = offsets.iter().map(|&iv| base_root + iv).collect();
        let avg = raw.iter().sum::<i32>() / raw.len().max(1) as i32;
        let oct = ((cur_midi - avg) as f64 / 12.0).round() as i32 * 12;
        for m in &mut raw {
            *m += oct;
        }
        while raw.iter().any(|&m| m > hi) {
            for m in &mut raw {
                *m -= 12;
            }
        }
        while raw.iter().any(|&m| m < lo) {
            for m in &mut raw {
                *m += 12;
            }
        }
        raw.into_iter().map(|m| m.clamp(lo, hi)).collect()
    };

    match kind {
        CellKind::VocalRiff => {
            // Memorable Wynton Kelly / Sonny Rollins singing riff (e.g. 3 -> 5 -> 6 -> 5 -> 3)
            shift_near(&[third_iv, fifth_iv, 9, fifth_iv, third_iv])
        }
        CellKind::Digital1235 => {
            // Bert Ligon / Coltrane 1-2-3-5 digital pattern (or b3-4-5-b7 on minor!)
            if is_minor_chord(chord.quality) {
                shift_near(&[0, 2, 3, fifth_iv, 9, fifth_iv])
            } else {
                shift_near(&[0, 2, third_iv, fifth_iv, 9, fifth_iv])
            }
        }
        CellKind::TruePivotArp => {
            // AUTHENTIC BARRY HARRIS OCTAVE-DROP PIVOT ARPEGGIO:
            // Hit upper chord tone `R` (or 3), drop next 3 chord tones down an octave (`[3-12, 5-12, 7-12]`)
            // and sweep right back up into the upper register — max interval = 8–9 semitones!
            let top_anchor = nearest_pc_midi(r, (cur_midi + 3).clamp(lo + 8, hi), lo + 7, hi);
            let p1 = (top_anchor + third_iv - 12).clamp(lo, hi);
            let p2 = (top_anchor + fifth_iv - 12).clamp(lo, hi);
            let p3 = (top_anchor + seventh_iv - 12).clamp(lo, hi);
            let p4 = (top_anchor + 2).clamp(lo, hi); // 9th apex!
            vec![top_anchor, p1, p2, p3, top_anchor, p4]
        }
        CellKind::DimOnDom => {
            // BARRY HARRIS PARENT DIMINISHED 7TH ON DOMINANT (`3 - 5 - b7 - b9 -> 5/3`!)
            // Literally B-D-F-Ab over G7 — the purest bebop dominant sound in jazz history!
            if is_dominant(chord.quality) {
                shift_near(&[4, 7, 10, 13, 10, 7])
            } else {
                // On non-dominants, use the 3-5-7-9 chord-up sweep!
                shift_near(&[third_iv, fifth_iv, seventh_iv, 14, 12, 9])
            }
        }
        CellKind::CryMeARiver => {
            // CLASSIC BIRD / BUD / BARRY "CRY ME A RIVER" ALTERED CELL (`13 - 5 - #9 - b9 -> 7/3`)
            if is_dominant(chord.quality) {
                shift_near(&[9, 7, 3, 1, 0, -2])
            } else {
                // Smooth 9 -> 7 -> 6 -> 5 -> 3 Barry descent!
                shift_near(&[14, seventh_iv, 9, fifth_iv, third_iv])
            }
        }
        CellKind::ChordsUpScalesDown => {
            // BARRY'S GOLDEN RULE: 4-note arpeggio UP (`R-3-5-7`), then half-step scale DOWN (`9-b7/7-6-5`)!
            shift_near(&[0, third_iv, fifth_iv, seventh_iv, 9, fifth_iv, third_iv])
        }
        CellKind::BluesBebop => {
            // WYNTON KELLY / HANK MOBLEY SOUL-BEBOP: `b3 -> ♮3 -> 5 -> 6 -> b7 -> 6 -> 5 -> 3`!
            shift_near(&[3, 4, 7, 9, 10, 9, 7, third_iv])
        }
        CellKind::QuartalAngular => {
            // WOODY SHAW / McCOY TYNER WIDE FOURTHS (`+1st` outside-leaning stacked 4ths!)
            shift_near(&[1, 6, 11, 8, 13, 10, 5])
        }
        CellKind::AugmentedSym => {
            // COLTRANE / BARRY 3-PARENT SYMMETRIC AUGMENTED HEXATONIC (`D0 -> D1 -> D2` major-3rd portals!)
            shift_near(&[0, 4, 3, 7, 8, 11, 12, 8])
        }
    }
}

fn extension_pool(chord: &Chord, ext: ExtensionMode, lo: i32, hi: i32) -> Option<Vec<i32>> {
    let r = chord.root.chroma() as i32;
    match ext {
        ExtensionMode::FourBrothersChain => {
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
            let (t1, t2) = if is_dominant(chord.quality) {
                ((r + 1) % 12, (r + 8) % 12)
            } else if is_minor_chord(chord.quality) {
                ((r + 3) % 12, (r + 5) % 12)
            } else {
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
            let (base_scale, _) = barry_pools(chord, lo - 1, hi - 1);
            Some(
                base_scale
                    .into_iter()
                    .map(|m| (m + 1).clamp(lo, hi))
                    .collect(),
            )
        }
        ExtensionMode::ColtraneAxis | ExtensionMode::SheetsOfSound => {
            // Symmetric Augmented Hexatonic (3 Major Triads a Major 3rd apart: R, R+4, R+8 -> D0, D1, D2!)
            let pcs = [
                r % 12,
                (r + 3) % 12,
                (r + 4) % 12,
                (r + 7) % 12,
                (r + 8) % 12,
                (r + 11) % 12,
            ];
            Some(
                (lo..=hi)
                    .filter(|m| pcs.contains(&m.rem_euclid(12)))
                    .collect(),
            )
        }
        ExtensionMode::QuartalOutside => {
            // Half-step-outside pentatonic (`r+1` minor/major pentatonic for Woody Shaw / McCoy fourths!)
            let o = (r + 1) % 12;
            let pcs = [o, (o + 2) % 12, (o + 5) % 12, (o + 7) % 12, (o + 10) % 12];
            Some(
                (lo..=hi)
                    .filter(|m| pcs.contains(&m.rem_euclid(12)))
                    .collect(),
            )
        }
        _ => None,
    }
}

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

    if matches!(
        ext,
        ExtensionMode::FourBrothersChain
            | ExtensionMode::UpperStructureTriads
            | ExtensionMode::ColtraneAxis
            | ExtensionMode::QuartalOutside
            | ExtensionMode::SheetsOfSound
    ) || (ext == ExtensionMode::ChromaticSideslip && in_outside_window)
    {
        if let Some(pool) = extension_pool(chord, ext, lo, hi) {
            if !pool.is_empty() {
                let dir = if diff >= 0 { 1 } else { -1 };
                let step = if matches!(ext, ExtensionMode::QuartalOutside | ExtensionMode::ColtraneAxis)
                    || (ext == ExtensionMode::UpperStructureTriads && diff.abs() > 3)
                {
                    dir * 2
                } else {
                    dir
                };
                return step_in_pool(&pool, cur_midi, step);
            }
        }
    }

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

/// Memorable opening rhythmic riff established in Period 0 and recalled/displaced in A2 & Final A/C!
#[derive(Clone)]
struct MotifSeed {
    dur_eighths: Vec<i64>,
    pickup_eighths: i64,
    cell: CellKind,
}

fn choose_opening_motif(style: SoloistStyle, rng: &mut u64) -> MotifSeed {
    let pick = (lcg(rng) % 3) as usize;
    match style {
        SoloistStyle::Lyrical => match pick {
            // Singing Miles/Dexter call: upbeat pickup -> long 2.5-beat hold -> tiny comma rest (-1) -> singing resolution!
            0 => MotifSeed {
                dur_eighths: vec![1, 2, 5, -1, 1, 2, 4],
                pickup_eighths: 5,
                cell: CellKind::VocalRiff,
            },
            // Floating 1-2-3-5 vocal call -> 1-beat speech comma (-2) -> warm tied answer!
            1 => MotifSeed {
                dur_eighths: vec![1, 2, 1, 3, -2, 1, 1, 5],
                pickup_eighths: 3,
                cell: CellKind::Digital1235,
            },
            _ => MotifSeed {
                dur_eighths: vec![2, 1, 4, -1, 1, 2, 4],
                pickup_eighths: 5,
                cell: CellKind::VocalRiff,
            },
        },
        SoloistStyle::BluesSoul => match pick {
            // Wynton Kelly / Hank Mobley pocket call: punchy riff -> 1-beat comma (-2) -> gospel answer!
            0 => MotifSeed {
                dur_eighths: vec![1, 2, 1, 3, -2, 1, 1, 1, 4],
                pickup_eighths: 5,
                cell: CellKind::BluesBebop,
            },
            1 => MotifSeed {
                dur_eighths: vec![2, 1, 1, 4, -1, 1, 2, 3],
                pickup_eighths: 3,
                cell: CellKind::VocalRiff,
            },
            _ => MotifSeed {
                dur_eighths: vec![1, 1, 2, 3, -2, 1, 1, 4],
                pickup_eighths: 5,
                cell: CellKind::BluesBebop,
            },
        },
        SoloistStyle::Bebop => match pick {
            // Conversational Bud/Barry statement: 3-note upbeat hook -> tiny half-beat comma (-1) -> bebop cascade into hold!
            0 => MotifSeed {
                dur_eighths: vec![1, 2, 2, -1, 1, 1, 1, 1, 1, 4],
                pickup_eighths: 5,
                cell: CellKind::Digital1235,
            },
            1 => MotifSeed {
                dur_eighths: vec![1, 1, 1, 3, -2, 1, 1, 1, 1, 3],
                pickup_eighths: 3,
                cell: CellKind::ChordsUpScalesDown,
            },
            _ => MotifSeed {
                dur_eighths: vec![1, 1, 3, -1, 1, 1, 1, 1, 1, 4],
                pickup_eighths: 5,
                cell: CellKind::VocalRiff,
            },
        },
    }
}

/// Internal intermediate step before final bebop articulation & backwards-targeted enclosure polish.
struct DraftNote {
    pos_8: i64,
    d8: i64,
    midi: i32,
    is_bar_downbeat: bool,
    is_last: bool,
    is_chord_tone: bool,
    is_triplet: bool,
    is_double_time: bool,
}

/// Realize a single multi-bar, over-the-barline phrase with:
/// 1. Idiomatic jazz/Barry cell vocabulary (`CellKind`) anchored to the continuous `throughline`
/// 2. **Hal Galper Forward-Motion Backwards-Targeted Enclosures** into EVERY barline & landing target `T`
/// 3. **Authentic Bebop Articulation ("Doo-DAT" upbeat accents, ghosted passing notes, staccato pops & legato slurs)**!
#[allow(clippy::too_many_arguments)]
fn realize_phrase(
    progression: &Timeline<Chord>,
    throughline: &[(f64, f64, i32)],
    start_q8: i64,
    max_end_q8: i64,
    durs_8: &[i64],
    cell_kind: CellKind,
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
    let n_steps = durs_8.len();
    if n_steps == 0 || pos_8 >= max_end_q8 {
        return pos_8;
    }

    // 1. Build the primary idiomatic cell anchored cleanly near our starting throughline!
    //    Whenever the phrase crosses into a NEW chord mid-phrase, we dynamically refresh
    //    `active_cell` for that chord (injecting `DimOnDom` / `CryMeARiver` on dominants!).
    let start_beat = pos_8 as f64 * 0.5;
    let start_chord = if ext == ExtensionMode::HarmonicAnticipation {
        upcoming_chord_within(progression, start_beat, 1.5)
            .unwrap_or_else(|| chord_at_beat(progression, start_beat))
    } else {
        chord_at_beat(progression, start_beat)
    };
    let tl_start = throughline_at(throughline, start_beat, reg_lo, reg_hi);
    let anchor_start = ((*cur_midi * 2 + tl_start) / 3).clamp(reg_lo, reg_hi);
    let mut active_cell_key = (start_chord.root, start_chord.quality);
    let mut active_cell_pitches =
        build_idiomatic_cell(cell_kind, start_chord, anchor_start, reg_lo, reg_hi);
    let mut cell_step_idx = 0usize;

    // Compute planned cadence target on the guide-tone throughline (negative durs = internal comma rests!)
    let total_phrase_8: i64 = durs_8.iter().map(|d| d.abs()).sum();
    let last_dur_abs = durs_8.iter().rev().find(|&&d| d > 0).copied().unwrap_or(2);
    let planned_end_8 = (start_q8 + total_phrase_8 - last_dur_abs).min(max_end_q8 - 1);
    let planned_end_beat = planned_end_8 as f64 * 0.5;
    let landing_chord = chord_at_beat(progression, planned_end_beat);
    let tl_end = throughline_at(throughline, planned_end_beat, reg_lo, reg_hi);
    let landing_target = pick_guide_target(landing_chord, tl_end, reg_lo, reg_hi);

    let peak_idx = n_steps / 2;
    let mut draft: Vec<DraftNote> = Vec::with_capacity(n_steps);
    let mut local_m = if let Some(&first_c) = active_cell_pitches.first() {
        if (first_c - *cur_midi).abs() <= 9 {
            first_c
        } else {
            pick_guide_target(start_chord, anchor_start, reg_lo, reg_hi)
        }
    } else {
        pick_guide_target(start_chord, anchor_start, reg_lo, reg_hi)
    };

    let mut emitted_dt = false;

    for i in 0..n_steps {
        if pos_8 >= max_end_q8 {
            break;
        }
        // Negative duration = authentic internal speech-like "comma" micro-rest inside the phrase!
        if durs_8[i] < 0 {
            pos_8 += -durs_8[i];
            continue;
        }
        let d8 = durs_8[i].min(max_end_q8 - pos_8).max(1);
        let beat = pos_8 as f64 * 0.5;
        let actual_chord = chord_at_beat(progression, beat);
        // Classic jazz "and of 4" tied anticipation: if landing a held note on `pos_8 % 8 == 7`,
        // aim straight at the NEXT bar's chord & let it ring across Beat 1!
        let is_last = i + 1 == n_steps || pos_8 + d8 >= max_end_q8;
        let is_and4_anticipation = is_last && pos_8 % 8 == 7 && d8 >= 2;
        let harm_chord = if is_and4_anticipation {
            chord_at_beat(progression, beat + 0.5)
        } else if ext == ExtensionMode::HarmonicAnticipation && pos_8 % 8 != 0 {
            upcoming_chord_within(progression, beat, 1.0).unwrap_or(actual_chord)
        } else {
            actual_chord
        };

        // Per-chord idiomatic cell refresh! Whenever a multi-bar sentence enters a new chord
        // (especially a V7 dominant inside a ii-V-I!), switch into authentic chord-specific language!
        let cur_key = (harm_chord.root, harm_chord.quality);
        if cur_key != active_cell_key {
            active_cell_key = cur_key;
            let local_kind = if is_dominant(harm_chord.quality) {
                if use_tritone_color {
                    CellKind::CryMeARiver
                } else {
                    CellKind::DimOnDom
                }
            } else {
                cell_kind
            };
            active_cell_pitches = build_idiomatic_cell(local_kind, harm_chord, local_m, reg_lo, reg_hi);
            cell_step_idx = 0;
        }

        let (scale_pool, _) = barry_pools(harm_chord, reg_lo, reg_hi);
        let is_bar_downbeat = pos_8 % 8 == 0;
        let in_outside_window = ext == ExtensionMode::ChromaticSideslip
            && !is_bar_downbeat
            && !is_last
            && i >= 1
            && i + 2 < n_steps;
        let tl_here = throughline_at(
            throughline,
            if is_and4_anticipation { beat + 0.5 } else { beat },
            reg_lo,
            reg_hi,
        );

        let mut next_m = if is_bar_downbeat {
            let guide_anchor = if i == 0 { *cur_midi } else { (local_m + tl_here) / 2 };
            let cand = pick_guide_target(actual_chord, guide_anchor.clamp(reg_lo, reg_hi), reg_lo, reg_hi);
            if (cand - local_m).abs() > 11 {
                pick_guide_target(actual_chord, local_m.clamp(reg_lo, reg_hi), reg_lo, reg_hi)
            } else {
                cand
            }
        } else if draft.is_empty() {
            local_m
        } else if is_last {
            let target_ch = if is_and4_anticipation { harm_chord } else { actual_chord };
            let cand = pick_guide_target(target_ch, tl_here, reg_lo, reg_hi);
            if (cand - local_m).abs() > 11 {
                pick_guide_target(target_ch, local_m.clamp(reg_lo, reg_hi), reg_lo, reg_hi)
            } else {
                cand
            }
        } else if matches!(
            ext,
            ExtensionMode::CoreThroughline
                | ExtensionMode::MotifDisplaced
                | ExtensionMode::HarmonicAnticipation
        ) && cell_step_idx < active_cell_pitches.len()
        {
            let cell_target = active_cell_pitches[cell_step_idx];
            cell_step_idx += 1;
            if (cell_target - local_m).abs() <= 9 {
                cell_target
            } else {
                next_barry_step(
                    harm_chord,
                    local_m,
                    cell_target,
                    use_tritone_color,
                    ext,
                    false,
                    reg_lo,
                    reg_hi,
                )
            }
        } else {
            let target_dir = if i < peak_idx {
                (tl_here + 4).min(reg_hi)
            } else {
                landing_target
            };
            next_barry_step(
                harm_chord,
                local_m,
                target_dir,
                use_tritone_color,
                ext,
                in_outside_window,
                reg_lo,
                reg_hi,
            )
        };

        // Keep every interval vocal & connected (allow wider Woody Shaw / Eric Dolphy angular leaps in GoHard!)
        next_m = next_m.clamp(reg_lo, reg_hi);
        let max_leap = if matches!(ext, ExtensionMode::QuartalOutside | ExtensionMode::ColtraneAxis) {
            12
        } else if cell_kind == CellKind::TruePivotArp && i <= 2 {
            10
        } else {
            9
        };
        if !is_bar_downbeat && !is_last && (next_m - local_m).abs() > max_leap {
            let dir = (next_m - local_m).signum();
            next_m = step_in_pool(&scale_pool, (local_m + dir * 5).clamp(reg_lo, reg_hi), 0);
        }

        let pc = next_m.rem_euclid(12) as u8;
        let sixth = (actual_chord.root.chroma() + 9) % 12;
        let is_ct = actual_chord.pcset().contains(pc)
            || (!is_dominant(actual_chord.quality) && pc == sixth);

        let is_dt = matches!(ext, ExtensionMode::DoubleTimeFlurry | ExtensionMode::SheetsOfSound)
            && (!emitted_dt || ext == ExtensionMode::SheetsOfSound)
            && !is_last
            && i >= 1
            && i + 1 < n_steps
            && d8 >= 2;
        if is_dt {
            emitted_dt = true;
        }
        let is_trip = !is_dt && use_triplet_peak && i == peak_idx && d8 == 2 && pos_8 % 2 == 0;

        draft.push(DraftNote {
            pos_8,
            d8,
            midi: next_m,
            is_bar_downbeat,
            is_last,
            is_chord_tone: is_ct,
            is_triplet: is_trip,
            is_double_time: is_dt,
        });
        local_m = next_m;
        pos_8 += d8;
    }

    // -------------------------------------------------------------------------
    // 2. HAL GALPER FORWARD MOTION: BACKWARDS-TARGETED ENCLOSURES!
    // Walk through EVERY barline crossing and phrase cadence in `draft` and shape
    // the 2–3 preceding eighth-notes BACKWARDS from target `T` so the line pulls
    // magnetically into Beat 1 with ZERO clumsy barline jumps!
    // -------------------------------------------------------------------------
    for idx in 1..draft.len() {
        let is_target_anchor = draft[idx].is_bar_downbeat || (use_enclosure_end && draft[idx].is_last);
        if !is_target_anchor || draft[idx].is_double_time || draft[idx].is_triplet {
            continue;
        }
        let target_m = draft[idx].midi;

        // Check if we have 2 consecutive interior 8th-notes right before this target!
        let can_enclose_2 = idx >= 2
            && draft[idx - 1].d8 == 1
            && draft[idx - 2].d8 == 1
            && !draft[idx - 1].is_bar_downbeat
            && !draft[idx - 2].is_bar_downbeat
            && !draft[idx - 1].is_double_time
            && !draft[idx - 2].is_double_time
            && !draft[idx - 1].is_triplet
            && !draft[idx - 2].is_triplet;

        if can_enclose_2 {
            let prev_m = if idx >= 3 { draft[idx - 3].midi } else { draft[idx - 2].midi };
            let c_prev = chord_at_beat(progression, draft[idx - 2].pos_8 as f64 * 0.5);
            let (s_pool, _) = barry_pools(c_prev, reg_lo, reg_hi);
            let above_diat = step_in_pool(&s_pool, target_m + 1, 0).max(target_m + 1).min(reg_hi);
            let below_chrom = (target_m - 1).max(reg_lo);

            // Only apply enclosure if it connects smoothly (<= 8 semitones) from the prior note!
            if (above_diat - prev_m).abs() <= 8 {
                // Classic Parker / Barry / Ligon 3-note surround: [diatonic above, half-step below -> Target!]
                draft[idx - 2].midi = above_diat;
                draft[idx - 2].is_chord_tone = false;
                draft[idx - 1].midi = below_chrom;
                draft[idx - 1].is_chord_tone = false;
                // Optional 4-note Parker double-chromatic surround when 3 eighth-notes precede target!
                if idx >= 3
                    && draft[idx - 3].d8 == 1
                    && !draft[idx - 3].is_bar_downbeat
                    && !draft[idx - 3].is_double_time
                    && !draft[idx - 3].is_triplet
                    && style == SoloistStyle::Bebop
                {
                    let upper_start = (target_m + 2).min(reg_hi);
                    let prev3 = if idx >= 4 { draft[idx - 4].midi } else { upper_start };
                    if (upper_start - prev3).abs() <= 8 {
                        draft[idx - 3].midi = upper_start;
                        draft[idx - 2].midi = (target_m + 1).min(reg_hi);
                        draft[idx - 1].midi = below_chrom;
                    }
                }
            }
        } else if draft[idx - 1].d8 == 1
            && !draft[idx - 1].is_bar_downbeat
            && !draft[idx - 1].is_double_time
            && !draft[idx - 1].is_triplet
        {
            // Single half-step chromatic leading-tone pull straight into Beat 1!
            let prev_m = if idx >= 2 { draft[idx - 2].midi } else { draft[idx - 1].midi };
            let approach = if prev_m <= target_m {
                (target_m - 1).max(reg_lo)
            } else {
                (target_m + 1).min(reg_hi)
            };
            if (approach - prev_m).abs() <= 8 {
                draft[idx - 1].midi = approach;
                draft[idx - 1].is_chord_tone = false;
            }
        }
    }

    // -------------------------------------------------------------------------
    // 3. AUTHENTIC BEBOP ARTICULATION ("Doo-DAT" UPBEAT ACCENTS + GHOST NOTES + LEGATO/STACCATO!)
    // Emit final `SoloistNote`s with true horn/piano micro-dynamics & durations!
    // -------------------------------------------------------------------------
    let ext_tag = ext.tag();
    let draft_len = draft.len();

    for (i, dn) in draft.iter().enumerate() {
        if dn.is_bar_downbeat {
            *barline_checks += 1;
            let c = chord_at_beat(progression, dn.pos_8 as f64 * 0.5);
            let pc = dn.midi.rem_euclid(12) as u8;
            let sixth = (c.root.chroma() + 9) % 12;
            if c.pcset().contains(pc) || (!is_dominant(c.quality) && pc == sixth) {
                *barline_hits += 1;
            }
        }

        // Expressive human phrase arch
        let progress = (i as f64) / (draft_len.max(2) - 1) as f64;
        let arch = (progress * std::f64::consts::PI).sin();

        let is_upbeat = dn.pos_8 % 2 == 1;
        let next_is_contiguous = i + 1 < draft_len && draft[i + 1].pos_8 == dn.pos_8 + dn.d8;
        let leap_in = if i > 0 { (dn.midi - draft[i - 1].midi).abs() } else { 0 };
        let is_peak = i > 0
            && i + 1 < draft_len
            && dn.midi > draft[i - 1].midi
            && dn.midi >= draft[i + 1].midi;

        // FLIPPED FROM CLASSICAL TO TRUE JAZZ BEBOP ARTICULATION:
        // - Upbeats ("and"s) carry the forward-motion "DAT" accent (+8..+11)!
        // - Weak chromatic/enclosure passing tones are GHOSTED (-14..16 vel)!
        // - 3-vs-4 Hemiola accents every 3rd eighth-note across the barline!
        let art_vel: f64 = if ext == ExtensionMode::Hemiola3v4 {
            if (dn.pos_8 - start_q8) % 3 == 0 {
                13.0
            } else {
                -10.0
            }
        } else if !dn.is_chord_tone && dn.d8 == 1 && !dn.is_last && !is_peak {
            // Authentic jazz GHOST NOTE on weak passing/enclosure tone!
            -15.0
        } else if is_upbeat && dn.d8 == 1 {
            // Signature bebop "Doo-DAT" upbeat accent!
            match style {
                SoloistStyle::Bebop => 10.0,
                SoloistStyle::BluesSoul => 8.0,
                SoloistStyle::Lyrical => 5.0,
            }
        } else if is_peak || leap_in >= 5 {
            9.0
        } else if dn.is_last {
            // Warm resolved landing (slight breath taper if descending)
            if i > 0 && dn.midi < draft[i - 1].midi { -2.0 } else { 4.0 }
        } else {
            -4.0
        };

        let vel = (83.0
            + 18.0 * arch
            + art_vel
            + if matches!(
                ext,
                ExtensionMode::ColtraneAxis
                    | ExtensionMode::QuartalOutside
                    | ExtensionMode::SheetsOfSound
            ) {
                5.0
            } else {
                0.0
            })
        .round()
        .clamp(62.0, 122.0) as u8;

        // DOUBLE-TIME 16TH-NOTE FLURRY OR COLTRANE SHEETS-OF-SOUND CASCADE!
        if dn.is_double_time {
            let max_16 = if ext == ExtensionMode::SheetsOfSound { 12 } else { 8 };
            let n_16ths = (dn.d8 * 2).min(max_16) as usize;
            let base_on = Rational::new(dn.pos_8, 2).unwrap();
            let mut dt_m = dn.midi;
            let dt_peak = n_16ths / 2;
            let next_target = if i + 1 < draft_len { draft[i + 1].midi } else { landing_target };
            for k in 0..n_16ths {
                let sub_on = base_on + Rational::from_int(k as i64) * r1_4;
                let sub_chord = chord_at_beat(progression, sub_on.to_f64());
                let (s_pool, c_pool) = barry_pools(sub_chord, reg_lo, reg_hi);
                if k > 0 {
                    dt_m = if ext == ExtensionMode::SheetsOfSound && k <= dt_peak {
                        // Blazing Coltrane Augmented / Diminished Symmetry climb!
                        let sym_pool = extension_pool(sub_chord, ExtensionMode::ColtraneAxis, reg_lo, reg_hi)
                            .unwrap_or_else(|| c_pool.clone());
                        step_in_pool(&sym_pool, dt_m, 1).min(reg_hi)
                    } else if k <= dt_peak {
                        step_in_pool(&c_pool, dt_m, 1).min(reg_hi)
                    } else {
                        next_barry_step(
                            sub_chord,
                            dt_m,
                            next_target,
                            use_tritone_color,
                            if ext == ExtensionMode::SheetsOfSound {
                                ExtensionMode::FourBrothersChain
                            } else {
                                ExtensionMode::CoreThroughline
                            },
                            false,
                            reg_lo,
                            reg_hi,
                        )
                    };
                    if (dt_m - *cur_midi).abs() > 8 {
                        dt_m = step_in_pool(&s_pool, *cur_midi, (dt_m - *cur_midi).signum());
                    }
                }
                // Subtle off-16th bebop lift + peak bloom!
                let sub_vel = (vel as i32
                    + if k == dt_peak {
                        10
                    } else if k % 2 == 1 {
                        4
                    } else {
                        -6
                    })
                .clamp(68, 122) as u8;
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
            continue;
        }

        // Authentic un-swung 1-beat Barry Triplet Ornament!
        if dn.is_triplet {
            let on = Rational::new(dn.pos_8, 2).unwrap();
            let c = chord_at_beat(progression, dn.pos_8 as f64 * 0.5);
            let (s_pool, _) = barry_pools(c, reg_lo, reg_hi);
            let upper = step_in_pool(&s_pool, dn.midi, 1).clamp(reg_lo, reg_hi);
            for (tk, tm) in [dn.midi, upper, dn.midi].into_iter().enumerate() {
                out_notes.push(SoloistNote {
                    onset: on + Rational::from_int(tk as i64) * r1_3,
                    duration: r1_3,
                    pitch: midi_to_pitch(tm),
                    velocity: vel.saturating_sub(if tk == 1 { 7 } else { 0 }),
                    device: device.into(),
                    detail: detail.into(),
                    period_role: period_role.into(),
                    extension_tag: ext_tag.into(),
                });
            }
            *cur_midi = dn.midi;
            continue;
        }

        // Authentic Blues / Lyrical chromatic grace scoop (`b3 -> ♮3` or lower neighbor!)
        let grace = (style == SoloistStyle::BluesSoul || (style == SoloistStyle::Lyrical && dn.is_last))
            && dn.d8 >= 2
            && (i == 0 || dn.is_last || is_peak)
            && dn.pos_8 >= 1
            && (dn.pos_8 as f64 * 0.5 - start_beat) >= 0.25;
        let onset = Rational::new(dn.pos_8, 2).unwrap();
        if grace {
            out_notes.push(SoloistNote {
                onset: onset - r1_8,
                duration: r1_8,
                pitch: midi_to_pitch(dn.midi - 1),
                velocity: vel.saturating_sub(22),
                device: device.into(),
                detail: detail.into(),
                period_role: period_role.into(),
                extension_tag: ext_tag.into(),
            });
        }

        // HYBRID HORN/PIANO ARTICULATION DURATIONS:
        // - Upbeat eighth slurring into next downbeat ("Doo-DAT"): creamy 105% legato!
        // - Syncopated peak or isolated riff stab: crisp 62% staccato horn pop!
        // - Stepwise scalar run: smooth 96% legato!
        // - Sustained phrase landing: warm 98% full hold!
        let dur = if dn.d8 == 1 {
            if is_peak && leap_in >= 4 && style != SoloistStyle::Lyrical {
                r1_2 * Rational::new(62, 100).unwrap()
            } else if is_upbeat && next_is_contiguous {
                r1_2 * Rational::new(105, 100).unwrap()
            } else {
                r1_2 * Rational::new(94, 100).unwrap()
            }
        } else if dn.d8 == 2 && is_upbeat && !dn.is_last && style == SoloistStyle::BluesSoul {
            // Punchy Wynton Kelly syncopated quarter pop!
            Rational::new(72, 100).unwrap()
        } else {
            Rational::new(dn.d8, 2).unwrap() * Rational::new(98, 100).unwrap()
        };

        out_notes.push(SoloistNote {
            onset,
            duration: dur,
            pitch: midi_to_pitch(dn.midi),
            velocity: vel,
            device: device.into(),
            detail: detail.into(),
            period_role: period_role.into(),
            extension_tag: ext_tag.into(),
        });
        *cur_midi = dn.midi;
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

/// Compose a complete, masterfully structured Barry Harris solo with baked-in Guide-Tone Throughlines,
/// Forward-Motion Over-the-Barline Phrasing, Thematic Callbacks, Authentic Bebop Articulation, and
/// Progressive Concept Extension (`SoloStretch`)!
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

    let mut cursor_q8: i64 = 0;
    let period_bars: usize = if total_bars == 12 { 4 } else { 8 };
    let num_periods = (total_bars + period_bars - 1) / period_bars;

    let breath_8: i64 = match style {
        SoloistStyle::Lyrical => 6,   // 3 full beats of air so piano answers warmly!
        SoloistStyle::BluesSoul => 5, // 2.5 beats Wynton pocket space!
        SoloistStyle::Bebop => 4,     // 2 beats crisp breath between forward-motion arcs!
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

        let stretch_lift: i32 = match eff_stretch {
            SoloStretch::GoHard => 5, // Fearless altissimo reach up to F6!
            SoloStretch::Stretch => 3,
            SoloStretch::Develop => 1,
            _ => 0,
        };
        let (period_role, reg_lo, reg_hi) = if num_periods == 3 {
            match p_idx {
                0 => ("Blues I · Singing Riff & Throughline", 66, 78 + stretch_lift),
                1 => ("Blues IV · Displaced Development", 69, 82 + stretch_lift),
                _ => ("Blues Turnaround · Climax & Callback", 70, 84 + stretch_lift),
            }
        } else if num_periods == 2 {
            match p_idx {
                0 => ("Section A · Opening Riff & Throughline", 66, 78 + stretch_lift),
                _ => ("Section B · Extension & Thematic Home", 70, 84 + stretch_lift),
            }
        } else {
            match p_idx {
                0 => ("A1 · Singing Opening Motif & Throughline", 66, 78 + stretch_lift),
                1 => ("A2 · Displaced Motif & Pivot Contrast", 68, 81 + stretch_lift),
                2 => ("B Bridge · Upper-Register Concept Climax", 71, 85 + stretch_lift),
                _ => ("Final A/C · Thematic Callback & Home Cadence", 68, 84 + stretch_lift),
            }
        };

        // ---------------------------------------------------------------------
        // SUB-PHRASE 1: OPENING CALL / MOTIF DEVELOPMENT / BRIDGE PEAK / THEMATIC CALLBACK!
        // ---------------------------------------------------------------------
        let desired_pickup = if p_idx == 0 {
            motif.pickup_eighths
        } else if eff_stretch != SoloStretch::Inside && p_idx == 1 {
            (motif.pickup_eighths + 3) % 7 + 1
        } else {
            motif.pickup_eighths
        };
        let ph1_start = (p_start_8 + desired_pickup).max(cursor_q8 + breath_8);
        if ph1_start + 4 >= total_q8 {
            break;
        }

        let (durs1, cell1, ext1, dev1, det1, trip1, trit1, enc1): (
            Vec<i64>,
            CellKind,
            ExtensionMode,
            &str,
            &str,
            bool,
            bool,
            bool,
        ) = match (eff_stretch, p_idx) {
            // GO HARD Period 0: Immediate angular Woody Shaw Outside Quartals!
            (SoloStretch::GoHard, 0) => (
                vec![1, 1, 2, -1, 1, 1, 2, 1, 1, 3],
                CellKind::QuartalAngular,
                ExtensionMode::QuartalOutside,
                "🔥 Woody Shaw Angular Quartals (+1st Outside)",
                "Launches immediately into wide stacked-fourth outside pentatonic shapes before locking back onto the throughline!",
                false,
                true,
                true,
            ),
            // GO HARD Period 1: Blazing Coltrane Major-3rd Axis (`D0 -> D1 -> D2` portals!)
            (SoloStretch::GoHard, 1) => (
                vec![1, 1, 1, 1, 2, -1, 1, 1, 1, 1, 1, 3],
                CellKind::AugmentedSym,
                ExtensionMode::ColtraneAxis,
                "🔥 Coltrane Major-3rd Axis (D0→D1→D2)",
                "Divides the octave into 3 major-third portals—jumping across all 3 Barry Diminished Parents over standard changes!",
                false,
                true,
                true,
            ),
            // GO HARD Period 2 (Bridge): Blazing 12-Note Coltrane Sheets of Sound!
            (SoloStretch::GoHard, 2) => (
                vec![1, 1, 4, 4, 1, 1, 1, 3],
                CellKind::AugmentedSym,
                ExtensionMode::SheetsOfSound,
                "🔥 Sheets of Sound · 12-Note Augmented 16th Cascade",
                "Unleashes back-to-back Coltrane/Barry 16th-note cascades across symmetric augmented & Four Brothers geometry!",
                false,
                true,
                true,
            ),
            // GO HARD Period 3+ (Final A/C): Fearless Outside Sideslip Callback + Quartal Climax!
            (SoloStretch::GoHard, _) => (
                vec![1, 1, 2, 4, -1, 1, 1, 1, 4],
                CellKind::QuartalAngular,
                ExtensionMode::SheetsOfSound,
                "🔥 Extreme Climax · Outside Quartals → Sheets of Sound",
                "Pushes angular fourths and 16th-note cascades right to the outer edge before snapping triumphantly home!",
                false,
                true,
                true,
            ),
            // Period 0: Spacious, memorable Vocal Riff / 1-2-3-5 Hook over the Guide-Tone Throughline!
            (_, 0) => (
                motif.dur_eighths.clone(),
                motif.cell,
                ExtensionMode::CoreThroughline,
                "🎵 Singing Opening Riff · Doo-DAT Articulation",
                "Establishes a memorable vocal motif over the continuous 3rd–7th throughline with upbeat bebop accents & backwards barline enclosure.",
                false,
                false,
                true,
            ),
            // Period 1 (A2 / Blues IV): Develop & Displace A1's Motif, contrasting with True Barry Pivot!
            (SoloStretch::Inside, 1) => {
                let mut d = motif.dur_eighths.clone();
                d.extend([1, 1, 3]);
                (
                    d,
                    CellKind::TruePivotArp,
                    ExtensionMode::CoreThroughline,
                    "↩ True Barry Octave-Drop Pivot · Motif Answer",
                    "Answers Period 1 with an authentic Octave-Drop Pivot Arpeggio and backwards-targeted 4-note surround!",
                    style == SoloistStyle::Bebop,
                    false,
                    true,
                )
            }
            (SoloStretch::Develop, 1) => {
                let mut d = motif.dur_eighths.clone();
                d.extend([1, 1, 1, 3]);
                (
                    d,
                    CellKind::Digital1235,
                    ExtensionMode::MotifDisplaced,
                    "🔁 Displaced Motif (+1.5b) · 1–2–3–5 Sequence",
                    "Shifts the opening motif 1.5 beats across the barline and sequences Bert Ligon's 1–2–3–5 digital cell!",
                    true,
                    false,
                    true,
                )
            }
            (SoloStretch::Stretch, 1) => (
                vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 3],
                CellKind::TruePivotArp,
                ExtensionMode::Hemiola3v4,
                "📐 3-vs-4 Hemiola Across the Barline",
                "Superimposes accented 3-eighth-note cells across 4/4 time with ghosted passing tones, snapping straight onto Beat 1!",
                false,
                true,
                true,
            ),
            // Period 2 (Bridge / Turnaround): Diminished-on-Dominant / Cry Me a River / 4 Brothers / Double-Time!
            (SoloStretch::Inside, 2) => (
                vec![1, 1, 2, 1, 1, 1, 1, 1, 3],
                CellKind::DimOnDom,
                ExtensionMode::CoreThroughline,
                "💎 Diminished-on-Dominant (3–5–b7–b9) · Bridge Lift",
                "Arpeggiates Barry's Parent Diminished 7th over dominant tension, resolving half-step into Beat 1's guide tone!",
                true,
                true,
                true,
            ),
            (SoloStretch::Develop, 2) => (
                vec![1, 1, 1, 1, 2, 1, 1, 1, 1, 3],
                CellKind::CryMeARiver,
                ExtensionMode::FourBrothersChain,
                "🎨 Four Brothers + Cry-Me-a-River Altered Cell",
                "Combines Barry's Four Brothers diminished chain with the classic Bird/Bud altered dominant cell into the bridge peak!",
                true,
                true,
                true,
            ),
            (SoloStretch::Stretch, 2) => (
                vec![1, 1, 2, 4, 1, 1, 1, 1, 3],
                CellKind::ChordsUpScalesDown,
                ExtensionMode::DoubleTimeFlurry,
                "⚡ Double-Time 16th Flurry · Chords Up, Scales Down",
                "Launches a silky 16th-note double-time Barry cascade soaring over the bridge right into a backwards-targeted Beat 1!",
                false,
                true,
                true,
            ),
            // Final A/C (Period 3+): THEMATIC CALLBACK of A1's Motif + Concept Climax!
            (SoloStretch::Stretch, _) => {
                let use_slip = (lcg(&mut rng) % 2) == 0;
                if use_slip {
                    let mut d = motif.dur_eighths.clone();
                    d.extend([1, 1, 3]);
                    (
                        d,
                        motif.cell,
                        ExtensionMode::ChromaticSideslip,
                        "🌀 Thematic Callback · Chromatic Sideslip (+1st → Home)",
                        "Recalls Period 1's opening motif, slips it up a half-step outside the changes, and snaps back home onto the throughline!",
                        false,
                        true,
                        true,
                    )
                } else {
                    (
                        vec![1, 1, 2, 1, 1, 2, 1, 1, 3],
                        CellKind::UpperStructureTriads_or_pivot(),
                        ExtensionMode::UpperStructureTriads,
                        "✨ Upper-Structure Triad Pairs (D0/D1/D2) → Callback",
                        "Floats bright adjacent major triad pairs above the final A/C changes before locking home!",
                        false,
                        true,
                        true,
                    )
                }
            }
            (SoloStretch::Develop, _) => {
                // Explicit thematic callback of Period 1's opening riff lifted into the climax!
                let mut d = motif.dur_eighths.clone();
                d.extend([1, 1, 3]);
                (
                    d,
                    motif.cell,
                    ExtensionMode::UpperStructureTriads,
                    "🗣️ Opening Motif Callback · Upper-Structure Lift",
                    "Brings back Period 1's signature riff lifted with upper-structure triads and a crisp 4-note enclosure!",
                    true,
                    true,
                    true,
                )
            }
            _ => {
                // Inside Final A/C: Singable callback of Period 1's motif!
                let mut d = motif.dur_eighths.clone();
                d.extend([1, 1, 3]);
                (
                    d,
                    motif.cell,
                    ExtensionMode::CoreThroughline,
                    "🗣️ Thematic Motif Callback → 5–4–3–2 Home",
                    "Recalls Period 1's opening motif to unify the full 32-bar solo, closing on Barry's 5–4–3–2 cadence!",
                    false,
                    false,
                    true,
                )
            }
        };

        devices_used.push(dev1.into());
        record_ext(ext1);
        let ph1_cap = (p_end_8 + 2).min(total_q8);
        let end1 = realize_phrase(
            progression,
            &throughline,
            ph1_start,
            ph1_cap,
            &durs1,
            cell1,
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
        // SUB-PHRASE 2 (ON 8-BAR PERIODS): BARS 4.5–7 CONSEQUENT / ii–V–I HEART!
        // Ensures the soloist genuinely develops through the Bars 5–7 harmonic cadence
        // (e.g. Am7b5 -> D7alt -> Gm6 on Autumn Leaves, C7 -> F7 on Rhythm Changes)
        // with zero 4-bar dead-air holes!
        // ---------------------------------------------------------------------
        let mut last_end = end1;
        if p_len_bars >= 6 {
            let ph2_start = end1 + breath_8;
            let ph2_cap = (p_end_8 - 10).min(total_q8);
            if ph2_start + 8 <= ph2_cap {
                let (d_mid, cell_mid, ext_mid, dev_mid, det_mid, trip_mid): (
                    Vec<i64>,
                    CellKind,
                    ExtensionMode,
                    &str,
                    &str,
                    bool,
                ) = match (eff_stretch, p_idx % 4) {
                    (SoloStretch::GoHard, 0 | 2) => (
                        vec![1, 1, 4, -1, 1, 1, 4, 1, 3],
                        CellKind::AugmentedSym,
                        ExtensionMode::SheetsOfSound,
                        "🔥 Bars 5–7 Sheets of Sound · Four Brothers & Augmented",
                        "Tears through the Bars 5–7 cadence with blazing 16th-note symmetric cascades before resolving into Bar 7!",
                        false,
                    ),
                    (SoloStretch::GoHard, _) => (
                        vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 3],
                        CellKind::QuartalAngular,
                        ExtensionMode::Hemiola3v4,
                        "🔥 Bars 5–7 Polyrhythmic 3-vs-4 Quartal Assault",
                        "Drives accented 3-against-4 stacked-fourth cells straight across the barlines of Bars 5–7!",
                        false,
                    ),
                    (SoloStretch::Stretch, 0 | 2) => (
                        vec![1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 3],
                        CellKind::DimOnDom,
                        ExtensionMode::FourBrothersChain,
                        "💎 ii–V–I Answer · Dim7-on-Dom & 4 Brothers",
                        "Answers Period's opening across Bars 5–7 with Parent Diminished 7th & Four Brothers tension into the tonic!",
                        true,
                    ),
                    (SoloStretch::Stretch, _) => (
                        vec![1, 1, 2, 4, 1, 1, 1, 1, 3],
                        CellKind::CryMeARiver,
                        ExtensionMode::DoubleTimeFlurry,
                        "⚡ Bars 5–7 Double-Time ii–V–I Resolution",
                        "Cascades through the Bars 5–7 ii–V–I cadence with a silky double-time flurry into the 3rd!",
                        false,
                    ),
                    (SoloStretch::Develop, _) => (
                        vec![1, 1, 1, 1, 2, 1, 1, 1, 1, 2, 1, 3],
                        if style == SoloistStyle::BluesSoul {
                            CellKind::BluesBebop
                        } else {
                            CellKind::DimOnDom
                        },
                        ExtensionMode::CoreThroughline,
                        "💎 Bars 5–7 Consequent · Dim7-on-Dom → Tonic",
                        "Weaves through the Bars 5–7 ii–V–I cadence using Barry's Diminished-on-Dominant and a backwards 4-note enclosure!",
                        style == SoloistStyle::Bebop,
                    ),
                    _ => (
                        match style {
                            SoloistStyle::Lyrical => vec![1, 2, 1, 2, 1, 2, 1, 3],
                            SoloistStyle::BluesSoul => vec![1, 1, 2, 1, 1, 2, 1, 3],
                            SoloistStyle::Bebop => vec![1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 3],
                        },
                        if p_idx % 2 == 0 {
                            CellKind::DimOnDom
                        } else {
                            CellKind::ChordsUpScalesDown
                        },
                        ExtensionMode::CoreThroughline,
                        "🗣️ Bars 5–7 Consequent · Chords Up, Scales Down",
                        "Answers the opening statement across the Bars 5–7 ii–V–I with balanced breath and magnetic Bar 7 landing!",
                        style == SoloistStyle::Bebop,
                    ),
                };

                devices_used.push(dev_mid.into());
                record_ext(ext_mid);
                let end_mid = realize_phrase(
                    progression,
                    &throughline,
                    ph2_start,
                    ph2_cap,
                    &d_mid,
                    cell_mid,
                    &mut cur_midi,
                    reg_lo,
                    reg_hi,
                    style,
                    ext_mid,
                    trip_mid,
                    true,
                    true,
                    dev_mid,
                    det_mid,
                    period_role,
                    &mut notes,
                    &mut barline_checks,
                    &mut barline_hits,
                    &mut double_time_note_count,
                );
                cursor_q8 = end_mid;
                last_end = end_mid;
                phrase_windows.push(PhraseWindow {
                    start_beat: ph2_start as f64 * 0.5,
                    end_beat: end_mid as f64 * 0.5,
                    period_role: period_role.into(),
                });
            }
        }

        // ---------------------------------------------------------------------
        // SUB-PHRASE 3 (OR SUB-PHRASE 2 ON 4-BAR BLUES):
        // TRUE OVER-THE-BARLINE SECTION BRIDGE!
        // Anchored directly in Bar 7.5–8 (or Bar 3.5–4 on Blues) so it LITERALLY
        // SWEEPS OVER Bar 8 -> Bar 9 Beat 1, Bar 16 -> Bar 17 Beat 1, Bar 24 -> Bar 25 Beat 1!
        // ---------------------------------------------------------------------
        let bridge_launch_floor = if has_next_period {
            p_end_8 - 9 // Guarantees bridge spans right across the 8-bar / 4-bar section seam!
        } else {
            p_end_8 - 14 // Final period closing cadence
        };
        let ph_br_start = (last_end + breath_8).max(bridge_launch_floor);
        let bridge_overshoot: i64 = if has_next_period { 4 } else { 0 };
        let ph_br_cap = (p_end_8 + bridge_overshoot).min(total_q8);

        if ph_br_start + 5 <= ph_br_cap && p_len_bars >= 4 {
            // Exact length so the final note lands cleanly AT OR JUST AFTER `p_end_8` (Beat 1 of next section!)
            let (d_br, cell_br, ext_br, dev_br, det_br, trip_br): (
                Vec<i64>,
                CellKind,
                ExtensionMode,
                &str,
                &str,
                bool,
            ) = if has_next_period {
                match (eff_stretch, p_idx % 3) {
                    (SoloStretch::GoHard, 0) => (
                        vec![1, 1, 4, 1, 1, 3],
                        CellKind::AugmentedSym,
                        ExtensionMode::ColtraneAxis,
                        "🔥 Coltrane Axis Over-the-Barline Bridge",
                        "Modulates across all 3 Diminished Parents right over Bar 8/16 into the next section's Beat 1!",
                        false,
                    ),
                    (SoloStretch::GoHard, 1) => (
                        vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 3],
                        CellKind::QuartalAngular,
                        ExtensionMode::QuartalOutside,
                        "🔥 Woody Shaw Outside Quartal Section Bridge",
                        "Slides wide stacked-fourth shapes a half-step outside across Bar 16 before locking onto Beat 1!",
                        false,
                    ),
                    (SoloStretch::GoHard, _) => (
                        vec![1, 1, 4, 1, 1, 3],
                        CellKind::AugmentedSym,
                        ExtensionMode::SheetsOfSound,
                        "🔥 Sheets-of-Sound 16th Bridge Across Bar 24→25",
                        "Blazing double-time cascade launching over the barline straight into the final section!",
                        false,
                    ),
                    (SoloStretch::Stretch, 0) => (
                        vec![1, 1, 2, 4, 1, 1, 3],
                        CellKind::ChordsUpScalesDown,
                        ExtensionMode::DoubleTimeFlurry,
                        "⚡ Over-the-Barline Double-Time Section Bridge",
                        "Launches a double-time 16th-note Barry cascade across Bar 8/16, landing squarely on Beat 1 of the next section!",
                        false,
                    ),
                    (SoloStretch::Stretch, 1) => (
                        vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 3],
                        CellKind::DimOnDom,
                        ExtensionMode::ChromaticSideslip,
                        "🌀 Sideslip Bridge Over Section Barline",
                        "Slips outside across Bar 8/16 and resolves via backwards chromatic enclosure onto the next section's 3rd!",
                        false,
                    ),
                    (SoloStretch::Develop, 1) => (
                        vec![1, 1, 1, 1, 2, 1, 1, 1, 3],
                        CellKind::DimOnDom,
                        ExtensionMode::FourBrothersChain,
                        "🎨 4 Brothers + Dim7 Bridge Over Section Seam",
                        "Connects right over the 8-bar turnaround via Barry's Four Brothers diminished arpeggio into the next section!",
                        true,
                    ),
                    _ => (
                        match style {
                            SoloistStyle::Lyrical => vec![1, 2, 1, 1, 1, 1, 3],
                            SoloistStyle::BluesSoul => vec![1, 1, 2, 1, 1, 1, 3],
                            SoloistStyle::Bebop => vec![1, 1, 1, 1, 2, 1, 1, 1, 3],
                        },
                        if style == SoloistStyle::BluesSoul {
                            CellKind::BluesBebop
                        } else {
                            CellKind::ChordsUpScalesDown
                        },
                        ExtensionMode::HarmonicAnticipation,
                        "⏭ Forward-Motion Over-the-Barline Section Bridge",
                        "Anticipates the next 8-bar section's harmony in Bar 8 and sweeps over the barline onto Beat 1!",
                        style == SoloistStyle::Bebop,
                    ),
                }
            } else if matches!(eff_stretch, SoloStretch::Stretch | SoloStretch::GoHard)
                && style != SoloistStyle::Lyrical
            {
                (
                    vec![1, 1, 4, 4, 1, 4],
                    if eff_stretch == SoloStretch::GoHard {
                        CellKind::AugmentedSym
                    } else {
                        CellKind::ChordsUpScalesDown
                    },
                    if eff_stretch == SoloStretch::GoHard {
                        ExtensionMode::SheetsOfSound
                    } else {
                        ExtensionMode::DoubleTimeFlurry
                    },
                    if eff_stretch == SoloStretch::GoHard {
                        "🔥 Final Sheets-of-Sound Coda → Tonic Slam"
                    } else {
                        "⚡ Final Double-Time Coda → Tonic Guide Tone"
                    },
                    "Triumphant double-time cascade resolving squarely onto the final tonic guide tone!",
                    false,
                )
            } else {
                (
                    vec![1, 2, 1, 1, 1, 1, 4],
                    if style == SoloistStyle::BluesSoul {
                        CellKind::BluesBebop
                    } else {
                        CellKind::VocalRiff
                    },
                    ExtensionMode::CoreThroughline,
                    "🏠 Final Turnaround & Warm Home Resolution",
                    "Answers the final callback with a singing cadence, backwards enclosure, and generous breathing space.",
                    false,
                )
            };

            devices_used.push(dev_br.into());
            record_ext(ext_br);
            let end_br = realize_phrase(
                progression,
                &throughline,
                ph_br_start,
                ph_br_cap,
                &d_br,
                cell_br,
                &mut cur_midi,
                reg_lo,
                reg_hi,
                style,
                ext_br,
                trip_br,
                p_idx > 0,
                true,
                dev_br,
                det_br,
                period_role,
                &mut notes,
                &mut barline_checks,
                &mut barline_hits,
                &mut double_time_note_count,
            );
            cursor_q8 = end_br;
            phrase_windows.push(PhraseWindow {
                start_beat: ph_br_start as f64 * 0.5,
                end_beat: end_br as f64 * 0.5,
                period_role: period_role.into(),
            });
        }
    }

    notes.sort_by(|a, b| a.onset.cmp(&b.onset));

    let over_barline_phrase_count = phrase_windows
        .iter()
        .filter(|w| {
            (w.start_beat / 4.0).floor() < ((w.end_beat - 0.05).max(w.start_beat) / 4.0).floor()
        })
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

impl CellKind {
    #[allow(non_snake_case)]
    fn UpperStructureTriads_or_pivot() -> Self {
        Self::TruePivotArp
    }
}
