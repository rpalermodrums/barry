//! WebAssembly bindings (`wasm-bindgen`) for `barry` (Barry Harris superset).

use amadeus_audio::{render_timeline, AuditionConfig, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline,
};
use amadeus_io::NoteEvent;
use barry_core::{
    all_5432_phrases, all_borrows, analyze_progression, arrange_solo_piano, bipolar_morph,
    build_trio_arrangement, builtin_solo_pieces, builtin_standards, chromatic_scale_rule,
    contrary_motion_cycle, cross_parent_hops, descend_with_half_steps, dominant_eight_triads,
    dominant_four_minors, explain_any_voicing, four_brothers, generate_bebop_line,
    guitar_drop_cycle, harmonize_line_locked_hands, lookup_solo_piece, lookup_standard,
    map_chord_to_scales, monk_voicing_corpus, move_under_melody, reharmonize_progression,
    BebopScaleFamily, BipolarMove, DiminishedParent, SixthDimKind, SixthDimScale, SoloStyle,
    SpreadKind,
};
use wasm_bindgen::prelude::*;

fn to_js_err(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn parse_kind(kind: &str) -> Result<SixthDimKind, JsValue> {
    match kind.to_ascii_lowercase().as_str() {
        "major6" | "maj6" | "major_6th_diminished" => Ok(SixthDimKind::Major6Dim),
        "minor6" | "min6" | "minor_6th_diminished" => Ok(SixthDimKind::Minor6Dim),
        "dom7" | "dominant7" | "dominant_7th_diminished" => Ok(SixthDimKind::Dom7Dim),
        "dom7b5" | "7b5" | "dominant_7b5_diminished" => Ok(SixthDimKind::Dom7b5Dim),
        _ => Err(JsValue::from_str(&format!("unknown 6th-dim kind `{kind}`"))),
    }
}

fn parse_spread(spread: &str) -> SpreadKind {
    match spread.to_ascii_lowercase().as_str() {
        "close" => SpreadKind::Close,
        "drop3" => SpreadKind::Drop3,
        "drop24" => SpreadKind::Drop24,
        _ => SpreadKind::Drop2,
    }
}

fn parse_family(family: &str) -> Result<BebopScaleFamily, JsValue> {
    match family.to_ascii_lowercase().as_str() {
        "dominant" | "dom" | "mixolydian" => Ok(BebopScaleFamily::Dominant),
        "major" | "maj" | "ionian" => Ok(BebopScaleFamily::Major),
        "minor6" | "min6" | "m6" => Ok(BebopScaleFamily::Minor6),
        "dorian" | "m7" => Ok(BebopScaleFamily::Dorian),
        _ => Err(JsValue::from_str(&format!("unknown bebop scale family `{family}`"))),
    }
}

#[wasm_bindgen(js_name = "mapChordToScales")]
pub fn map_chord_to_scales_js(symbol: &str) -> Result<JsValue, JsValue> {
    let chord: Chord = symbol.parse().map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&map_chord_to_scales(&chord)).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "fourBrothers")]
pub fn four_brothers_js(symbol: &str) -> Result<JsValue, JsValue> {
    let chord: Chord = symbol.parse().map_err(to_js_err)?;
    let out: Option<Vec<String>> = four_brothers(&chord)
        .map(|arr| arr.iter().map(|c| c.to_string()).collect());
    serde_wasm_bindgen::to_value(&out).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "harmonizedCycle")]
pub fn harmonized_cycle_js(tonic: &str, kind: &str, spread: &str, octave: i16) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let cycle: Vec<Vec<String>> = sd
        .harmonized_cycle(parse_spread(spread), octave)
        .into_iter()
        .map(|v| v.pitches().iter().map(|p| p.to_string()).collect())
        .collect();
    serde_wasm_bindgen::to_value(&cycle).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "renderCyclePcm")]
