//! Melody-led nocturnal reharmonization, vocal-pocket voicing scorer and syncopated pluck realizer.
//!
//! Textbook chord-first reharmonization ignores the lead line. When the top voice is an
//! isolated vocal melody (and sometimes a fixed bassline), three practical gaps appear:
//!
//! 1. **Melody clashes.** Chords proposed from the changes alone can put a semitone (`1`) or
//!    flat-ninth (`13`) rub under a *held* melody note. [`nocturnal_reharm`] generates
//!    Barry Harris sixth-diminished, borrowed-diminished, Phrygian `bII/V` and
//!    extended-dominant upper structures per harmonic window, **voices every candidate**, and
//!    rejects any voicing whose pitches rub a sustained or strong-beat melody note
//!    ([`audit_melody_clashes`]), unless the melody note is explicitly marked as a passing tone.
//!    A fixed bass pitch per window (e.g. an existing `1 -> 2 -> 3` bassline) is honored exactly.
//! 2. **Vocal-pocket masking.** Close mid-register drop-2 clusters sit on the vocal formant
//!    region (about `300–2500 Hz`). [`score_vocal_pocket_clarity`] rewards
//!    `sub bass + chest anchor (110–250 Hz) + open upper triad/dyad` voicings and penalizes
//!    dense `C3..C4` clusters and voices crowding an active melody note.
//! 3. **Static block chords.** [`realize_pluck_pattern`] turns voiced windows into
//!    syncopated plucks: [`PluckPattern::EeAndAhOffbeat`] (16th hits at `+0.25/+0.50/+0.75`
//!    with the downbeat silent except an optional phrase-start anchor) and
//!    [`PluckPattern::TwoStepPluck`] (`+0.0/+1.5/+3.0` per bar, `+0.0/+1.25` per half-bar).
//!
//! Everything is deterministic and measures *symbolic* clashes and register density only; it
//! is not a listening verdict. Pitch classes use `0 = C` and MIDI `60 = C4`.

use serde::{Deserialize, Serialize};

use crate::error::BarryError;

const EPS: f64 = 1e-6;

/// Chest-anchor register (`~110–250 Hz`) as MIDI pitches.
pub const CHEST_ANCHOR_RANGE: (u8, u8) = (46, 58);
/// Sub-bass ceiling: anything at or below this pitch counts as the sub/bass voice.
pub const SUB_BASS_CEILING: u8 = 47;
/// Dense mid-register zone (`C3..=C4`) where close voicings crowd the vocal.
pub const MID_CLUSTER_ZONE: (u8, u8) = (48, 60);
/// Lowest pitch used for the open crystalline upper voices.
pub const UPPER_FLOOR: u8 = 72;

/// Convert a frequency in Hz to a (fractional) MIDI pitch (`A4 = 440 Hz = 69`).
pub fn hz_to_midi(hz: f64) -> f64 {
    69.0 + 12.0 * (hz / 440.0).log2()
}

/// Default active vocal register from the `300–2500 Hz` fundamental/low-harmonic zone.
pub fn default_vocal_midi_range() -> (u8, u8) {
    (
        hz_to_midi(300.0).round().clamp(0.0, 127.0) as u8,
        hz_to_midi(2500.0).round().clamp(0.0, 127.0) as u8,
    )
}

const PC_NAMES: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];

/// Pitch-class name (flat spelling) for `pc % 12`.
pub fn pc_name(pc: u8) -> &'static str {
    PC_NAMES[(pc % 12) as usize]
}

fn midi_name(m: u8) -> String {
    format!("{}{}", pc_name(m), (m as i16 / 12) - 1)
}

fn parse_tonic(s: &str) -> Result<u8, BarryError> {
    let t = s.trim();
    let mut chars = t.chars();
    let base = match chars.next().map(|c| c.to_ascii_uppercase()) {
        Some('C') => 0i32,
        Some('D') => 2,
        Some('E') => 4,
        Some('F') => 5,
        Some('G') => 7,
        Some('A') => 9,
        Some('B') => 11,
        _ => {
            return Err(BarryError::HarmonizationFailed(format!(
                "unrecognized tonic `{s}` (expected a note name such as `A`, `F#`, `Bb`)"
            )))
        }
    };
    let mut pc = base;
    for c in chars {
        match c {
            '#' | '♯' => pc += 1,
            'b' | '♭' => pc -= 1,
            _ => {
                return Err(BarryError::HarmonizationFailed(format!(
                    "unrecognized tonic `{s}`"
                )))
            }
        }
    }
    Ok(pc.rem_euclid(12) as u8)
}

// ---------------------------------------------------------------------------------------
// Inputs
// ---------------------------------------------------------------------------------------

/// One note of the fixed lead melody.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MelodyNote {
    pub onset_beats: f64,
    pub duration_beats: f64,
    pub midi_pitch: u8,
    /// Explicitly mark a short passing tone: clashes against it are reported but allowed.
    #[serde(default)]
    pub passing: bool,
}

impl MelodyNote {
    pub fn new(onset_beats: f64, duration_beats: f64, midi_pitch: u8) -> Self {
        Self {
            onset_beats,
            duration_beats,
            midi_pitch,
            passing: false,
        }
    }

    pub fn passing(onset_beats: f64, duration_beats: f64, midi_pitch: u8) -> Self {
        Self {
            passing: true,
            ..Self::new(onset_beats, duration_beats, midi_pitch)
        }
    }

    fn end(&self) -> f64 {
        self.onset_beats + self.duration_beats
    }

    /// How strictly this note must be protected from the chord.
    pub fn weight(&self) -> MelodyWeight {
        if self.passing {
            MelodyWeight::Passing
        } else if self.duration_beats >= 0.75 - EPS
            || (self.onset_beats - self.onset_beats.round()).abs() < EPS
        {
            MelodyWeight::Strong
        } else {
            MelodyWeight::Weak
        }
    }
}

/// Protection level of a melody note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MelodyWeight {
    /// Sustained (`>= 0.75` beat) or on an integer beat: semitone / `b9` rubs are rejected.
    Strong,
    /// Short off-beat note not marked passing: rubs are penalized, not rejected.
    Weak,
    /// Explicit passing tone: rubs are reported as allowed.
    Passing,
}

/// A fixed bass pitch that begins at `onset_beats` and sustains until the next bass note.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BassNote {
    pub onset_beats: f64,
    pub midi_pitch: u8,
}

/// A harmonic-rhythm window, optionally carrying its own fixed bass pitch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HarmonicWindow {
    pub start_beats: f64,
    pub duration_beats: f64,
    #[serde(default)]
    pub bass_pitch: Option<u8>,
}

/// Harmonic color the generator should favor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NocturnalMood {
    /// Dark minor: minor tonic family, `b6`/`b2` color, bright major tonic glare is penalized.
    #[default]
    NocturnalMinor,
    /// Minor sixth-diminished scale of chords (`m6` + `vii°7` and their 1-/2-voice borrows).
    MinorSixthDim,
    /// Phrygian turnaround: `bII/V` and `bII7/V` pivot over the dominant.
    PhrygianTurnaround,
    /// Borrowed-dominant upper-structure triads and `vii°7` (`V7b9`) over a dominant bass.
    ExtendedDominant,
    /// Contrast mode: bright major tonic library.
    Major,
}

