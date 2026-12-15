//! Multi-Voice Barry Harris Frontline & Jazz Ensemble Arranger.
//!
//! Brings authentic polyphonic jazz frontline writing directly into the live soloist & jam engine:
//! 1. **Counterpoint Duet (`CounterpointDuet`)** — Mulligan/Baker & Miles/Trane interactive 2-voice
//!    counterpoint: Voice 2 weaves soft contrary-motion guide-tone long tones underneath Voice 1's
//!    phrases, then steps forward with an inverted/contrary motivic answer during Voice 1's breaths!
//! 2. **2-Horn Barry 6th-Diminished Soli (`TwoHornSoli`)** — Blue Note / Jazz Messengers 2-horn
//!    harmony where every Tonic-6th lead note gets a clean Tonic-6th harmony horn below (3–9 st)
//!    and every Diminished-7th lead note gets a Diminished-7th harmony horn below (zero rubs!).
//! 3. **3-Horn Supersax Shout Soli (`ThreeHornShout`)** — Supersax / Thad Jones 3-voice Barry
//!    6th-Diminished open-triad horn section (`voice_index = 5, 6, 7`) with clean `>= 3` st spacing!
//! 4. **Dual Soloists (`DualSoloists`)** — Two contrasting front-line soloists (`voice_index = 5`
//!    and `voice_index = 6`) trading 4-bar turns with complementary `TasteProfile`s, then uniting
//!    in Barry 2-Horn harmony on the final 4-bar turnaround!

use amadeus_core::{Chord, ChordQuality, Pitch, Rational, SpellingPreference, Timeline};
use serde::{Deserialize, Serialize};

use crate::jam::JamNote;
use crate::sixth_dim::{map_chord_to_scales, SixthDimKind, SixthDimScale};
use crate::soloist::{
    improvise_barry_solo_with_taste, PhraseWindow, SoloStretch, SoloistStyle,
};
use crate::taste::TasteProfile;

/// Multi-voice front-line ensemble arrangement mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum FrontlineMode {
    /// Classic single front-line soloist (`voice_index = 5`).
    #[default]
    SingleSoloist,
    /// Interactive 2-voice jazz counterpoint (`voice_index = 5` & `6`): soft contrary guide-tone
    /// counterlines under phrases + inverted motivic call-and-response inside breathing rests!
    CounterpointDuet,
    /// Classic Blue Note 2-horn Barry Harris 6th-Diminished harmonized soli (`voice_index = 5` & `6`).
    TwoHornSoli,
    /// Supersax / Thad Jones 3-horn Barry 6th-Diminished open-triad shout soli (`voice_index = 5, 6, 7`).
    ThreeHornShout,
    /// Full 5-horn Supersax / George Shearing big-band block soli: Lead Alto (`5`) + 3 inner Barry
    /// 6th-Diminished horns (`6..=8`) + Baritone Sax doubling Lead an octave down (`9`, `-12` st).
    FiveHornSupersax,
    /// Two contrasting front-line soloists trading 4-bar solos (`5` ↔ `6`) + 2-horn harmonized tag!
    DualSoloists,
}

impl FrontlineMode {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "duet" | "counterpoint" | "counterpoint-duet" | "call-response" | "mulligan" => {
                Self::CounterpointDuet
            }
            "2horn" | "2-horn" | "two-horn" | "two-horn-soli" | "soli" | "duo-soli" => {
                Self::TwoHornSoli
            }
            "3horn" | "3-horn" | "three-horn" | "three-horn-shout" | "shout" | "supersax" => {
                Self::ThreeHornShout
            }
            "5horn" | "5-horn" | "five-horn" | "five-horn-supersax" | "supersax-5" | "big-band" => {
                Self::FiveHornSupersax
            }
            "dual" | "dual-soloists" | "battle" | "chase" | "two-soloists" => Self::DualSoloists,
            _ => Self::SingleSoloist,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SingleSoloist => "🎷 Single Frontline",
            Self::CounterpointDuet => "🗣️ Counterpoint Duet (2 Voices)",
            Self::TwoHornSoli => "🎺 2-Horn Barry 6th-Dim Soli",
            Self::ThreeHornShout => "🎷 3-Horn Supersax Shout Soli",
            Self::FiveHornSupersax => "🎷 5-Horn Supersax Block Soli",
            Self::DualSoloists => "🎙️ Dual Soloists (Horn Chase)",
        }
    }

    pub fn short_id(self) -> &'static str {
        match self {
            Self::SingleSoloist => "single",
            Self::CounterpointDuet => "duet",
            Self::TwoHornSoli => "2horn",
            Self::ThreeHornShout => "3horn",
            Self::FiveHornSupersax => "5horn",
            Self::DualSoloists => "dual",
        }
    }

    pub fn is_multi_voice(self) -> bool {
        self != Self::SingleSoloist
    }
}