pub fn render_cycle_pcm(tonic: &str, kind: &str, spread: &str, octave: i16, bpm: f64) -> Result<js_sys::Float32Array, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let mut events = Vec::new();
    for (i, v) in sd.harmonized_cycle(parse_spread(spread), octave).into_iter().enumerate() {
        let onset = Rational::from_int(i as i64);
        for (vi, &p) in v.pitches().iter().enumerate() {
            events.push(TimedEvent::new(onset, Rational::ONE, NoteEvent::new(p, 92).with_voice(vi)));
        }
    }
    let tl = Timeline::from_events(events);
    let buf = render_timeline(&tl, &AuditionConfig { bpm, ..Default::default() }, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "allBorrows")]
pub fn all_borrows_js(tonic: &str, kind: &str, count: u8, spread: &str, octave: i16) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let base = sd.chord_at(0, parse_spread(spread), octave);
    serde_wasm_bindgen::to_value(&all_borrows(&base, &sd, count)).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "descendHalfSteps")]
pub fn descend_half_steps_js(tonic: &str, family: &str, start_pitch: &str, num_notes: usize, hs_count: Option<u8>) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let start: Pitch = start_pitch.parse().map_err(to_js_err)?;
    let phrase = descend_with_half_steps(spc, parse_family(family)?, start, num_notes, hs_count).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&phrase).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "renderBebopLinePcm")]
pub fn render_bebop_line_pcm(
    chords: Vec<String>,
    start_pitch: &str,
    beats_per_chord: i32,
    bpm: f64,
    swing: f64,
    seed: u32,
) -> Result<js_sys::Float32Array, JsValue> {
    let dur = Rational::from_int(beats_per_chord.max(1) as i64);
    let mut prog_evs = Vec::new();
    for (i, sym) in chords.iter().enumerate() {
        prog_evs.push(TimedEvent::new(Rational::from_int(i as i64) * dur, dur, sym.parse::<Chord>().map_err(to_js_err)?));
    }
    let prog = Timeline::from_events(prog_evs);
    let start: Pitch = start_pitch.parse().map_err(to_js_err)?;
    let line = generate_bebop_line(&prog, Meter::COMMON, start, seed as u64).map_err(to_js_err)?;

    let mut combined = Vec::new();
    for ev in line.timeline.events() {
        combined.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(4)));
    }
    for c_ev in prog.events() {
        for (vi, p) in c_ev.value.default_voicing(3).into_iter().take(4).enumerate() {
            combined.push(TimedEvent::new(c_ev.onset, c_ev.duration, NoteEvent::new(p, 62).with_voice(vi)));
        }
    }
    let tl = Timeline::from_events(combined);
    let cfg = AuditionConfig {
        bpm,
        swing_ratio: swing,
        strum_ms: 0.0,
        patch: SynthPatch::ElectricPiano,
        ..Default::default()
    };
    let buf = render_timeline(&tl, &cfg, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "analyzeAndReharmonize")]
pub fn analyze_and_reharmonize_js(chords: Vec<String>, beats_per_chord: i32) -> Result<JsValue, JsValue> {
    let dur = Rational::from_int(beats_per_chord.max(1) as i64);
    let mut prog_evs = Vec::new();
    for (i, sym) in chords.iter().enumerate() {
        prog_evs.push(TimedEvent::new(Rational::from_int(i as i64) * dur, dur, sym.parse::<Chord>().map_err(to_js_err)?));
    }
    let prog = Timeline::from_events(prog_evs);
    let analysis = analyze_progression(&prog);
    let reharms = reharmonize_progression(&prog);
    serde_wasm_bindgen::to_value(&(analysis, reharms)).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "listStandards")]
