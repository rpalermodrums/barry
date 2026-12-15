//! Impro-Visor-Style Probabilistic Jazz Grammar (PCFG), Curated Bebop Cell Vault & Grammar Learner.
//!
//! Translates Bob Keller's declarative Probabilistic Context-Free Grammar (PCFG) framework into
//! pure, zero-dependency, deterministic Rust upgraded with Barry Harris's 6th-diminished &
//! half-step vocabulary:
//! - Abstract melodic role alphabet (`ChordTone`, `GuideTone`, `ColorTension`, `SixthDimScale`,
//!   `BarryHalfStep`, `ChromaticApproach`, `Enclosure`, `Rest`)
//! - 4 curated built-in grammars (`BarryBebop`, `BirdParker`, `MilesSpace`, `ColtraneDigital`)
//! - 12 canonical jazz/bebop cells (`builtin_bebop_cells`) realizable over any chord in all 12 keys
//! - `learn_grammar_from_notes`: extracts an empirical PCFG from any human solo or MIDI take so
//!   `barry` can immediately improvise over *any other tune* in that exact rhythmic & melodic style!

use std::collections::BTreeMap;

use amadeus_core::{Chord, Pitch, Rational, SpellingPreference, Timeline};
use serde::{Deserialize, Serialize};

use crate::error::BarryError;
use crate::practice::PlayerNote;
use crate::sixth_dim::map_chord_to_scales;
use crate::soloist::SoloistNote;

/// Abstract harmonic/melodic role of a note token (Impro-Visor upgraded with Barry Harris roles).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AbstractRole {
    ChordTone,
    GuideTone,
    ColorTension,
    SixthDimScale,
    BarryHalfStep,
    ChromaticApproach,
    Enclosure,
    Rest,
}

/// Desired melodic contour direction from the previous pitch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Slope {
    Up,
    Down,
    Same,
    Any,
}

/// Single abstract melody terminal with role, duration in eighth notes (`1..=8`), and melodic slope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct AbstractToken {
    pub role: AbstractRole,
    pub dur_eighths: u8,
    pub slope: Slope,
}

impl AbstractToken {
    pub const fn new(role: AbstractRole, dur_eighths: u8, slope: Slope) -> Self {
        Self {
            role,
            dur_eighths,
            slope,
        }
    }

    pub const fn rest(dur_eighths: u8) -> Self {
        Self {
            role: AbstractRole::Rest,
            dur_eighths,
            slope: Slope::Any,
        }
    }
}

/// Symbol in a PCFG production right-hand side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GrammarSymbol {
    NonTerminal(String),
    Terminal(AbstractToken),
}

/// Weighted production rule `lhs -> rhs` with positive sampling weight.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrammarRule {
    pub lhs: String,
    pub rhs: Vec<GrammarSymbol>,
    pub weight: f64,
}

/// Complete Probabilistic Context-Free Grammar for jazz improvisation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JazzGrammar {
    pub name: String,
    pub description: String,
    pub rules: Vec<GrammarRule>,
}

/// Harmonic context tag for a curated [`BebopCell`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CellContext {
    Major,
    Minor7,
    Dominant7,
    AlteredDom,
    IiV,
    Turnaround,
}

/// Canonical jazz / bebop melodic idiom cell realizable over any chord and anchor pitch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BebopCell {
    pub id: &'static str,
    pub name: &'static str,
    pub context: CellContext,
    pub origin: &'static str,
    pub tokens: Vec<AbstractToken>,
    pub contour_st: Vec<i8>,
}

// ============================================================================
// Deterministic Seeded PRNG (SplitMix64)
// ============================================================================

struct Rng64(u64);