/// Output of multi-voice front-line arrangement: complete front-line notes (`voice_index = 5..=7`)
/// plus per-beat counter-voice pitches for live keyboard/staff display and descriptive tag!
#[derive(Debug, Clone)]
pub struct FrontlineArrangement {
    pub notes: Vec<JamNote>,
    /// `(beat, pitch)` entries for secondary/counter voices (`voice_index >= 6`) for live UI painting.
    pub counter_voice_events: Vec<(f64, Pitch)>,
    pub ensemble_tag: String,
}

fn pitch_midi(p: Pitch) -> i32 {
    p.semitones() as i32 + 12
}

fn midi_to_pitch(m: i32) -> Pitch {
    Pitch::from_midi(m.clamp(46, 94) as u8, SpellingPreference::Flat)
        .unwrap_or_else(|_| "C4".parse().unwrap())
}

struct EnsembleSpan<'a> {
    onset: f64,
    end: f64,
    chord: &'a Chord,
    scale: SixthDimScale,
}

struct EnsembleProgCache<'a> {
    total_beats: f64,
    spans: Vec<EnsembleSpan<'a>>,
}

impl<'a> EnsembleProgCache<'a> {
    fn new(progression: &'a Timeline<Chord>) -> Self {
        let total_beats = progression.total_duration().to_f64().max(1.0);
        let spans = progression
            .events()
            .iter()
            .map(|ev| EnsembleSpan {
                onset: ev.onset.to_f64(),
                end: ev.end().to_f64(),
                chord: &ev.value,
                scale: primary_barry_scale(&ev.value),
            })
            .collect();
        Self { total_beats, spans }
    }

    fn at_beat(&self, beat: f64) -> Option<&EnsembleSpan<'a>> {
        if self.spans.is_empty() {
            return None;
        }
        let wrapped = if beat.is_finite() {
            beat.rem_euclid(self.total_beats)
        } else {
            0.0
        };
        let idx = self.spans.partition_point(|s| s.onset <= wrapped + 1e-4);
        if idx > 0 && wrapped < self.spans[idx - 1].end - 1e-4 {
            return Some(&self.spans[idx - 1]);
        }
        Some(&self.spans[0])
    }
}

fn primary_barry_scale(chord: &Chord) -> SixthDimScale {
    map_chord_to_scales(chord)
        .into_iter()
        .next()
        .map(|m| m.scale)
        .unwrap_or_else(|| SixthDimScale::new(chord.root, SixthDimKind::Major6Dim))
}

/// Harmonize a single lead horn pitch strictly inside Barry Harris's 6th-Diminished scale:
/// - Lead on Tonic 6th tone -> `count` (`1` or `2`) clean Tonic-6th harmony pitches below (`>= 3` st apart).
/// - Lead on Diminished 7th tone -> `count` clean Diminished-7th harmony pitches below (`>= 3` st apart).
/// - Lead on chromatic/outside passing tone -> clean parallel jazz intervals (`-3/-4`, `-7/-9`) below.
///
/// Guarantees ZERO harsh minor-2nd (`1` st) or major-2nd (`2` st) horn rubs!
pub fn harmonize_barry_horn_below(lead: Pitch, chord: &Chord, count: usize) -> Vec<Pitch> {
    if count == 0 {
        return Vec::new();
    }
    harmonize_barry_horn_with_scale(lead, chord, primary_barry_scale(chord), count)
}