pub fn list_standards_js() -> Result<JsValue, JsValue> {
    #[derive(serde::Serialize)]
    struct StdSummary {
        slug: String,
        title: String,
        key_name: String,
        default_bpm: f64,
        chords: Vec<String>,
    }
    let list: Vec<StdSummary> = builtin_standards()
        .into_iter()
        .map(|s| StdSummary {
            slug: s.slug,
            title: s.title,
            key_name: s.key_name,
            default_bpm: s.default_bpm,
            chords: s.progression.events().iter().map(|e| e.value.to_string()).collect(),
        })
        .collect();
    serde_wasm_bindgen::to_value(&list).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "renderStandardTrioPcm")]
pub fn render_standard_trio_pcm(
    slug: &str,
    solo_voice: &str,
    bpm: f64,
    swing: f64,
    seed: u32,
) -> Result<js_sys::Float32Array, JsValue> {
    let std = lookup_standard(slug).ok_or_else(|| JsValue::from_str("unknown standard"))?;
    let line = generate_bebop_line(&std.progression, Meter::COMMON, std.start_solo_pitch, seed as u64)
        .map_err(to_js_err)?;
    let trio = build_trio_arrangement(&std.progression, &line, SpreadKind::Drop2);
    let mut combined = Vec::new();
    let mode = solo_voice.to_ascii_lowercase();
    if mode == "all" || mode == "melody" {
        for ev in trio.melody.events() {
            combined.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(5)));
        }
    }
    if mode == "all" || mode == "comp" {
        for ev in trio.comp.events() {
            for (vi, &p) in ev.value.pitches().iter().enumerate() {
                combined.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, 64).with_voice(1 + vi)));
            }
        }
    }
    if mode == "all" || mode == "bass" {
        for ev in trio.bass.events() {
            combined.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value, 86).with_voice(0)));
        }
    }
    let tl = Timeline::from_events(combined);
    let cfg = AuditionConfig {
        bpm,
        swing_ratio: swing,
        strum_ms: 0.0,
        patch: SynthPatch::ElectricPiano,
        ..Default::default()
    };
    let buf = render_timeline(&tl, &cfg, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "guitarCycle")]
pub fn guitar_cycle_js(tonic: &str, kind: &str, spread: &str, octave: i16) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let rows: Vec<(Vec<String>, Option<String>)> = guitar_drop_cycle(&sd, parse_spread(spread), octave, 4)
        .into_iter()
        .map(|(v, f)| (v.pitches().iter().map(|p| p.to_string()).collect(), f.map(|x| x.chord_box)))
        .collect();
    serde_wasm_bindgen::to_value(&rows).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "renderContraryPcm")]
pub fn render_contrary_pcm(tonic: &str, kind: &str, spread: &str, steps: usize, bpm: f64) -> Result<js_sys::Float32Array, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let seq = contrary_motion_cycle(&sd, parse_spread(spread), 4, steps, true);
    let mut events = Vec::new();
    for (i, v) in seq.into_iter().enumerate() {
        let onset = Rational::from_int((i * 2) as i64);
        for (vi, &p) in v.pitches().iter().enumerate() {
            events.push(TimedEvent::new(onset, Rational::from_int(2), NoteEvent::new(p, 92).with_voice(vi)));
        }
    }
    let buf = render_timeline(&Timeline::from_events(events), &AuditionConfig { bpm, ..Default::default() }, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "renderUnderMelodyPcm")]
pub fn render_under_melody_pcm(tonic: &str, kind: &str, spread: &str, steps: usize, bpm: f64) -> Result<js_sys::Float32Array, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let start = sd.chord_at(0, parse_spread(spread), 4);
    let seq = move_under_melody(&start, &sd, steps, -1);
    let mut events = Vec::new();
    for (i, v) in seq.into_iter().enumerate() {
        let onset = Rational::from_int((i * 2) as i64);
        for (vi, &p) in v.pitches().iter().enumerate() {
            events.push(TimedEvent::new(onset, Rational::from_int(2), NoteEvent::new(p, 92).with_voice(vi)));
        }
    }
    let buf = render_timeline(&Timeline::from_events(events), &AuditionConfig { bpm, ..Default::default() }, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "contraryCycleData")]