impl Rng64 {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

fn nt(s: &str) -> GrammarSymbol {
    GrammarSymbol::NonTerminal(s.to_string())
}

fn t(role: AbstractRole, dur_eighths: u8, slope: Slope) -> GrammarSymbol {
    GrammarSymbol::Terminal(AbstractToken::new(role, dur_eighths, slope))
}

fn rest(dur_eighths: u8) -> GrammarSymbol {
    GrammarSymbol::Terminal(AbstractToken::rest(dur_eighths))
}

/// Four curated built-in probabilistic jazz grammars (`BarryBebop`, `BirdParker`, `MilesSpace`, `ColtraneDigital`).
pub fn builtin_jazz_grammars() -> Vec<JazzGrammar> {
    use AbstractRole as R;
    use Slope as S;

    vec![
        // 1. BarryBebop: Chords-Up / Scales-Down, half-step parity, balanced breathing
        JazzGrammar {
            name: "BarryBebop".into(),
            description: "Barry Harris 6th-diminished bebop: chords-up/scales-down, verified half-steps, enclosures & natural breaths.".into(),
            rules: vec![
                GrammarRule { lhs: "Bar".into(), rhs: vec![nt("H4"), nt("H4")], weight: 0.65 },
                GrammarRule { lhs: "Bar".into(), rhs: vec![rest(2), nt("H4"), nt("Q2")], weight: 0.20 },
                GrammarRule { lhs: "Bar".into(), rhs: vec![nt("H4"), t(R::GuideTone, 2, S::Down), rest(2)], weight: 0.15 },
                // Half-bar (4 eighths)
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::ChordTone, 1, S::Up), t(R::ChordTone, 1, S::Up), t(R::SixthDimScale, 1, S::Down), t(R::BarryHalfStep, 1, S::Down)],
                    weight: 0.32,
                },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::GuideTone, 1, S::Down), t(R::SixthDimScale, 1, S::Down), t(R::Enclosure, 1, S::Up), t(R::ChromaticApproach, 1, S::Down)],
                    weight: 0.28,
                },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::ChordTone, 2, S::Up), nt("Q2")],
                    weight: 0.22,
                },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![rest(1), t(R::ColorTension, 1, S::Up), t(R::GuideTone, 2, S::Down)],
                    weight: 0.18,
                },
                // Quarter-bar (2 eighths)
                GrammarRule {
                    lhs: "Q2".into(),
                    rhs: vec![t(R::SixthDimScale, 1, S::Down), t(R::ChromaticApproach, 1, S::Down)],
                    weight: 0.55,
                },
                GrammarRule {
                    lhs: "Q2".into(),
                    rhs: vec![t(R::GuideTone, 2, S::Any)],
                    weight: 0.45,
                },
            ],
        },
        // 2. BirdParker: High-density swinging 8ths, chromatic enclosures & upper extensions
        JazzGrammar {
            name: "BirdParker".into(),
            description: "Charlie Parker bebop fire: continuous 8th-note streams, chromatic enclosures, 9th/13th colors & upbeat pickups.".into(),
            rules: vec![
                GrammarRule { lhs: "Bar".into(), rhs: vec![nt("H4"), nt("H4")], weight: 0.80 },
                GrammarRule { lhs: "Bar".into(), rhs: vec![rest(1), t(R::ChromaticApproach, 1, S::Up), nt("H4"), nt("Q2")], weight: 0.20 },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::ColorTension, 1, S::Up), t(R::ChordTone, 1, S::Down), t(R::BarryHalfStep, 1, S::Down), t(R::GuideTone, 1, S::Down)],
                    weight: 0.36,
                },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::ChordTone, 1, S::Up), t(R::ColorTension, 1, S::Up), t(R::Enclosure, 1, S::Down), t(R::ChromaticApproach, 1, S::Up)],
                    weight: 0.34,
                },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::SixthDimScale, 1, S::Down), t(R::SixthDimScale, 1, S::Down), t(R::BarryHalfStep, 1, S::Down), t(R::ChordTone, 1, S::Down)],
                    weight: 0.30,
                },
                GrammarRule {
                    lhs: "Q2".into(),
                    rhs: vec![t(R::Enclosure, 1, S::Up), t(R::ChromaticApproach, 1, S::Down)],
                    weight: 0.65,
                },
                GrammarRule {
                    lhs: "Q2".into(),
                    rhs: vec![t(R::GuideTone, 1, S::Down), t(R::SixthDimScale, 1, S::Down)],
                    weight: 0.35,
                },
            ],
        },
        // 3. MilesSpace: Cool minimalist breathing, singing long tones & wide Voids
        JazzGrammar {
            name: "MilesSpace".into(),
            description: "Miles Davis / Ahmad Jamal minimalist grammar: generous silences, singing held guide tones & lyrical 2-3 note calls.".into(),
            rules: vec![
                GrammarRule { lhs: "Bar".into(), rhs: vec![rest(4), nt("H4")], weight: 0.36 },
                GrammarRule { lhs: "Bar".into(), rhs: vec![nt("H4"), rest(4)], weight: 0.34 },
                GrammarRule { lhs: "Bar".into(), rhs: vec![rest(2), t(R::GuideTone, 4, S::Any), rest(2)], weight: 0.20 },
                GrammarRule { lhs: "Bar".into(), rhs: vec![rest(8)], weight: 0.10 },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::ColorTension, 1, S::Up), t(R::GuideTone, 3, S::Down)],
                    weight: 0.40,
                },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::ChordTone, 2, S::Any), t(R::SixthDimScale, 2, S::Down)],
                    weight: 0.35,
                },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![rest(1), t(R::GuideTone, 1, S::Up), t(R::ColorTension, 2, S::Same)],
                    weight: 0.25,
                },
            ],
        },
        // 4. ColtraneDigital: 1-2-3-5 digital cells, sheets-of-sound runs & bold leaps
        JazzGrammar {
            name: "ColtraneDigital".into(),
            description: "John Coltrane digital patterns: 1-2-3-5 cells, angular arpeggio cascades & relentless forward momentum.".into(),
            rules: vec![
                GrammarRule { lhs: "Bar".into(), rhs: vec![nt("H4"), nt("H4")], weight: 0.85 },
                GrammarRule { lhs: "Bar".into(), rhs: vec![nt("H4"), t(R::ChordTone, 2, S::Up), nt("Q2")], weight: 0.15 },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::ChordTone, 1, S::Up), t(R::SixthDimScale, 1, S::Up), t(R::GuideTone, 1, S::Up), t(R::ChordTone, 1, S::Up)],
                    weight: 0.40,
                },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::ColorTension, 1, S::Up), t(R::ChordTone, 1, S::Down), t(R::GuideTone, 1, S::Up), t(R::ColorTension, 1, S::Down)],
                    weight: 0.35,
                },
                GrammarRule {
                    lhs: "H4".into(),
                    rhs: vec![t(R::ChordTone, 1, S::Down), t(R::GuideTone, 1, S::Down), t(R::ChordTone, 1, S::Down), t(R::ChromaticApproach, 1, S::Up)],
                    weight: 0.25,
                },
                GrammarRule {
                    lhs: "Q2".into(),
                    rhs: vec![t(R::ColorTension, 1, S::Up), t(R::GuideTone, 1, S::Down)],
                    weight: 1.0,
                },
            ],
        },
    ]
}