fn harmonize_barry_horn_with_scale(
    lead: Pitch,
    chord: &Chord,
    scale: SixthDimScale,
    count: usize,
) -> Vec<Pitch> {
    if count == 0 {
        return Vec::new();
    }
    let lead_m = pitch_midi(lead);
    let lead_pc = lead_m.rem_euclid(12) as u8;
    let tonic_pcs = scale.tonic_chord().pcset();
    let dim_pcs = scale.diminished_chord().pcset();

    let use_set = if tonic_pcs.contains(lead_pc) {
        Some(tonic_pcs)
    } else if dim_pcs.contains(lead_pc) {
        Some(dim_pcs)
    } else {
        None
    };

    let mut chosen: Vec<i32> = Vec::with_capacity(count);
    let mut upper = lead_m;

    if let Some(pcset) = use_set {
        for _ in 0..count {
            // Search strictly 3..=9 semitones below `upper` for the richest clean Barry 6th-dim horn tone
            // (preferring 3rd/4th = 3–5 st first, then 6th = 6–9 st — pure Supersax / Blue Note voicing!).
            let mut found: Option<i32> = None;
            for delta in 3..=9 {
                let cand = upper - delta;
                if cand < 48 {
                    break;
                }
                let pc = cand.rem_euclid(12) as u8;
                if pcset.contains(pc) && chosen.iter().all(|&x| (x - cand).abs() >= 3) {
                    found = Some(cand);
                    break;
                }
            }
            if let Some(m) = found {
                chosen.push(m);
                upper = m;
            } else {
                // Safe parallel 3rd/4th fallback if near bottom of horn register
                let fb = (upper - 4).max(48);
                if (upper - fb) >= 3 {
                    chosen.push(fb);
                    upper = fb;
                }
            }
        }
    } else {
        // Chromatic passing / outside lead note: lock smooth parallel jazz horn intervals (`-4` or `-3`, then `-4`)
        let is_minor = matches!(
            chord.quality,
            ChordQuality::Minor
                | ChordQuality::Minor7
                | ChordQuality::Minor6
                | ChordQuality::MinorMajor7
                | ChordQuality::HalfDiminished7
        );
        let iv1 = if is_minor { 3 } else { 4 };
        let h1 = (lead_m - iv1).max(48);
        if lead_m - h1 >= 3 {
            chosen.push(h1);
            if count >= 2 {
                let h2 = (h1 - 4).max(46);
                if h1 - h2 >= 3 {
                    chosen.push(h2);
                }
            }
        }
    }

    chosen.into_iter().map(midi_to_pitch).collect()
}

/// Build the 4 harmony horns below `lead` for a true 5-Horn Supersax / Big-Band Block Soli:
/// returns `[alto2, tenor1, tenor2, baritone_sax]` where `baritone_sax == lead - 12` (exact
/// octave double of Lead!) and all 5 simultaneous voices (`[lead, alto2, tenor1, tenor2, bari]`)
/// stay strictly `>= 3` semitones apart (zero `< 3` st rubs, using Drop-2 open spread when needed).
pub fn harmonize_five_horn_supersax(lead: Pitch, chord: &Chord) -> Vec<Pitch> {
    harmonize_five_horn_with_scale(lead, primary_barry_scale(chord))
}