pub fn contrary_cycle_data_js(tonic: &str, kind: &str, spread: &str, steps: usize) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let seq: Vec<Vec<String>> = contrary_motion_cycle(&sd, parse_spread(spread), 4, steps, true)
        .into_iter()
        .map(|v| v.pitches().iter().map(|p| p.to_string()).collect())
        .collect();
    serde_wasm_bindgen::to_value(&seq).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "underMelodyData")]
pub fn under_melody_data_js(tonic: &str, kind: &str, spread: &str, steps: usize) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let start = sd.chord_at(0, parse_spread(spread), 4);
    let seq: Vec<Vec<String>> = move_under_melody(&start, &sd, steps, -1)
        .into_iter()
        .map(|v| v.pitches().iter().map(|p| p.to_string()).collect())
        .collect();
    serde_wasm_bindgen::to_value(&seq).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "renderVoicingPcm")]
pub fn render_voicing_pcm(pitches: Vec<String>, bpm: f64) -> Result<js_sys::Float32Array, JsValue> {
    let parsed: Vec<Pitch> = pitches.iter().map(|s| s.parse()).collect::<Result<_, _>>().map_err(to_js_err)?;
    let evs = parsed
        .into_iter()
        .enumerate()
        .map(|(i, p)| TimedEvent::new(Rational::ZERO, Rational::from_int(2), NoteEvent::new(p, 96).with_voice(i)))
        .collect();
    let buf = render_timeline(&Timeline::from_events(evs), &AuditionConfig { bpm, ..Default::default() }, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "renderDescendPcm")]
pub fn render_descend_pcm(
    tonic: &str,
    family: &str,
    start_pitch: &str,
    num_notes: usize,
    hs_count: Option<u8>,
    bpm: f64,
    swing: f64,
) -> Result<js_sys::Float32Array, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let start: Pitch = start_pitch.parse().map_err(to_js_err)?;
    let phrase = descend_with_half_steps(spc, parse_family(family)?, start, num_notes, hs_count).map_err(to_js_err)?;
    let tl = phrase.timeline.map_values(|ap| NoteEvent::new(ap.pitch, 100));
    let cfg = AuditionConfig {
        bpm,
        swing_ratio: swing,
        strum_ms: 0.0,
        patch: SynthPatch::ElectricPiano,
        ..Default::default()
    };
    let buf = render_timeline(&tl, &cfg, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "borrowCards")]
pub fn borrow_cards_js(tonic: &str, kind: &str, count: u8, spread: &str, octave: i16) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let base = sd.chord_at(0, parse_spread(spread), octave);
    #[derive(serde::Serialize)]
    struct Card {
        pitches: Vec<String>,
        borrow_count: u8,
        moved_voices: Vec<usize>,
        detected: Option<String>,
    }
    let cards: Vec<Card> = all_borrows(&base, &sd, count)
        .into_iter()
        .take(10)
        .map(|b| Card {
            pitches: b.voicing.pitches().iter().map(|p| p.to_string()).collect(),
            borrow_count: b.borrow_count,
            moved_voices: b.moved_voices,
            detected: b.detected_symbol,
        })
        .collect();
    serde_wasm_bindgen::to_value(&cards).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "descendCards")]
pub fn descend_cards_js(
    tonic: &str,
    family: &str,
    start_pitch: &str,
    num_notes: usize,
    hs_count: Option<u8>,
) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let start: Pitch = start_pitch.parse().map_err(to_js_err)?;
    let phrase = descend_with_half_steps(spc, parse_family(family)?, start, num_notes, hs_count).map_err(to_js_err)?;
    #[derive(serde::Serialize)]
    struct NoteRow {
        pitch: String,
        role: String,
        provenance: String,
        downbeat: bool,
    }
    #[derive(serde::Serialize)]
    struct Out {
        device: String,
        downbeat_ratio: f64,
        notes: Vec<NoteRow>,
    }
    let notes = phrase
        .timeline
        .events()
        .iter()
        .enumerate()
        .map(|(i, e)| NoteRow {
            pitch: e.value.pitch.to_string(),
            role: format!("{:?}", e.value.role),
            provenance: e.value.provenance.clone(),
            downbeat: i % 2 == 0,
        })
        .collect();
    serde_wasm_bindgen::to_value(&Out {
        device: phrase.device,
        downbeat_ratio: phrase.downbeat_chord_tone_ratio,
        notes,
    })
    .map_err(to_js_err)
}

