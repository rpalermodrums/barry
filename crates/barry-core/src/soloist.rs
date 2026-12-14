//! Authentic Barry Harris Master Soloist Engine.
//!
//! Replaces monotonic downward scale runs with true jazz improvisation grounded in
//! Barry Harris's workshop canon:
//! - **Chords Up, Scales Down**: ascends via chord/pivot/triad/diminished arpeggios and
//!   descends gracefully via Barry's half-step parity rules + triplet turns.
//! - **Barline Guide-Tone Gravity**: always looks ahead to the next chord's 3rd or 7th,
//!   connecting barlines with 3-note chromatic enclosures, dominant `b9` diminished resolutions,
//!   or swinging `"and"-of-4` anticipatory holds.
//! - **Conversational Sentence Structure & Motifs**: weaves 2-to-4-bar arches, motific
//!   call-and-response echoes, sustained singing target notes, and real breathing rests —
//!   with zero mid-phrase octave-teleport jumps.

use amadeus_core::{Chord, ChordQuality, Pitch, Rational, SpellingPreference, Timeline};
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
    /// Human-readable Barry Harris improvisation device driving this note/phrase.
    pub device: String,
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

/// Primary 8-note Barry Harris scale pitch classes (plus chord-tone mask) for a chord.
fn barry_pitch_pool(chord: &Chord, lo: i32, hi: i32) -> (Vec<i32>, Vec<i32>, SixthDimScale) {
    let scale = map_chord_to_scales(chord)
        .into_iter()
        .next()
        .map(|m| m.scale)
        .unwrap_or_else(|| SixthDimScale::major6(chord.root));

    let family = BebopScaleFamily::from_chord(chord);
    let base_scale = family.base_scale(chord.root);

    // 7-note diatonic / bebop scale tones inside [lo, hi]
    let mut scale_midis: Vec<i32> = Vec::new();
    let scale_pcs: Vec<u8> = base_scale
        .pitch_classes()
        .into_iter()
        .map(|p| p.chroma())
        .collect();
    for m in lo..=hi {
        let pc = (m % 12) as u8;
        if scale_pcs.contains(&pc) {
            scale_midis.push(m);
        }
    }

    // Chord tones (root, 3rd, 5th, 6th/7th) inside [lo, hi]
    let mut chord_pcs: Vec<u8> = chord.pitch_classes().into_iter().map(|p| p.chroma()).collect();
    // Include the Barry 6th as a warm tonic chord tone on major/minor chords!
    let sixth_pc = (chord.root.chroma() + 9) % 12;
    if !is_dominant(chord.quality) && !chord_pcs.contains(&sixth_pc) {
        chord_pcs.push(sixth_pc);
    }
    let mut chord_midis: Vec<i32> = Vec::new();
    for m in lo..=hi {
        let pc = (m % 12) as u8;
        if chord_pcs.contains(&pc) {
            chord_midis.push(m);
        }
    }
    if scale_midis.is_empty() {
        scale_midis = (lo..=hi).step_by(2).collect();
    }
    if chord_midis.is_empty() {
        chord_midis = scale_midis.clone();
    }
    (scale_midis, chord_midis, scale)
}

/// Find the closest sweet guide tone (3rd prioritized, then 7th/6th, then 5th) of `chord`
/// near `ref_midi` inside the singing register `[66, 84]`.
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

/// Step up or down by `delta` degrees within `sorted_pool` from the nearest pitch to `cur_midi`.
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

