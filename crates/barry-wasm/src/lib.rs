//! WebAssembly bindings (`wasm-bindgen`) for `barry` (Barry Harris superset).

use amadeus_audio::{render_timeline, AuditionConfig, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline,
};
use amadeus_io::NoteEvent;
use barry_core::{
    all_borrows, analyze_progression, build_trio_arrangement, builtin_standards,
    contrary_motion_cycle, descend_with_half_steps, four_brothers, generate_bebop_line,
    guitar_drop_cycle, lookup_standard, map_chord_to_scales, move_under_melody,
    reharmonize_progression, BebopScaleFamily, SixthDimKind, SixthDimScale, SpreadKind,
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