// ============================================================================
// v0.3 "Theory of Theories & Monk Edition" WASM Endpoints
// ============================================================================

#[wasm_bindgen(js_name = "monkCorpus")]
pub fn monk_corpus_js() -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(&monk_voicing_corpus()).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "explainAnyVoicing")]
pub fn explain_any_voicing_js(pitches: Vec<String>) -> Result<JsValue, JsValue> {
    let parsed: Vec<Pitch> = pitches
        .iter()
        .map(|s| s.parse())
        .collect::<Result<_, _>>()
        .map_err(to_js_err)?;
    if parsed.is_empty() {
        return Err(JsValue::from_str("provide at least 1 pitch"));
    }
    serde_wasm_bindgen::to_value(&explain_any_voicing(&parsed)).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "bipolarMorph")]
pub fn bipolar_morph_js(parent_idx: u8, moves: Vec<i8>) -> Result<JsValue, JsValue> {
    let parent = DiminishedParent::from_pc(parent_idx % 3);
    let m = [
        BipolarMove::from_i8(*moves.first().unwrap_or(&0)),
        BipolarMove::from_i8(*moves.get(1).unwrap_or(&0)),
        BipolarMove::from_i8(*moves.get(2).unwrap_or(&0)),
        BipolarMove::from_i8(*moves.get(3).unwrap_or(&0)),
    ];
    let res = bipolar_morph(parent, m, 4);
    #[derive(serde::Serialize)]
    struct Out {
        parent: String,
        parent_pcs: [u8; 4],
        moves: [i8; 4],
        l1_distance: u8,
        pitches: Vec<String>,
        class: String,
        detected_symbol: Option<String>,
        whole_tone_split: (u8, u8),
        semitone_rubs: Vec<(u8, u8)>,
        explanation: String,
    }
    serde_wasm_bindgen::to_value(&Out {
        parent: res.parent.to_string(),
        parent_pcs: res.parent.pcs(),
        moves: [m[0].delta(), m[1].delta(), m[2].delta(), m[3].delta()],
        l1_distance: res.l1_distance,
        pitches: res.pitches.iter().map(|p| p.to_string()).collect(),
        class: format!("{:?}", res.class),
        detected_symbol: res.detected_symbol,
        whole_tone_split: res.whole_tone_split,
        semitone_rubs: res.semitone_rubs,
        explanation: res.explanation,
    })
    .map_err(to_js_err)
}

#[wasm_bindgen(js_name = "dominantLattice")]
pub fn dominant_lattice_js(symbol: &str) -> Result<JsValue, JsValue> {
    let chord: Chord = symbol.parse().map_err(to_js_err)?;
    let minors = dominant_four_minors(&chord);
    let triads = dominant_eight_triads(&chord);
    #[derive(serde::Serialize)]
    struct Out {
        chord: String,
        parent: String,
        minors: Vec<barry_core::DominantMinorColor>,
        triads: Vec<barry_core::DiminishedTriad>,
    }
    let parent = barry_core::diminished_parent_of(&chord)
        .unwrap_or_else(|| DiminishedParent::from_pc((chord.root.chroma() + 1) % 12));
    serde_wasm_bindgen::to_value(&Out {
        chord: chord.to_string(),
        parent: parent.to_string(),
        minors: minors.into_iter().collect(),
        triads,
    })
    .map_err(to_js_err)
}