fn harmonize_five_horn_with_scale(lead: Pitch, scale: SixthDimScale) -> Vec<Pitch> {
    let lead_m = pitch_midi(lead);
    let bari_m = (lead_m - 12).max(40);
    let lead_pc = lead_m.rem_euclid(12) as u8;
    let tonic_pcs = scale.tonic_chord().pcset();
    let dim_pcs = scale.diminished_chord().pcset();

    let pcset = if tonic_pcs.contains(lead_pc) {
        Some(tonic_pcs)
    } else if dim_pcs.contains(lead_pc) {
        Some(dim_pcs)
    } else {
        None
    };

    let mut used = vec![lead_m, bari_m];
    let mut inner: Vec<i32> = Vec::with_capacity(3);
    let mut used_pcs = vec![lead_pc];

    // Candidate search order: inside `(bari_m..lead_m)` first (descending), then Drop-2 below `bari_m` down to F#2 (42)
    let mut search_range: Vec<i32> = ((bari_m + 3)..=(lead_m - 3)).rev().collect();
    search_range.extend((42..=(bari_m - 3)).rev());

    // Pass 1: Distinct pitch classes strictly from Barry's active 6th-dim chord
    if let Some(pcs) = pcset {
        for &m in &search_range {
            if inner.len() >= 3 {
                break;
            }
            let pc = m.rem_euclid(12) as u8;
            if pcs.contains(pc)
                && !used_pcs.contains(&pc)
                && used.iter().all(|&u| (u - m).abs() >= 3)
            {
                inner.push(m);
                used.push(m);
                used_pcs.push(pc);
            }
        }
        // Pass 2: Allow doubling a non-lead chord tone in open position if 2-semitone lock-out occurred
        for &m in &search_range {
            if inner.len() >= 3 {
                break;
            }
            let pc = m.rem_euclid(12) as u8;
            if pcs.contains(pc) && pc != lead_pc && used.iter().all(|&u| (u - m).abs() >= 3) {
                inner.push(m);
                used.push(m);
            }
        }
    }

    // Pass 3: Chromatic passing lead or extreme register fallback — clean parallel thirds/fourths >= 3st apart
    for &m in &search_range {
        if inner.len() >= 3 {
            break;
        }
        let pc = m.rem_euclid(12) as u8;
        if pc != lead_pc && used.iter().all(|&u| (u - m).abs() >= 3) {
            inner.push(m);
            used.push(m);
        }
    }

    inner.sort_unstable_by(|a, b| b.cmp(a));
    let mut out: Vec<Pitch> = inner
        .into_iter()
        .map(|m| {
            Pitch::from_midi(m.clamp(38, 94) as u8, SpellingPreference::Flat)
                .unwrap_or_else(|_| "C4".parse().unwrap())
        })
        .collect();
    out.push(
        Pitch::from_midi(bari_m.clamp(38, 94) as u8, SpellingPreference::Flat)
            .unwrap_or_else(|_| "C3".parse().unwrap()),
    );
    out
}

fn nearest_guide_below(chord: &Chord, ref_midi: i32, max_midi: i32, lo: i32) -> i32 {
    let guides: Vec<u8> = chord.guide_tones().into_iter().map(|g| g.chroma()).collect();
    let pcs = chord.pcset();
    let mut best = ref_midi.clamp(lo, max_midi);
    let mut best_score = 10_000_i32;

    for m in lo..=max_midi {
        let pc = m.rem_euclid(12) as u8;
        let bonus = if guides.contains(&pc) {
            0
        } else if pcs.contains(pc) {
            3
        } else {
            continue;
        };
        let score = (m - ref_midi).abs() * 2 + bonus;
        if score < best_score {
            best_score = score;
            best = m;
        }
    }
    best
}

fn nearest_scale_step(chord: &Chord, target_midi: i32, lo: i32, hi: i32) -> i32 {
    let sc = primary_barry_scale(chord);
    let t_pcs = sc.tonic_chord().pcset();
    let d_pcs = sc.diminished_chord().pcset();
    let mut best = target_midi.clamp(lo, hi);
    let mut best_d = 999;
    for m in lo..=hi {
        let pc = m.rem_euclid(12) as u8;
        if t_pcs.contains(pc) || d_pcs.contains(pc) {
            let d = (m - target_midi).abs();
            if d < best_d {
                best_d = d;
                best = m;
            }
        }
    }
    best
}