fn expand_nonterminal(
    grammar: &JazzGrammar,
    symbol: &str,
    rng: &mut Rng64,
    depth: usize,
    out: &mut Vec<AbstractToken>,
) {
    if depth > 10 {
        out.push(AbstractToken::new(AbstractRole::GuideTone, 2, Slope::Any));
        return;
    }
    let matching: Vec<&GrammarRule> = grammar
        .rules
        .iter()
        .filter(|r| r.lhs == symbol && r.weight > 0.0)
        .collect();
    if matching.is_empty() {
        out.push(AbstractToken::new(AbstractRole::ChordTone, 2, Slope::Any));
        return;
    }
    let total_w: f64 = matching.iter().map(|r| r.weight).sum();
    let mut pick = rng.next_f64() * total_w;
    let mut chosen = matching[0];
    for r in &matching {
        pick -= r.weight;
        if pick <= 0.0 {
            chosen = r;
            break;
        }
    }
    for sym in &chosen.rhs {
        match sym {
            GrammarSymbol::Terminal(tok) => out.push(*tok),
            GrammarSymbol::NonTerminal(name) => {
                expand_nonterminal(grammar, name, rng, depth + 1, out);
            }
        }
    }
}

fn chord_at_beat(progression: &Timeline<Chord>, beat: f64) -> Option<&Chord> {
    let evs = progression.events();
    if evs.is_empty() {
        return None;
    }
    let total = progression.total_duration().to_f64().max(1.0);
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

fn role_pitch_classes(chord: &Chord, role: AbstractRole) -> Vec<u8> {
    let root_pc = chord.root.chroma();
    match role {
        AbstractRole::Rest => Vec::new(),
        AbstractRole::ChordTone => chord.pcset().to_vec(),
        AbstractRole::GuideTone => {
            let guides: Vec<u8> = chord.guide_tones().iter().map(|g| g.chroma()).collect();
            if guides.is_empty() {
                chord.pcset().to_vec()
            } else {
                guides
            }
        }
        AbstractRole::ColorTension => {
            // 9th, 13th/6th, and passing Barry tensions
            vec![(root_pc + 2) % 12, (root_pc + 9) % 12, (root_pc + 5) % 12]
        }
        AbstractRole::SixthDimScale => map_chord_to_scales(chord)
            .first()
            .map(|m| {
                let mut v = m.scale.tonic_chord().pcset().to_vec();
                for p in m.scale.diminished_chord().pcset().to_vec() {
                    if !v.contains(&p) {
                        v.push(p);
                    }
                }
                v
            })
            .unwrap_or_else(|| chord.pcset().to_vec()),
        AbstractRole::BarryHalfStep => {
            // Barry half-step bridges: #5/b6 (root+8) and major 7th (root+11)
            vec![(root_pc + 8) % 12, (root_pc + 11) % 12, (root_pc + 6) % 12]
        }
        AbstractRole::ChromaticApproach | AbstractRole::Enclosure => {
            // Half-step neighbors around guide tones
            let guides: Vec<u8> = chord.guide_tones().iter().map(|g| g.chroma()).collect();
            let mut v = Vec::new();
            for g in &guides {
                v.push((g + 1) % 12);
                v.push((g + 11) % 12);
            }
            if v.is_empty() {
                v.push((root_pc + 11) % 12);
                v.push((root_pc + 1) % 12);
            }
            v
        }
    }
}

fn choose_midi_for_token(
    cur_midi: i32,
    chord: &Chord,
    next_chord: &Chord,
    tok: AbstractToken,
) -> i32 {
    let lo = 57_i32; // A3
    let hi = 82_i32; // Bb5
    let target_chord = if matches!(tok.role, AbstractRole::ChromaticApproach | AbstractRole::Enclosure) {
        next_chord
    } else {
        chord
    };
    let pcs = role_pitch_classes(target_chord, tok.role);
    if pcs.is_empty() {
        return cur_midi.clamp(lo, hi);
    }

    let mut best = cur_midi.clamp(lo, hi);
    let mut best_cost = f64::INFINITY;
    for m in lo..=hi {
        let pc = m.rem_euclid(12) as u8;
        if !pcs.contains(&pc) {
            continue;
        }
        let delta = m - cur_midi;
        let dir_penalty = match tok.slope {
            Slope::Up => {
                if delta > 0 && delta <= 7 {
                    0.0
                } else if delta == 0 {
                    6.0
                } else {
                    12.0
                }
            }
            Slope::Down => {
                if (-7..0).contains(&delta) {
                    0.0
                } else if delta == 0 {
                    6.0
                } else {
                    12.0
                }
            }
            Slope::Same => (delta.abs() as f64) * 3.0,
            Slope::Any => {
                if delta == 0 {
                    2.5
                } else {
                    0.0
                }
            }
        };
        let leap_cost = (delta.abs() as f64) * 0.85
            + if delta.abs() > 7 { 8.0 } else { 0.0 }
            + ((m - 69).abs() as f64) * 0.08;
        let cost = dir_penalty + leap_cost;
        if cost < best_cost {
            best_cost = cost;
            best = m;
        }
    }
    best
}

fn midi_to_pitch_flat(m: i32) -> Pitch {
    Pitch::from_midi(m.clamp(36, 100) as u8, SpellingPreference::Flat)
        .unwrap_or_else(|_| "G4".parse().unwrap())
}

/// Generate a complete, deterministic jazz solo from a [`JazzGrammar`] over `progression`,
/// conserving exact eighth-note bar budgets and realizing every abstract token inside Barry's
/// 6th-diminished & guide-tone framework.
pub fn generate_pcfg_solo(
    grammar: &JazzGrammar,
    progression: &Timeline<Chord>,
    start_pitch: Pitch,
    seed: u64,
) -> Result<Vec<SoloistNote>, BarryError> {
    if progression.is_empty() {
        return Err(BarryError::InvalidHalfStepRule(
            "cannot generate PCFG solo over empty progression".into(),
        ));
    }
    let total_beats = progression.total_duration().to_f64();
    let total_eighths = (total_beats * 2.0).round().max(2.0) as i64;
    let num_bars = ((total_eighths + 7) / 8) as usize;

    let mut rng = Rng64::new(seed);
    let mut tokens: Vec<AbstractToken> = Vec::with_capacity(total_eighths as usize);

    for _ in 0..num_bars {
        let mut bar_toks = Vec::new();
        expand_nonterminal(grammar, "Bar", &mut rng, 0, &mut bar_toks);
        // Guarantee exact 8-eighth budget per bar (trim overflow or pad with guide-tone/rest)
        let mut used = 0i64;
        for mut tok in bar_toks {
            if used >= 8 {
                break;
            }
            let d = (tok.dur_eighths.max(1) as i64).min(8 - used);
            tok.dur_eighths = d as u8;
            tokens.push(tok);
            used += d;
        }
        if used < 8 {
            tokens.push(AbstractToken::rest((8 - used) as u8));
        }
    }

    let mut notes = Vec::new();
    let mut cursor_e = 0i64;
    let mut cur_midi = (start_pitch.semitones() as i32 + 12).clamp(57, 82);

    for tok in tokens {
        if cursor_e >= total_eighths {
            break;
        }
        let dur_e = (tok.dur_eighths.max(1) as i64).min(total_eighths - cursor_e);
        if tok.role != AbstractRole::Rest {
            let beat_f = cursor_e as f64 * 0.5;
            let next_beat_f = (cursor_e + dur_e) as f64 * 0.5;
            if let (Some(ch), Some(next_ch)) = (
                chord_at_beat(progression, beat_f),
                chord_at_beat(progression, next_beat_f),
            ) {
                cur_midi = choose_midi_for_token(cur_midi, ch, next_ch, tok);
                let vel = if cursor_e % 2 == 1 { 104 } else { 94 };
                notes.push(SoloistNote {
                    onset: Rational::new(cursor_e, 2).unwrap(),
                    duration: Rational::new(dur_e, 2).unwrap(),
                    pitch: midi_to_pitch_flat(cur_midi),
                    velocity: vel,
                    device: format!("PCFG:{}", grammar.name),
                    detail: format!("{:?} ({:?})", tok.role, tok.slope),
                    period_role: format!("Bar {}", (cursor_e / 8) + 1),
                    extension_tag: format!("🎲 {} Grammar", grammar.name),
                });
            }
        }
        cursor_e += dur_e;
    }

    Ok(notes)
}

// ============================================================================
// Curated 12-Cell Bebop & Jazz Idiom Vault
// ============================================================================

/// 12 canonical jazz & bebop melodic cells (Barry Harris, Charlie Parker, John Coltrane,
/// Bert Ligon, Miles Davis) realizable over any chord in all 12 keys.
pub fn builtin_bebop_cells() -> Vec<BebopCell> {
    use AbstractRole as R;
    use AbstractToken as T;
    use Slope as S;

    vec![
        BebopCell {
            id: "barry-5432",
            name: "Barry 5-4-3-2 Descent",
            context: CellContext::Dominant7,
            origin: "Barry Harris Workshop",
            tokens: vec![
                T::new(R::ChordTone, 1, S::Same),
                T::new(R::SixthDimScale, 1, S::Down),
                T::new(R::GuideTone, 1, S::Down),
                T::new(R::ColorTension, 1, S::Down),
                T::new(R::ChordTone, 2, S::Down),
            ],
            contour_st: vec![0, -2, -3, -5, -7],
        },
        BebopCell {
            id: "cry-me-a-river",
            name: "Cry Me a River Altered Cell",
            context: CellContext::AlteredDom,
            origin: "Classic Altered Bebop Idiom",
            tokens: vec![
                T::new(R::ColorTension, 1, S::Up),
                T::new(R::BarryHalfStep, 1, S::Down),
                T::new(R::ColorTension, 1, S::Down),
                T::new(R::GuideTone, 1, S::Down),
                T::new(R::ChromaticApproach, 1, S::Down),
                T::new(R::GuideTone, 3, S::Down),
            ],
            contour_st: vec![0, -1, -3, -4, -6, -7],
        },
        BebopCell {
            id: "honeysuckle-rose",
            name: "Honeysuckle Rose Cell",
            context: CellContext::Minor7,
            origin: "Fats Waller / Charlie Parker",
            tokens: vec![
                T::new(R::ChordTone, 1, S::Up),
                T::new(R::ColorTension, 1, S::Up),
                T::new(R::GuideTone, 1, S::Up),
                T::new(R::SixthDimScale, 1, S::Down),
                T::new(R::ChordTone, 2, S::Down),
            ],
            contour_st: vec![0, 2, 3, 2, 0],
        },
        BebopCell {
            id: "coltrane-1235",
            name: "Coltrane 1-2-3-5 Digital Cell",
            context: CellContext::Major,
            origin: "John Coltrane (Giant Steps)",
            tokens: vec![
                T::new(R::ChordTone, 1, S::Same),
                T::new(R::ColorTension, 1, S::Up),
                T::new(R::GuideTone, 1, S::Up),
                T::new(R::ChordTone, 1, S::Up),
            ],
            contour_st: vec![0, 2, 4, 7],
        },
        BebopCell {
            id: "parker-enclosure",
            name: "Parker Chromatic Enclosure",
            context: CellContext::IiV,
            origin: "Charlie Parker (Confirmation)",
            tokens: vec![
                T::new(R::Enclosure, 1, S::Up),
                T::new(R::ChromaticApproach, 1, S::Down),
                T::new(R::Enclosure, 1, S::Down),
                T::new(R::GuideTone, 3, S::Up),
            ],
            contour_st: vec![2, -1, 1, 0],
        },
        BebopCell {
            id: "barry-pivot-arp",
            name: "Barry Octave-Drop Pivot Arpeggio",
            context: CellContext::Major,
            origin: "Barry Harris Single-Note Method",
            tokens: vec![
                T::new(R::ChordTone, 1, S::Same),
                T::new(R::GuideTone, 1, S::Down),
                T::new(R::ChordTone, 1, S::Up),
                T::new(R::GuideTone, 1, S::Up),
                T::new(R::ColorTension, 2, S::Up),
            ],
            contour_st: vec![0, -8, -5, -1, 2],
        },
        BebopCell {
            id: "dim7-on-dom",
            name: "Dim7-on-Dom Resolution (3-5-b7-b9)",
            context: CellContext::Dominant7,
            origin: "Barry Harris Diminished Parent",
            tokens: vec![
                T::new(R::GuideTone, 1, S::Same),
                T::new(R::ChordTone, 1, S::Up),
                T::new(R::GuideTone, 1, S::Up),
                T::new(R::BarryHalfStep, 1, S::Up),
                T::new(R::GuideTone, 2, S::Down),
            ],
            contour_st: vec![0, 3, 6, 9, 8],
        },
        BebopCell {
            id: "tritones-minor-cascade",
            name: "Tritone's Minor (bII m6) Cascade",
            context: CellContext::AlteredDom,
            origin: "Barry Harris Tritone's Minor",
            tokens: vec![
                T::new(R::BarryHalfStep, 1, S::Up),
                T::new(R::ColorTension, 1, S::Up),
                T::new(R::SixthDimScale, 1, S::Down),
                T::new(R::BarryHalfStep, 1, S::Down),
                T::new(R::GuideTone, 2, S::Down),
            ],
            contour_st: vec![0, 3, 2, -1, -3],
        },
        BebopCell {
            id: "bird-blues-turnaround",
            name: "Bird Blues Turnaround Arc",
            context: CellContext::Turnaround,
            origin: "Charlie Parker (Blues for Alice)",
            tokens: vec![
                T::new(R::ChordTone, 1, S::Up),
                T::new(R::GuideTone, 1, S::Up),
                T::new(R::BarryHalfStep, 1, S::Down),
                T::new(R::SixthDimScale, 1, S::Down),
                T::new(R::ChromaticApproach, 1, S::Down),
                T::new(R::GuideTone, 3, S::Down),
            ],
            contour_st: vec![0, 4, 3, 1, 0, -1],
        },
        BebopCell {
            id: "ligon-guide-neighbor",
            name: "Ligon Guide-Tone Neighbor",
            context: CellContext::IiV,
            origin: "Bert Ligon Linear Harmony",
            tokens: vec![
                T::new(R::GuideTone, 1, S::Same),
                T::new(R::SixthDimScale, 1, S::Up),
                T::new(R::GuideTone, 1, S::Down),
                T::new(R::ChromaticApproach, 1, S::Down),
                T::new(R::GuideTone, 2, S::Down),
            ],
            contour_st: vec![0, 2, 0, -1, -2],
        },
        BebopCell {
            id: "hemiola-3-over-4",
            name: "3-over-4 Hemiola Superimposition",
            context: CellContext::Dominant7,
            origin: "Hard Bop Rhythmic Displacement",
            tokens: vec![
                T::new(R::ColorTension, 1, S::Up),
                T::new(R::GuideTone, 1, S::Down),
                T::new(R::ChordTone, 1, S::Down),
                T::new(R::ColorTension, 1, S::Up),
                T::new(R::GuideTone, 1, S::Down),
                T::new(R::ChordTone, 1, S::Down),
            ],
            contour_st: vec![0, -2, -5, 0, -2, -5],
        },
        BebopCell {
            id: "miles-pentatonic-sigh",
            name: "Miles Pentatonic Sigh",
            context: CellContext::Minor7,
            origin: "Miles Davis (Kind of Blue)",
            tokens: vec![
                T::new(R::ColorTension, 2, S::Up),
                T::new(R::GuideTone, 2, S::Down),
                T::new(R::ChordTone, 4, S::Down),
            ],
            contour_st: vec![0, -2, -5],
        },
    ]
}

/// Realize any [`BebopCell`] cleanly over `chord` anchored near `anchor`, snapping onto the
/// chord's Barry 6th-diminished & guide-tone lattice in any of the 12 keys.
pub fn realize_cell_over_chord(cell: &BebopCell, chord: &Chord, anchor: Pitch) -> Vec<SoloistNote> {
    let base_m = (anchor.semitones() as i32 + 12).clamp(57, 81);
    let chord_pcs = chord.pcset().to_vec();
    let guides: Vec<u8> = chord.guide_tones().iter().map(|g| g.chroma()).collect();
    let sd_pcs = role_pitch_classes(chord, AbstractRole::SixthDimScale);

    // Snap anchor cleanly onto nearest chord/guide tone
    let mut anchor_m = base_m;
    let mut best_d = 99;
    for d in -4..=4 {
        let m = base_m + d;
        let pc = m.rem_euclid(12) as u8;
        if (guides.contains(&pc) || chord_pcs.contains(&pc)) && d.abs() < best_d {
            anchor_m = m;
            best_d = d.abs();
        }
    }

    let mut out = Vec::with_capacity(cell.tokens.len());
    let mut cursor_e = 0i64;
    for (idx, tok) in cell.tokens.iter().enumerate() {
        let dur_e = tok.dur_eighths.max(1) as i64;
        if tok.role != AbstractRole::Rest {
            let desired = anchor_m + cell.contour_st.get(idx).copied().unwrap_or(0) as i32;
            let allowed = match tok.role {
                AbstractRole::ChordTone => &chord_pcs,
                AbstractRole::GuideTone if !guides.is_empty() => &guides,
                AbstractRole::SixthDimScale => &sd_pcs,
                _ => &sd_pcs,
            };
            let snapped = if matches!(
                tok.role,
                AbstractRole::ChromaticApproach
                    | AbstractRole::Enclosure
                    | AbstractRole::BarryHalfStep
            ) {
                desired.clamp(54, 86)
            } else {
                let mut best = desired.clamp(54, 86);
                let mut bd = 99;
                for off in [0, -1, 1, -2, 2] {
                    let cand = (desired + off).clamp(54, 86);
                    let pc = cand.rem_euclid(12) as u8;
                    if allowed.contains(&pc) && off.abs() < bd {
                        best = cand;
                        bd = off.abs();
                    }
                }
                best
            };

            out.push(SoloistNote {
                onset: Rational::new(cursor_e, 2).unwrap(),
                duration: Rational::new(dur_e, 2).unwrap(),
                pitch: midi_to_pitch_flat(snapped),
                velocity: if cursor_e % 2 == 1 { 104 } else { 96 },
                device: format!("Cell:{}", cell.id),
                detail: cell.name.into(),
                period_role: format!("{:?}", cell.context),
                extension_tag: format!("🧩 {}", cell.origin),
            });
        }
        cursor_e += dur_e;
    }
    out
}

// ============================================================================
// Learn-from-Solo PCFG Grammar Learner (Impro-Visor Signature Feature)
// ============================================================================

/// Abstract every note in a human solo (or MIDI transcription) into its chord-relative
/// [`AbstractToken`] (`role`, quantized `dur_eighths`, `slope`) and extract an empirical
/// weighted [`JazzGrammar`] (`"Bar"` + `"H4"` rules) that preserves rhythmic density and
/// harmonic role habits when generating fresh solos over *any other tune*!
pub fn learn_grammar_from_notes(
    name: &str,
    notes: &[PlayerNote],
    progression: &Timeline<Chord>,
) -> JazzGrammar {
    if notes.is_empty() || progression.is_empty() {
        let mut fallback = builtin_jazz_grammars()
            .into_iter()
            .next()
            .unwrap();
        fallback.name = name.to_string();
        fallback.description = format!("Learned fallback grammar `{name}` (no input notes).");
        return fallback;
    }

    let mut sorted = notes.to_vec();
    sorted.sort_by(|a, b| a.onset_beat.total_cmp(&b.onset_beat));

    let max_end_beat = sorted
        .iter()
        .map(|n| n.onset_beat + n.duration_beats.max(0.5))
        .fold(4.0_f64, f64::max);
    let total_bars = ((max_end_beat / 4.0).ceil() as usize).max(1);

    // Map each quantized eighth-note slot `(0..total_bars*8)` to optional `(midi, dur_eighths)`
    let total_slots = total_bars * 8;
    let mut slot_note: Vec<Option<(u8, u8)>> = vec![None; total_slots];
    for n in &sorted {
        let s = (n.onset_beat * 2.0).round().max(0.0) as usize;
        if s < total_slots && slot_note[s].is_none() {
            let d = (n.duration_beats * 2.0).round().clamp(1.0, 4.0) as u8;
            slot_note[s] = Some((n.midi, d));
        }
    }

    // Build half-bar (`4` eighths) abstract token sequences with empirical counts
    let mut half_bar_counts: BTreeMap<Vec<AbstractToken>, usize> = BTreeMap::new();
    let mut prev_midi: Option<i32> = None;

    for half_idx in 0..(total_bars * 2) {
        let base_slot = half_idx * 4;
        let mut seq: Vec<AbstractToken> = Vec::new();
        let mut local = 0usize;

        while local < 4 {
            let abs_slot = base_slot + local;
            if let Some((midi, raw_dur)) = slot_note[abs_slot] {
                let dur = (raw_dur as usize).min(4 - local).max(1) as u8;
                let beat_f = abs_slot as f64 * 0.5;
                let Some(ch) = chord_at_beat(progression, beat_f) else {
                    local += dur as usize;
                    continue;
                };
                let pc = midi % 12;
                let guides: Vec<u8> = ch.guide_tones().iter().map(|g| g.chroma()).collect();
                let chord_pcs = ch.pcset().to_vec();
                let sd_pcs = role_pitch_classes(ch, AbstractRole::SixthDimScale);
                let root_pc = ch.root.chroma();

                let role = if guides.contains(&pc) {
                    AbstractRole::GuideTone
                } else if chord_pcs.contains(&pc) {
                    AbstractRole::ChordTone
                } else if pc == (root_pc + 2) % 12 || pc == (root_pc + 9) % 12 {
                    AbstractRole::ColorTension
                } else if sd_pcs.contains(&pc) {
                    AbstractRole::SixthDimScale
                } else {
                    AbstractRole::ChromaticApproach
                };

                let slope = match prev_midi {
                    Some(pm) if (midi as i32) > pm => Slope::Up,
                    Some(pm) if (midi as i32) < pm => Slope::Down,
                    Some(_) => Slope::Same,
                    None => Slope::Any,
                };
                prev_midi = Some(midi as i32);
                seq.push(AbstractToken::new(role, dur, slope));
                local += dur as usize;
            } else {
                // Coalesce consecutive empty eighth-slots inside this half-bar into one Rest token
                let mut rest_len = 0u8;
                while local < 4 && slot_note[base_slot + local].is_none() {
                    rest_len += 1;
                    local += 1;
                }
                seq.push(AbstractToken::rest(rest_len));
            }
        }
        *half_bar_counts.entry(seq).or_insert(0) += 1;
    }

    let mut rules = vec![GrammarRule {
        lhs: "Bar".into(),
        rhs: vec![nt("H4"), nt("H4")],
        weight: 1.0,
    }];
    let total_halves: usize = half_bar_counts.values().sum::<usize>().max(1);
    for (seq, cnt) in half_bar_counts {
        rules.push(GrammarRule {
            lhs: "H4".into(),
            rhs: seq.into_iter().map(GrammarSymbol::Terminal).collect(),
            weight: cnt as f64 / total_halves as f64,
        });
    }

    JazzGrammar {
        name: name.to_string(),
        description: format!(
            "Empirical PCFG learned from {} notes across {} bars ({} distinct half-bar patterns).",
            sorted.len(),
            total_bars,
            rules.len().saturating_sub(1)
        ),
        rules,
    }
}