#[wasm_bindgen(js_name = "renderVoicingPairPcm")]
pub fn render_voicing_pair_pcm(
    voicing_a: Vec<String>,
    voicing_b: Vec<String>,
    bpm: f64,
    piano: bool,
) -> Result<js_sys::Float32Array, JsValue> {
    let pa: Vec<Pitch> = voicing_a.iter().map(|s| s.parse()).collect::<Result<_, _>>().map_err(to_js_err)?;
    let pb: Vec<Pitch> = voicing_b.iter().map(|s| s.parse()).collect::<Result<_, _>>().map_err(to_js_err)?;
    let mut evs = Vec::new();
    for (i, p) in pa.into_iter().enumerate() {
        evs.push(TimedEvent::new(Rational::ZERO, Rational::from_int(2), NoteEvent::new(p, 92).with_voice(i)));
    }
    for (i, p) in pb.into_iter().enumerate() {
        evs.push(TimedEvent::new(Rational::from_int(2), Rational::from_int(3), NoteEvent::new(p, 92).with_voice(i)));
    }
    let cfg = AuditionConfig {
        bpm,
        strum_ms: 14.0,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(evs), &cfg, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "renderVoicingStyledPcm")]
pub fn render_voicing_styled_pcm(
    pitches: Vec<String>,
    bpm: f64,
    piano: bool,
) -> Result<js_sys::Float32Array, JsValue> {
    let parsed: Vec<Pitch> = pitches.iter().map(|s| s.parse()).collect::<Result<_, _>>().map_err(to_js_err)?;
    let evs = parsed
        .into_iter()
        .enumerate()
        .map(|(i, p)| TimedEvent::new(Rational::ZERO, Rational::from_int(3), NoteEvent::new(p, 94).with_voice(i)))
        .collect();
    let cfg = AuditionConfig {
        bpm,
        strum_ms: 12.0,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(evs), &cfg, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

fn parse_solo_style(style: &str) -> SoloStyle {
    match style.to_ascii_lowercase().as_str() {
        "monk" | "monk_bite" | "monkbite" => SoloStyle::MonkBite,
        "locked" | "locked_hands" | "lockedhands" => SoloStyle::LockedHands,
        _ => SoloStyle::CleanBarry,
    }
}

#[wasm_bindgen(js_name = "listSoloPieces")]
pub fn list_solo_pieces_js() -> Result<JsValue, JsValue> {
    #[derive(serde::Serialize)]
    struct PieceSummary {
        slug: String,
        title: String,
        key_name: String,
        default_bpm: f64,
        chords: Vec<String>,
        notes: String,
        parent_hops: Vec<barry_core::ParentTransition>,
    }
    let out: Vec<PieceSummary> = builtin_solo_pieces()
        .into_iter()
        .map(|p| {
            let cs: Vec<Chord> = p.chords.events().iter().map(|e| e.value.clone()).collect();
            let hops = cross_parent_hops(&cs);
            PieceSummary {
                slug: p.slug,
                title: p.title,
                key_name: p.key_name,
                default_bpm: p.default_bpm,
                chords: cs.iter().map(|c| c.to_string()).collect(),
                notes: p.notes,
                parent_hops: hops,
            }
        })
        .collect();
    serde_wasm_bindgen::to_value(&out).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "arrangeSoloPiece")]
pub fn arrange_solo_piece_js(slug: &str, style: &str) -> Result<JsValue, JsValue> {
    let piece = lookup_solo_piece(slug).ok_or_else(|| JsValue::from_str("unknown solo piece"))?;
    let arr = arrange_solo_piano(&piece, parse_solo_style(style));
    #[derive(serde::Serialize)]
    struct SliceRow {
        beat: f64,
        chord: String,
        scale: String,
        melody: String,
        lh: Vec<String>,
        rh: Vec<String>,
        technique: String,
    }
    #[derive(serde::Serialize)]
    struct Out {
        piece_slug: String,
        style: String,
        retained_rub_count: usize,
        inner_motion_count: usize,
        slices: Vec<SliceRow>,
    }
    let slices = arr
        .slices
        .into_iter()
        .map(|s| SliceRow {
            beat: s.onset.to_f64(),
            chord: s.chord_symbol,
            scale: s.scale_used,
            melody: s.melody_pitch.to_string(),
            lh: s.lh_pitches.iter().map(|p| p.to_string()).collect(),
            rh: s.rh_pitches.iter().map(|p| p.to_string()).collect(),
            technique: s.technique,
        })
        .collect();
    serde_wasm_bindgen::to_value(&Out {
        piece_slug: arr.piece_slug,
        style: format!("{:?}", arr.style),
        retained_rub_count: arr.retained_rub_count,
        inner_motion_count: arr.inner_motion_count,
        slices,
    })
    .map_err(to_js_err)
}

#[wasm_bindgen(js_name = "renderSoloPiecePcm")]
pub fn render_solo_piece_pcm(
    slug: &str,
    style: &str,
    bpm: f64,
    piano: bool,
) -> Result<js_sys::Float32Array, JsValue> {
    let piece = lookup_solo_piece(slug).ok_or_else(|| JsValue::from_str("unknown solo piece"))?;
    let arr = arrange_solo_piano(&piece, parse_solo_style(style));
    let mut evs = Vec::new();
    for sl in arr.slices {
        for (i, p) in sl.lh_pitches.into_iter().enumerate() {
            evs.push(TimedEvent::new(
                sl.onset,
                sl.duration + Rational::EIGHTH,
                NoteEvent::new(p, 84).with_voice(i),
            ));
        }
        let rh_len = sl.rh_pitches.len();
        for (i, p) in sl.rh_pitches.into_iter().enumerate() {
            let vel = if i + 1 == rh_len { 104 } else { 76 };
            evs.push(TimedEvent::new(
                sl.onset,
                sl.duration,
                NoteEvent::new(p, vel).with_voice(4 + i),
            ));
        }
    }
    let cfg = AuditionConfig {
        bpm,
        swing_ratio: piece.swing,
        strum_ms: 8.0,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(evs), &cfg, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "workshop5432")]
pub fn workshop_5432_js(symbol: &str) -> Result<JsValue, JsValue> {
    let chord: Chord = symbol.parse().map_err(to_js_err)?;
    let phrases = all_5432_phrases(&chord, 4).map_err(to_js_err)?;
    let family = BebopScaleFamily::from_chord(&chord);
    let chrom_desc = chromatic_scale_rule(chord.root, family, chord.root.in_octave(5), false, 9);
    let chrom_asc = chromatic_scale_rule(chord.root, family, chord.root.in_octave(4), true, 9);

    #[derive(serde::Serialize)]
    struct PhraseRow {
        id: String,
        label: String,
        pitches: Vec<String>,
        roles: Vec<String>,
        downbeat_ratio: f64,
    }
    let to_row = |id: &str, label: String, ph: barry_core::BebopPhrase| PhraseRow {
        id: id.into(),
        label,
        pitches: ph.timeline.events().iter().map(|e| e.value.pitch.to_string()).collect(),
        roles: ph.timeline.events().iter().map(|e| format!("{:?}", e.value.role)).collect(),
        downbeat_ratio: ph.downbeat_chord_tone_ratio,
    };

    let mut rows = Vec::new();
    for (idx, ph) in phrases.into_iter().enumerate() {
        let trig = 5 - idx;
        rows.push(to_row(
            &format!("trig-{trig}"),
            format!("5-4-3-2 Trigger {trig} ({symbol})"),
            ph,
        ));
    }
    rows.push(to_row("chrom-desc", format!("Barry Chromatic Descent ({symbol})"), chrom_desc));
    rows.push(to_row("chrom-asc", format!("Barry Chromatic Ascent ({symbol})"), chrom_asc));
    serde_wasm_bindgen::to_value(&rows).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "renderWorkshopPhrasePcm")]
