//! Horizontal voice movement ("Movers vs. Hitters"): parallel scale motion, contrary motion,
//! independent voice deltas, 2/3-voice reductions, and Viterbi DP melody harmonization.

use amadeus_core::{
    analyze_voice_leading, Chord, Fretboard, FretboardVoicing, Interval, Pitch, Rational,
    TimedEvent, Timeline, Voicing,
};
use serde::{Deserialize, Serialize};

use crate::borrowing::{all_borrows, BorrowExplanation, explain_as_borrow};
use crate::error::BarryError;
use crate::sixth_dim::{map_chord_to_scales, SixthDimScale, SpreadKind};

/// Move all voices of `voicing` in parallel by `delta` steps through `scale`.
pub fn step_parallel(
    voicing: &Voicing,
    scale: &SixthDimScale,
    delta: i32,
) -> Result<Voicing, BarryError> {
    let deltas = vec![delta; voicing.len()];
    move_voices(voicing, scale, &deltas)
}

/// Move upper voices (`split..len`) by `upper_delta` and lower voices (`0..split`) by `lower_delta`
/// in contrary motion through `scale`.
pub fn step_contrary(
    voicing: &Voicing,
    scale: &SixthDimScale,
    upper_delta: i32,
    lower_delta: i32,
    split: usize,
) -> Result<Voicing, BarryError> {
    if split == 0 || split >= voicing.len() {
        return Err(BarryError::InvalidMovement(format!(
            "split index {split} must be in 1..{}",
            voicing.len()
        )));
    }
    let mut deltas = vec![lower_delta; voicing.len()];
    for d in &mut deltas[split..] {
        *d = upper_delta;
    }
    move_voices(voicing, scale, &deltas)
}