/// Build an interactive Mulligan/Baker & Miles/Trane Counterpoint Voice (`voice_index = 6`)
/// that LISTENS to Voice 1 (`lead_notes` & `phrase_windows`):
/// 1. Under active Voice 1 phrases: plays sparse, singing **contrary-motion guide-tone long tones**
///    (`vel 64–74`, warm alto/tenor register `55..68`, always `>= 3` st away from Voice 1!).
/// 2. Inside Voice 1's breathing rests (`>= 1.75` beats): steps forward (`vel 84–94`) with a
///    **3–4 note inverted/contrary motivic answer** resolving cleanly onto the upcoming chord's guide tone!
fn build_counterpoint_voice(
    lead_notes: &[JamNote],
    phrase_windows: &[PhraseWindow],
    cache: &EnsembleProgCache<'_>,
) -> Vec<JamNote> {
    let mut out = Vec::new();
    let total_beats = cache.total_beats;
    let mut cur_m = 62_i32; // Warm D4 alto/tenor center

    // 1. Soft contrary-motion guide-tone counterlines tucked under longer Voice 1 phrases!
    for w in phrase_windows {
        let w_len = w.end_beat - w.start_beat;
        if w_len < 2.5 {
            continue;
        }
        // Inspect Voice 1's melodic direction during this phrase so Voice 2 moves in CONTRARY motion!
        let w_notes: Vec<&JamNote> = lead_notes
            .iter()
            .filter(|n| {
                let b = n.onset.to_f64();
                b >= w.start_beat - 0.05 && b <= w.end_beat + 0.05
            })
            .collect();
        if w_notes.len() < 2 {
            continue;
        }
        let v1_start = pitch_midi(w_notes.first().unwrap().pitch);
        let v1_end = pitch_midi(w_notes.last().unwrap().pitch);
        let v1_min = w_notes.iter().map(|n| pitch_midi(n.pitch)).min().unwrap_or(68);
        let v1_dir = (v1_end - v1_start).signum();

        // Enter gently ~1 beat after Voice 1 begins (staggered entry = unmistakable polyphony!)
        let c1_beat = ((w.start_beat + 1.0) * 2.0).round() / 2.0;
        if c1_beat + 1.5 >= w.end_beat || c1_beat + 1.5 >= total_beats {
            continue;
        }
        let max_hi = (v1_min - 3).clamp(57, 68);
        let Some(sp1) = cache.at_beat(c1_beat) else {
            continue;
        };
        let m1 = nearest_guide_below(sp1.chord, cur_m, max_hi, 54);
        let dur1_b = ((w.end_beat - c1_beat) * 0.5).clamp(1.0, 2.5);
        let dur1_q4 = (dur1_b * 4.0).round() as i64;
        out.push(JamNote {
            onset: Rational::new((c1_beat * 2.0).round() as i64, 2).unwrap(),
            duration: Rational::new(dur1_q4, 4).unwrap(),
            pitch: midi_to_pitch(m1),
            velocity: 68,
            voice_index: 6,
        });
        cur_m = m1;

        // Second contrary-motion guide-tone glide inside the same phrase!
        let c2_beat = c1_beat + dur1_q4 as f64 * 0.25;
        if c2_beat + 1.0 <= w.end_beat && c2_beat + 1.0 < total_beats {
            if let Some(sp2) = cache.at_beat(c2_beat) {
                // Move OPPOSITE to Voice 1's contour (`-v1_dir * 3` semitones)!
                let desired = (m1 - v1_dir * 3).clamp(54, max_hi);
                let m2 = nearest_guide_below(sp2.chord, desired, max_hi, 54);
                let dur2_b = (w.end_beat - c2_beat).clamp(1.0, 2.0);
                let dur2_q4 = (dur2_b * 4.0).round() as i64;
                out.push(JamNote {
                    onset: Rational::new((c2_beat * 2.0).round() as i64, 2).unwrap(),
                    duration: Rational::new(dur2_q4, 4).unwrap(),
                    pitch: midi_to_pitch(m2),
                    velocity: 64,
                    voice_index: 6,
                });
                cur_m = m2;
            }
        }
    }

    // 2. Call-and-Response Answers inside Voice 1's breathing rests (`gap >= 1.75` beats)!
    for win_pair in phrase_windows.windows(2) {
        let gap_start = win_pair[0].end_beat;
        let gap_end = win_pair[1].start_beat;
        let gap_len = gap_end - gap_start;
        if gap_len < 1.75 {
            continue;
        }
        // Extract Voice 1's final 3-note contour right before breathing so Voice 2 answers in INVERSION!
        let tail: Vec<i32> = lead_notes
            .iter()
            .filter(|n| {
                let b = n.onset.to_f64();
                b >= win_pair[0].start_beat - 0.05 && b <= gap_start + 0.05
            })
            .rev()
            .take(4)
            .map(|n| pitch_midi(n.pitch))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let inv_steps: Vec<i32> = if tail.len() >= 3 {
            tail.windows(2)
                .map(|w| -(w[1] - w[0]).clamp(-5, 5))
                .collect()
        } else {
            vec![2, -3, -2]
        };

        // Start answer half a beat after Voice 1 releases so the handoff breathes naturally!
        let ans_start_q8 = ((gap_start + 0.5) * 2.0).round() as i64;
        let ans_cap_q8 = ((gap_end - 0.25) * 2.0).floor() as i64;
        if ans_start_q8 + 3 > ans_cap_q8 {
            continue;
        }

        let mut pos_q8 = ans_start_q8;
        let durs_q8: &[i64] = if ans_cap_q8 - ans_start_q8 >= 6 {
            &[1, 1, 2, 2]
        } else {
            &[1, 1, 2]
        };

        let Some(start_sp) = cache.at_beat(pos_q8 as f64 * 0.5) else {
            continue;
        };
        let mut ans_m = nearest_guide_below(start_sp.chord, cur_m.clamp(58, 70), 72, 56);

        for (step_i, &d8) in durs_q8.iter().enumerate() {
            if pos_q8 >= ans_cap_q8 {
                break;
            }
            let use_d8 = d8.min(ans_cap_q8 - pos_q8).max(1);
            let b = pos_q8 as f64 * 0.5;
            let Some(sp) = cache.at_beat(b) else {
                break;
            };
            let ch = sp.chord;
            let is_last = step_i + 1 == durs_q8.len() || pos_q8 + use_d8 >= ans_cap_q8;
            if step_i > 0 {
                if is_last {
                    ans_m = nearest_guide_below(ch, ans_m, 72, 55);
                } else {
                    let iv = inv_steps.get(step_i - 1).copied().unwrap_or(-2);
                    ans_m = nearest_scale_step(ch, (ans_m + iv).clamp(55, 72), 55, 72);
                }
            }
            // Authentic jazz upbeat lift on the contrapuntal answer!
            let vel = if is_last {
                86
            } else if pos_q8 % 2 == 1 {
                92
            } else {
                82
            };
            out.push(JamNote {
                onset: Rational::new(pos_q8, 2).unwrap(),
                duration: Rational::new(use_d8 * 94, 200).unwrap(),
                pitch: midi_to_pitch(ans_m),
                velocity: vel,
                voice_index: 6,
            });
            pos_q8 += use_d8;
        }
        cur_m = ans_m;
    }

    out
}