pub fn render_workshop_phrase_pcm(
    symbol: &str,
    pitches: Vec<String>,
    locked_hands: bool,
    bpm: f64,
    swing: f64,
    piano: bool,
) -> Result<js_sys::Float32Array, JsValue> {
    let chord: Chord = symbol.parse().map_err(to_js_err)?;
    let parsed: Vec<Pitch> = pitches.iter().map(|s| s.parse()).collect::<Result<_, _>>().map_err(to_js_err)?;
    let prog = Timeline::from_events(vec![TimedEvent::new(
        Rational::ZERO,
        Rational::from_int(8),
        chord.clone(),
    )]);
    let mel_evs: Vec<TimedEvent<barry_core::AnnotatedPitch>> = parsed
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            TimedEvent::new(
                Rational::from_int(i as i64) * Rational::EIGHTH,
                Rational::EIGHTH,
                barry_core::AnnotatedPitch {
                    pitch: p,
                    role: barry_core::ToneRole::ChordTone,
                    provenance: "workshop".into(),
                },
            )
        })
        .collect();
    let line = barry_core::BebopLine {
        timeline: Timeline::from_events(mel_evs),
        downbeat_chord_tone_ratio: 1.0,
        devices_used: vec![],
    };

    let mut evs = Vec::new();
    if locked_hands {
        let blocks = harmonize_line_locked_hands(&line, &prog);
        for ev in blocks.events() {
            let n = ev.value.pitches().len();
            for (vi, &p) in ev.value.pitches().iter().enumerate() {
                let vel = if vi + 1 == n { 104 } else { 76 };
                evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, vel).with_voice(vi)));
            }
        }
    } else {
        // Single-note line + soft LH shell comp!
        for ev in line.timeline.events() {
            evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(4)));
        }
        for (vi, p) in chord.default_voicing(3).into_iter().take(4).enumerate() {
            evs.push(TimedEvent::new(Rational::ZERO, Rational::from_int(4), NoteEvent::new(p, 58).with_voice(vi)));
        }
    }
    let cfg = AuditionConfig {
        bpm,
        swing_ratio: swing,
        strum_ms: 0.0,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(evs), &cfg, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "renderLockedHandsStandardPcm")]
