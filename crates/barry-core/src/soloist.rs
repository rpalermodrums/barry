//! Authentic Barry Harris Period & Phrase Architect Soloist Engine (v3).
//!
//! Instead of generating disconnected bar-by-bar licks, this engine composes complete
//! **8-bar Musical Periods** (Antecedent → Consequent → Development → Climax → Cadence)
//! across continuous song time with:
//! - **Real Cross-Barline Phrasing**: phrases launch on authentic jazz pickups (beat 2, "and" of 2,
//!   beat 3, "and" of 3), cross barlines cleanly onto the next chord's 3rd or 7th, and finish with
//!   sustained landing tones + **1.5 to 3.5 beats of real breathing space** for the comping pianist.
//! - **Chorus-Level Dramatic Register Arc**: opens spaciously in the mid-register (`A1`), develops
//!   the opening motif (`A2`), lifts into the upper register with Tritone's Minor / Diminished
//!   tension on the Bridge (`B`), and peaks + resolves home cleanly (`A3 / C`).
//! - **Full Barry Harris Workshop Vocabulary**: Octave-Drop Pivots, Tritone's Minor (`bII m6`),
//!   Important Minor (`V m6`), Ascending Extra-Note (`#5`), Descending Half-Step Rules, true
//!   un-swung Barry Triplets, 4-Note Surrounds, 5–4–3–2 turns, and Blues/Gospel scoops.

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoloistNote {
    pub onset: Rational,
    pub duration: Rational,
    pub pitch: Pitch,
    pub velocity: u8,
    pub device: String,
    pub detail: String,
    pub period_role: String,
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
    pub notes: Vec<SoloistNote>,
    /// Active speaking windows `(start_beat, end_beat)` so the comping pianist knows EXACTLY when the soloist breathes!
    pub phrase_windows: Vec<PhraseWindow>,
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

fn barry_pools(chord: &Chord, lo: i32, hi: i32) -> (Vec<i32>, Vec<i32>) {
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
        let pc = (m % 12) as u8;
        let role_bonus = if Some(pc) == third_pc {
            0
        } else if Some(pc) == seventh_pc {
            1
        } else if pcset.contains(pc) && pc != chord.root.chroma() {
            // Actual chord fifth (natural 5th, b5 on m7b5/7b5, or #5 on aug!)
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

/// Choose a Barry Harris pitch smoothly connecting `cur_midi` toward `target_midi` over `chord`,
/// honoring Tritone's Minor (`bII m6`), Important Minor (`V m6`), or Half-Step Scale rules!
fn next_barry_step(
    chord: &Chord,
    cur_midi: i32,
    target_midi: i32,
    prefer_color: bool,
    lo: i32,
    hi: i32,
) -> i32 {
    let (scale_pool, chord_pool) = barry_pools(chord, lo, hi);
    let diff = target_midi - cur_midi;

    // On dominant chords in high-tension passages, lean into Barry's Tritone's Minor (`bII m6`: b9, 3, b13, b7)
    if prefer_color && is_dominant(chord.quality) {
        let r = chord.root.chroma() as i32;
        let b2_pcs = [(r + 1) % 12, (r + 3) % 12, (r + 4) % 12, (r + 8) % 12, (r + 10) % 12];
        let color_pool: Vec<i32> = (lo..=hi)
            .filter(|m| b2_pcs.contains(&m.rem_euclid(12)))
            .collect();
        if !color_pool.is_empty() {
            return step_in_pool(&color_pool, cur_midi, if diff >= 0 { 1 } else { -1 });
        }
    }

    if diff.abs() <= 1 {
        step_in_pool(&scale_pool, cur_midi, if cur_midi < (lo + hi) / 2 { 1 } else { -1 })
    } else if diff > 4 {
        // Chords Up: climb cleanly along chord tones!
        step_in_pool(&chord_pool, cur_midi, 1)
    } else if diff > 0 {
        // Ascending Extra-Note (#5 passing tone when stepping from 5th!)
        let fifth_pc = (chord.root.chroma() as i32 + 7) % 12;
        let next_diat = step_in_pool(&scale_pool, cur_midi, 1);
        if cur_midi.rem_euclid(12) == fifth_pc && next_diat - cur_midi == 2 {
            cur_midi + 1
        } else {
            next_diat
        }
    } else if diff < -4 {
        // Smooth chord-tone drop or scale step down
        step_in_pool(&scale_pool, cur_midi, -1)
    } else {
        // Descending Barry Half-Step Rule (b7->6 on Dom, 6->b6->5 on Maj/Min!)
        let root_pc = chord.root.chroma() as i32;
        let hs_pc = if is_dominant(chord.quality) { root_pc } else { (root_pc + 9) % 12 };
        let next_diat = step_in_pool(&scale_pool, cur_midi, -1);
        if cur_midi.rem_euclid(12) == hs_pc && cur_midi - next_diat == 2 {
            cur_midi - 1
        } else {
            next_diat
        }
    }
}

/// Reusable rhythmic/contour motif established in Period 1 (Bars 1–2) and developed across the form!
#[derive(Clone)]
struct MotifSeed {
    /// Relative durations in 1/2-beat units (e.g. `[1, 2, 1, 3]` = eighth, quarter, eighth, dotted-quarter)
    dur_eighths: Vec<i64>,
    /// Relative contour steps (`+1` up, `-1` down, `+2` chord leap up, `-2` chord leap down)
    contour: Vec<i32>,
    /// Beat pickup offset inside the first bar (in 1/2-beat units, e.g. `2` = beat 2, `3` = "and" of 2, `5` = "and" of 3)
    pickup_eighths: i64,
}

fn choose_opening_motif(style: SoloistStyle, rng: &mut u64) -> MotifSeed {
    let pick = (lcg(rng) % 3) as usize;
    match style {
        SoloistStyle::Lyrical => match pick {
            // Singing pickup on beat 2 -> quarter -> eighth -> held dotted-quarter -> soft resolve
            0 => MotifSeed { dur_eighths: vec![1, 2, 1, 3, 2], contour: vec![0, 1, 1, -1, -1], pickup_eighths: 2 },
            // Syncopated "and of 2" -> held quarter -> 2 eighths -> long half-note landing
            1 => MotifSeed { dur_eighths: vec![1, 2, 1, 1, 4], contour: vec![0, 2, -1, -1, -1], pickup_eighths: 3 },
            // Late-bar pickup ("and of 3") crossing the barline onto a singing half-note!
            _ => MotifSeed { dur_eighths: vec![1, 1, 1, 3, 2], contour: vec![0, 1, 1, 0, -1], pickup_eighths: 5 },
        },
        SoloistStyle::BluesSoul => match pick {
            // Pocket blues call: "and of 1" scoop -> quarter -> rest/syncopation -> gospel 6-5-3
            0 => MotifSeed { dur_eighths: vec![1, 2, 1, 1, 3], contour: vec![0, 2, 1, -1, -2], pickup_eighths: 1 },
            // Punchy beat 2 call -> 2 eighths -> syncopated dotted-quarter hold
            1 => MotifSeed { dur_eighths: vec![2, 1, 1, 3, 2], contour: vec![0, 1, -1, 2, -1], pickup_eighths: 2 },
            // "and of 3" blues pickup crossing barline into soulful hold!
            _ => MotifSeed { dur_eighths: vec![1, 1, 2, 1, 3], contour: vec![0, 1, 1, -1, -1], pickup_eighths: 5 },
        },
        SoloistStyle::Bebop => match pick {
            // Classic Bud/Barry upbeat launch ("and of 2") crossing barline with Pivot -> Scale -> Target!
            0 => MotifSeed { dur_eighths: vec![1, 1, 1, 1, 1, 1, 3], contour: vec![0, -3, 1, 1, 1, -1, -1], pickup_eighths: 3 },
            // Beat 2 pickup -> chord climb -> descending half-step cascade -> syncopated hold!
            1 => MotifSeed { dur_eighths: vec![1, 1, 1, 1, 1, 1, 1, 2], contour: vec![0, 2, 2, -1, -1, -1, -1, 0], pickup_eighths: 2 },
            // "and of 3" cross-barline pickup -> quarter anchor -> 4-eighth bebop answer -> held target!
            _ => MotifSeed { dur_eighths: vec![1, 1, 2, 1, 1, 1, 1, 3], contour: vec![0, 1, 1, -1, -1, -1, 1, 0], pickup_eighths: 5 },
        },
    }
}

/// Realize a single multi-bar musical phrase starting at `start_q8` (in eighth-notes)
/// with exact harmonic adaptation at every note, expressive dynamic arch, and barline enclosure landing!
#[allow(clippy::too_many_arguments)]
fn realize_phrase(
    progression: &Timeline<Chord>,
    start_q8: i64,
    total_q8: i64,
    durs_8: &[i64],
    contour: &[i32],
    cur_midi: &mut i32,
    reg_lo: i32,
    reg_hi: i32,
    style: SoloistStyle,
    use_triplet_peak: bool,
    use_tritone_color: bool,
    use_enclosure_end: bool,
    device: &str,
    detail: &str,
    period_role: &str,
    out_notes: &mut Vec<SoloistNote>,
    barline_checks: &mut usize,
    barline_hits: &mut usize,
) -> i64 {
    let r1_8 = Rational::new(1, 8).unwrap();
    let r1_3 = Rational::new(1, 3).unwrap();
    let r1_2 = Rational::new(1, 2).unwrap();

    let mut pos_8 = start_q8;
    let n_steps = durs_8.len().min(contour.len());
    if n_steps == 0 || pos_8 >= total_q8 {
        return pos_8;
    }

    // Look ahead to the exact landing beat of the final note so the entire phrase aims with gravity!
    let total_phrase_8: i64 = durs_8.iter().take(n_steps).sum();
    let end_beat = ((start_q8 + total_phrase_8 - durs_8[n_steps - 1]).min(total_q8 - 1)) as f64 * 0.5;
    let landing_chord = chord_at_beat(progression, end_beat);
    let landing_target = pick_guide_target(landing_chord, (*cur_midi).clamp(reg_lo + 2, reg_hi - 2), reg_lo, reg_hi);

    // First note aligns cleanly to a chord/guide tone of the starting beat's harmony
    let start_chord = chord_at_beat(progression, pos_8 as f64 * 0.5);
    *cur_midi = pick_guide_target(start_chord, *cur_midi, reg_lo, reg_hi);

    let peak_idx = n_steps / 2;

    for i in 0..n_steps {
        if pos_8 >= total_q8 {
            break;
        }
        let d8 = durs_8[i].min(total_q8 - pos_8).max(1);
        let beat = pos_8 as f64 * 0.5;
        let chord = chord_at_beat(progression, beat);
        let (scale_pool, chord_pool) = barry_pools(chord, reg_lo, reg_hi);
        let is_bar_downbeat = pos_8 % 8 == 0;
        let is_last = i + 1 == n_steps;

        // Compute target pitch for this note inside the phrase arc!
        let next_m = if i == 0 {
            *cur_midi
        } else if is_last {
            // Always land squarely on a guide/chord tone of the ACTUAL chord at this beat!
            pick_guide_target(chord, landing_target, reg_lo, reg_hi)
        } else if is_bar_downbeat {
            // Crossing a barline mid-phrase! Always resolve squarely onto the new chord's 3rd/7th/5th!
            pick_guide_target(chord, *cur_midi, reg_lo, reg_hi)
        } else if use_enclosure_end && n_steps >= 4 && i + 3 == n_steps {
            // 3-note surround: diatonic above landing target (strictly on weak/interior beat, never clashing Beat 1!)
            step_in_pool(&scale_pool, landing_target + 2, 0).clamp(reg_lo, reg_hi)
        } else if use_enclosure_end && n_steps >= 4 && i + 2 == n_steps {
            // Chromatic half-step below landing target -> pulls magnetically into final note!
            (landing_target - 1).clamp(reg_lo, reg_hi)
        } else {
            let c = contour[i];
            if c == -3 && *cur_midi >= reg_lo + 7 {
                // Authentic Barry Octave-Drop Pivot (drop a ~6th cleanly, max 8-9 semitones!)
                step_in_pool(&chord_pool, *cur_midi, -3).max(*cur_midi - 9).max(reg_lo)
            } else if c.abs() >= 2 {
                // Chord arpeggio leap
                step_in_pool(&chord_pool, *cur_midi, c.signum())
            } else if c == 0 {
                *cur_midi
            } else {
                // Smooth Barry scale/color step guided toward the phrase's landing target!
                let desired = if c > 0 { (*cur_midi + 2).min(reg_hi) } else { (*cur_midi - 2).max(reg_lo) };
                let blended = if i + 3 >= n_steps { landing_target } else { desired };
                next_barry_step(chord, *cur_midi, blended, use_tritone_color, reg_lo, reg_hi)
            }
        };

        let clamped_m = next_m.clamp(reg_lo, reg_hi);

        if is_bar_downbeat {
            *barline_checks += 1;
            let pc = clamped_m.rem_euclid(12) as u8;
            let sixth = (chord.root.chroma() + 9) % 12;
            if chord.pcset().contains(pc) || (!is_dominant(chord.quality) && pc == sixth) {
                *barline_hits += 1;
            }
        }

        // Expressive human phrase arch (swells warmly to peak, relaxes naturally on cadence!)
        let progress = (i as f64) / (n_steps.max(2) - 1) as f64;
        let arch = (progress * std::f64::consts::PI).sin();
        let beat_boost = if pos_8 % 2 == 0 { 5.0 } else { -4.0 };
        let vel = (82.0 + 22.0 * arch + beat_boost).round().clamp(72.0, 114.0) as u8;

        // Optional authentic 1-beat Barry Triplet Ornament right at the phrase peak (when d8 == 2 on a beat!)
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
                });
            }
            *cur_midi = clamped_m;
            pos_8 += d8;
            continue;
        }

        // Optional tasteful blues/chromatic grace scoop (never on passing 8ths, only on singing quarter/held notes!)
        let grace = (style == SoloistStyle::BluesSoul || (style == SoloistStyle::Lyrical && is_last))
            && d8 >= 2
            && (i == 0 || is_last)
            && pos_8 >= 1;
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
            });
        }

        // Crisp swing articulation: 8th notes slightly detached (92%), held landing tones warm & full!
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
        });
        *cur_midi = clamped_m;
        pos_8 += d8;
    }

    pos_8
}

