//! WebAssembly bindings (`wasm-bindgen`) for `barry` (Barry Harris superset).

use amadeus_audio::{render_timeline, AuditionConfig, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline,
};
use amadeus_io::NoteEvent;
use barry_core::{
    all_borrows, analyze_progression, descend_with_half_steps, four_brothers, generate_bebop_line,
    map_chord_to_scales, reharmonize_progression, BebopScaleFamily, SixthDimKind, SixthDimScale,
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
