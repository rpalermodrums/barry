//! Authentic Barry Harris Master Soloist Engine (v2 — Full Workshop Vocabulary).
//!
//! Builds real, singing, barline-targeted jazz solos from Barry Harris's actual canon:
//! - **True Octave-Drop Pivot Arpeggios**: start high, drop a 6th, surge up `3–5–7–9`!
//! - **Tritone's Minor (`bII m6`) & Important Minor (`V m6`) on Dominants**: e.g. `Abm6`
//!   (`b9–3–b13–b7`) or `Dm6` (`5–b7–9–3`) over `G7`, resolving smoothly by half-step into Tonic!
//! - **Chords Up, Scales Down + Ascending Extra-Note Rule**: true bidirectional arches with
//!   chord tones locked to strong downbeats both going up and coming down.
//! - **3-Note & 4-Note Bebop Enclosures (Surrounds)** targeting the next chord's 3rd or 7th.
//! - **5–4–3–2 Sequential Motifs, Barry Triplet Turns, Blues Scoops, Call-and-Response Echoes,
//!   and Natural Breathing Rests** — with zero mid-phrase octave-teleport jumps.

use amadeus_core::{
    Chord, ChordQuality, Pitch, Rational, SpelledPitchClass, SpellingPreference, Timeline,
};
use serde::{Deserialize, Serialize};