/// Build a Barry Harris half-step descent (inserting chromatic passing tone between 1–7 or 5–4
/// so chord tones stay locked to downbeats!) smoothly aimed toward `target_midi`.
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

    // Classic Barry half-step insertion rule:
    // - Dominant 7: half-step between root and b7 (or 2 and 1 if needed)
    // - Major / Minor: half-step between 6 and 5 (b6 passing tone!)
    let root_pc = chord.root.chroma() as i32;
    let half_step_after_pc = if is_dominant(chord.quality) {
        root_pc // descending from root -> M7 -> b7!
    } else {
        (root_pc + 9) % 12 // descending from 6 -> b6 -> 5!
    };

    let mut inserted_chromatic = false;
    while out.len() < count {
        let cur_pc = cur.rem_euclid(12);
        let next_diat = step_in_pool(scale_pool, cur, -1);
        // Insert Barry's signature chromatic half-step when descending across a whole step
        // at the characteristic passing point (keeps chord tones on downbeats!)
        if !inserted_chromatic && cur_pc == half_step_after_pc && (cur - next_diat) == 2 {
            cur -= 1;
            inserted_chromatic = true;
            out.push(cur);
            if out.len() < count {
                cur = next_diat;
                out.push(cur);
            }
        } else if next_diat < cur {
            cur = next_diat;
            out.push(cur);
        } else {
            // Reached bottom of singing range -> rebound cleanly up a chord tone!
            cur = step_in_pool(chord_pool, cur, 2);
            out.push(cur);
        }
    }
    out
}