/// Complementary `TasteProfile` for Voice 2 in `FrontlineMode::DualSoloists` so the two horns
/// have genuinely contrasting musical personalities during their 4-bar solo chase!
fn contrasting_taste(primary: TasteProfile) -> TasteProfile {
    match primary {
        TasteProfile::Storyteller => TasteProfile::Architect,
        TasteProfile::Minimalist => TasteProfile::Virtuoso,
        TasteProfile::Architect => TasteProfile::Minimalist,
        TasteProfile::Virtuoso => TasteProfile::Storyteller,
    }
}

/// Apply the selected `FrontlineMode` to Voice 1's improvised solo notes (`voice_index == 5`),
/// returning the complete multi-voice front-line notes (`voice_index = 5, 6, 7`) plus secondary
/// voice events for real-time Grand Staff & keyboard visualization!
#[allow(clippy::too_many_arguments)]
pub fn apply_frontline_arrangement(
    mode: FrontlineMode,
    lead_notes: Vec<JamNote>,
    phrase_windows: &[PhraseWindow],
    progression: &Timeline<Chord>,
    start_pitch: Pitch,
    soloist_style: SoloistStyle,
    stretch: SoloStretch,
    taste: TasteProfile,
    chorus_index: u32,
    seed: u64,
) -> FrontlineArrangement {
    let cache = EnsembleProgCache::new(progression);
    match mode {
        FrontlineMode::SingleSoloist => FrontlineArrangement {
            notes: lead_notes,
            counter_voice_events: Vec::new(),
            ensemble_tag: "🎷 Single Frontline".into(),
        },
        FrontlineMode::CounterpointDuet => {
            let counter = build_counterpoint_voice(&lead_notes, phrase_windows, &cache);
            let counter_events: Vec<(f64, Pitch)> = counter
                .iter()
                .map(|n| (n.onset.to_f64(), n.pitch))
                .collect();
            let mut combined = lead_notes;
            combined.extend(counter);
            combined.sort_by(|a, b| a.onset.cmp(&b.onset));
            FrontlineArrangement {
                notes: combined,
                counter_voice_events: counter_events,
                ensemble_tag: "🗣️ 2-Voice Jazz Counterpoint (Contrary Guide-Tones & Inverted Echoes)".into(),
            }
        }
        FrontlineMode::TwoHornSoli => {
            let mut combined = Vec::with_capacity(lead_notes.len() * 2);
            let mut counter_events = Vec::with_capacity(lead_notes.len());
            for n in lead_notes {
                let onset_f = n.onset.to_f64();
                if let Some(sp) = cache.at_beat(onset_f) {
                    let harm = harmonize_barry_horn_with_scale(n.pitch, sp.chord, sp.scale, 1);
                    if let Some(&h1) = harm.first() {
                        counter_events.push((onset_f, h1));
                        combined.push(JamNote {
                            onset: n.onset,
                            duration: n.duration,
                            pitch: h1,
                            velocity: n.velocity.saturating_sub(8).max(56),
                            voice_index: 6,
                        });
                    }
                }
                combined.push(n);
            }
            combined.sort_by(|a, b| a.onset.cmp(&b.onset));
            FrontlineArrangement {
                notes: combined,
                counter_voice_events: counter_events,
                ensemble_tag: "🎺 2-Horn Barry 6th-Diminished Soli (Tonic↔Dim7 Lock)".into(),
            }
        }
        FrontlineMode::ThreeHornShout => {
            let mut combined = Vec::with_capacity(lead_notes.len() * 3);
            let mut counter_events = Vec::with_capacity(lead_notes.len() * 2);
            for n in lead_notes {
                let onset_f = n.onset.to_f64();
                if let Some(sp) = cache.at_beat(onset_f) {
                    let harm = harmonize_barry_horn_with_scale(n.pitch, sp.chord, sp.scale, 2);
                    for (hi, &hp) in harm.iter().enumerate() {
                        counter_events.push((onset_f, hp));
                        combined.push(JamNote {
                            onset: n.onset,
                            duration: n.duration,
                            pitch: hp,
                            velocity: n.velocity.saturating_sub(if hi == 0 { 8 } else { 11 }).max(54),
                            voice_index: 6 + hi,
                        });
                    }
                }
                combined.push(n);
            }
            combined.sort_by(|a, b| a.onset.cmp(&b.onset));
            FrontlineArrangement {
                notes: combined,
                counter_voice_events: counter_events,
                ensemble_tag: "🎷 3-Horn Supersax Barry 6th-Diminished Shout Section".into(),
            }
        }
        FrontlineMode::FiveHornSupersax => {
            let mut combined = Vec::with_capacity(lead_notes.len() * 5);
            let mut counter_events = Vec::with_capacity(lead_notes.len() * 4);
            for n in lead_notes {
                let onset_f = n.onset.to_f64();
                if let Some(sp) = cache.at_beat(onset_f) {
                    let harm = harmonize_five_horn_with_scale(n.pitch, sp.scale);
                    // harm = [alto2 (v6), tenor1 (v7), tenor2 (v8), baritone_double_lead (v9)]
                    for (hi, &hp) in harm.iter().enumerate() {
                        counter_events.push((onset_f, hp));
                        let vel_drop = match hi {
                            0 => 8,
                            1 => 11,
                            2 => 13,
                            _ => 6, // Baritone doubling Lead sits warmly anchored on bottom!
                        };
                        combined.push(JamNote {
                            onset: n.onset,
                            duration: n.duration,
                            pitch: hp,
                            velocity: n.velocity.saturating_sub(vel_drop).max(54),
                            voice_index: 6 + hi,
                        });
                    }
                }
                combined.push(n);
            }
            combined.sort_by(|a, b| a.onset.cmp(&b.onset));
            FrontlineArrangement {
                notes: combined,
                counter_voice_events: counter_events,
                ensemble_tag: "🎷 5-Horn Supersax Barry 6th-Dim Block Soli (Alto·Alto·Tenor·Tenor·Bari -8va)"
                    .into(),
            }
        }
        FrontlineMode::DualSoloists => {
            // Generate Voice 2's contrasting solo (different TasteProfile & fresh seed!)
            let v2_taste = contrasting_taste(taste);
            let v2_solo = improvise_barry_solo_with_taste(
                progression,
                start_pitch,
                soloist_style,
                stretch,
                v2_taste,
                chorus_index,
                seed.wrapping_add(54_321),
            );

            let total_bars = (progression.total_duration().to_f64() / 4.0).ceil() as usize;
            let final_tag_bar = total_bars.saturating_sub(4);

            let mut combined = Vec::new();
            let mut counter_events = Vec::new();

            // Voice 1 takes even 4-bar turns (Bars 1-4, 9-12, 17-20, 25-28) + leads final 4-bar harmonized tag!
            for n in lead_notes {
                let b = n.onset.to_f64();
                let bar = (b / 4.0).floor() as usize;
                if bar >= final_tag_bar {
                    if let Some(sp) = cache.at_beat(b) {
                        if let Some(&h1) =
                            harmonize_barry_horn_with_scale(n.pitch, sp.chord, sp.scale, 1).first()
                        {
                            counter_events.push((b, h1));
                            combined.push(JamNote {
                                onset: n.onset,
                                duration: n.duration,
                                pitch: h1,
                                velocity: n.velocity.saturating_sub(7).max(58),
                                voice_index: 6,
                            });
                        }
                    }
                    combined.push(n);
                } else if (bar / 4).is_multiple_of(2) {
                    combined.push(n);
                }
            }

            // Voice 2 takes odd 4-bar turns (Bars 5-8, 13-16, 21-24) with its contrasting TasteProfile!
            for sn in v2_solo.notes {
                let b = sn.onset.to_f64();
                let bar = (b / 4.0).floor() as usize;
                if bar < final_tag_bar && (bar / 4) % 2 == 1 {
                    counter_events.push((b, sn.pitch));
                    combined.push(JamNote {
                        onset: sn.onset,
                        duration: sn.duration,
                        pitch: sn.pitch,
                        velocity: sn.velocity,
                        voice_index: 6,
                    });
                }
            }

            combined.sort_by(|a, b| a.onset.cmp(&b.onset));
            FrontlineArrangement {
                notes: combined,
                counter_voice_events: counter_events,
                ensemble_tag: format!(
                    "🎙️ Dual Soloists · {} ↔ {} + 2-Horn Tag",
                    taste.short_id(),
                    v2_taste.short_id()
                ),
            }
        }
    }
}