/// Move each individual voice by its own signed scale-step delta inside `scale`
/// (enabling 1-, 2-, and 3-voice independent movement).
pub fn move_voices(
    voicing: &Voicing,
    scale: &SixthDimScale,
    deltas: &[i32],
) -> Result<Voicing, BarryError> {
    if deltas.len() != voicing.len() {
        return Err(BarryError::InvalidMovement(format!(
            "expected {} voice deltas, got {}",
            voicing.len(),
            deltas.len()
        )));
    }
    let base_oct = voicing.bottom().octave() - 1;
    let mut moved = Vec::with_capacity(voicing.len());
    for (&p, &d) in voicing.pitches().iter().zip(deltas.iter()) {
        if d == 0 {
            moved.push(p);
        } else {
            let step = scale.step_of_pitch(p, base_oct).ok_or_else(|| {
                BarryError::InvalidMovement(format!("pitch {p} is not in {scale}"))
            })?;
            moved.push(scale.pitch_at_step(step + d, base_oct));
        }
    }
    let out = Voicing::new(moved)?;
    if out.len() != voicing.len() {
        return Err(BarryError::InvalidMovement(
            "voice movement caused voice collision/unison".into(),
        ));
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Texture {
    Thirds,
    Sixths,
    Tenths,
    ShellPlusMover,
    TriadTop,
}

/// Thin a 4-voice chord into classic 2- or 3-voice Barry Harris textures.
pub fn reduce_voices(voicing: &Voicing, texture: Texture) -> Result<Voicing, BarryError> {
    let p = voicing.pitches();
    if p.len() < 4 {
        return Ok(voicing.clone());
    }
    let n = p.len();
    let subset = match texture {
        Texture::Thirds => vec![p[n - 2], p[n - 1]],
        Texture::Sixths => vec![p[n - 3], p[n - 1]],
        Texture::Tenths => vec![p[0], p[n - 1]],
        Texture::ShellPlusMover => vec![p[0], p[1], p[n - 1]],
        Texture::TriadTop => vec![p[n - 3], p[n - 2], p[n - 1]],
    };
    Ok(Voicing::new(subset)?)
}

/// Static-Melody Inner-Voice Movement: hold the top melody voice fixed while moving the 3 lower
/// voices stepwise down (or up) through `scale` — classic Barry Harris ballad / comping counterpoint.
pub fn move_under_melody(
    start: &Voicing,
    scale: &SixthDimScale,
    num_steps: usize,
    lower_direction: i32,
) -> Vec<Voicing> {
    let dir = if lower_direction >= 0 { 1 } else { -1 };
    let mut seq = vec![start.clone()];
    let mut cur = start.clone();
    let n = start.len();
    if n < 2 {
        return seq;
    }
    let mut deltas = vec![dir; n];
    deltas[n - 1] = 0; // Keep melody pinned!

    for _ in 0..num_steps {
        if let Ok(next) = move_voices(&cur, scale, &deltas) {
            if next.top() == start.top() {
                seq.push(next.clone());
                cur = next;
                continue;
            }
        }
        // If inner voice hits melody ceiling, move bottom 2 voices only!
        if n >= 3 {
            let mut inner_deltas = vec![0; n];
            inner_deltas[0] = dir;
            inner_deltas[1] = dir;
            if let Ok(next) = move_voices(&cur, scale, &inner_deltas) {
                if next.top() == start.top() {
                    seq.push(next.clone());
                    cur = next;
                    continue;
                }
            }
        }
        break;
    }
    seq
}

/// Automated multi-step contrary-motion harmonization inside `scale`:
/// upper voices ascend while lower voices descend (expansion), or contract back inward.
pub fn contrary_motion_cycle(
    scale: &SixthDimScale,
    spread: SpreadKind,
    base_octave: i16,
    steps: usize,
    expanding: bool,
) -> Vec<Voicing> {
    let start = scale.chord_at(0, spread, base_octave);
    let mut seq = vec![start.clone()];
    let mut cur = start;
    let (up_d, lo_d) = if expanding { (1, -1) } else { (-1, 1) };
    let split = cur.len() / 2;
    for _ in 0..steps {
        match step_contrary(&cur, scale, up_d, lo_d, split) {
            Ok(next) => {
                seq.push(next.clone());
                cur = next;
            }
            Err(_) => break,
        }
    }
    seq
}

/// Map a complete Barry Harris 6th-diminished Drop-2/Drop-3 cycle onto standard 6-string guitar
/// fingerings (Alan Kingstone style!).
pub fn guitar_drop_cycle(
    scale: &SixthDimScale,
    spread: SpreadKind,
    base_octave: i16,
    max_span: u8,
) -> Vec<(Voicing, Option<FretboardVoicing>)> {
    let fb = Fretboard::guitar_standard();
    scale
        .harmonized_cycle(spread, base_octave)
        .into_iter()
        .map(|v| {
            let best = fb.find_voicings(&v, max_span, false).into_iter().next();
            (v, best)
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarmonizeConfig {
    pub spread: SpreadKind,
    pub low_limit: Pitch,
    pub high_limit: Pitch,
    pub prefer_contrary_weight: f64,
    pub allow_one_note_borrow: bool,
    pub avoid_minor_ninths: bool,
}

impl Default for HarmonizeConfig {
    fn default() -> Self {
        Self {
            spread: SpreadKind::Drop2,
            low_limit: "E2".parse().unwrap(),
            high_limit: "G5".parse().unwrap(),
            prefer_contrary_weight: 2.0,
            allow_one_note_borrow: true,
            avoid_minor_ninths: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarmonizedSlice {
    pub melody_pitch: Pitch,
    pub voicing: Voicing,
    pub scale: SixthDimScale,
    pub borrow_explanation: Option<BorrowExplanation>,
    pub chromatic_approach_dim: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarmonizationResult {
    pub timeline: Timeline<HarmonizedSlice>,
    pub total_l1_motion: u32,
    pub total_contrary_pairs: usize,
}

/// Viterbi dynamic-programming melody harmonizer strictly inside Barry Harris's 6th-diminished universe.
///
/// Every melody note becomes the top voice of a Drop-2 / Drop-3 / Close voicing drawn from
/// the active chord's Barry Harris scale (or a chromatic passing diminished chord when the melody
/// steps outside the 8-note scale), minimizing total voice-leading cost while rewarding contrary motion.
pub fn harmonize_melody(
    melody: &Timeline<Pitch>,
    progression: &Timeline<Chord>,
    cfg: &HarmonizeConfig,
) -> Result<HarmonizationResult, BarryError> {
    if melody.is_empty() {
        return Err(BarryError::HarmonizationFailed("empty melody".into()));
    }

    let mut per_step_cands: Vec<Vec<HarmonizedSlice>> = Vec::with_capacity(melody.len());
    for mel_ev in melody.events() {
        let mel_p = mel_ev.value;
        // Locate active chord at melody onset (default to first chord if none spans onset)
        let active_chord = progression
            .events()
            .iter()
            .find(|c| mel_ev.onset >= c.onset && mel_ev.onset < c.end())
            .or_else(|| progression.events().last())
            .map(|c| &c.value)
            .ok_or_else(|| BarryError::HarmonizationFailed("empty chord progression".into()))?;

        let mappings = map_chord_to_scales(active_chord);
        let primary_scale = mappings
            .first()
            .map(|m| m.scale)
            .unwrap_or_else(|| SixthDimScale::major6(active_chord.root));
        let mut cands = Vec::new();

        // Search primary and secondary Barry scales for exact melody-on-top voicings
        for mapping in mappings.iter().take(2) {
            let sc = mapping.scale;
            let base_oct = mel_p.octave() - 2;
            if let Some(mel_step) = sc.step_of_pitch(mel_p, base_oct) {
                // Exact harmonized scale chord whose top voice is mel_p (top of close is step+6)
                let base_voicing = sc.chord_at(mel_step - 6, cfg.spread, base_oct);
                // Adjust octave if needed so top pitch matches mel_p exactly
                if let Some(aligned) = align_top_pitch(&base_voicing, mel_p, cfg) {
                    let expl = explain_as_borrow(
                        amadeus_core::PCSet::from_pcs(aligned.pitches().iter().map(|p| p.chroma())),
                        &sc,
                    );
                    cands.push(HarmonizedSlice {
                        melody_pitch: mel_p,
                        voicing: aligned.clone(),
                        scale: sc,
                        borrow_explanation: expl,
                        chromatic_approach_dim: false,
                    });
                    if cfg.allow_one_note_borrow {
                        for bv in all_borrows(&aligned, &sc, 1) {
                            if bv.voicing.top().is_enharmonic(mel_p) {
                                if let Some(b_al) = align_top_pitch(&bv.voicing, mel_p, cfg) {
                                    let expl = explain_as_borrow(
                                        amadeus_core::PCSet::from_pcs(b_al.pitches().iter().map(|p| p.chroma())),
                                        &sc,
                                    );
                                    cands.push(HarmonizedSlice {
                                        melody_pitch: mel_p,
                                        voicing: b_al,
                                        scale: sc,
                                        borrow_explanation: expl,
                                        chromatic_approach_dim: false,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        // Chromatic passing diminished fallback for non-scale melody tones (classic Barry Harris rule!)
        if cands.is_empty() {
            let dim_close = Voicing::new(vec![
                mel_p - Interval::MAJOR_6,
                mel_p - Interval::DIM_5,
                mel_p - Interval::MINOR_3,
                mel_p,
            ])?;
            let dim_v = match cfg.spread {
                SpreadKind::Close => dim_close,
                SpreadKind::Drop2 => dim_close.drop2()?,
                SpreadKind::Drop3 => dim_close.drop3()?,
                SpreadKind::Drop24 => dim_close.drop24()?,
            };
            cands.push(HarmonizedSlice {
                melody_pitch: mel_p,
                voicing: dim_v,
                scale: primary_scale,
                borrow_explanation: None,
                chromatic_approach_dim: true,
            });
        }

        per_step_cands.push(cands);
    }

    // Viterbi dynamic programming over candidate slices
    let n = per_step_cands.len();
    let mut dp: Vec<Vec<f64>> = vec![Vec::new(); n];
    let mut back: Vec<Vec<usize>> = vec![Vec::new(); n];

    dp[0] = per_step_cands[0]
        .iter()
        .map(|c| unary_cost(c, cfg))
        .collect();
    back[0] = vec![0; per_step_cands[0].len()];

    for t in 1..n {
        let m = per_step_cands[t].len();
        dp[t] = vec![f64::INFINITY; m];
        back[t] = vec![0; m];
        for j in 0..m {
            let u = unary_cost(&per_step_cands[t][j], cfg);
            for i in 0..per_step_cands[t - 1].len() {
                let vl = analyze_voice_leading(
                    &per_step_cands[t - 1][i].voicing,
                    &per_step_cands[t][j].voicing,
                );
                let trans = vl.l1_semitones as f64
                    + (vl.max_leap as f64) * 0.5
                    - (vl.contrary_pairs as f64) * cfg.prefer_contrary_weight;
                let total = dp[t - 1][i] + u + trans;
                if total < dp[t][j] {
                    dp[t][j] = total;
                    back[t][j] = i;
                }
            }
        }
    }

    // Backtrack optimal path
    let mut chosen_idx = vec![0usize; n];
    let mut best_last = 0usize;
    let mut best_val = f64::INFINITY;
    for (j, &v) in dp[n - 1].iter().enumerate() {
        if v < best_val {
            best_val = v;
            best_last = j;
        }
    }
    chosen_idx[n - 1] = best_last;
    for t in (1..n).rev() {
        chosen_idx[t - 1] = back[t][chosen_idx[t]];
    }

    let mut events = Vec::with_capacity(n);
    let mut total_l1 = 0u32;
    let mut total_contrary = 0usize;
    for t in 0..n {
        let slice = per_step_cands[t][chosen_idx[t]].clone();
        if t > 0 {
            let prev = &per_step_cands[t - 1][chosen_idx[t - 1]];
            let vl = analyze_voice_leading(&prev.voicing, &slice.voicing);
            total_l1 += vl.l1_semitones;
            total_contrary += vl.contrary_pairs;
        }
        let mel_ev = &melody.events()[t];
        events.push(TimedEvent::new(mel_ev.onset, mel_ev.duration, slice));
    }

    Ok(HarmonizationResult {
        timeline: Timeline::from_events(events),
        total_l1_motion: total_l1,
        total_contrary_pairs: total_contrary,
    })
}

fn align_top_pitch(v: &Voicing, target_top: Pitch, cfg: &HarmonizeConfig) -> Option<Voicing> {
    let diff = target_top.semitones() - v.top().semitones();
    if diff % 12 != 0 {
        return None;
    }
    let octs = diff / 12;
    let shifted = v.transpose(Interval::P8 * octs);
    if shifted.bottom() < cfg.low_limit || shifted.top() > cfg.high_limit {
        return None;
    }
    Some(shifted)
}

fn unary_cost(slice: &HarmonizedSlice, cfg: &HarmonizeConfig) -> f64 {
    let mut cost = 0.0;
    if cfg.avoid_minor_ninths {
        cost += (slice.voicing.minor_ninth_rubs().len() as f64) * 20.0;
    }
    if let Some(expl) = &slice.borrow_explanation {
        cost += (expl.borrow_count as f64) * 1.5;
    }
    if slice.chromatic_approach_dim {
        cost += 4.0;
    }
    cost
}

// ============================================================================
// Strudel / Alda-Inspired Barry Movement Mini-DSL
// ============================================================================

#[derive(Debug, Clone)]
enum DslNode {
    Atom(String),
    Group(Vec<DslNode>),
}

fn parse_dsl_nodes(input: &str) -> Result<Vec<DslNode>, BarryError> {
    let chars: Vec<char> = input.chars().collect();
    let mut pos = 0usize;

    fn parse_seq(chars: &[char], pos: &mut usize, stop_bracket: bool) -> Result<Vec<DslNode>, BarryError> {
        let mut nodes = Vec::new();
        while *pos < chars.len() {
            let c = chars[*pos];
            if c.is_whitespace() {
                *pos += 1;
            } else if c == '[' {
                *pos += 1;
                let inner = parse_seq(chars, pos, true)?;
                if inner.is_empty() {
                    return Err(BarryError::InvalidMovement("empty `[...]` subdivision in movement DSL".into()));
                }
                nodes.push(DslNode::Group(inner));
            } else if c == ']' {
                if stop_bracket {
                    *pos += 1;
                    return Ok(nodes);
                } else {
                    return Err(BarryError::InvalidMovement("unmatched `]` in movement DSL".into()));
                }
            } else {
                let start = *pos;
                let mut paren_depth = 0usize;
                while *pos < chars.len() {
                    let ch = chars[*pos];
                    if ch == '(' {
                        paren_depth += 1;
                    } else if ch == ')' {
                        paren_depth = paren_depth.saturating_sub(1);
                    } else if paren_depth == 0 && (ch.is_whitespace() || ch == '[' || ch == ']') {
                        break;
                    }
                    *pos += 1;
                }
                nodes.push(DslNode::Atom(chars[start..*pos].iter().collect()));
            }
        }
        if stop_bracket {
            return Err(BarryError::InvalidMovement("unclosed `[` in movement DSL".into()));
        }
        Ok(nodes)
    }

    parse_seq(&chars, &mut pos, false)
}

fn apply_dsl_atom(
    atom: &str,
    cur: &Voicing,
    start: &Voicing,
    scale: &SixthDimScale,
) -> Result<Option<Voicing>, BarryError> {
    let tok = atom.trim();
    if tok == "~" {
        return Ok(None);
    }
    if tok == "." || tok.eq_ignore_ascii_case("hold") || tok == "0" {
        return Ok(Some(cur.clone()));
    }
    if tok.eq_ignore_ascii_case("reset") || tok.eq_ignore_ascii_case("r") {
        return Ok(Some(start.clone()));
    }
    // Parallel signed integer step: `+1`, `-2`, `1`
    if let Ok(delta) = tok.parse::<i32>() {
        return Ok(Some(step_parallel(cur, scale, delta)?));
    }
    // Contrary motion: `c(+1,-1)` or `c(1, -1)`
    if let Some(inner) = tok
        .strip_prefix("c(")
        .or_else(|| tok.strip_prefix("C("))
        .and_then(|s| s.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() != 2 {
            return Err(BarryError::InvalidMovement(format!(
                "contrary op `{tok}` requires 2 deltas `c(upper,lower)`"
            )));
        }
        let up: i32 = parts[0]
            .parse()
            .map_err(|_| BarryError::InvalidMovement(format!("invalid upper delta in `{tok}`")))?;
        let lo: i32 = parts[1]
            .parse()
            .map_err(|_| BarryError::InvalidMovement(format!("invalid lower delta in `{tok}`")))?;
        let split = (cur.len() / 2).max(1);
        return Ok(Some(step_contrary(cur, scale, up, lo, split)?));
    }
    // Per-voice deltas: `v(0,0,+1,+1)`
    if let Some(inner) = tok
        .strip_prefix("v(")
        .or_else(|| tok.strip_prefix("V("))
        .and_then(|s| s.strip_suffix(')'))
    {
        let deltas: Vec<i32> = inner
            .split(',')
            .map(|p| {
                p.trim()
                    .parse::<i32>()
                    .map_err(|_| BarryError::InvalidMovement(format!("invalid voice delta `{p}` in `{tok}`")))
            })
            .collect::<Result<_, _>>()?;
        return Ok(Some(move_voices(cur, scale, &deltas)?));
    }
    // Borrow 1/2/3 notes: `b1`, `b2`, `b3`
    if let Some(rest) = tok.strip_prefix('b').or_else(|| tok.strip_prefix('B')) {
        if let Ok(cnt) = rest.parse::<u8>() {
            if (1..=3).contains(&cnt) {
                let b = all_borrows(cur, scale, cnt).into_iter().next().ok_or_else(|| {
                    BarryError::InvalidMovement(format!("no valid {cnt}-note borrow from {cur}"))
                })?;
                return Ok(Some(b.voicing));
            }
        }
    }
    Err(BarryError::InvalidMovement(format!(
        "unknown movement DSL token `{tok}` (expected `±n`, `c(u,l)`, `v(...)`, `b1`..`b3`, `.`, `~`, or `[...]`)"
    )))
}

/// Evaluate a Strudel/Alda-inspired Barry Harris voice-movement pattern into an exact rational [`Timeline<Voicing>`].
///
/// Syntax (each top-level token occupies `1` beat; `[...]` subdivides its slot equally using `amadeus_core::Rational`):
/// - `±n` (e.g. `+1`, `-1`, `+2`): parallel step through `scale`
/// - `c(u,l)` (e.g. `c(+1,-1)`): contrary motion (`upper` voices by `u`, `lower` voices by `l`)
/// - `v(d0,d1,...)` (e.g. `v(0,0,+1,+1)`): independent per-voice deltas
/// - `b1`, `b2`, `b3`: 1-, 2-, or 3-note Barry borrowing inside `scale`
/// - `.` / `0`: hold current voicing; `r`: reset to `start`; `~`: rest
/// - `[a b ...]`: equal rational subdivision (nestable)
pub fn eval_movement_pattern(
    start: &Voicing,
    scale: &SixthDimScale,
    dsl: &str,
) -> Result<Timeline<Voicing>, BarryError> {
    let nodes = parse_dsl_nodes(dsl)?;
    if nodes.is_empty() {
        return Err(BarryError::InvalidMovement(
            "empty movement pattern DSL".into(),
        ));
    }

    let mut events: Vec<TimedEvent<Voicing>> = Vec::new();
    let mut cur = start.clone();
    let mut onset = Rational::ZERO;

    fn eval_list(
        nodes: &[DslNode],
        slot_dur: Rational,
        cur: &mut Voicing,
        start: &Voicing,
        scale: &SixthDimScale,
        onset: &mut Rational,
        events: &mut Vec<TimedEvent<Voicing>>,
    ) -> Result<(), BarryError> {
        for node in nodes {
            match node {
                DslNode::Atom(tok) => {
                    if let Some(next_v) = apply_dsl_atom(tok, cur, start, scale)? {
                        events.push(TimedEvent::new(*onset, slot_dur, next_v.clone()));
                        *cur = next_v;
                    }
                    *onset = *onset + slot_dur;
                }
                DslNode::Group(children) => {
                    let sub_dur = slot_dur
                        * Rational::new(1, children.len() as i64).map_err(|_| {
                            BarryError::InvalidMovement("invalid subdivision length".into())
                        })?;
                    eval_list(children, sub_dur, cur, start, scale, onset, events)?;
                }
            }
        }
        Ok(())
    }

    eval_list(&nodes, Rational::ONE, &mut cur, start, scale, &mut onset, &mut events)?;
    Ok(Timeline::from_events(events))
}