/// Build a Barry Harris Dominant `b9` Diminished Arpeggio (`3 - 5 - b7 - b9`) ascending or descending!
fn build_dom_dim_arpeggio(chord: &Chord, start_midi: i32, ascending: bool, lo: i32, hi: i32) -> Vec<i32> {
    let root_pc = chord.root.chroma() as i32;
    let dim_pcs = [
        (root_pc + 4) % 12,  // 3rd
        (root_pc + 7) % 12,  // 5th
        (root_pc + 10) % 12, // b7
        (root_pc + 1) % 12,  // b9
    ];
    let mut pool: Vec<i32> = (lo..=hi)
        .filter(|m| dim_pcs.contains(&m.rem_euclid(12)))
        .collect();
    if pool.is_empty() {
        return vec![start_midi];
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
    // Avoid flat repeats at range boundaries
    if out.len() >= 2 && out[out.len() - 1] == out[out.len() - 2] {
        pool.reverse();
    }
    out
}

/// Build a 3-note Barry Harris Enclosure leading directly into `target_midi` on the next Beat 1:
/// `(scale_above, half_step_below)` -> lands on `target_midi`!
fn enclosure_approach(target_midi: i32, scale_pool: &[i32]) -> [i32; 2] {
    let above = step_in_pool(scale_pool, target_midi + 2, 0).max(target_midi + 1);
    let below = target_midi - 1;
    [above, below]
}

/// Compose a complete, singing, arch-contoured, barline-targeted Barry Harris solo over `progression`.
pub fn improvise_barry_solo(
    progression: &Timeline<Chord>,
    start_pitch: Pitch,
    style: SoloistStyle,
    seed: u64,
) -> SoloistChorus {
    const LO: i32 = 66; // F#4 — always cleanly above comping pocket!
    const HI: i32 = 85; // Db6 — singing trumpet/alto/piano sweet spot!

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

    let mut cur_midi = (start_pitch.semitones() as i32).clamp(70, 80);
    // Align opening note to a strong guide tone of Bar 1
    cur_midi = pick_guide_target(&spans[0].value, cur_midi, 69, 81);

    let mut notes: Vec<SoloistNote> = Vec::new();
    let mut devices_used: Vec<String> = Vec::new();

    // Remember the last motif's relative pitch contour & rhythmic cells for true Call-and-Response!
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

        // If the previous bar targeted a guide tone for this Beat 1, start RIGHT on it!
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

        // Look ahead to the NEXT chord's guide tone (3rd or 7th) so our phrase has real harmonic gravity!
        let next_target = pick_guide_target(next_chord, cur_midi, LO + 2, HI - 2);

        // Determine sentence position (4-bar musical sentences!)
        let phrase_slot = idx % 4;
        let roll = lcg(&mut rng) % 100;

        // If previous bar anticipated Beat 1 on the "and of 4", skip Beat 1 here (note is already ringing!)
        let start_beat_off = if anticipated_next {
            anticipated_next = false;
            r1
        } else {
            Rational::ZERO
        };

        // Helper to push a note with tasteful optional blues/chromatic grace scoop
        let mut push_note = |onset: Rational, dur: Rational, midi: i32, vel: u8, dev: &str, grace: bool| {
            let m = midi.clamp(LO, HI);
            if grace && onset >= r1_8 {
                notes.push(SoloistNote {
                    onset: onset - r1_8,
                    duration: r1_8,
                    pitch: midi_to_pitch(m - 1),
                    velocity: vel.saturating_sub(20),
                    device: dev.into(),
                });
            }
            notes.push(SoloistNote {
                onset,
                duration: dur,
                pitch: midi_to_pitch(m),
                velocity: vel,
                device: dev.into(),
            });
        };

        // =====================================================================
        // FAST 2-BEAT HARMONIC RHYTHM (Rhythm Changes, Giant Steps, Turnarounds)
        // =====================================================================
        if beats <= 2 {
            let on = span.onset;
            if start_beat_off > Rational::ZERO {
                // Already ringing from anticipation -> crisp 2-note enclosure into next chord!
                let enc = enclosure_approach(next_target, &scale_pool);
                let dev = "🎯 Enclosure → Next 3rd";
                devices_used.push(dev.into());
                push_note(on + r1, r1_2, enc[0], 92, dev, false);
                push_note(on + r3_2, r1_2, enc[1], 96, dev, false);
                pending_target = Some(next_target);
                continue;
            }

            if is_dominant(chord.quality) {
                // Barry Dominant b9 Diminished 4-eighth burst resolving smoothly to Tonic!
                let dim = build_dom_dim_arpeggio(chord, cur_midi, cur_midi < 75, LO, HI);
                let dev = "✨ Dom b9 Dim7 Arp";
                devices_used.push(dev.into());
                for (k, &m) in dim.iter().take(4).enumerate() {
                    let vel = 90 + (k as u8 * 4);
                    push_note(on + Rational::from_int(k as i64) * r1_2, r1_2, m, vel, dev, false);
                }
                pending_target = Some(next_target);
            } else if cur_midi < 73 {
                // Chords Up: bright 3-note chord arpeggio climbing + step into next target!
                let dev = "↗ Chord Arpeggio Up";
                devices_used.push(dev.into());
                let p0 = step_in_pool(&chord_pool, cur_midi, 0);
                let p1 = step_in_pool(&chord_pool, p0, 1);
                let p2 = step_in_pool(&chord_pool, p0, 2);
                let enc = enclosure_approach(next_target, &scale_pool);
                push_note(on, r1_2, p0, 96, dev, style == SoloistStyle::BluesSoul);
                push_note(on + r1_2, r1_2, p1, 92, dev, false);
                push_note(on + r1, r1_2, p2, 100, dev, false);
                push_note(on + r3_2, r1_2, enc[1], 94, dev, false);
                pending_target = Some(next_target);
            } else if phrase_slot == 3 && style == SoloistStyle::Lyrical {
                // Singing held target + clean breath!
                let dev = "🌬️ Singing Hold + Breath";
                devices_used.push(dev.into());
                push_note(on, r3_2, cur_midi, 100, dev, false);
                pending_target = Some(next_target);
            } else {
                // Crisp 4-note descent with final chromatic approach into next Beat 1!
                let dev = "↘ Half-Step Link";
                devices_used.push(dev.into());
                let desc = build_barry_descent(chord, &scale_pool, &chord_pool, cur_midi, 3);
                for (k, &m) in desc.iter().enumerate() {
                    push_note(on + Rational::from_int(k as i64) * r1_2, r1_2, m, 98 - (k as u8 * 3), dev, false);
                }
                let approach = if next_target > cur_midi { next_target - 1 } else { next_target + 1 };
                push_note(on + r3_2, r1_2, approach, 94, dev, false);
                pending_target = Some(next_target);
            }
            continue;
        }

        // =====================================================================
        // FULL 4-BEAT OR 8-BEAT CHORD SPAN (Singing Arches, Motifs & Breathing!)
        // =====================================================================
        let sub_bars = (beats / 4).max(1);
        for sb in 0..sub_bars {
            let bar_on = span.onset + Rational::from_int(sb * 4);
            let is_last_sub = sb + 1 == sub_bars;
            let bar_target = if is_last_sub {
                next_target
            } else {
                // Within an 8-beat chord, move gracefully to another guide tone!
                step_in_pool(&chord_pool, cur_midi, if cur_midi < 75 { 1 } else { -1 })
            };
            let local_start = if sb == 0 { start_beat_off } else { Rational::ZERO };

            match style {
                // -------------------------------------------------------------
                // STYLE 1: LYRICAL (Miles / Hank Mobley / Bill Evans Singing!)
                // Long held guide tones, 2-bar call-and-response motifs, air!
                // -------------------------------------------------------------
                SoloistStyle::Lyrical => {
                    if phrase_slot == 3 && is_last_sub {
                        // Sentence landing: sing the resolved guide tone for 2 full beats, then BREATHE 2 beats!
                        let dev = "🌬️ Target Hold & Breath";
                        devices_used.push(dev.into());
                        push_note(bar_on + local_start, r2, cur_midi, 102, dev, true);
                        pending_target = Some(bar_target);
                        last_motif_steps = None;
                    } else if let Some(ref motif) = last_motif_steps.clone() {
                        // Call-and-Response ECHO: answer the previous bar's motif on the new chord!
                        let dev = "🗣️ Motific Answer → Target";
                        devices_used.push(dev.into());
                        let m0 = step_in_pool(&chord_pool, cur_midi, 0);
                        let m1 = step_in_pool(&scale_pool, m0, motif.get(1).copied().unwrap_or(1));
                        let m2 = step_in_pool(&scale_pool, m0, motif.get(2).copied().unwrap_or(2));
                        // Anticipate NEXT bar's guide tone (`bar_target`) on the "and" of 4 and hold across Beat 1!
                        push_note(bar_on + r1_2, r1_2, m0, 90, dev, false);
                        push_note(bar_on + r1, r1, m1, 98, dev, false);
                        push_note(bar_on + r2, r1_2, m2, 94, dev, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r3_2, bar_target, 104, dev, false);
                        anticipated_next = is_last_sub;
                        pending_target = Some(bar_target);
                        last_motif_steps = None;
                    } else if cur_midi < 74 {
                        // Lyrical ascending chord melody (remember motif for next bar's echo!)
                        let dev = "🎵 Lyrical Triad Lift";
                        devices_used.push(dev.into());
                        let p0 = step_in_pool(&chord_pool, cur_midi, 0);
                        let p1 = step_in_pool(&chord_pool, p0, 1);
                        let p2 = step_in_pool(&chord_pool, p0, 2);
                        let p3 = step_in_pool(&scale_pool, p2, -1);
                        push_note(bar_on + local_start, r1, p0, 94, dev, true);
                        push_note(bar_on + r1, r1_2, p1, 90, dev, false);
                        push_note(bar_on + r3_2, r3_2, p2, 106, dev, false);
                        push_note(bar_on + Rational::from_int(3), r1, p3, 92, dev, false);
                        last_motif_steps = Some(vec![0, 2, 3]);
                        pending_target = Some(bar_target);
                    } else {
                        // Singing descending phrase with warm Barry triplet turn & enclosure!
                        let dev = "🎵 Triplet Turn → Enclosure";
                        devices_used.push(dev.into());
                        let top = cur_midi;
                        let upper = step_in_pool(&scale_pool, top, 1);
                        let mid = step_in_pool(&scale_pool, top, -1);
                        let enc = enclosure_approach(bar_target, &scale_pool);
                        // Gentle breath on beat 1, then lyrical triplet ornament on beat 2!
                        push_note(bar_on + r1, r1_3, top, 98, dev, false);
                        push_note(bar_on + r1 + r1_3, r1_3, upper, 94, dev, false);
                        push_note(bar_on + r1 + r1_3 + r1_3, r1_3, top, 96, dev, false);
                        push_note(bar_on + r2, r1, mid, 102, dev, false);
                        push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 92, dev, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 96, dev, false);
                        last_motif_steps = Some(vec![0, -1, -2]);
                        pending_target = Some(bar_target);
                    }
                }

                // -------------------------------------------------------------
                // STYLE 2: BLUES & SOUL POCKET (Wynton Kelly / Bobby Timmons!)
                // b3->3 scoops, repeating groovy riffs, gospel 6th turns!
                // -------------------------------------------------------------
                SoloistStyle::BluesSoul => {
                    let root_pc = chord.root.chroma() as i32;
                    // Anchor smoothly near `cur_midi` so Bridge-to-A transitions never leap abruptly!
                    let third_m = pick_guide_target(chord, cur_midi.clamp(70, 79), LO + 2, HI - 4);
                    let fifth_m = step_in_pool(&chord_pool, third_m, 1);
                    let sixth_m = (third_m..=HI)
                        .find(|m| m.rem_euclid(12) == (root_pc + 9) % 12)
                        .unwrap_or(fifth_m + 2)
                        .min(HI);

                    if phrase_slot == 3 && is_last_sub {
                        // Soulful 6 -> 5 -> 3 sigh + 1.5-beat pocket breath!
                        let dev = "🔥 Gospel 6→5→3 Resolve";
                        devices_used.push(dev.into());
                        push_note(bar_on + local_start, r1_2, sixth_m, 106, dev, true);
                        push_note(bar_on + r1_2, r1_2, fifth_m, 98, dev, false);
                        push_note(bar_on + r1, r3_2, third_m, 104, dev, false);
                        pending_target = Some(bar_target);
                    } else if roll < 45 {
                        // Catchy syncopated Blues Scoop Riff ("and of 1" punch + held 5th + blues slide!)
                        let dev = "🔥 Blues Scoop Riff";
                        devices_used.push(dev.into());
                        push_note(bar_on + r1_2, r1_2, third_m, 102, dev, true);
                        push_note(bar_on + r1, r1, fifth_m, 108, dev, false);
                        push_note(bar_on + r2, r1_2, sixth_m, 100, dev, false);
                        push_note(bar_on + Rational::new(5, 2).unwrap(), r1, fifth_m, 96, dev, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, third_m, 98, dev, true);
                        pending_target = Some(bar_target);
                    } else if is_dominant(chord.quality) {
                        // Soulful Dominant b9 Diminished turnaround!
                        let dev = "✨ Blues Dim7 Tension";
                        devices_used.push(dev.into());
                        let dim = build_dom_dim_arpeggio(chord, third_m, true, LO, HI);
                        push_note(bar_on + r1_2, r1_2, dim[0], 96, dev, true);
                        push_note(bar_on + r1, r1_2, dim[1], 100, dev, false);
                        push_note(bar_on + r3_2, r1_2, dim[2], 104, dev, false);
                        push_note(bar_on + r2, r1, dim[3], 110, dev, false);
                        let enc = enclosure_approach(bar_target, &scale_pool);
                        push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 96, dev, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, false);
                        pending_target = Some(bar_target);
                    } else {
                        // Double-hit rhythmic pocket call!
                        let dev = "🔥 Syncopated Soul Call";
                        devices_used.push(dev.into());
                        push_note(bar_on + local_start, r3_4, fifth_m, 106, dev, true);
                        push_note(bar_on + r1, r1_2, sixth_m, 98, dev, false);
                        push_note(bar_on + r3_2, r1, fifth_m, 104, dev, false);
                        // Anticipate next chord's guide tone on "and of 4"!
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r3_2, bar_target, 108, dev, true);
                        anticipated_next = is_last_sub;
                        pending_target = Some(bar_target);
                    }
                }

                // -------------------------------------------------------------
                // STYLE 3: AUTHENTIC BARRY HARRIS BEBOP
                // Chords/Pivots/Triads UP -> Triplet Turn -> Half-Step Scale DOWN
                // -> Barline Enclosure -> Clean Breathing Rest!
                // -------------------------------------------------------------
                SoloistStyle::Bebop => {
                    if phrase_slot == 3 && is_last_sub {
                        // Resolve sentence cleanly with 5-4-3-2 landing + 1.5-beat breath!
                        let dev = "🌬️ Cadence Resolve & Breath";
                        devices_used.push(dev.into());
                        let desc = build_barry_descent(chord, &scale_pool, &chord_pool, cur_midi, 4);
                        push_note(bar_on + local_start, r1_2, desc[0], 102, dev, false);
                        if local_start == Rational::ZERO {
                            push_note(bar_on + r1_2, r1_2, desc[1], 96, dev, false);
                            push_note(bar_on + r1, r1_2, desc[2], 94, dev, false);
                            push_note(bar_on + r3_2, r3_2, desc[3], 104, dev, false);
                        } else {
                            push_note(bar_on + r3_2, r3_2, desc[2], 104, dev, false);
                        }
                        pending_target = Some(bar_target);
                    } else if is_dominant(chord.quality) {
                        // Barry's signature Dominant b9 Diminished Arpeggio UP -> Half-Step resolve into Tonic!
                        let dev = "✨ Dom b9 Dim7 → Tonic 3rd";
                        devices_used.push(dev.into());
                        let asc = cur_midi < 78;
                        let dim = build_dom_dim_arpeggio(chord, cur_midi, asc, LO, HI);
                        let enc = enclosure_approach(bar_target, &scale_pool);
                        if local_start == Rational::ZERO {
                            // Upbeat "and of 1" launch into 4-note dim arpeggio + 3-note enclosure!
                            push_note(bar_on + r1_2, r1_2, dim[0], 94, dev, false);
                            push_note(bar_on + r1, r1_2, dim[1], 98, dev, false);
                            push_note(bar_on + r3_2, r1_2, dim[2], 104, dev, false);
                            push_note(bar_on + r2, r1_2, dim[3], 110, dev, false);
                            let mid = step_in_pool(&scale_pool, dim[3], -1);
                            push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, mid, 98, dev, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 94, dev, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, false);
                        } else {
                            push_note(bar_on + r1, r1_2, dim[0], 96, dev, false);
                            push_note(bar_on + r3_2, r1_2, dim[1], 102, dev, false);
                            push_note(bar_on + r2, r1_2, dim[2], 108, dev, false);
                            push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, dim[3], 104, dev, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 94, dev, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, false);
                        }
                        pending_target = Some(bar_target);
                    } else if cur_midi < 75 {
                        // CHORDS UP, SCALES DOWN! Classic Barry Harris Pivot/Triad Climb -> Graceful Turn!
                        let dev = "↗ Pivot/Triad Up → ↘ Scale Down";
                        devices_used.push(dev.into());
                        let p0 = step_in_pool(&chord_pool, cur_midi, 0);
                        let p1 = step_in_pool(&chord_pool, p0, 1);
                        let p2 = step_in_pool(&chord_pool, p0, 2);
                        let p3 = step_in_pool(&chord_pool, p0, 3);
                        let peak = p3.min(HI);
                        let d1 = step_in_pool(&scale_pool, peak, -1);
                        let enc = enclosure_approach(bar_target, &scale_pool);

                        if local_start == Rational::ZERO {
                            // Classic Barry Pivot / Arpeggio climbing UP across beats 1-2, then turning DOWN!
                            push_note(bar_on, r1_2, p0, 96, dev, is_minor(chord.quality));
                            push_note(bar_on + r1_2, r1_2, p1, 92, dev, false);
                            push_note(bar_on + r1, r1_2, p2, 100, dev, false);
                            push_note(bar_on + r3_2, r1_2, peak, 108, dev, false);
                            // Crisp Barry triplet turn at the peak OR smooth step down!
                            push_note(bar_on + r2, r1_2, d1, 102, dev, false);
                            push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, step_in_pool(&scale_pool, d1, -1), 96, dev, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 94, dev, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, false);
                        } else {
                            push_note(bar_on + r1, r1_2, p0, 94, dev, false);
                            push_note(bar_on + r3_2, r1_2, p1, 98, dev, false);
                            push_note(bar_on + r2, r1_2, p2, 104, dev, false);
                            push_note(bar_on + Rational::new(5, 2).unwrap(), r1_2, peak, 108, dev, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 96, dev, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, false);
                        }
                        pending_target = Some(bar_target);
                    } else if roll < 45 {
                        // Barry Triplet Ornament at peak -> Half-Step Scale Descent -> Anticipatory Hold!
                        let dev = "🌀 Barry Triplet → Half-Step Scale";
                        devices_used.push(dev.into());
                        let top = cur_midi;
                        let upper = step_in_pool(&scale_pool, top, 1);
                        let desc = build_barry_descent(chord, &scale_pool, &chord_pool, top, 5);
                        if local_start == Rational::ZERO {
                            push_note(bar_on, r1_3, top, 104, dev, false);
                            push_note(bar_on + r1_3, r1_3, upper, 96, dev, false);
                            push_note(bar_on + r1_3 + r1_3, r1_3, top, 100, dev, false);
                            for (k, &m) in desc.iter().skip(1).take(4).enumerate() {
                                push_note(
                                    bar_on + r1 + Rational::from_int(k as i64) * r1_2,
                                    r1_2,
                                    m,
                                    98 - (k as u8 * 3),
                                    dev,
                                    false,
                                );
                            }
                            // Syncopated "and of 4" anticipation into the next chord's 3rd!
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r3_2, bar_target, 106, dev, false);
                            anticipated_next = is_last_sub;
                        } else {
                            push_note(bar_on + r1, r1_3, top, 102, dev, false);
                            push_note(bar_on + r1 + r1_3, r1_3, upper, 96, dev, false);
                            push_note(bar_on + r1 + r1_3 + r1_3, r1_3, top, 100, dev, false);
                            let enc = enclosure_approach(bar_target, &scale_pool);
                            push_note(bar_on + r2, r1, desc[1], 98, dev, false);
                            push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 94, dev, false);
                            push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, false);
                        }
                        pending_target = Some(bar_target);
                    } else {
                        // Crisp Upbeat "and of 1" Half-Step Descent -> 3-Note Barline Enclosure!
                        let dev = "↘ Half-Step Scale → 🎯 Enclosure";
                        devices_used.push(dev.into());
                        let desc = build_barry_descent(chord, &scale_pool, &chord_pool, cur_midi, 5);
                        let enc = enclosure_approach(bar_target, &scale_pool);
                        let start_k = if local_start == Rational::ZERO { 1 } else { 2 };
                        for (j, &m) in desc.iter().take(6 - start_k).enumerate() {
                            let pos = Rational::from_int((start_k + j) as i64) * r1_2;
                            push_note(bar_on + pos, r1_2, m, 98 - (j as u8 * 2), dev, false);
                        }
                        push_note(bar_on + Rational::from_int(3), r1_2, enc[0], 94, dev, false);
                        push_note(bar_on + Rational::new(7, 2).unwrap(), r1_2, enc[1], 100, dev, false);
                        pending_target = Some(bar_target);
                    }
                }
            }
            cur_midi = bar_target;
        }
    }

    // Sort & compute real Barry Harris harmonic quality metrics (downbeat chord-tone lock & barline resolution!)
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