pub fn render_locked_hands_standard_pcm(
    slug: &str,
    locked_hands: bool,
    bpm: f64,
    swing: f64,
    seed: u32,
    piano: bool,
) -> Result<js_sys::Float32Array, JsValue> {
    let std = lookup_standard(slug).ok_or_else(|| JsValue::from_str("unknown standard"))?;
    let line = generate_bebop_line(&std.progression, Meter::COMMON, std.start_solo_pitch, seed as u64)
        .map_err(to_js_err)?;
    let trio = build_trio_arrangement(&std.progression, &line, SpreadKind::Drop2);

    let mut evs = Vec::new();
    // Always keep walking bass grounding the harmony!
    for ev in trio.bass.events() {
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value, 86).with_voice(0)));
    }
    if locked_hands {
        let blocks = harmonize_line_locked_hands(&line, &std.progression);
        for ev in blocks.events() {
            let n = ev.value.pitches().len();
            for (vi, &p) in ev.value.pitches().iter().enumerate() {
                let vel = if vi + 1 == n { 104 } else { 72 };
                evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, vel).with_voice(1 + vi)));
            }
        }
    } else {
        for ev in trio.comp.events() {
            for (vi, &p) in ev.value.pitches().iter().enumerate() {
                evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, 62).with_voice(1 + vi)));
            }
        }
        for ev in trio.melody.events() {
            evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(6)));
        }
    }
    let cfg = AuditionConfig {
        bpm,
        swing_ratio: swing,
        strum_ms: 0.0,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(evs), &cfg, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}