impl NocturnalMood {
    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s
            .trim()
            .to_ascii_lowercase()
            .replace(['-', ' '], "_")
            .as_str()
        {
            "nocturnal_minor" | "nocturnal" | "dark_minor" | "minor" => Some(Self::NocturnalMinor),
            "minor_sixth_dim" | "minor_6th_diminished" | "minor6" | "minor_sixth_diminished" => {
                Some(Self::MinorSixthDim)
            }
            "phrygian_turnaround" | "phrygian" | "phrygian_noir" => Some(Self::PhrygianTurnaround),
            "extended_dominant" | "dominant" | "borrowed_dominant" => Some(Self::ExtendedDominant),
            "major" | "bright_major" => Some(Self::Major),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::NocturnalMinor => "nocturnal_minor",
            Self::MinorSixthDim => "minor_sixth_dim",
            Self::PhrygianTurnaround => "phrygian_turnaround",
            Self::ExtendedDominant => "extended_dominant",
            Self::Major => "major",
        }
    }
}

/// Rhythmic articulation applied by [`realize_pluck_pattern`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluckPattern {
    /// 16th hits at `+0.25, +0.50, +0.75` of each beat; downbeats silent except phrase anchors.
    #[serde(alias = "ee_and_ah")]
    EeAndAhOffbeat,
    /// `+0.0, +1.5, +3.0` per 4-beat bar, `+0.0, +1.25` per 2-beat half-bar.
    #[serde(alias = "two_step")]
    TwoStepPluck,
}

impl PluckPattern {
    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s
            .trim()
            .to_ascii_lowercase()
            .replace(['-', ' '], "_")
            .as_str()
        {
            "ee_and_ah" | "ee_and_ah_offbeat" | "eeandah" => Some(Self::EeAndAhOffbeat),
            "two_step" | "two_step_pluck" | "2step" | "2_step" => Some(Self::TwoStepPluck),
            _ => None,
        }
    }
}

/// Pluck realization options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluckOptions {
    /// Sound a full-voicing downbeat stab at phrase starts (`EeAndAhOffbeat` only).
    #[serde(default = "default_true")]
    pub phrase_anchor: bool,
    /// Repeat the phrase-start anchor every this many beats. `None`: only at beat `0.0`.
    #[serde(default)]
    pub phrase_length_beats: Option<f64>,
    /// Gate length of an arp pluck in beats.
    #[serde(default = "default_gate")]
    pub gate_beats: f64,
}

fn default_true() -> bool {
    true
}
fn default_gate() -> f64 {
    0.2
}

impl Default for PluckOptions {
    fn default() -> Self {
        Self {
            phrase_anchor: true,
            phrase_length_beats: None,
            gate_beats: 0.2,
        }
    }
}

/// Full request for [`nocturnal_reharm`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NocturnalReharmRequest {
    pub melody: Vec<MelodyNote>,
    /// Key tonic, e.g. `"A"`, `"F#"`, `"Bb"`.
    pub tonic: String,
    #[serde(default)]
    pub mood: NocturnalMood,
    /// Uniform harmonic-rhythm window length (ignored when `windows` is given).
    #[serde(default = "default_window_beats")]
    pub window_beats: f64,
    /// Explicit windows (overrides `window_beats`/`total_beats`).
    #[serde(default)]
    pub windows: Option<Vec<HarmonicWindow>>,
    /// Total length; defaults to the melody end rounded up to a whole window.
    #[serde(default)]
    pub total_beats: Option<f64>,
    /// Optional fixed bassline (honored exactly for the windows it covers).
    #[serde(default)]
    pub bass: Vec<BassNote>,
    /// Active vocal register; defaults to the `300–2500 Hz` zone.
    #[serde(default)]
    pub vocal_midi_range: Option<(u8, u8)>,
    /// Realize the chosen voicings with this pluck pattern.
    #[serde(default)]
    pub pattern: Option<PluckPattern>,
    #[serde(default)]
    pub pluck: PluckOptions,
}

fn default_window_beats() -> f64 {
    4.0
}

impl NocturnalReharmRequest {
    pub fn new(melody: Vec<MelodyNote>, tonic: impl Into<String>, mood: NocturnalMood) -> Self {
        Self {
            melody,
            tonic: tonic.into(),
            mood,
            window_beats: default_window_beats(),
            windows: None,
            total_beats: None,
            bass: Vec::new(),
            vocal_midi_range: None,
            pattern: None,
            pluck: PluckOptions::default(),
        }
    }
}