/// Compose a complete, period-structured, cross-barline Barry Harris solo with thematic development!
pub fn improvise_barry_solo(
    progression: &Timeline<Chord>,
    start_pitch: Pitch,
    style: SoloistStyle,
    seed: u64,
) -> SoloistChorus {
    let spans = progression.events();
    if spans.is_empty() {
        return SoloistChorus {
            style,
            notes: Vec::new(),
            phrase_windows: Vec::new(),
            devices_used: Vec::new(),
            downbeat_chord_tone_ratio: 1.0,
            barline_resolution_rate: 1.0,
        };
    }

    let total_beats = progression.total_duration().to_f64();
    let total_bars = (total_beats / 4.0).round() as usize;
    let total_q8 = (total_beats * 2.0).round() as i64;

    let mut rng = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(0xBF58_476D_1CE4_E5B9);

    let motif = choose_opening_motif(style, &mut rng);
    let mut cur_midi = (start_pitch.semitones() as i32 + 12).clamp(69, 78);

    let mut notes: Vec<SoloistNote> = Vec::new();
    let mut phrase_windows: Vec<PhraseWindow> = Vec::new();
    let mut devices_used: Vec<String> = Vec::new();
    let mut barline_checks = 0usize;
    let mut barline_hits = 0usize;

    // Divide the full form into authentic 4-bar / 8-bar Musical Periods!
    // (12-bar Blues: 3 x 4-bar Call/Response/Turnaround; 16/32/36/64-bar forms: 8-bar Periods!)
    let period_bars: usize = if total_bars == 12 { 4 } else { 8 };
    let num_periods = (total_bars + period_bars - 1) / period_bars;

    for p_idx in 0..num_periods {
        let p_start_bar = p_idx * period_bars;
        let p_end_bar = ((p_idx + 1) * period_bars).min(total_bars);
        let p_len_bars = p_end_bar - p_start_bar;
        let p_start_8 = (p_start_bar as i64) * 8;
        let p_end_8 = (p_end_bar as i64) * 8;

        // Chorus-level dramatic arc: Period 0 (Opening) -> Period 1 (Development) -> Period 2 (Bridge Peak) -> Final (Climax & Home)!
        let (period_role, reg_lo, reg_hi, tension_period) = if num_periods <= 2 {
            if p_idx == 0 {
                ("Period A · Statement & Motif", 66, 79, false)
            } else {
                ("Period B · Peak & Resolution", 69, 85, true)
            }
        } else if num_periods == 3 {
            // 12-Bar Blues Call -> Response -> Climax Turnaround
            match p_idx {
                0 => ("Blues Call · Opening Riff", 66, 78, false),
                1 => ("Blues IV · Response & Lift", 69, 82, false),
                _ => ("Blues Turnaround · Climax", 71, 85, true),
            }
        } else {
            // Full 32 / 36 / 64-bar AABA / AABC Form!
            let frac = p_idx as f64 / (num_periods - 1) as f64;
            if p_idx == 0 {
                ("A1 · Opening Statement", 66, 78, false)
            } else if frac < 0.55 {
                ("A2 · Motif Development", 68, 81, false)
            } else if p_idx + 1 < num_periods {
                ("B Bridge · Upper-Register Peak", 71, 86, true)
            } else {
                ("Final A/C · Climax & Home Cadence", 68, 84, true)
            }
        };

        // ---------------------------------------------------------------------
        // SUB-PHRASE 1: ANTECEDENT (First half of the period — opens with pickup!)
        // ---------------------------------------------------------------------
        let ph1_start = (p_start_8 + motif.pickup_eighths).min(p_end_8 - 2);
        let (durs1, cont1, dev1, det1, trip1, enc1) = match p_idx {
            0 => (
                motif.dur_eighths.clone(),
                motif.contour.clone(),
                "🎵 Thematic Motif (Antecedent)",
                "Establishing the solo's opening rhythmic & melodic motif with generous breathing room.",
                false,
                false,
            ),
            1 => {
                // Develop the EXACT motif from A1 with an extended bebop tail!
                let mut d = motif.dur_eighths.clone();
                let mut c = motif.contour.clone();
                if style != SoloistStyle::Lyrical {
                    d.extend_from_slice(&[1, 1, 1, 2]);
                    c.extend_from_slice(&[1, -1, -1, 0]);
                }
                (
                    d,
                    c,
                    "🗣️ Motif Callback & Variation",
                    "Echoing & expanding the A1 opening motif across the new harmonic colors.",
                    style == SoloistStyle::Bebop,
                    true,
                )
            }
            _ if tension_period => {
                // Bridge / Climax: cross-barline Barry Pivot + Tritone's Minor (bII m6) surge!
                let dom_hint = chord_at_beat(progression, (ph1_start as f64 * 0.5) + 2.0);
                let b2_name = pc_name(dom_hint.root.chroma() as i32 + 1);
                let det_owned = if is_dominant(dom_hint.quality) {
                    format!("Unleashing {b2_name}m6 (Tritone's Minor) & Barry pivot arches across the barline!")
                } else {
                    "Lifting into the upper register with a cross-barline Barry Pivot & 4-note surround!".into()
                };
                devices_used.push("✨ Bridge Pivot & Tritone Minor".into());
                let (d_b, c_b): (Vec<i64>, Vec<i32>) = match style {
                    SoloistStyle::Lyrical => (vec![1, 2, 1, 1, 1, 3, 2], vec![0, 2, 1, -1, -1, 1, -1]),
                    SoloistStyle::BluesSoul => (vec![1, 2, 1, 1, 2, 1, 3], vec![0, 2, 1, -1, 1, -1, -1]),
                    SoloistStyle::Bebop => (vec![1, 1, 1, 1, 2, 1, 1, 1, 1, 3], vec![0, -3, 1, 1, 1, -1, -1, -1, 1, 0]),
                };
                let end1 = realize_phrase(
                    progression,
                    ph1_start,
                    p_end_8.min(total_q8),
                    &d_b,
                    &c_b,
                    &mut cur_midi,
                    reg_lo,
                    reg_hi,
                    style,
                    true,
                    true,
                    true,
                    "✨ Bridge Arch · Tritone Minor",
                    &det_owned,
                    period_role,
                    &mut notes,
                    &mut barline_checks,
                    &mut barline_hits,
                );
                phrase_windows.push(PhraseWindow {
                    start_beat: ph1_start as f64 * 0.5,
                    end_beat: end1 as f64 * 0.5,
                    period_role: period_role.into(),
                });
                // Breathe 2–3 beats, then build the Consequent resolution into the next period!
                let breath_8 = if style == SoloistStyle::Lyrical { 5 } else { 4 };
                let ph2_start = end1 + breath_8;
                if ph2_start + 5 <= p_end_8.min(total_q8) && p_len_bars >= 6 {
                    let (d2, c2): (Vec<i64>, Vec<i32>) = match style {
                        SoloistStyle::Lyrical => (vec![1, 2, 1, 1, 4], vec![0, -1, -1, -1, 0]),
                        SoloistStyle::BluesSoul => (vec![1, 1, 2, 1, 1, 3], vec![0, 1, -1, -1, -1, 0]),
                        SoloistStyle::Bebop => (vec![1, 1, 1, 1, 1, 1, 1, 3], vec![0, 1, -1, -1, -1, -1, 1, 0]),
                    };
                    let dev2 = if p_idx + 1 == num_periods {
                        "🌬️ 5–4–3–2 Home Cadence"
                    } else {
                        "🎯 Consequent → Next Period"
                    };
                    let det2 = if p_idx + 1 == num_periods {
                        "Barry 5–4–3–2 resolution settling cleanly onto home tonic with a final breath."
                    } else {
                        "Answering the Bridge climax with a Barry half-step descent & barline enclosure."
                    };
                    devices_used.push(dev2.into());
                    let end2 = realize_phrase(
                        progression,
                        ph2_start,
                        p_end_8.min(total_q8),
                        &d2,
                        &c2,
                        &mut cur_midi,
                        reg_lo,
                        reg_hi,
                        style,
                        false,
                        true,
                        true,
                        dev2,
                        det2,
                        period_role,
                        &mut notes,
                        &mut barline_checks,
                        &mut barline_hits,
                    );
                    phrase_windows.push(PhraseWindow {
                        start_beat: ph2_start as f64 * 0.5,
                        end_beat: end2 as f64 * 0.5,
                        period_role: period_role.into(),
                    });
                }
                continue;
            }
            _ => (
                motif.dur_eighths.clone(),
                motif.contour.clone(),
                "↗ Chords Up, Scales Down",
                "Cross-barline Barry Harris arch balancing ascending chord tones with descending scales.",
                false,
                true,
            ),
        };

        devices_used.push(dev1.into());
        let end1 = realize_phrase(
            progression,
            ph1_start,
            p_end_8.min(total_q8),
            &durs1,
            &cont1,
            &mut cur_midi,
            reg_lo,
            reg_hi,
            style,
            trip1,
            false,
            enc1,
            dev1,
            det1,
            period_role,
            &mut notes,
            &mut barline_checks,
            &mut barline_hits,
        );
        phrase_windows.push(PhraseWindow {
            start_beat: ph1_start as f64 * 0.5,
            end_beat: end1 as f64 * 0.5,
            period_role: period_role.into(),
        });

        // ---------------------------------------------------------------------
        // SUB-PHRASE 2: CONSEQUENT ANSWER (After 2–3 beats of real silence!)
        // ---------------------------------------------------------------------
        let breath_8: i64 = match style {
            SoloistStyle::Lyrical => 6,   // 3 full beats of real air so comping answers!
            SoloistStyle::BluesSoul => 5, // 2.5 beats pocket breath!
            SoloistStyle::Bebop => 4,     // 2 full beats crisp breath!
        };
        let ph2_start = end1 + breath_8;
        if ph2_start + 4 <= p_end_8.min(total_q8) && p_len_bars >= 6 {
            let (d2, c2, dev2, det2): (Vec<i64>, Vec<i32>, &str, &str) = match style {
                SoloistStyle::Lyrical => (
                    vec![1, 2, 1, 3, 2],
                    vec![0, 1, -1, -1, 0],
                    "🗣️ Consequent Answer & Hold",
                    "Answering the opening motif with a warm singing resolution & space before the next period.",
                ),
                SoloistStyle::BluesSoul => (
                    vec![1, 1, 2, 1, 1, 3],
                    vec![0, 2, -1, -1, -1, 0],
                    "🔥 Soul Response → 6–5–3",
                    "Answering the blues call with a syncopated gospel 6→5→3 landing.",
                ),
                SoloistStyle::Bebop => (
                    vec![1, 1, 1, 1, 2, 1, 1, 1, 3],
                    vec![0, -3, 1, 1, -1, -1, -1, 1, 0],
                    "↩ Pivot Answer → 🎯 Surround",
                    "Answering with an Octave-Drop Pivot, Barry triplet peak, and 4-note surround into the cadence!",
                ),
            };
            devices_used.push(dev2.into());
            let end2 = realize_phrase(
                progression,
                ph2_start,
                p_end_8.min(total_q8),
                &d2,
                &c2,
                &mut cur_midi,
                reg_lo,
                reg_hi,
                style,
                style == SoloistStyle::Bebop,
                p_idx > 0,
                true,
                dev2,
                det2,
                period_role,
                &mut notes,
                &mut barline_checks,
                &mut barline_hits,
            );
            phrase_windows.push(PhraseWindow {
                start_beat: ph2_start as f64 * 0.5,
                end_beat: end2 as f64 * 0.5,
                period_role: period_role.into(),
            });

            // On long 16-bar periods (e.g. Cherokee 64-bar form), add a 3rd bridging sentence!
            let ph3_start = end2 + breath_8;
            if ph3_start + 6 <= p_end_8.min(total_q8) {
                let (d3, c3): (Vec<i64>, Vec<i32>) = match style {
                    SoloistStyle::Lyrical => (vec![1, 2, 1, 2, 3], vec![0, 1, 1, -1, 0]),
                    _ => (vec![1, 1, 1, 1, 1, 1, 3], vec![0, 2, -1, -1, -1, 1, 0]),
                };
                let dev3 = "🎯 Turnaround Bridge Link";
                let det3 = "Weaving a cross-barline Barry enclosure into the next 8-bar section!";
                devices_used.push(dev3.into());
                let end3 = realize_phrase(
                    progression,
                    ph3_start,
                    p_end_8.min(total_q8),
                    &d3,
                    &c3,
                    &mut cur_midi,
                    reg_lo,
                    reg_hi,
                    style,
                    false,
                    true,
                    true,
                    dev3,
                    det3,
                    period_role,
                    &mut notes,
                    &mut barline_checks,
                    &mut barline_hits,
                );
                phrase_windows.push(PhraseWindow {
                    start_beat: ph3_start as f64 * 0.5,
                    end_beat: end3 as f64 * 0.5,
                    period_role: period_role.into(),
                });
            }
        }
    }

    notes.sort_by(|a, b| a.onset.cmp(&b.onset));

    let mut downbeats = 0usize;
    let mut chord_hits = 0usize;
    for n in &notes {
        let b = n.onset.to_f64();
        if b.fract().abs() < 0.02 {
            let chord = chord_at_beat(progression, b);
            downbeats += 1;
            let pc = n.pitch.chroma();
            let sixth = (chord.root.chroma() + 9) % 12;
            if chord.pcset().contains(pc) || pc == sixth {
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

    SoloistChorus {
        style,
        notes,
        phrase_windows,
        devices_used,
        downbeat_chord_tone_ratio: downbeat_ratio,
        barline_resolution_rate: resolution_rate,
    }
}