use crate::melody::BebopScaleFamily;
use crate::sixth_dim::{map_chord_to_scales, SixthDimScale};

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoloistNote {
    pub onset: Rational,
    pub duration: Rational,
    pub pitch: Pitch,
    pub velocity: u8,
    /// Short badge label for the active Barry Harris device.
    pub device: String,
    /// Plain-English 1-line musical explanation of why this phrase works here.
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoloistChorus {
    pub style: SoloistStyle,
    pub notes: Vec<SoloistNote>,
    pub devices_used: Vec<String>,
    pub downbeat_chord_tone_ratio: f64,
    pub barline_resolution_rate: f64,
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

fn is_minor(q: ChordQuality) -> bool {
    matches!(
        q,
        ChordQuality::Minor
            | ChordQuality::Minor6
            | ChordQuality::Minor7
            | ChordQuality::HalfDiminished7
            | ChordQuality::MinorMajor7
    )
}

/// Primary scale & chord-tone pools inside `[lo, hi]`.
fn barry_pitch_pool(chord: &Chord, lo: i32, hi: i32) -> (Vec<i32>, Vec<i32>, SixthDimScale) {
    let scale = map_chord_to_scales(chord)
        .into_iter()
        .next()
        .map(|m| m.scale)
        .unwrap_or_else(|| SixthDimScale::major6(chord.root));

    let family = BebopScaleFamily::from_chord(chord);
    let base_scale = family.base_scale(chord.root);

    let scale_pcs: Vec<u8> = base_scale
        .pitch_classes()
        .into_iter()
        .map(|p| p.chroma())
        .collect();
    let mut scale_midis: Vec<i32> = (lo..=hi)
        .filter(|m| scale_pcs.contains(&((m % 12) as u8)))
        .collect();

    let mut chord_pcs: Vec<u8> = chord.pitch_classes().into_iter().map(|p| p.chroma()).collect();
    let sixth_pc = (chord.root.chroma() + 9) % 12;
    if !is_dominant(chord.quality) && !chord_pcs.contains(&sixth_pc) {
        chord_pcs.push(sixth_pc);
    }
    let mut chord_midis: Vec<i32> = (lo..=hi)
        .filter(|m| chord_pcs.contains(&((m % 12) as u8)))
        .collect();

    if scale_midis.is_empty() {
        scale_midis = (lo..=hi).step_by(2).collect();
    }
    if chord_midis.is_empty() {
        chord_midis = scale_midis.clone();
    }
    (scale_midis, chord_midis, scale)
}

/// Closest guide tone (3rd prioritized, then 7th, then 5th/6th) of `chord` near `ref_midi`.
fn pick_guide_target(chord: &Chord, ref_midi: i32, lo: i32, hi: i32) -> i32 {
    let guides: Vec<u8> = chord.guide_tones().into_iter().map(|g| g.chroma()).collect();
    let third_pc = guides.first().copied();
    let seventh_pc = guides.get(1).copied();
    let fifth_pc = (chord.root.chroma() + 7) % 12;
    let sixth_pc = (chord.root.chroma() + 9) % 12;

    let mut best_m = ref_midi.clamp(lo, hi);
    let mut best_score = 10_000_i32;

    for m in lo..=hi {
        let pc = (m % 12) as u8;
        let role_bonus = if Some(pc) == third_pc {
            0
        } else if Some(pc) == seventh_pc {
            1
        } else if pc == fifth_pc {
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

/// Barry Harris Descending Half-Step Rule (keeps chord tones locked to downbeats).
fn build_barry_descent(
    chord: &Chord,
    scale_pool: &[i32],
    chord_pool: &[i32],
    start_midi: i32,
    count: usize,
) -> Vec<i32> {
    let mut out = Vec::with_capacity(count);
    if count == 0 {
        return out;
    }
    let mut cur = step_in_pool(scale_pool, start_midi, 0);
    out.push(cur);

    let root_pc = chord.root.chroma() as i32;
    let half_step_after_pc = if is_dominant(chord.quality) {
        root_pc
    } else {
        (root_pc + 9) % 12
    };

    let mut inserted = false;
    while out.len() < count {
        let cur_pc = cur.rem_euclid(12);
        let next_diat = step_in_pool(scale_pool, cur, -1);
        if !inserted && cur_pc == half_step_after_pc && (cur - next_diat) == 2 {
            cur -= 1;
            inserted = true;
            out.push(cur);
            if out.len() < count {
                cur = next_diat;
                out.push(cur);
            }
        } else if next_diat < cur {
            cur = next_diat;
            out.push(cur);
        } else {
            cur = step_in_pool(chord_pool, cur, 2);
            out.push(cur);
        }
    }
    out
}

/// Barry Harris Ascending "Extra-Note" Scale Run (inserts `#5` between 5 and 6 going UP!).
fn build_barry_ascent(
    chord: &Chord,
    scale_pool: &[i32],
    chord_pool: &[i32],
    start_midi: i32,
    count: usize,
) -> Vec<i32> {
    let mut out = Vec::with_capacity(count);
    if count == 0 {
        return out;
    }
    let mut cur = step_in_pool(scale_pool, start_midi, 0);
    out.push(cur);
    let fifth_pc = (chord.root.chroma() as i32 + 7) % 12;
    let mut inserted = false;
    while out.len() < count {
        let cur_pc = cur.rem_euclid(12);
        let next_diat = step_in_pool(scale_pool, cur, 1);
        if !inserted && cur_pc == fifth_pc && (next_diat - cur) == 2 {
            cur += 1; // #5 passing tone going up!
            inserted = true;
            out.push(cur);
            if out.len() < count {
                cur = next_diat;
                out.push(cur);
            }
        } else if next_diat > cur {
            cur = next_diat;
            out.push(cur);
        } else {
            cur = step_in_pool(chord_pool, cur, -2);
            out.push(cur);
        }
    }
    out
}

/// **Authentic Barry Harris Octave-Drop Pivot Arpeggio!**
/// Instead of running straight up `1-3-5-7`, hits the first note high, drops down a ~6th
/// (inverted chord tone below), and surges UP through the remaining 3 chord tones!
/// (e.g., `C5 -> E4 -> G4 -> B4 -> D5`, kept strictly within <= 9-semitone drop for vocal smoothness!)
fn build_true_pivot(chord_pool: &[i32], start_midi: i32, lo: i32, hi: i32) -> [i32; 4] {
    let top = step_in_pool(chord_pool, start_midi.clamp(lo + 7, hi), 0);
    // Drop 3 chord-tone steps (~a 6th or 7th down — max 9 semitones!) then surge back UP!
    let p1 = step_in_pool(chord_pool, top, -3).max(top - 9).max(lo);
    let p2 = step_in_pool(chord_pool, p1, 1);
    let p3 = step_in_pool(chord_pool, p1, 2);
    [top, p1, p2, p3]
}

/// **Barry Harris's Tritone's Minor (`bII m6`) over a Dominant 7th!**
/// Over `G7`, `Abm6` = `Ab (b9) – B (3rd) – Eb (b13) – F (b7)` (+ optional `Bb (#9)`),
/// creating unmistakable Bird/Bud/Barry altered tension resolving cleanly into Tonic!
fn build_tritone_minor_line(dom_chord: &Chord, start_midi: i32, lo: i32, hi: i32) -> (Vec<i32>, String) {
    let root_pc = dom_chord.root.chroma() as i32;
    let b2_root = (root_pc + 1) % 12; // e.g., Ab over G7
    // bII m6 chord tones: b9, 3rd, b13, b7 (plus #9 color!)
    let b2_m6_pcs = [
        b2_root,              // b9
        (root_pc + 3) % 12,   // #9
        (root_pc + 4) % 12,   // 3rd
        (root_pc + 8) % 12,   // b13
        (root_pc + 10) % 12,  // b7
    ];
    let pool: Vec<i32> = (lo..=hi)
        .filter(|m| b2_m6_pcs.contains(&m.rem_euclid(12)))
        .collect();
    let label = format!("{}m6 over {} (b9–3–b13–b7)", pc_name(b2_root), pc_name(root_pc));
    if pool.len() < 4 {
        return (vec![start_midi; 4], label);
    }
    let idx = pool
        .iter()
        .enumerate()
        .min_by_key(|(_, &m)| (m - start_midi).abs())
        .map(|(i, _)| i)
        .unwrap_or(0);
    let asc = start_midi < 76;
    let mut out = Vec::with_capacity(4);
    for k in 0..4 {
        let pos = if asc {
            (idx + k).min(pool.len() - 1)
        } else {
            idx.saturating_sub(k)
        };
        out.push(pool[pos]);
    }
    (out, label)
}

/// **Barry Harris's Important Minor (`V m6`) over a Dominant 7th!**
/// Over `G7`, `Dm6` = `D (5) – F (b7) – A (9) – B (3)` — classic swinging straight-ahead bop!
fn build_important_minor_line(dom_chord: &Chord, start_midi: i32, lo: i32, hi: i32) -> (Vec<i32>, String) {
    let root_pc = dom_chord.root.chroma() as i32;
    let fifth_root = (root_pc + 7) % 12; // e.g., D over G7
    let v_m6_pcs = [
        fifth_root,           // 5th
        (root_pc + 10) % 12,  // b7
        (root_pc + 2) % 12,   // 9th
        (root_pc + 4) % 12,   // 3rd
    ];
    let pool: Vec<i32> = (lo..=hi)
        .filter(|m| v_m6_pcs.contains(&m.rem_euclid(12)))
        .collect();
    let label = format!("{}m6 Important Minor over {}7", pc_name(fifth_root), pc_name(root_pc));
    if pool.len() < 4 {
        return (vec![start_midi; 4], label);
    }
    let idx = pool
        .iter()
        .enumerate()
        .min_by_key(|(_, &m)| (m - start_midi).abs())
        .map(|(i, _)| i)
        .unwrap_or(0);
    let asc = start_midi < 75;
    let mut out = Vec::with_capacity(4);
    for k in 0..4 {
        let pos = if asc {
            (idx + k).min(pool.len() - 1)
        } else {
            idx.saturating_sub(k)
        };
        out.push(pool[pos]);
    }
    (out, label)
}

/// Barry Harris Dominant `b9` Diminished Arpeggio (`3 - 5 - b7 - b9`).
fn build_dom_dim_arpeggio(chord: &Chord, start_midi: i32, ascending: bool, lo: i32, hi: i32) -> Vec<i32> {
    let root_pc = chord.root.chroma() as i32;
    let dim_pcs = [
        (root_pc + 4) % 12,
        (root_pc + 7) % 12,
        (root_pc + 10) % 12,
        (root_pc + 1) % 12,
    ];
    let pool: Vec<i32> = (lo..=hi)
        .filter(|m| dim_pcs.contains(&m.rem_euclid(12)))
        .collect();
    if pool.is_empty() {
        return vec![start_midi; 4];
    }
    let idx = pool
        .iter()
        .enumerate()
        .min_by_key(|(_, &m)| (m - start_midi).abs())
        .map(|(i, _)| i)
        .unwrap_or(0);
    let mut out = Vec::with_capacity(4);
    for step in 0..4 {
        let pos = if ascending {
            (idx + step).min(pool.len() - 1)
        } else {
            idx.saturating_sub(step)
        };
        out.push(pool[pos]);
    }
    out
}

/// 2-note enclosure approach `(scale_above, half_step_below)` landing on `target_midi`.
fn enclosure_2(target_midi: i32, scale_pool: &[i32]) -> [i32; 2] {
    let above = step_in_pool(scale_pool, target_midi + 2, 0).max(target_midi + 1);
    let below = target_midi - 1;
    [above, below]
}

/// **Classic 4-Note Bebop Chromatic Surround (3 approach notes -> target on Beat 1!)**:
/// `diat_above -> chrom_above -> chrom_below -> TARGET`!
fn surround_3(target_midi: i32, scale_pool: &[i32]) -> [i32; 3] {
    let diat_above = step_in_pool(scale_pool, target_midi + 2, 0).max(target_midi + 2);
    let chrom_above = target_midi + 1;
    let chrom_below = target_midi - 1;
    [diat_above, chrom_above, chrom_below]
}

/// Compose a complete, singing, arch-contoured, barline-targeted Barry Harris solo over `progression`.
pub fn improvise_barry_solo(
    progression: &Timeline<Chord>,
    start_pitch: Pitch,
    style: SoloistStyle,
    seed: u64,
) -> SoloistChorus {
    const LO: i32 = 66; // F#4 — cleanly above comping pocket
    const HI: i32 = 85; // Db6 — singing horn/piano sweet spot

    let spans = progression.events();
    if spans.is_empty() {
        return SoloistChorus {
            style,
            notes: Vec::new(),
            devices_used: Vec::new(),
            downbeat_chord_tone_ratio: 1.0,
            barline_resolution_rate: 1.0,
        };
    }

    let mut rng = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(0xBF58_476D_1CE4_E5B9);

    let mut cur_midi = (start_pitch.semitones() as i32 + 12).clamp(70, 80);
    cur_midi = pick_guide_target(&spans[0].value, cur_midi, 69, 81);

    let mut notes: Vec<SoloistNote> = Vec::new();
    let mut devices_used: Vec<String> = Vec::new();

    let mut last_motif_steps: Option<Vec<i32>> = None;
    let mut pending_target: Option<i32> = None;
    let mut anticipated_next = false;

    let mut barline_checks = 0usize;
    let mut barline_hits = 0usize;

    let r1_8 = Rational::new(1, 8).unwrap();
    let r1_3 = Rational::new(1, 3).unwrap();
    let r1_2 = Rational::new(1, 2).unwrap();
    let r3_4 = Rational::new(3, 4).unwrap();
    let r1 = Rational::ONE;
    let r3_2 = Rational::new(3, 2).unwrap();
    let r2 = Rational::from_int(2);

    for (idx, span) in spans.iter().enumerate() {
        let chord = &span.value;
        let next_chord = &spans[(idx + 1) % spans.len()].value;
        let beats = (span.duration.to_f64().round() as i64).max(2);
        let (scale_pool, chord_pool, _sd) = barry_pitch_pool(chord, LO, HI);

        if let Some(tgt) = pending_target.take() {
            cur_midi = tgt.clamp(LO, HI);
            barline_checks += 1;
            let pc = cur_midi.rem_euclid(12) as u8;
            let sixth = (chord.root.chroma() + 9) % 12;
            if chord.pcset().contains(pc) || (!is_dominant(chord.quality) && pc == sixth) {
                barline_hits += 1;
            }
        } else {
            cur_midi = pick_guide_target(chord, cur_midi, LO + 2, HI - 2);
        }

        let next_target = pick_guide_target(next_chord, cur_midi, LO + 2, HI - 2);
        let next_tgt_name = midi_to_pitch(next_target).to_string();
        let phrase_slot = idx % 4;
        let roll = lcg(&mut rng) % 100;

        let start_beat_off = if anticipated_next {
            anticipated_next = false;
            r1
        } else {
            Rational::ZERO
        };

        let mut push_note = |onset: Rational, dur: Rational, midi: i32, vel: u8, dev: &str, det: &str, grace: bool| {
            let m = midi.clamp(LO, HI);
            if grace && onset >= r1_8 {
                notes.push(SoloistNote {
                    onset: onset - r1_8,
                    duration: r1_8,
                    pitch: midi_to_pitch(m - 1),
                    velocity: vel.saturating_sub(20),
                    device: dev.into(),
                    detail: det.into(),
                });
            }
            notes.push(SoloistNote {
                onset,
                duration: dur,
                pitch: midi_to_pitch(m),
                velocity: vel,
                device: dev.into(),
                detail: det.into(),
            });
        };

        // =====================================================================
        // FAST 2-BEAT HARMONIC RHYTHM (Rhythm Changes, Giant Steps, Turnarounds)
        // =====================================================================
        if beats <= 2 {
            let on = span.onset;
            if start_beat_off > Rational::ZERO {
                let enc = enclosure_2(next_target, &scale_pool);
                let dev = "🎯 Enclosure → Next 3rd";
                let det = format!("Enclosing {next_tgt_name} from above & half-step below.");
                devices_used.push(dev.into());
                push_note(on + r1, r1_2, enc[0], 92, dev, &det, false);
                push_note(on + r3_2, r1_2, enc[1], 96, dev, &det, false);
                pending_target = Some(next_target);
                continue;
            }

            if is_dominant(chord.quality) {
                if roll < 50 {
                    // Barry's Tritone's Minor (bII m6) over fast V7!
                    let (tm, desc) = build_tritone_minor_line(chord, cur_midi, LO, HI);
                    let dev = "✨ Tritone's Minor (bII m6)";
                    let det = format!("{desc} → resolving cleanly into {next_tgt_name}!");
                    devices_used.push(dev.into());
                    for (k, &m) in tm.iter().take(4).enumerate() {
                        push_note(on + Rational::from_int(k as i64) * r1_2, r1_2, m, 92 + (k as u8 * 4), dev, &det, false);
                    }
                } else {
                    let dim = build_dom_dim_arpeggio(chord, cur_midi, cur_midi < 75, LO, HI);
                    let dev = "✨ Dom b9 Dim7 Arp";
                    let det = format!("Parent diminished (3–5–b7–b9) pulling into {next_tgt_name}.");
                    devices_used.push(dev.into());
                    for (k, &m) in dim.iter().take(4).enumerate() {
                        push_note(on + Rational::from_int(k as i64) * r1_2, r1_2, m, 90 + (k as u8 * 4), dev, &det, false);
                    }
                }
                pending_target = Some(next_target);
            } else if cur_midi >= 74 && roll < 55 {
                // Authentic Barry Octave-Drop Pivot (high note -> drop a 6th -> surge up!)
                let piv = build_true_pivot(&chord_pool, cur_midi, LO, HI);
                let dev = "↩ Octave-Drop Pivot";
                let det = format!("Dropped down to {} then surged up chord tones into {next_tgt_name}!", midi_to_pitch(piv[1]));
                devices_used.push(dev.into());
                for (k, &m) in piv.iter().enumerate() {
                    push_note(on + Rational::from_int(k as i64) * r1_2, r1_2, m, 94 + (k as u8 * 3), dev, &det, false);
                }
                pending_target = Some(next_target);
            } else if cur_midi < 74 {
                let dev = "↗ Ascending Extra-Note Climb";
                let det = format!("Barry ascending scale with #5 passing tone aiming at {next_tgt_name}.");
                devices_used.push(dev.into());
                let asc = build_barry_ascent(chord, &scale_pool, &chord_pool, cur_midi, 3);
                let enc = enclosure_2(next_target, &scale_pool);
                for (k, &m) in asc.iter().enumerate() {
                    push_note(on + Rational::from_int(k as i64) * r1_2, r1_2, m, 94 + (k as u8 * 3), dev, &det, false);
                }
                push_note(on + r3_2, r1_2, enc[1], 96, dev, &det, false);
                pending_target = Some(next_target);
            } else if phrase_slot == 3 && style == SoloistStyle::Lyrical {
                let dev = "🌬️ Singing Hold + Breath";
                let det = "Holding the resolved guide tone to let the rhythm section breathe.";
                devices_used.push(dev.into());
                push_note(on, r3_2, cur_midi, 100, dev, det, false);
                pending_target = Some(next_target);
            } else {
                let dev = "↘ Half-Step Link";
                let det = format!("Barry half-step descent stepping chromatically into {next_tgt_name}.");
                devices_used.push(dev.into());
                let desc = build_barry_descent(chord, &scale_pool, &chord_pool, cur_midi, 3);
                for (k, &m) in desc.iter().enumerate() {
                    push_note(on + Rational::from_int(k as i64) * r1_2, r1_2, m, 98 - (k as u8 * 3), dev, &det, false);
                }
                let approach = if next_target > cur_midi { next_target - 1 } else { next_target + 1 };
                push_note(on + r3_2, r1_2, approach, 94, dev, &det, false);
                pending_target = Some(next_target);
            }
            continue;
        }

        // =====================================================================
        // FULL 4-BEAT OR 8-BEAT CHORD SPAN
        // =====================================================================
        let sub_bars = (beats / 4).max(1);
        for sb in 0..sub_bars {
            let bar_on = span.onset + Rational::from_int(sb * 4);
            let is_last_sub = sb + 1 == sub_bars;
            let bar_target = if is_last_sub {
                next_target
            } else {
                step_in_pool(&chord_pool, cur_midi, if cur_midi < 75 { 1 } else { -1 })
            };
            let bar_tgt_name = midi_to_pitch(bar_target).to_string();
            let local_start = if sb == 0 { start_beat_off } else { Rational::ZERO };

            match style {
                // -------------------------------------------------------------
                // STYLE 1: LYRICAL SINGING
                // -------------------------------------------------------------
                SoloistStyle::Lyrical => {
                    if phrase_slot == 3 && is_last_sub {
                        let dev = "🌬️ Target Hold & Breath";
                        let det = "Singing the resolved guide tone for 2 full beats, then breathing.";
                        devices_used.push(dev.into());
                        push_note(bar_on + local_start, r2, cur_midi, 102, dev, det, true);
                        pending_target = Some(bar_target);
                        last_motif_steps = None;
                    } else if let Some(ref motif) = last_motif_steps.clone() {
                        let dev = "🗣️ Motific Answer → Target";
                        let det = format!("Echoing the previous motif & anticipating {bar_tgt_name} on the 'and' of 4!");
                        devices_used.push(dev.into());
                        let m0 = step_in_pool(&chord_pool, cur_midi, 0);
                        let m1 = step_in_pool(&scale_pool, m0, motif.get(1).copied().unwrap_or(1));
                        let m2 = step_in_pool(&scale_pool, m0, motif.get(2).copied().unwrap_or(2));
                        push_note(bar_on + r1_2, r1_2, m0, 90, dev, &det, false);
                        push_note(bar_on + r1, r1, m1, 98, dev, &det, false);
                        push_note(bar_on + r2, r1_2, m2, 94, dev, &det, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r3_2, bar_target, 104, dev, &det, false);
                        anticipated_next = is_last_sub;
                        pending_target = Some(bar_target);
                        last_motif_steps = None;
                    } else if is_dominant(chord.quality) && roll < 50 {
                        let (im, desc) = build_important_minor_line(chord, cur_midi, LO, HI);
                        let dev = "✨ Important Minor (V m6)";
                        let det = format!("Lyrical {desc} floating smoothly toward {bar_tgt_name}.");
                        devices_used.push(dev.into());
                        push_note(bar_on + local_start, r1, im[0], 94, dev, &det, false);
                        push_note(bar_on + r1, r1_2, im[1], 92, dev, &det, false);
                        push_note(bar_on + r3_2, r3_2, im[2], 104, dev, &det, false);
                        push_note(bar_on + Rational::from_int(3), r1, im[3], 96, dev, &det, false);
                        pending_target = Some(bar_target);
                    } else if cur_midi < 74 {
                        let dev = "🎵 Lyrical Triad Lift";
                        let det = "Ascending chord-tone melody lifting into the upper singing register.";
                        devices_used.push(dev.into());
                        let p0 = step_in_pool(&chord_pool, cur_midi, 0);
                        let p1 = step_in_pool(&chord_pool, p0, 1);
                        let p2 = step_in_pool(&chord_pool, p0, 2);
                        let p3 = step_in_pool(&scale_pool, p2, -1);
                        push_note(bar_on + local_start, r1, p0, 94, dev, det, true);
                        push_note(bar_on + r1, r1_2, p1, 90, dev, det, false);
                        push_note(bar_on + r3_2, r3_2, p2, 106, dev, det, false);
                        push_note(bar_on + Rational::from_int(3), r1, p3, 92, dev, det, false);
                        last_motif_steps = Some(vec![0, 2, 3]);
                        pending_target = Some(bar_target);
                    } else {
                        let dev = "🎵 Triplet Turn → Surround";
                        let det = format!("Ornamental Barry triplet turn cascading into a surround on {bar_tgt_name}.");
                        devices_used.push(dev.into());
                        let top = cur_midi;
                        let upper = step_in_pool(&scale_pool, top, 1);
                        let sur = surround_3(bar_target, &scale_pool);
                        push_note(bar_on + r1, r1_3, top, 98, dev, &det, false);
                        push_note(bar_on + r1 + r1_3, r1_3, upper, 94, dev, &det, false);
                        push_note(bar_on + r1 + r1_3 + r1_3, r1_3, top, 96, dev, &det, false);
                        push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, sur[0], 96, dev, &det, false);
                        push_note(bar_on + Rational::from_int(3), r1_2, sur[1], 92, dev, &det, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, sur[2], 98, dev, &det, false);
                        last_motif_steps = Some(vec![0, -1, -2]);
                        pending_target = Some(bar_target);
                    }
                }

                // -------------------------------------------------------------
                // STYLE 2: BLUES & SOUL POCKET
                // -------------------------------------------------------------
                SoloistStyle::BluesSoul => {
                    let root_pc = chord.root.chroma() as i32;
                    let third_m = pick_guide_target(chord, cur_midi.clamp(70, 79), LO + 2, HI - 4);
                    let fifth_m = step_in_pool(&chord_pool, third_m, 1);
                    let sixth_m = (third_m..=HI)
                        .find(|m| m.rem_euclid(12) == (root_pc + 9) % 12)
                        .unwrap_or(fifth_m + 2)
                        .min(HI);

                    if phrase_slot == 3 && is_last_sub {
                        let dev = "🔥 Gospel 6→5→3 Resolve";
                        let det = "Classic soul-jazz 6th-to-5th-to-3rd sigh with pocket breathing room.";
                        devices_used.push(dev.into());
                        push_note(bar_on + local_start, r1_2, sixth_m, 106, dev, det, true);
                        push_note(bar_on + r1_2, r1_2, fifth_m, 98, dev, det, false);
                        push_note(bar_on + r1, r3_2, third_m, 104, dev, det, false);
                        pending_target = Some(bar_target);
                    } else if roll < 45 {
                        let dev = "🔥 Blues Scoop Riff";
                        let det = "Half-step blues grace scoop into the 3rd & syncopated 5–6 pocket bounce.";
                        devices_used.push(dev.into());
                        push_note(bar_on + r1_2, r1_2, third_m, 102, dev, det, true);
                        push_note(bar_on + r1, r1, fifth_m, 108, dev, det, false);
                        push_note(bar_on + r2, r1_2, sixth_m, 100, dev, det, false);
                        push_note(bar_on + Rational::new(5, 2).unwrap(), r1, fifth_m, 96, dev, det, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, third_m, 98, dev, det, true);
                        pending_target = Some(bar_target);
                    } else if is_dominant(chord.quality) {
                        let (tm, desc) = build_tritone_minor_line(chord, third_m, LO, HI);
                        let dev = "✨ Blues Tritone Minor";
                        let det = format!("Gritty {desc} turning straight into {bar_tgt_name}!");
                        devices_used.push(dev.into());
                        push_note(bar_on + r1_2, r1_2, tm[0], 98, dev, &det, true);
                        push_note(bar_on + r1, r1_2, tm[1], 102, dev, &det, false);
                        push_note(bar_on + r3_2, r1_2, tm[2], 106, dev, &det, false);
                        push_note(bar_on + r2, r1, tm[3], 110, dev, &det, false);
                        let enc = enclosure_2(bar_target, &scale_pool);
                        push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 96, dev, &det, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, &det, false);
                        pending_target = Some(bar_target);
                    } else {
                        let dev = "🔥 Syncopated Soul Call";
                        let det = format!("Anticipating {bar_tgt_name} on the 'and' of 4 with a blues slide!");
                        devices_used.push(dev.into());
                        push_note(bar_on + local_start, r3_4, fifth_m, 106, dev, &det, true);
                        push_note(bar_on + r1, r1_2, sixth_m, 98, dev, &det, false);
                        push_note(bar_on + r3_2, r1, fifth_m, 104, dev, &det, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r3_2, bar_target, 108, dev, &det, true);
                        anticipated_next = is_last_sub;
                        pending_target = Some(bar_target);
                    }
                }

                // -------------------------------------------------------------
                // STYLE 3: AUTHENTIC BARRY HARRIS BEBOP (FULL WORKSHOP CANON!)
                // -------------------------------------------------------------
                SoloistStyle::Bebop => {
                    if phrase_slot == 3 && is_last_sub {
                        // Barry's signature 5-4-3-2 turnaround resolve + breathing rest!
                        let dev = "🌬️ 5–4–3–2 Cadence & Breath";
                        let det = "Barry's 5–4–3–2 descending turn settling cleanly onto a held chord tone.";
                        devices_used.push(dev.into());
                        let desc = build_barry_descent(chord, &scale_pool, &chord_pool, cur_midi, 4);
                        push_note(bar_on + local_start, r1_2, desc[0], 102, dev, det, false);
                        if local_start == Rational::ZERO {
                            push_note(bar_on + r1_2, r1_2, desc[1], 96, dev, det, false);
                            push_note(bar_on + r1, r1_2, desc[2], 94, dev, det, false);
                            push_note(bar_on + r3_2, r3_2, desc[3], 104, dev, det, false);
                        } else {
                            push_note(bar_on + r3_2, r3_2, desc[2], 104, dev, det, false);
                        }
                        pending_target = Some(bar_target);
                    } else if is_dominant(chord.quality) {
                        if roll < 55 {
                            // BARRY'S #1 DOMINANT SECRET: Tritone's Minor (bII m6) -> 4-Note Surround into Tonic!
                            let (tm, desc) = build_tritone_minor_line(chord, cur_midi, LO, HI);
                            let sur = surround_3(bar_target, &scale_pool);
                            let dev = "✨ Tritone's Minor (bII m6)";
                            let det = format!("Barry's secret: {desc} → 4-note surround into {bar_tgt_name}!");
                            devices_used.push(dev.into());
                            if local_start == Rational::ZERO {
                                push_note(bar_on + r1_2, r1_2, tm[0], 96, dev, &det, false);
                                push_note(bar_on + r1, r1_2, tm[1], 100, dev, &det, false);
                                push_note(bar_on + r3_2, r1_2, tm[2], 106, dev, &det, false);
                                push_note(bar_on + r2, r1_2, tm[3], 110, dev, &det, false);
                                push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, sur[0], 98, dev, &det, false);
                                push_note(bar_on + Rational::from_int(3), r1_2, sur[1], 94, dev, &det, false);
                                push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, sur[2], 102, dev, &det, false);
                            } else {
                                push_note(bar_on + r1, r1_2, tm[0], 98, dev, &det, false);
                                push_note(bar_on + r3_2, r1_2, tm[1], 104, dev, &det, false);
                                push_note(bar_on + r2, r1_2, tm[2], 108, dev, &det, false);
                                push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, sur[0], 96, dev, &det, false);
                                push_note(bar_on + Rational::from_int(3), r1_2, sur[1], 94, dev, &det, false);
                                push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, sur[2], 102, dev, &det, false);
                            }
                        } else {
                            // Barry's Important Minor (V m6) + Parent Diminished b9 -> Enclosure!
                            let (im, desc) = build_important_minor_line(chord, cur_midi, LO, HI);
                            let enc = enclosure_2(bar_target, &scale_pool);
                            let dev = "✨ Important Minor (V m6)";
                            let det = format!("{desc} gliding straight into {bar_tgt_name}!");
                            devices_used.push(dev.into());
                            push_note(bar_on + local_start, r1_2, im[0], 96, dev, &det, false);
                            if local_start == Rational::ZERO {
                                push_note(bar_on + r1_2, r1_2, im[1], 94, dev, &det, false);
                            }
                            push_note(bar_on + r1, r1_2, im[2], 102, dev, &det, false);
                            push_note(bar_on + r3_2, r1_2, im[3], 108, dev, &det, false);
                            let d1 = step_in_pool(&scale_pool, im[3], -1);
                            push_note(bar_on + r2, r1_2, d1, 100, dev, &det, false);
                            push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, step_in_pool(&scale_pool, d1, -1), 96, dev, &det, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 94, dev, &det, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, &det, false);
                        }
                        pending_target = Some(bar_target);
                    } else if cur_midi >= 74 && roll < 42 {
                        // TRUE BARRY OCTAVE-DROP PIVOT ARPEGGIO! (High note -> drop a 6th -> surge up -> enclose!)
                        let piv = build_true_pivot(&chord_pool, cur_midi, LO, HI);
                        let sur = surround_3(bar_target, &scale_pool);
                        let dev = "↩ Octave-Drop Pivot → 🎯 Surround";
                        let det = format!("Dropped from {} to {}, surged up chord tones & enclosed {bar_tgt_name}!", midi_to_pitch(piv[0]), midi_to_pitch(piv[1]));
                        devices_used.push(dev.into());
                        if local_start == Rational::ZERO {
                            push_note(bar_on, r1_2, piv[0], 102, dev, &det, false);
                            push_note(bar_on + r1_2, r1_2, piv[1], 92, dev, &det, false);
                            push_note(bar_on + r1, r1_2, piv[2], 98, dev, &det, false);
                            push_note(bar_on + r3_2, r1_2, piv[3], 106, dev, &det, false);
                            let peak = step_in_pool(&scale_pool, piv[3], 1);
                            push_note(bar_on + r2, r1_2, peak, 108, dev, &det, false);
                            push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, sur[0], 98, dev, &det, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, sur[1], 94, dev, &det, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, sur[2], 102, dev, &det, false);
                        } else {
                            push_note(bar_on + r1, r1_2, piv[0], 100, dev, &det, false);
                            push_note(bar_on + r3_2, r1_2, piv[1], 94, dev, &det, false);
                            push_note(bar_on + r2, r1_2, piv[2], 102, dev, &det, false);
                            push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, piv[3], 108, dev, &det, false);
                            let enc = enclosure_2(bar_target, &scale_pool);
                            push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 96, dev, &det, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, &det, false);
                        }
                        pending_target = Some(bar_target);
                    } else if cur_midi < 75 {
                        // CHORDS UP / ASCENDING EXTRA-NOTE RUN -> SCALE TURN!
                        let asc = build_barry_ascent(chord, &scale_pool, &chord_pool, cur_midi, 5);
                        let sur = surround_3(bar_target, &scale_pool);
                        let dev = "↗ Extra-Note Ascent → 🎯 Surround";
                        let det = format!("Barry ascending scale (#5 chromatic pass) into a 4-note surround on {bar_tgt_name}.");
                        devices_used.push(dev.into());
                        if local_start == Rational::ZERO {
                            for (k, &m) in asc.iter().take(5).enumerate() {
                                push_note(bar_on + Rational::from_int(k as i64) * r1_2, r1_2, m, 94 + (k as u8 * 3), dev, &det, k == 0 && is_minor(chord.quality));
                            }
                            push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, sur[0], 98, dev, &det, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, sur[1], 94, dev, &det, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, sur[2], 102, dev, &det, false);
                        } else {
                            for (k, &m) in asc.iter().take(3).enumerate() {
                                push_note(bar_on + r1 + Rational::from_int(k as i64) * r1_2, r1_2, m, 96 + (k as u8 * 4), dev, &det, false);
                            }
                            push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, sur[0], 98, dev, &det, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, sur[1], 94, dev, &det, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, sur[2], 102, dev, &det, false);
                        }
                        pending_target = Some(bar_target);
                    } else {
                        // Barry Triplet Ornament -> Half-Step Scale Descent -> Anticipation or Surround!
                        let top = cur_midi;
                        let upper = step_in_pool(&scale_pool, top, 1);
                        let desc = build_barry_descent(chord, &scale_pool, &chord_pool, top, 5);
                        let dev = "🌀 Barry Triplet → Half-Step Scale";
                        let det = format!("Triplet flick at {top_n} cascading down Barry's half-step rule into {bar_tgt_name}!", top_n = midi_to_pitch(top));
                        devices_used.push(dev.into());
                        if local_start == Rational::ZERO {
                            push_note(bar_on, r1_3, top, 104, dev, &det, false);
                            push_note(bar_on + r1_3, r1_3, upper, 96, dev, &det, false);
                            push_note(bar_on + r1_3 + r1_3, r1_3, top, 100, dev, &det, false);
                            for (k, &m) in desc.iter().skip(1).take(4).enumerate() {
                                push_note(
                                    bar_on + r1 + Rational::from_int(k as i64) * r1_2,
                                    r1_2,
                                    m,
                                    98 - (k as u8 * 3),
                                    dev,
                                    &det,
                                    false,
                                );
                            }
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r3_2, bar_target, 106, dev, &det, false);
                            anticipated_next = is_last_sub;
                        } else {
                            push_note(bar_on + r1, r1_3, top, 102, dev, &det, false);
                            push_note(bar_on + r1 + r1_3, r1_3, upper, 96, dev, &det, false);
                            push_note(bar_on + r1 + r1_3 + r1_3, r1_3, top, 100, dev, &det, false);
                            let enc = enclosure_2(bar_target, &scale_pool);
                            push_note(bar_on + r2, r1, desc[1], 98, dev, &det, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 94, dev, &det, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, &det, false);
                        }
                        pending_target = Some(bar_target);
                    }
                }
            }
            cur_midi = bar_target;
        }
    }

    notes.sort_by(|a, b| a.onset.cmp(&b.onset));
    let mut downbeats = 0usize;
    let mut chord_hits = 0usize;
    for n in &notes {
        let b = n.onset.to_f64();
        if b.fract().abs() < 0.02 {
            if let Some(span) = spans.iter().find(|c| n.onset >= c.onset && n.onset < c.end()) {
                downbeats += 1;
                let pc = n.pitch.chroma();
                let sixth = (span.value.root.chroma() + 9) % 12;
                if span.value.pcset().contains(pc) || pc == sixth {
                    chord_hits += 1;
                }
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

    SoloistChorus {
        style,
        notes,
        devices_used,
        downbeat_chord_tone_ratio: downbeat_ratio,
        barline_resolution_rate: resolution_rate,
    }
}