// ---------------------------------------------------------------------------------------
// Clash audit
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClashKind {
    /// Voiced chord pitch exactly `1` semitone from the melody note.
    MinorSecond,
    /// Voiced chord pitch exactly `13` semitones from the melody note.
    FlatNinth,
    /// Voiced chord pitch exactly `11` semitones from the melody note (soft).
    MajorSeventh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClashSeverity {
    /// Rejects the voicing.
    Hard,
    /// Penalized but kept.
    Soft,
    /// Explicit passing tone: reported only.
    AllowedPassing,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClashFinding {
    pub melody_pitch: u8,
    pub melody_onset_beats: f64,
    pub voicing_pitch: u8,
    pub semitones: u8,
    pub kind: ClashKind,
    pub severity: ClashSeverity,
    pub description: String,
}

fn overlaps(n: &MelodyNote, start: f64, end: f64) -> bool {
    n.onset_beats < end - EPS && n.end() > start + EPS
}

/// Audit a voicing against every melody note sounding during `[window_start, window_end)`.
///
/// Semitone (`1`) and flat-ninth (`13`) distances to a `Strong` note are `Hard`; to a `Weak`
/// note `Soft`; to a `Passing` note `AllowedPassing`. A major seventh (`11`) against a strong
/// note is `Soft`.
pub fn audit_melody_clashes(
    voicing: &[u8],
    melody: &[MelodyNote],
    window_start: f64,
    window_end: f64,
) -> Vec<ClashFinding> {
    let mut out = Vec::new();
    for n in melody.iter().filter(|n| overlaps(n, window_start, window_end)) {
        let w = n.weight();
        for &p in voicing {
            let d = (p as i16 - n.midi_pitch as i16).unsigned_abs() as u8;
            let (kind, severity) = match (d, w) {
                (1, MelodyWeight::Strong) => (ClashKind::MinorSecond, ClashSeverity::Hard),
                (13, MelodyWeight::Strong) => (ClashKind::FlatNinth, ClashSeverity::Hard),
                (1, MelodyWeight::Weak) => (ClashKind::MinorSecond, ClashSeverity::Soft),
                (13, MelodyWeight::Weak) => (ClashKind::FlatNinth, ClashSeverity::Soft),
                (1, MelodyWeight::Passing) => (ClashKind::MinorSecond, ClashSeverity::AllowedPassing),
                (13, MelodyWeight::Passing) => (ClashKind::FlatNinth, ClashSeverity::AllowedPassing),
                (11, MelodyWeight::Strong) => (ClashKind::MajorSeventh, ClashSeverity::Soft),
                _ => continue,
            };
            out.push(ClashFinding {
                melody_pitch: n.midi_pitch,
                melody_onset_beats: n.onset_beats,
                voicing_pitch: p,
                semitones: d,
                kind,
                severity,
                description: format!(
                    "{} vs melody {} at beat {:.2} ({} semitones, {:?})",
                    midi_name(p),
                    midi_name(n.midi_pitch),
                    n.onset_beats,
                    d,
                    severity
                ),
            });
        }
    }
    out
}

fn soft_penalty(findings: &[ClashFinding]) -> f64 {
    findings
        .iter()
        .map(|f| match (f.severity, f.kind) {
            (ClashSeverity::Soft, ClashKind::MajorSeventh) => 3.0,
            (ClashSeverity::Soft, _) => 6.0,
            _ => 0.0,
        })
        .sum()
}

fn has_hard(findings: &[ClashFinding]) -> bool {
    findings.iter().any(|f| f.severity == ClashSeverity::Hard)
}

// ---------------------------------------------------------------------------------------
// Vocal-pocket scorer
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VocalPocketScore {
    /// `0..=100`, higher is clearer for the lead vocal.
    pub score: f64,
    pub mid_cluster_penalty: f64,
    pub masking_penalty: f64,
    pub register_bonus: f64,
    pub voice_leading_bonus: f64,
    pub has_sub_bass: bool,
    pub has_chest_anchor: bool,
    pub open_upper: bool,
    pub notes: Vec<String>,
}

/// Score how well `voicing` (`[bass, ...upper]`, any order) leaves room for the lead vocal.
///
/// Penalizes close clusters in `C3..=C4`, voices within 3 semitones of an active melody note
/// inside the vocal register (`4..=5` lightly), and rewards a sub bass, a `110–250 Hz` chest
/// anchor and an open upper structure. `previous` (if any) adds a smooth voice-leading bonus.
pub fn score_vocal_pocket_clarity(
    voicing: &[u8],
    vocal_midi_range: Option<(u8, u8)>,
    active_melody: &[u8],
    previous: Option<&[u8]>,
) -> VocalPocketScore {
    let mut v = voicing.to_vec();
    v.sort_unstable();
    if v.is_empty() {
        return VocalPocketScore {
            score: 0.0,
            mid_cluster_penalty: 0.0,
            masking_penalty: 0.0,
            register_bonus: 0.0,
            voice_leading_bonus: 0.0,
            has_sub_bass: false,
            has_chest_anchor: false,
            open_upper: false,
            notes: vec!["empty voicing".into()],
        };
    }
    let (mut lo, mut hi) = vocal_midi_range.unwrap_or_else(default_vocal_midi_range);
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    let mut notes = Vec::new();

    // Dense mid-register cluster.
    let mid: Vec<u8> = v
        .iter()
        .copied()
        .filter(|p| (MID_CLUSTER_ZONE.0..=MID_CLUSTER_ZONE.1).contains(p))
        .collect();
    let close_pairs = mid.windows(2).filter(|w| w[1] - w[0] <= 4).count();
    let mut mid_pen = 14.0 * close_pairs as f64;
    if mid.len() >= 3 {
        mid_pen += 10.0 * (mid.len() as f64 - 2.0);
    }
    if mid_pen > 0.0 {
        notes.push(format!(
            "{} voices in C3..C4 with {} close pair(s) crowd the vocal pocket",
            mid.len(),
            close_pairs
        ));
    }

    // Masking of the active melody.
    let mut mask_pen = 0.0;
    for &p in &v {
        if p < lo || p > hi {
            continue;
        }
        let nearest = active_melody
            .iter()
            .map(|&m| (p as i16 - m as i16).unsigned_abs())
            .min();
        match nearest {
            Some(0) => mask_pen += 3.0,
            Some(1..=3) => {
                mask_pen += 10.0;
                notes.push(format!("{} sits on top of the melody", midi_name(p)));
            }
            Some(4..=5) => mask_pen += 3.0,
            _ => {}
        }
    }

    // Register rewards.
    let lowest = v[0];
    let has_sub_bass = lowest <= SUB_BASS_CEILING;
    let chest: Vec<u8> = v
        .iter()
        .copied()
        .skip(1)
        .filter(|p| (CHEST_ANCHOR_RANGE.0..=CHEST_ANCHOR_RANGE.1).contains(p))
        .collect();
    let has_chest_anchor = !chest.is_empty() && has_sub_bass;
    let uppers: Vec<u8> = v.iter().copied().filter(|&p| p >= UPPER_FLOOR).collect();
    let below_upper_top = v.iter().copied().filter(|&p| p < UPPER_FLOOR).max();
    let open_upper = uppers.len() >= 2
        && below_upper_top
            .map(|b| uppers[0] as i16 - b as i16 >= 9)
            .unwrap_or(true);
    let mut bonus = 0.0;
    if has_sub_bass {
        bonus += 6.0;
    }
    if has_chest_anchor {
        bonus += 8.0;
    }
    if open_upper {
        bonus += 10.0;
    }
    if v.len() <= 6 {
        bonus += 4.0;
    }

    // Smooth contrapuntal motion above the bass.
    let mut vl_bonus = 0.0;
    if let Some(prev) = previous {
        let d = mean_voice_motion(prev, &v);
        vl_bonus = (8.0 - 2.0 * d).max(0.0);
    }

    let score = (70.0 - mid_pen - mask_pen + bonus + vl_bonus).clamp(0.0, 100.0);
    VocalPocketScore {
        score,
        mid_cluster_penalty: mid_pen,
        masking_penalty: mask_pen,
        register_bonus: bonus,
        voice_leading_bonus: vl_bonus,
        has_sub_bass,
        has_chest_anchor,
        open_upper,
        notes,
    }
}

/// Mean nearest-voice distance (semitones) from each non-bass voice of `next` to `prev`.
fn mean_voice_motion(prev: &[u8], next: &[u8]) -> f64 {
    let mut p = prev.to_vec();
    p.sort_unstable();
    let mut n = next.to_vec();
    n.sort_unstable();
    let pu: Vec<u8> = p.into_iter().skip(1).collect();
    let nu: Vec<u8> = n.into_iter().skip(1).collect();
    if pu.is_empty() || nu.is_empty() {
        return 0.0;
    }
    let total: f64 = nu
        .iter()
        .map(|&x| {
            pu.iter()
                .map(|&y| (x as i16 - y as i16).unsigned_abs() as f64)
                .fold(f64::MAX, f64::min)
        })
        .sum();
    total / nu.len() as f64
}

// ---------------------------------------------------------------------------------------
// Candidate templates
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateFamily {
    TonicMinor,
    SixthDimTonic,
    PassingDiminished,
    BorrowedSixthDim,
    RelativeMajor,
    Subdominant,
    Dominant,
    PhrygianTurnaround,
    ExtendedDominant,
    MajorTonic,
    /// Last-resort bass + fifth anchor.
    OpenFifthAnchor,
}

#[derive(Debug, Clone)]
struct Template {
    label: String,
    family: CandidateFamily,
    root_pc: u8,
    pcs: Vec<u8>,
    forced_bass_pc: Option<u8>,
}

fn tpl(
    tonic: u8,
    label: &str,
    family: CandidateFamily,
    root: u8,
    offs: &[u8],
    forced_bass: Option<u8>,
) -> Template {
    Template {
        label: label.into(),
        family,
        root_pc: (tonic + root) % 12,
        pcs: offs.iter().map(|o| (tonic + o) % 12).collect(),
        forced_bass_pc: forced_bass.map(|b| (tonic + b) % 12),
    }
}

fn guess_root(pcs: &[u8]) -> u8 {
    *pcs.iter()
        .max_by_key(|&&r| {
            pcs.iter()
                .filter(|&&o| matches!((o + 12 - r) % 12, 3 | 4 | 7 | 10 | 11))
                .count()
        })
        .unwrap_or(&0)
}

fn has_internal_semitone(pcs: &[u8]) -> bool {
    for (i, &a) in pcs.iter().enumerate() {
        for &b in &pcs[i + 1..] {
            if (a + 12 - b) % 12 == 1 || (b + 12 - a) % 12 == 1 {
                return true;
            }
        }
    }
    false
}

/// All sets reachable from `bases` by moving one or two voices one scale step inside `scale`.
fn scale_borrows(
    tonic: u8,
    scale: &[u8; 8],
    bases: &[[u8; 4]; 2],
    existing: &mut Vec<Vec<u8>>,
) -> Vec<Template> {
    let mut out = Vec::new();
    for base in bases {
        for k in 1..=2usize {
            for mask in 0u8..16 {
                if mask.count_ones() as usize != k {
                    continue;
                }
                for dir in [1i32, -1] {
                    let mut next: Vec<u8> = Vec::new();
                    let mut ok = true;
                    for (i, &off) in base.iter().enumerate() {
                        if mask & (1 << i) == 0 {
                            next.push(off);
                            continue;
                        }
                        match scale.iter().position(|&s| s == off) {
                            Some(pos) => {
                                let np = (pos as i32 + dir).rem_euclid(8) as usize;
                                next.push(scale[np]);
                            }
                            None => ok = false,
                        }
                    }
                    if !ok {
                        continue;
                    }
                    let mut key = next.clone();
                    key.sort_unstable();
                    key.dedup();
                    if key.len() != 4
                        || has_internal_semitone(&key)
                        || existing.contains(&key)
                    {
                        continue;
                    }
                    existing.push(key.clone());
                    let abs: Vec<u8> = next.iter().map(|o| (tonic + o) % 12).collect();
                    let root = guess_root(&abs);
                    out.push(Template {
                        label: format!(
                            "6th-dim borrow x{k} [{}]",
                            abs.iter().map(|&p| pc_name(p)).collect::<Vec<_>>().join(" ")
                        ),
                        family: CandidateFamily::BorrowedSixthDim,
                        root_pc: root,
                        pcs: abs,
                        forced_bass_pc: None,
                    });
                }
            }
        }
    }
    out
}

fn build_templates(tonic: u8, mood: NocturnalMood) -> Vec<Template> {
    use CandidateFamily as F;
    let mut t = Vec::new();
    let mut seen: Vec<Vec<u8>> = Vec::new();
    let mut push = |t: &mut Vec<Template>, tp: Template| {
        let mut key: Vec<u8> = tp.pcs.iter().map(|p| (p + 12 - tonic) % 12).collect();
        key.sort_unstable();
        seen.push(key);
        t.push(tp);
    };

    if mood == NocturnalMood::Major {
        for tp in [
            tpl(tonic, "I", F::MajorTonic, 0, &[0, 4, 7], None),
            tpl(tonic, "I6", F::MajorTonic, 0, &[0, 4, 7, 9], None),
            tpl(tonic, "Imaj7", F::MajorTonic, 0, &[0, 4, 7, 11], None),
            tpl(tonic, "ii7", F::Subdominant, 2, &[2, 5, 9, 0], None),
            tpl(tonic, "IV", F::Subdominant, 5, &[5, 9, 0], None),
            tpl(tonic, "V7", F::Dominant, 7, &[7, 11, 2, 5], None),
            tpl(tonic, "vi7", F::RelativeMajor, 9, &[9, 0, 4, 7], None),
            tpl(tonic, "vii°7", F::PassingDiminished, 11, &[11, 2, 5, 8], None),
        ] {
            push(&mut t, tp);
        }
        let scale = [0u8, 2, 4, 5, 7, 8, 9, 11];
        let extra = scale_borrows(tonic, &scale, &[[0, 4, 7, 9], [11, 2, 5, 8]], &mut seen);
        t.extend(extra);
        return t;
    }

    for tp in [
        tpl(tonic, "i", F::TonicMinor, 0, &[0, 3, 7], None),
        tpl(tonic, "i6", F::SixthDimTonic, 0, &[0, 3, 7, 9], None),
        tpl(tonic, "i7", F::TonicMinor, 0, &[0, 3, 7, 10], None),
        tpl(tonic, "i(add9)", F::TonicMinor, 0, &[0, 2, 3, 7], None),
        tpl(tonic, "ii°", F::PassingDiminished, 2, &[2, 5, 8], None),
        tpl(tonic, "iiø7", F::PassingDiminished, 2, &[2, 5, 8, 0], None),
        tpl(tonic, "III", F::RelativeMajor, 3, &[3, 7, 10], None),
        tpl(tonic, "IIImaj7", F::RelativeMajor, 3, &[3, 7, 10, 2], None),
        tpl(tonic, "iv", F::Subdominant, 5, &[5, 8, 0], None),
        tpl(tonic, "iv6", F::Subdominant, 5, &[5, 8, 0, 2], None),
        tpl(tonic, "v", F::Dominant, 7, &[7, 10, 2], None),
        tpl(tonic, "bVI", F::Subdominant, 8, &[8, 0, 3], None),
        tpl(tonic, "bVImaj7", F::Subdominant, 8, &[8, 0, 3, 7], None),
        tpl(tonic, "bVII", F::Dominant, 10, &[10, 2, 5], None),
        tpl(tonic, "vii°7", F::PassingDiminished, 11, &[11, 2, 5, 8], None),
        // Phrygian turnaround: bII over a dominant bass.
        tpl(tonic, "bII/V", F::PhrygianTurnaround, 1, &[1, 5, 8], Some(7)),
        tpl(tonic, "bII7/V", F::PhrygianTurnaround, 1, &[1, 5, 8, 11], Some(7)),
        // Extended dominant: upper-structure triads and a diminished7 (V7b9) over V.
        tpl(tonic, "V7b9 (vii°7/V)", F::ExtendedDominant, 7, &[11, 2, 5, 8], Some(7)),
        tpl(tonic, "II/V (V9#11 UST)", F::ExtendedDominant, 9, &[9, 1, 4], Some(7)),
        tpl(tonic, "bVI/V (V7#9b13 UST)", F::ExtendedDominant, 8, &[8, 0, 3], Some(7)),
        tpl(tonic, "iii/V (V9 UST)", F::ExtendedDominant, 11, &[11, 2, 6], Some(7)),
    ] {
        push(&mut t, tp);
    }
    let scale = [0u8, 2, 3, 5, 7, 8, 9, 11];
    let extra = scale_borrows(tonic, &scale, &[[0, 3, 7, 9], [11, 2, 5, 8]], &mut seen);
    t.extend(extra);
    t
}

fn mood_color(mood: NocturnalMood, tp: &Template, tonic: u8) -> f64 {
    use CandidateFamily as F;
    let rel: Vec<u8> = tp.pcs.iter().map(|p| (p + 12 - tonic) % 12).collect();
    let major_glare =
        tp.root_pc == tonic && rel.contains(&4) && rel.contains(&0) && mood != NocturnalMood::Major;
    let mut c = 0.0;
    if major_glare {
        c -= 30.0;
    } else if rel.contains(&4) && !matches!(tp.family, F::Dominant | F::ExtendedDominant) && mood != NocturnalMood::Major {
        c -= 8.0;
    }
    match mood {
        NocturnalMood::NocturnalMinor => {
            if matches!(tp.family, F::TonicMinor | F::SixthDimTonic) {
                c += 6.0;
            }
            if rel.contains(&8) || rel.contains(&1) {
                c += 3.0;
            }
            if tp.family == F::PhrygianTurnaround {
                c += 4.0;
            }
        }
        NocturnalMood::MinorSixthDim => {
            if matches!(
                tp.family,
                F::SixthDimTonic | F::BorrowedSixthDim | F::PassingDiminished
            ) {
                c += 10.0;
            }
        }
        NocturnalMood::PhrygianTurnaround => {
            if tp.family == F::PhrygianTurnaround {
                c += 14.0;
            }
            if rel.contains(&1) {
                c += 4.0;
            }
        }
        NocturnalMood::ExtendedDominant => {
            if tp.family == F::ExtendedDominant {
                c += 12.0;
            }
        }
        NocturnalMood::Major => {
            if tp.family == F::MajorTonic {
                c += 10.0;
            }
        }
    }
    if tp.family == F::OpenFifthAnchor {
        c -= 15.0;
    }
    c
}

// ---------------------------------------------------------------------------------------
// Voicing construction
// ---------------------------------------------------------------------------------------

fn pitch_at_or_above(pc: u8, floor: i16) -> u8 {
    let mut p = floor + ((pc as i16 - floor).rem_euclid(12));
    while p > 127 {
        p -= 12;
    }
    p as u8
}

/// Enumerate `[sub bass, chest anchor, open upper...]` voicings of `pcs` over the bass.
fn candidate_voicings(pcs: &[u8], bass_pc: u8, fixed_bass: Option<u8>) -> Vec<Vec<u8>> {
    let bass = fixed_bass.unwrap_or_else(|| pitch_at_or_above(bass_pc, 34));
    let chest_choices: Vec<u8> = {
        let non_bass: Vec<u8> = pcs.iter().copied().filter(|&p| p != bass_pc).collect();
        if non_bass.is_empty() {
            pcs.to_vec()
        } else {
            non_bass
        }
    };
    let mut out: Vec<Vec<u8>> = Vec::new();
    for &chest_pc in &chest_choices {
        let floor = CHEST_ANCHOR_RANGE.0.max(bass.saturating_add(7)) as i16;
        let c0 = pitch_at_or_above(chest_pc, floor);
        for chest in [c0, c0.saturating_add(12)] {
            if chest > 62 {
                continue;
            }
            let mut uppers_pcs: Vec<u8> = pcs.iter().copied().filter(|&p| p != chest_pc).collect();
            if uppers_pcs.is_empty() {
                uppers_pcs.push(chest_pc);
            }
            for base in [72i16, 74, 77, 79, 81] {
                let mut ups: Vec<u8> = uppers_pcs
                    .iter()
                    .map(|&p| pitch_at_or_above(p, base))
                    .collect();
                ups.sort_unstable();
                for open in [false, true] {
                    let mut u = ups.clone();
                    if open && u.len() >= 3 {
                        let mid = u.remove(1);
                        u.push(mid.saturating_add(12).min(127));
                        u.sort_unstable();
                    } else if open {
                        continue;
                    }
                    if u.iter().any(|&p| p > 108) {
                        continue;
                    }
                    let mut v = vec![bass, chest];
                    v.extend(u);
                    if !out.contains(&v) {
                        out.push(v);
                    }
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------
// Report types
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CandidateReport {
    pub label: String,
    pub family: CandidateFamily,
    pub root_pc: u8,
    pub chord_pitch_classes: Vec<String>,
    /// `[bass, chest, ...upper]` MIDI pitches.
    pub voicing: Vec<u8>,
    pub bass_is_fixed: bool,
    pub score: f64,
    pub mood_color: f64,
    pub pocket: VocalPocketScore,
    pub clash_findings: Vec<ClashFinding>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RejectedCandidate {
    pub label: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowReport {
    pub start_beats: f64,
    pub duration_beats: f64,
    pub fixed_bass_pitch: Option<u8>,
    pub active_melody_pitches: Vec<u8>,
    /// `None` when every candidate hard-clashed (reported, never silently accepted).
    pub selected: Option<CandidateReport>,
    pub alternatives: Vec<CandidateReport>,
    pub rejected_count: usize,
    pub rejected_sample: Vec<RejectedCandidate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NocturnalReharmReport {
    pub tonic: String,
    pub mood: NocturnalMood,
    pub windows: Vec<WindowReport>,
    pub unresolved_windows: usize,
    /// Hard clashes in the selected voicings (always `0`).
    pub hard_clash_count: usize,
    pub bass_constraints_satisfied: bool,
    pub mean_pocket_clarity: f64,
    pub chord_chart: String,
    /// Present when a pattern was requested.
    pub pluck_events: Vec<PluckEvent>,
}

// ---------------------------------------------------------------------------------------
// Planner
// ---------------------------------------------------------------------------------------

fn build_windows(req: &NocturnalReharmRequest) -> Result<Vec<HarmonicWindow>, BarryError> {
    let bad = |m: String| BarryError::HarmonizationFailed(m);
    if let Some(ws) = &req.windows {
        if ws.is_empty() {
            return Err(bad("`windows` must not be empty".into()));
        }
        for w in ws {
            if !(w.duration_beats > 0.0) || !(w.start_beats >= 0.0) {
                return Err(bad("every window needs start >= 0 and duration > 0".into()));
            }
        }
        return Ok(ws.clone());
    }
    if !(req.window_beats > 0.0) {
        return Err(bad("`window_beats` must be > 0".into()));
    }
    let melody_end = req.melody.iter().map(|n| n.end()).fold(0.0, f64::max);
    let total = req.total_beats.unwrap_or(melody_end);
    if !(total > 0.0) {
        return Err(bad("nothing to harmonize: empty melody and no `total_beats`".into()));
    }
    let count = ((total - EPS) / req.window_beats).ceil().max(1.0) as usize;
    Ok((0..count)
        .map(|i| HarmonicWindow {
            start_beats: i as f64 * req.window_beats,
            duration_beats: req.window_beats,
            bass_pitch: None,
        })
        .collect())
}

fn bass_for_window(w: &HarmonicWindow, bass: &[BassNote]) -> Option<u8> {
    if w.bass_pitch.is_some() {
        return w.bass_pitch;
    }
    let mut sorted: Vec<&BassNote> = bass.iter().collect();
    sorted.sort_by(|a, b| a.onset_beats.total_cmp(&b.onset_beats));
    sorted
        .iter()
        .rev()
        .find(|b| b.onset_beats <= w.start_beats + EPS)
        .or_else(|| {
            sorted
                .iter()
                .find(|b| b.onset_beats < w.start_beats + w.duration_beats - EPS)
        })
        .map(|b| b.midi_pitch)
}

struct Cand {
    report: CandidateReport,
}

fn transition_bonus(prev: &[u8], next: &[u8]) -> f64 {
    let motion = mean_voice_motion(prev, next);
    let bass_leap = (prev[0] as i16 - next[0] as i16).unsigned_abs() as f64;
    -(1.5 * motion).min(12.0) - (0.3 * bass_leap).min(3.0)
}

/// Generate melody-safe nocturnal / triadic-over-bass reharmonizations and (optionally)
/// realize them as syncopated plucks. This is the single entry point shared by the CLI and MCP.
pub fn nocturnal_reharm(req: &NocturnalReharmRequest) -> Result<NocturnalReharmReport, BarryError> {
    let tonic = parse_tonic(&req.tonic)?;
    for n in &req.melody {
        if n.midi_pitch > 127 || !(n.duration_beats > 0.0) || !(n.onset_beats >= 0.0) {
            return Err(BarryError::HarmonizationFailed(format!(
                "invalid melody note (onset {}, duration {}, pitch {})",
                n.onset_beats, n.duration_beats, n.midi_pitch
            )));
        }
    }
    let windows = build_windows(req)?;
    let templates = build_templates(tonic, req.mood);
    let vocal = req.vocal_midi_range;

    // 1. Candidates per window.
    let mut layers: Vec<Vec<Cand>> = Vec::new();
    let mut shells: Vec<WindowReport> = Vec::new();
    for w in &windows {
        let end = w.start_beats + w.duration_beats;
        let fixed = bass_for_window(w, &req.bass);
        let active: Vec<u8> = req
            .melody
            .iter()
            .filter(|n| overlaps(n, w.start_beats, end) && !n.passing)
            .map(|n| n.midi_pitch)
            .collect();
        let strong: Vec<u8> = req
            .melody
            .iter()
            .filter(|n| overlaps(n, w.start_beats, end) && n.weight() == MelodyWeight::Strong)
            .map(|n| n.midi_pitch)
            .collect();

        let mut all_templates = templates.clone();
        let anchor_pc = fixed.map(|b| b % 12).unwrap_or(tonic);
        all_templates.push(Template {
            label: "open fifth anchor".into(),
            family: CandidateFamily::OpenFifthAnchor,
            root_pc: anchor_pc,
            pcs: vec![anchor_pc, (anchor_pc + 7) % 12],
            forced_bass_pc: None,
        });

        let mut cands: Vec<Cand> = Vec::new();
        let mut rejected: Vec<RejectedCandidate> = Vec::new();
        for tp in &all_templates {
            let bass_pc = match fixed {
                Some(b) => b % 12,
                None => tp.forced_bass_pc.unwrap_or(tp.root_pc),
            };
            let mut best: Option<(f64, CandidateReport)> = None;
            let mut first_reject: Option<String> = None;
            for v in candidate_voicings(&tp.pcs, bass_pc, fixed) {
                let findings = audit_melody_clashes(&v, &req.melody, w.start_beats, end);
                if has_hard(&findings) {
                    if first_reject.is_none() {
                        first_reject = findings
                            .iter()
                            .find(|f| f.severity == ClashSeverity::Hard)
                            .map(|f| f.description.clone());
                    }
                    continue;
                }
                let pocket = score_vocal_pocket_clarity(&v, vocal, &active, None);
                let color = mood_color(req.mood, tp, tonic);
                let tone_fit = if strong.is_empty() {
                    0.0
                } else {
                    8.0 * strong
                        .iter()
                        .filter(|&&m| tp.pcs.contains(&(m % 12)))
                        .count() as f64
                        / strong.len() as f64
                };
                let score = color + tone_fit + 0.25 * pocket.score - soft_penalty(&findings);
                let slash = if bass_pc != tp.root_pc {
                    format!("{}/{}", tp.label, pc_name(bass_pc))
                } else {
                    tp.label.clone()
                };
                let rep = CandidateReport {
                    label: slash,
                    family: tp.family,
                    root_pc: tp.root_pc,
                    chord_pitch_classes: tp.pcs.iter().map(|&p| pc_name(p).to_string()).collect(),
                    voicing: v,
                    bass_is_fixed: fixed.is_some(),
                    score,
                    mood_color: color,
                    pocket,
                    clash_findings: findings,
                };
                if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                    best = Some((score, rep));
                }
            }
            match best {
                Some((_, rep)) => cands.push(Cand { report: rep }),
                None => rejected.push(RejectedCandidate {
                    label: tp.label.clone(),
                    reason: first_reject.unwrap_or_else(|| "no voicing available".into()),
                }),
            }
        }
        cands.sort_by(|a, b| {
            b.report
                .score
                .total_cmp(&a.report.score)
                .then_with(|| a.report.label.cmp(&b.report.label))
        });
        cands.truncate(10);
        shells.push(WindowReport {
            start_beats: w.start_beats,
            duration_beats: w.duration_beats,
            fixed_bass_pitch: fixed,
            active_melody_pitches: active,
            selected: None,
            alternatives: Vec::new(),
            rejected_count: rejected.len(),
            rejected_sample: rejected.into_iter().take(5).collect(),
        });
        layers.push(cands);
    }

    // 2. Viterbi over smooth voice-leading.
    let n = layers.len();
    let mut dp: Vec<Vec<f64>> = vec![Vec::new(); n];
    let mut bp: Vec<Vec<usize>> = vec![Vec::new(); n];
    for w in 0..n {
        if layers[w].is_empty() {
            continue;
        }
        let prev = if w > 0 && !layers[w - 1].is_empty() {
            Some(w - 1)
        } else {
            None
        };
        for i in 0..layers[w].len() {
            let s = layers[w][i].report.score;
            match prev {
                None => {
                    dp[w].push(s);
                    bp[w].push(0);
                }
                Some(p) => {
                    let mut best = (f64::MIN, 0usize);
                    for j in 0..layers[p].len() {
                        let t = dp[p][j]
                            + transition_bonus(
                                &layers[p][j].report.voicing,
                                &layers[w][i].report.voicing,
                            );
                        if t > best.0 {
                            best = (t, j);
                        }
                    }
                    dp[w].push(s + best.0);
                    bp[w].push(best.1);
                }
            }
        }
    }
    let mut chosen: Vec<Option<usize>> = vec![None; n];
    for w in (0..n).rev() {
        if layers[w].is_empty() {
            continue;
        }
        if w + 1 < n && chosen[w + 1].is_some() {
            chosen[w] = Some(bp[w + 1][chosen[w + 1].unwrap()]);
        } else {
            let mut bi = 0usize;
            for i in 0..dp[w].len() {
                if dp[w][i] > dp[w][bi] {
                    bi = i;
                }
            }
            chosen[w] = Some(bi);
        }
    }

    // 3. Assemble.
    let mut selected_voicings: Vec<(f64, f64, Vec<u8>)> = Vec::new();
    let mut hard = 0usize;
    let mut bass_ok = true;
    let mut pocket_sum = 0.0;
    let mut unresolved = 0usize;
    let mut chart: Vec<String> = Vec::new();
    for (w, shell) in shells.iter_mut().enumerate() {
        let layer = std::mem::take(&mut layers[w]);
        match chosen[w] {
            None => {
                unresolved += 1;
                chart.push("(unresolved)".into());
            }
            Some(ci) => {
                let reports: Vec<CandidateReport> = layer.into_iter().map(|c| c.report).collect();
                let sel = reports[ci].clone();
                hard += sel
                    .clash_findings
                    .iter()
                    .filter(|f| f.severity == ClashSeverity::Hard)
                    .count();
                if let Some(b) = shell.fixed_bass_pitch {
                    bass_ok &= sel.voicing[0] == b;
                }
                pocket_sum += sel.pocket.score;
                chart.push(sel.label.clone());
                selected_voicings.push((
                    shell.start_beats,
                    shell.duration_beats,
                    sel.voicing.clone(),
                ));
                shell.alternatives = reports
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != ci)
                    .take(3)
                    .map(|(_, r)| r.clone())
                    .collect();
                shell.selected = Some(sel);
            }
        }
    }
    let resolved = n - unresolved;
    let voiced: Vec<VoicedWindow> = selected_voicings
        .into_iter()
        .map(|(s, d, v)| VoicedWindow {
            start_beats: s,
            duration_beats: d,
            voicing: v,
        })
        .collect();
    let pluck_events = match req.pattern {
        Some(p) => realize_pluck_pattern(&voiced, p, &req.pluck),
        None => Vec::new(),
    };
    Ok(NocturnalReharmReport {
        tonic: pc_name(tonic).to_string(),
        mood: req.mood,
        windows: shells,
        unresolved_windows: unresolved,
        hard_clash_count: hard,
        bass_constraints_satisfied: bass_ok,
        mean_pocket_clarity: if resolved > 0 {
            pocket_sum / resolved as f64
        } else {
            0.0
        },
        chord_chart: chart.join(" | "),
        pluck_events,
    })
}

// ---------------------------------------------------------------------------------------
// Pluck realizer
// ---------------------------------------------------------------------------------------

/// A voiced chord occupying `[start_beats, start_beats + duration_beats)`; `voicing[0]` is the bass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoicedWindow {
    pub start_beats: f64,
    pub duration_beats: f64,
    pub voicing: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluckRole {
    /// Full-voicing stab at a phrase start.
    Anchor,
    /// Low (bass + chest) stab of a two-step bar.
    Stab,
    /// Single upper-voice arpeggio pluck.
    Arp,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluckEvent {
    pub onset_beats: f64,
    pub duration_beats: f64,
    pub midi_pitch: u8,
    pub velocity: u8,
    pub role: PluckRole,
}

fn r4(x: f64) -> f64 {
    (x * 10000.0).round() / 10000.0
}

fn is_phrase_start(t: f64, opts: &PluckOptions) -> bool {
    if !opts.phrase_anchor {
        return false;
    }
    match opts.phrase_length_beats {
        Some(l) if l > 0.0 => {
            let q = t / l;
            (q - q.round()).abs() < 1e-6
        }
        _ => t.abs() < 1e-6,
    }
}

/// Convert voiced windows into syncopated pluck events.
///
/// `EeAndAhOffbeat`: for every whole beat `b` inside a window, hits at `b+0.25`, `b+0.50`,
/// `b+0.75` cycling upward through the non-bass voices. The downbeat is silent except for a
/// full-voicing anchor at a phrase start (`beat 0.0` by default).
/// `TwoStepPluck`: `+0.0, +1.5, +3.0` per 4-beat bar, `+0.0, +1.25` per 2-beat half-bar,
/// with a low bass+chest stab on `+0.0` and upper arp plucks after it.
pub fn realize_pluck_pattern(
    windows: &[VoicedWindow],
    pattern: PluckPattern,
    opts: &PluckOptions,
) -> Vec<PluckEvent> {
    let gate = if opts.gate_beats > 0.0 { opts.gate_beats } else { 0.2 };
    let mut ev: Vec<PluckEvent> = Vec::new();
    for w in windows {
        if w.voicing.is_empty() || !(w.duration_beats > 0.0) {
            continue;
        }
        let mut voices = w.voicing.clone();
        voices.sort_unstable();
        let bass = voices[0];
        let tones: Vec<u8> = if voices.len() > 1 {
            voices[1..].to_vec()
        } else {
            voices.clone()
        };
        let end = w.start_beats + w.duration_beats;
        match pattern {
            PluckPattern::EeAndAhOffbeat => {
                if is_phrase_start(w.start_beats, opts) {
                    let dur = gate.min(w.duration_beats);
                    for (i, &p) in voices.iter().enumerate() {
                        ev.push(PluckEvent {
                            onset_beats: r4(w.start_beats),
                            duration_beats: r4(dur),
                            midi_pitch: p,
                            velocity: if i == 0 { 104 } else { 96 },
                            role: PluckRole::Anchor,
                        });
                    }
                }
                let mut k = 0usize;
                let beats = w.duration_beats.floor() as usize + 1;
                for b in 0..beats {
                    for (j, sub) in [0.25, 0.5, 0.75].iter().enumerate() {
                        let t = w.start_beats + b as f64 + sub;
                        if t >= end - EPS {
                            continue;
                        }
                        ev.push(PluckEvent {
                            onset_beats: r4(t),
                            duration_beats: r4(gate.min(end - t)),
                            midi_pitch: tones[k % tones.len()],
                            velocity: [82u8, 74, 68][j],
                            role: PluckRole::Arp,
                        });
                        k += 1;
                    }
                }
            }
            PluckPattern::TwoStepPluck => {
                let mut pos = w.start_beats;
                let mut arp = 0usize;
                let uppers: Vec<u8> = tones.iter().copied().filter(|&p| p >= UPPER_FLOOR).collect();
                let arp_tones = if uppers.is_empty() { tones.clone() } else { uppers };
                while pos < end - EPS {
                    let remaining = end - pos;
                    let (offsets, span): (&[f64], f64) = if remaining >= 4.0 - EPS {
                        (&[0.0, 1.5, 3.0], 4.0)
                    } else if remaining >= 2.0 - EPS {
                        (&[0.0, 1.25], 2.0)
                    } else {
                        (&[0.0], remaining)
                    };
                    for (idx, off) in offsets.iter().enumerate() {
                        let t = pos + off;
                        if t >= end - EPS {
                            continue;
                        }
                        if idx == 0 {
                            let chest = tones.iter().copied().find(|&p| p != bass);
                            let mut stab = vec![bass];
                            if let Some(c) = chest {
                                stab.push(c);
                            }
                            for p in stab {
                                ev.push(PluckEvent {
                                    onset_beats: r4(t),
                                    duration_beats: r4(0.5f64.min(end - t)),
                                    midi_pitch: p,
                                    velocity: 100,
                                    role: PluckRole::Stab,
                                });
                            }
                        } else {
                            ev.push(PluckEvent {
                                onset_beats: r4(t),
                                duration_beats: r4(gate.min(end - t)),
                                midi_pitch: arp_tones[arp % arp_tones.len()],
                                velocity: 86,
                                role: PluckRole::Arp,
                            });
                            arp += 1;
                        }
                    }
                    pos += span;
                }
            }
        }
    }
    ev.sort_by(|a, b| {
        a.onset_beats
            .total_cmp(&b.onset_beats)
            .then(a.midi_pitch.cmp(&b.midi_pitch))
    });
    ev
}

// ---------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn voiced(start: f64, dur: f64, v: &[u8]) -> VoicedWindow {
        VoicedWindow {
            start_beats: start,
            duration_beats: dur,
            voicing: v.to_vec(),
        }
    }

    #[test]
    fn default_vocal_range_matches_300_to_2500_hz() {
        let (lo, hi) = default_vocal_midi_range();
        assert_eq!((lo, hi), (62, 99));
    }

    #[test]
    fn clash_audit_flags_semitone_and_flat_ninth_only_for_strong_notes() {
        let strong = [MelodyNote::new(0.0, 2.0, 67)];
        let f = audit_melody_clashes(&[66, 54, 80], &strong, 0.0, 4.0);
        assert!(f
            .iter()
            .any(|c| c.kind == ClashKind::MinorSecond && c.severity == ClashSeverity::Hard));
        assert!(f
            .iter()
            .any(|c| c.kind == ClashKind::FlatNinth && c.severity == ClashSeverity::Hard));
        assert!(f.iter().any(|c| c.kind == ClashKind::FlatNinth));

        let passing = [MelodyNote::passing(0.5, 0.25, 67)];
        let f = audit_melody_clashes(&[66], &passing, 0.0, 4.0);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].severity, ClashSeverity::AllowedPassing);

        let weak = [MelodyNote::new(0.5, 0.25, 67)];
        let f = audit_melody_clashes(&[66], &weak, 0.0, 4.0);
        assert_eq!(f[0].severity, ClashSeverity::Soft);

        // Notes outside the window are ignored.
        assert!(audit_melody_clashes(&[66], &strong, 4.0, 8.0).is_empty());
    }

    #[test]
    fn open_nocturnal_voicing_outranks_muddy_mid_cluster() {
        let melody = [67u8];
        let open = score_vocal_pocket_clarity(&[38, 50, 72, 79, 84], None, &melody, None);
        let muddy = score_vocal_pocket_clarity(&[48, 52, 55, 59, 62], None, &melody, None);
        assert!(open.has_sub_bass && open.has_chest_anchor && open.open_upper);
        assert!(muddy.mid_cluster_penalty > 0.0);
        assert!(
            open.score > muddy.score + 40.0,
            "open {} vs muddy {}",
            open.score,
            muddy.score
        );
    }

    #[test]
    fn smooth_voice_leading_earns_bonus() {
        let prev = [38u8, 50, 72, 79, 84];
        let near = score_vocal_pocket_clarity(&[38, 50, 72, 77, 84], None, &[], Some(&prev));
        let far = score_vocal_pocket_clarity(&[38, 50, 96, 101, 105], None, &[], Some(&prev));
        assert!(near.voice_leading_bonus > far.voice_leading_bonus);
    }

    #[test]
    fn ee_and_ah_keeps_downbeats_silent_except_phrase_start() {
        let ws = [
            voiced(0.0, 4.0, &[38, 50, 72, 79, 84]),
            voiced(4.0, 4.0, &[40, 52, 71, 76, 83]),
        ];
        let ev = realize_pluck_pattern(&ws, PluckPattern::EeAndAhOffbeat, &PluckOptions::default());
        assert!(!ev.is_empty());
        for e in &ev {
            let frac = e.onset_beats - e.onset_beats.floor();
            if frac.abs() < 1e-9 {
                assert_eq!(e.onset_beats, 0.0, "downbeat only at phrase beat 0: {e:?}");
                assert_eq!(e.role, PluckRole::Anchor);
            } else {
                assert!(
                    [0.25, 0.5, 0.75].iter().any(|x| (frac - x).abs() < 1e-9),
                    "{e:?}"
                );
                assert_eq!(e.role, PluckRole::Arp);
            }
        }
        // 3 hits per beat for 8 beats.
        assert_eq!(ev.iter().filter(|e| e.role == PluckRole::Arp).count(), 24);
        // Without the anchor, beat 0 is silent too.
        let opts = PluckOptions {
            phrase_anchor: false,
            ..PluckOptions::default()
        };
        let ev = realize_pluck_pattern(&ws, PluckPattern::EeAndAhOffbeat, &opts);
        assert!(ev.iter().all(|e| (e.onset_beats.fract()).abs() > 1e-9));
    }

    #[test]
    fn ee_and_ah_repeats_anchor_every_phrase_length() {
        let ws: Vec<VoicedWindow> = (0..4)
            .map(|i| voiced(i as f64 * 4.0, 4.0, &[38, 50, 72, 79]))
            .collect();
        let opts = PluckOptions {
            phrase_length_beats: Some(8.0),
            ..PluckOptions::default()
        };
        let ev = realize_pluck_pattern(&ws, PluckPattern::EeAndAhOffbeat, &opts);
        let anchors: Vec<f64> = ev
            .iter()
            .filter(|e| e.role == PluckRole::Anchor)
            .map(|e| e.onset_beats)
            .collect();
        assert!(anchors.iter().all(|&t| t == 0.0 || t == 8.0));
        assert!(anchors.contains(&8.0));
    }

    #[test]
    fn two_step_hits_land_at_0_1p5_3_and_half_bar_0_1p25() {
        let bar = [voiced(0.0, 4.0, &[38, 50, 72, 79, 84])];
        let ev = realize_pluck_pattern(&bar, PluckPattern::TwoStepPluck, &PluckOptions::default());
        let mut onsets: Vec<f64> = ev.iter().map(|e| e.onset_beats).collect();
        onsets.dedup();
        assert_eq!(onsets, vec![0.0, 1.5, 3.0]);

        let half = [voiced(0.0, 2.0, &[38, 50, 72, 79, 84])];
        let ev = realize_pluck_pattern(&half, PluckPattern::TwoStepPluck, &PluckOptions::default());
        let mut onsets: Vec<f64> = ev.iter().map(|e| e.onset_beats).collect();
        onsets.dedup();
        assert_eq!(onsets, vec![0.0, 1.25]);
        // Downbeat stab is low (bass + chest); plucks are upper voices.
        assert!(ev
            .iter()
            .filter(|e| e.role == PluckRole::Stab)
            .all(|e| e.midi_pitch < UPPER_FLOOR));
        assert!(ev
            .iter()
            .filter(|e| e.role == PluckRole::Arp)
            .all(|e| e.midi_pitch >= UPPER_FLOOR));
    }

    #[test]
    fn tonic_parser_handles_accidentals() {
        assert_eq!(parse_tonic("A").unwrap(), 9);
        assert_eq!(parse_tonic("f#").unwrap(), 6);
        assert_eq!(parse_tonic("Bb").unwrap(), 10);
        assert!(parse_tonic("H").is_err());
    }

    #[test]
    fn invalid_requests_are_errors_not_panics() {
        let r = NocturnalReharmRequest::new(vec![], "A", NocturnalMood::NocturnalMinor);
        assert!(nocturnal_reharm(&r).is_err());
        let r = NocturnalReharmRequest::new(
            vec![MelodyNote::new(0.0, -1.0, 60)],
            "A",
            NocturnalMood::NocturnalMinor,
        );
        assert!(nocturnal_reharm(&r).is_err());
    }
}
