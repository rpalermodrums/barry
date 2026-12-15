//! Interactive Trading-4s Practice Partner & Live Barry Harris Coach Engine.
//!
//! Captures a musician's live 4-bar Web MIDI / keyboard solo, audits it through Barry Harris's
//! 6th-diminished & rhythmic-parity rules, extracts the player's own melodic motif DNA, and
//! generates a reactive 4-bar Barry Harris answering solo that quotes, adapts, and develops
//! what the player JUST played!

use amadeus_core::{Chord, Pitch, Rational, SpellingPreference, SymbolStyle, Timeline};
use serde::{Deserialize, Serialize};

use crate::jam::JamNote;
use crate::sixth_dim::map_chord_to_scales;
use crate::weimar::{analyze_solo_weimar, WeimarSoloProfile};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PlayerNote {
    /// Onset in beats relative to the start of the player's trade window (`0.0 .. trade_bars*4.0`).
    pub onset_beat: f64,
    pub duration_beats: f64,
    pub midi: u8,
    pub velocity: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerTakeAudit {
    pub note_count: usize,
    pub downbeat_chord_tone_pct: f64,
    pub sixth_dim_fit_pct: f64,
    pub guide_tone_hits: usize,
    pub half_step_runs: usize,
    pub space_ratio: f64,
    pub overall_score: f64,
    pub extracted_motif_intervals: Vec<i8>,
    pub motif_summary: String,
    pub coaching_tips: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReactiveTradeResponse {
    pub audit: PlayerTakeAudit,
    pub weimar_profile: WeimarSoloProfile,
    pub answer_start_bar: usize,
    pub answer_bar_count: usize,
    pub answer_strategy: String,
    pub answer_notes: Vec<JamNote>,
    pub answer_bar_summaries: Vec<String>,
}

fn chord_at_wrapped_beat(prog: &Timeline<Chord>, beat: f64) -> Option<&Chord> {
    let evs = prog.events();
    if evs.is_empty() {
        return None;
    }
    let total = prog.total_duration().to_f64().max(4.0);
    let wrapped = if beat.is_finite() {
        beat.rem_euclid(total)
    } else {
        0.0
    };
    let idx = evs.partition_point(|ev| ev.onset.to_f64() <= wrapped + 1e-4);
    if idx > 0 {
        let cand = &evs[idx - 1];
        if wrapped < cand.end().to_f64() - 1e-4 {
            return Some(&cand.value);
        }
    }
    Some(&evs[0].value)
}

fn scale_pcs_for_chord(chord: &Chord) -> Vec<u8> {
    if let Some(m) = map_chord_to_scales(chord).first() {
        let mut pcs = m.scale.tonic_chord().pcset().to_vec();
        for pc in m.scale.diminished_chord().pcset().to_vec() {
            if !pcs.contains(&pc) {
                pcs.push(pc);
            }
        }
        pcs
    } else {
        chord.pcset().to_vec()
    }
}

fn snap_midi_to_pcs(target_midi: i32, allowed_pcs: &[u8]) -> i32 {
    let clamped = target_midi.clamp(55, 86);
    if allowed_pcs.is_empty() {
        return clamped;
    }
    let mut best = clamped;
    let mut best_dist = 99;
    for delta in [0, -1, 1, -2, 2, -3, 3] {
        let cand = (clamped + delta).clamp(55, 86);
        let pc = cand.rem_euclid(12) as u8;
        if allowed_pcs.contains(&pc) && delta.abs() < best_dist {
            best = cand;
            best_dist = delta.abs();
        }
    }
    best
}

fn pitch_flat(midi: i32) -> Pitch {
    Pitch::from_midi(midi.clamp(36, 100) as u8, SpellingPreference::Flat)
        .unwrap_or_else(|_| "G4".parse().unwrap())
}

/// Audit a player's live 4-bar solo and synthesize a reactive 4-bar Barry Harris answering solo
/// quoting & developing the player's own melodic motif!
pub fn respond_to_player_fours(
    player_notes: &[PlayerNote],
    progression: &Timeline<Chord>,
    user_start_bar: usize,
    trade_bars: usize,
    seed: u64,
) -> ReactiveTradeResponse {
    let bars = trade_bars.clamp(2, 8);
    let trade_beats = (bars as f64) * 4.0;
    let user_base_beat = (user_start_bar as f64) * 4.0;
    let answer_start_bar = user_start_bar + bars;
    let answer_base_beat = (answer_start_bar as f64) * 4.0;

    if progression.events().is_empty() {
        return ReactiveTradeResponse {
            audit: PlayerTakeAudit {
                note_count: 0,
                downbeat_chord_tone_pct: 0.0,
                sixth_dim_fit_pct: 0.0,
                guide_tone_hits: 0,
                half_step_runs: 0,
                space_ratio: 1.0,
                overall_score: 0.0,
                extracted_motif_intervals: Vec::new(),
                motif_summary: "Empty chord progression — load a chart to trade 4s.".into(),
                coaching_tips: vec!["Add at least one chord bar to begin trading 4s.".into()],
            },
            weimar_profile: analyze_solo_weimar(&[], trade_beats),
            answer_start_bar,
            answer_bar_count: bars,
            answer_strategy: "Idle (no active chart)".into(),
            answer_notes: Vec::new(),
            answer_bar_summaries: Vec::new(),
        };
    }

    let mut sorted: Vec<PlayerNote> = player_notes
        .iter()
        .copied()
        .filter(|n| {
            n.onset_beat.is_finite()
                && n.onset_beat >= -0.25
                && n.onset_beat < trade_beats + 0.25
        })
        .map(|n| PlayerNote {
            duration_beats: if n.duration_beats.is_finite() {
                n.duration_beats.clamp(0.1, 8.0)
            } else {
                0.5
            },
            ..n
        })
        .collect();
    sorted.sort_by(|a, b| a.onset_beat.total_cmp(&b.onset_beat));

    // 1. Audit Player Take against Barry Harris 6th-Dim & Downbeat Parity
    let mut downbeat_total = 0usize;
    let mut downbeat_chord_hits = 0usize;
    let mut sixth_dim_hits = 0usize;
    let mut guide_tone_hits = 0usize;
    let mut half_step_runs = 0usize;

    let grid_len = (trade_beats * 4.0).ceil() as usize;
    let mut active_grid = vec![false; grid_len.max(1)];

    for (idx, n) in sorted.iter().enumerate() {
        let b = n.onset_beat.clamp(0.0, trade_beats - 0.05);
        let Some(ch) = chord_at_wrapped_beat(progression, user_base_beat + b) else {
            continue;
        };
        let pc = n.midi % 12;
        let sd_pcs = scale_pcs_for_chord(ch);
        let chord_pcs = ch.pcset().to_vec();
        let sixth_pc = (ch.root.chroma() + 9) % 12;
        let guides: Vec<u8> = ch.guide_tones().iter().map(|g| g.chroma()).collect();

        if sd_pcs.contains(&pc) {
            sixth_dim_hits += 1;
        }
        if guides.contains(&pc) {
            guide_tone_hits += 1;
        }

        // Check downbeat parity (within ±0.22 beats of an integer beat)
        let frac = b - b.floor();
        if frac <= 0.22 || frac >= 0.78 {
            downbeat_total += 1;
            if chord_pcs.contains(&pc) || pc == sixth_pc {
                downbeat_chord_hits += 1;
            }
        }

        if idx >= 2 {
            let d1 = sorted[idx - 1].midi as i32 - sorted[idx - 2].midi as i32;
            let d2 = n.midi as i32 - sorted[idx - 1].midi as i32;
            if d1.abs() == 1 && d2.abs() == 1 && d1 == d2 {
                half_step_runs += 1;
            }
        }

        let s = (b * 4.0).floor() as usize;
        let e = (((b + n.duration_beats.clamp(0.2, 4.0)) * 4.0).ceil() as usize).min(grid_len);
        for slot in active_grid.iter_mut().take(e).skip(s.min(grid_len)) {
            *slot = true;
        }
    }

    let sounding = active_grid.iter().filter(|&&x| x).count();
    let space_ratio = 1.0 - (sounding as f64 / active_grid.len().max(1) as f64);
    let downbeat_pct = if downbeat_total > 0 {
        (downbeat_chord_hits as f64 / downbeat_total as f64) * 100.0
    } else {
        0.0
    };
    let sd_pct = if !sorted.is_empty() {
        (sixth_dim_hits as f64 / sorted.len() as f64) * 100.0
    } else {
        0.0
    };

    // Extract player's core melodic motif (up to 5 intervals from their clearest phrase)
    let mut motif_intervals: Vec<i8> = Vec::new();
    let mut motif_durations: Vec<f64> = Vec::new();
    if sorted.len() >= 2 {
        let take_n = sorted.len().min(6);
        for w in sorted[..take_n].windows(2) {
            let iv = (w[1].midi as i32 - w[0].midi as i32).clamp(-12, 12) as i8;
            motif_intervals.push(iv);
        }
        for n in &sorted[..take_n] {
            motif_durations.push((n.duration_beats * 2.0).round().clamp(1.0, 4.0) / 2.0);
        }
    }

    // Coaching Tips (warm, specific, actionable Barry Harris feedback!)
    let mut tips = Vec::new();
    let overall_score = if sorted.is_empty() {
        tips.push("You laid out on those 4 bars — jump in on the next trade (use MIDI keyboard or QWERTY A–K)!".into());
        tips.push("Barry tip: start with just 3 notes on the chord's 3rd, 5th, and 6th and leave 2 beats of space.".into());
        0.0
    } else {
        if downbeat_pct >= 72.0 {
            tips.push(format!("Locked-in rhythmic parity ({:.0}% chord tones on downbeats) — your phrases resolve with authority!", downbeat_pct));
        } else {
            tips.push(format!("Downbeat alignment was {:.0}% — try Barry's 1-half-step rule when descending from a non-chord tone so 1–3–5–6/7 snap onto beats 1–2–3–4.", downbeat_pct));
        }
        if guide_tone_hits >= 3 {
            tips.push(format!("Strong guide-tone storytelling ({} 3rd/7th hits) — clearly outlining the changes!", guide_tone_hits));
        } else {
            tips.push("Aim for the 3rd or 7th on Beat 1 of each bar change to make the harmony sing without a bass player.".into());
        }
        if space_ratio < 0.18 {
            tips.push("Give your phrases more breathing room (aim for 25–45% silence so the band can answer you).".into());
        } else if space_ratio <= 0.60 {
            tips.push(format!("Great conversational phrasing ({:.0}% breathing space — Miles & Sonny Rollins pocket!).", space_ratio * 100.0));
        }
        if half_step_runs >= 1 {
            tips.push(format!("Detected {} chromatic half-step run(s) — authentic bebop forward motion!", half_step_runs));
        }
        let space_pts = if (0.20..=0.58).contains(&space_ratio) { 95.0 } else { 70.0 };
        let guide_pts = ((guide_tone_hits as f64 / (bars as f64 * 1.2)).min(1.0)) * 100.0;
        ((downbeat_pct * 0.35 + sd_pct * 0.25 + guide_pts * 0.22 + space_pts * 0.18).clamp(35.0, 99.0)).round()
    };

    let motif_summary = if motif_intervals.is_empty() {
        "No user phrase recorded — Barry plays a fresh 4-bar call to kick off the conversation!".into()
    } else {
        let iv_str = motif_intervals
            .iter()
            .map(|&v| if v > 0 { format!("+{v}") } else { format!("{v}") })
            .collect::<Vec<_>>()
            .join(", ");
        format!("Captured your {}-note motif [{iv_str}] — Barry answers by quoting & developing your exact contour!", motif_intervals.len() + 1)
    };

    // 2. Build Barry's Reactive 4-Bar Answering Solo!
    let invert_quote = (seed % 3) == 1 && motif_intervals.len() >= 3;
    let answer_strategy = if motif_intervals.is_empty() {
        "Fresh Barry Harris Opening Call (Chords-Up → Scale-Down)".into()
    } else if invert_quote {
        "Mirror-Inverted Echo of Your Motif → Barry Enclosure Spin-Out".into()
    } else {
        "Direct Quote of Your Motif (Re-Harmonized to 6th-Dim) → Half-Step Resolution".into()
    };

    let mut answer_notes: Vec<JamNote> = Vec::new();
    let mut bar_summaries: Vec<String> = Vec::new();
    let r_eighth = Rational::new(1, 2).unwrap();

    // Choose starting pitch near the user's register (clamped into comfortable sax/horn range F3..D5)
    let user_center = if sorted.is_empty() {
        70
    } else {
        (sorted.iter().map(|n| n.midi as i32).sum::<i32>() / sorted.len() as i32).clamp(62, 76)
    };
    let first_ans_chord = chord_at_wrapped_beat(progression, answer_base_beat)
        .expect("non-empty progression guarded above");
    let first_guides: Vec<u8> = first_ans_chord.guide_tones().iter().map(|g| g.chroma()).collect();
    let mut cur_midi = snap_midi_to_pcs(user_center, &first_guides);

    // Phase A (first half of answer): Quote / Invert the user's motif cleanly into the new chords!
    let quote_ivs: Vec<i8> = if motif_intervals.is_empty() {
        vec![3, 2, 2, -1, -2]
    } else if invert_quote {
        motif_intervals.iter().map(|&v| -v).collect()
    } else {
        motif_intervals.clone()
    };

    let total_eighths = (bars as i64) * 8;
    let end_beat_eighths = total_eighths - 4; // Land cleanly on final bar Beat 1 and hold -> breathe!
    let phase_a_limit = ((total_eighths / 2) - 3).clamp(5, end_beat_eighths - 4);
    let phase_b_floor = ((total_eighths / 2) + 1).min(end_beat_eighths - 3);

    let mut cursor_q: i64 = 1; // Start on the "& of 1" (classic jazz conversational pickup!)
    let mut emit_note = |onset_eighths: i64, dur_eighths: i64, midi: i32, vel: u8| {
        let on = Rational::new(onset_eighths, 2).unwrap();
        let dur = Rational::new(dur_eighths.max(1), 2).unwrap();
        answer_notes.push(JamNote {
            onset: on,
            duration: dur,
            pitch: pitch_flat(midi),
            velocity: vel,
            voice_index: 5,
        });
    };

    // Quote note 0
    emit_note(cursor_q, 2, cur_midi, 102);
    cursor_q += 2;
    for (idx, &iv) in quote_ivs.iter().enumerate() {
        if cursor_q >= phase_a_limit {
            break;
        }
        let beat_f = cursor_q as f64 * 0.5;
        let ch = chord_at_wrapped_beat(progression, answer_base_beat + beat_f)
            .expect("non-empty progression");
        let allowed = if cursor_q % 2 == 0 {
            ch.pcset().to_vec()
        } else {
            scale_pcs_for_chord(ch)
        };
        cur_midi = snap_midi_to_pcs(cur_midi + iv as i32, &allowed);
        let dur_e = motif_durations
            .get(idx + 1)
            .map(|&d| (d * 2.0).round().clamp(1.0, 3.0) as i64)
            .unwrap_or(1)
            .min((phase_a_limit - cursor_q).max(1));
        let vel = if cursor_q % 2 == 1 { 104 } else { 94 };
        emit_note(cursor_q, dur_e, cur_midi, vel);
        cursor_q += dur_e;
    }

    // Brief conversational breath before the second-half Barry spin-out!
    cursor_q = (cursor_q + 2).max(phase_b_floor).min(end_beat_eighths - 2);

    // Phase B (second half of answer): Barry Harris descending 6th-dim bebop spin-out + enclosure into final bar Beat 1!
    let target_bar4_chord =
        chord_at_wrapped_beat(progression, answer_base_beat + ((bars - 1) as f64) * 4.0)
            .expect("non-empty progression");
    let target_guides: Vec<u8> = target_bar4_chord.guide_tones().iter().map(|g| g.chroma()).collect();
    let target_end_midi = snap_midi_to_pcs(cur_midi - 4, &target_guides);

    while cursor_q < end_beat_eighths - 2 {
        let beat_f = cursor_q as f64 * 0.5;
        let ch = chord_at_wrapped_beat(progression, answer_base_beat + beat_f)
            .expect("non-empty progression");
        let sd = scale_pcs_for_chord(ch);
        let step_dir = if cur_midi > target_end_midi + 2 { -2 } else if cur_midi < target_end_midi - 3 { 2 } else { -1 };
        let allowed = if cursor_q % 2 == 0 { ch.pcset().to_vec() } else { sd };
        cur_midi = snap_midi_to_pcs(cur_midi + step_dir, &allowed);
        let vel = if cursor_q % 2 == 1 { 105 } else { 93 };
        emit_note(cursor_q, 1, cur_midi, vel);
        cursor_q += 1;
    }

    // Authentic 2-note Barry Enclosure (`+1` above, `-1` below -> target guide tone on final bar Beat 1!)
    emit_note(end_beat_eighths - 2, 1, target_end_midi + 1, 96);
    emit_note(end_beat_eighths - 1, 1, target_end_midi - 1, 102);
    emit_note(end_beat_eighths, 3, target_end_midi, 108);

    // Ignore unused warning on r_eighth
    let _ = r_eighth;

    for b in 0..bars {
        let ch = chord_at_wrapped_beat(progression, answer_base_beat + b as f64 * 4.0)
            .expect("non-empty progression");
        let role = match b {
            0 => "Echoing your motif DNA",
            1 => "Adapting motif into Barry 6th-Dim",
            2 => "Bebop half-step spin-out & enclosure",
            _ => "Guide-tone resolution → back to you!",
        };
        bar_summaries.push(format!(
            "Bar {} ({}) · {}",
            answer_start_bar + b + 1,
            ch.format(SymbolStyle::Ascii),
            role
        ));
    }

    let weimar_profile = analyze_solo_weimar(&sorted, trade_beats);

    ReactiveTradeResponse {
        audit: PlayerTakeAudit {
            note_count: sorted.len(),
            downbeat_chord_tone_pct: (downbeat_pct * 10.0).round() / 10.0,
            sixth_dim_fit_pct: (sd_pct * 10.0).round() / 10.0,
            guide_tone_hits,
            half_step_runs,
            space_ratio: (space_ratio * 100.0).round() / 100.0,
            overall_score,
            extracted_motif_intervals: motif_intervals,
            motif_summary,
            coaching_tips: tips,
        },
        weimar_profile,
        answer_start_bar,
        answer_bar_count: bars,
        answer_strategy,
        answer_notes,
        answer_bar_summaries: bar_summaries,
    }
}
