//! WebAssembly bindings (`wasm-bindgen`) for `barry` (Barry Harris superset).

use std::cell::{Cell, RefCell};

use amadeus_audio::{
    render_timeline, render_timeline_sf2, AuditionConfig, DrumGroove, SynthPatch,
};
use amadeus_core::{
    Chord, EqualTemperament, Key, KeyMode, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent,
    Timeline,
};
use amadeus_io::{
    decode_abc, decode_mei, decode_midi_pitched, decode_musicxml, encode_midi2_clip_bytes,
    encode_midi_bytes, encode_musicxml_score, Midi2Options, MidiOptions, NoteEvent,
};
use amadeus_score::{Score, ScoreNote};
use barry_core::{
    all_5432_phrases, all_borrows, analyze_chorus_weimar, analyze_progression, analyze_solo_weimar,
    arrange_solo_piano, augmented_three_majors, augmented_three_minors, barry_chromatic_scale,
    barry_plug_gui_snapshot, bipolar_morph, build_trio_arrangement, builtin_bebop_cells,
    builtin_chart_templates,
    builtin_dual_lens_benchmarks, builtin_jazz_grammars, builtin_solo_pieces, builtin_standards,
    chromatic_scale_rule, classical_rosetta_catalog, collapse_ii_v_to_dominant,
    compare_chart_dual_lens, compare_notes_dual_lens, compute_reactive_comping,
    contrary_motion_cycle, contrary_split_cycle, cross_parent_hops, descend_with_half_steps,
    descend_with_metric_start, dominant_eight_triads, dominant_four_minors,
    double_diminished_scale, dual_geometry_frame, dual_geometry_progression,
    empirical_swing_ratio, essential_scale_arpeggios, eval_movement_pattern, explain_any_voicing,
    export_improvisor_ls, export_ireal_url, four_brothers, four_resolutions_to_tonic,
    generate_ballad_rubato, generate_barry_drill, generate_bebop_line,
    generate_concert_arrangement, generate_jam_bar_slice, generate_jam_chorus, generate_pcfg_solo,
    generate_phrased_bebop_line, grade_barry_drill, guitar_drop_cycle,
    harmonize_line_locked_hands, improvise_barry_solo_with_taste, insert_diminished_bridges,
    instrument_groove_profile, learn_grammar_from_notes, lookup_solo_piece, lookup_standard,
    map_chord_to_scales, midi_channel_for_voice, modal_rosetta_catalog, monk_voicing_corpus,
    move_under_melody, parse_custom_chart, parse_improvisor_ls, parse_ireal_url,
    pretty_chord_waterfall, put_minor_in_front_of_dominants, realize_cell_over_chord,
    reduce_dual_lens_hierarchy, reduce_dual_lens_timeline, reharmonize_progression,
    render_barry_plug_gui_svg, respond_to_player_fours, rhythm_before_notes_demo,
    run_dual_lens_corpus_benchmark, sixth_dim_triads, sixth_dim_two_voice,
    solve_barry_guitar_voicings, voice_lead_progression_style, xray_polyphonic_voicing,
    AugmentedParent, BarryDrill, BassFeelMode, BebopScaleFamily, BipolarMove, ChromaticSkipStyle,
    CompingStyle, ContrarySplit, DiminishedParent, FrontlineMode, GuitarDropType, GuitarStringSet,
    JamChorus, JamRequest, JazzVoicingStyle, MetricStart, MinorSixthDimFlavor, MotifState,
    MotionMode, PianoMasterStyle, PlayerNote, RhythmLabMode, SixthDimKind, SixthDimScale, SoloMode,
    SoloStretch, SoloStyle, SoloistStyle, SpreadKind, TasteProfile, TwoVoiceMode,
};
use wasm_bindgen::prelude::*;

fn to_js_err(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn parse_kind(kind: &str) -> Result<SixthDimKind, JsValue> {
    SixthDimKind::from_str_loose(kind)
        .ok_or_else(|| JsValue::from_str(&format!("unknown 6th-dim kind `{kind}`")))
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

// ============================================================================
// Guided "Listen & Discover" Story Mode (Long-Form Passages + Synced Visual Cues)
// ============================================================================

#[derive(serde::Serialize)]
struct StoryCue {
    start_sec: f64,
    end_sec: f64,
    title: String,
    caption: String,
    lh_pitches: Vec<String>,
    rh_pitches: Vec<String>,
    accent_pitches: Vec<String>,
    badge: String,
}

fn build_story_response(
    evs: Vec<TimedEvent<NoteEvent>>,
    cues: Vec<StoryCue>,
    bpm: f64,
    swing: f64,
    strum_ms: f64,
    piano: bool,
) -> Result<JsValue, JsValue> {
    build_story_response_ex(evs, cues, bpm, swing, strum_ms, piano, false, false)
}

thread_local! {
    static STORY_TEMPO_SCALE: Cell<f64> = const { Cell::new(1.0) };
    static STORY_DRUMS_ON: Cell<bool> = const { Cell::new(true) };
}

#[wasm_bindgen(js_name = "setStoryPlaybackOptions")]
pub fn set_story_playback_options(tempo_scale: f64, drums_enabled: bool) {
    STORY_TEMPO_SCALE.with(|s| s.set(tempo_scale.clamp(0.55, 1.50)));
    STORY_DRUMS_ON.with(|d| d.set(drums_enabled));
}

#[allow(clippy::too_many_arguments)]
fn build_story_response_ex(
    evs: Vec<TimedEvent<NoteEvent>>,
    cues: Vec<StoryCue>,
    bpm: f64,
    swing: f64,
    strum_ms: f64,
    piano: bool,
    swing_drums: bool,
    upright_bass: bool,
) -> Result<JsValue, JsValue> {
    build_story_response_with_solo(evs, cues, bpm, swing, strum_ms, piano, None, swing_drums, upright_bass)
}

#[allow(clippy::too_many_arguments)]
fn build_story_response_with_solo(
    evs: Vec<TimedEvent<NoteEvent>>,
    mut cues: Vec<StoryCue>,
    bpm: f64,
    swing: f64,
    strum_ms: f64,
    piano: bool,
    solo_patch: Option<SynthPatch>,
    swing_drums: bool,
    upright_bass: bool,
) -> Result<JsValue, JsValue> {
    let scale = STORY_TEMPO_SCALE.with(|s| s.get());
    let drums_ok = STORY_DRUMS_ON.with(|d| d.get());
    let eff_bpm = (bpm * scale).clamp(40.0, 280.0);
    if (scale - 1.0).abs() > 1e-6 {
        for c in &mut cues {
            c.start_sec /= scale;
            c.end_sec /= scale;
        }
    }
    let tl = Timeline::from_events(evs);
    let cfg = AuditionConfig {
        bpm: eff_bpm,
        swing_ratio: swing,
        strum_ms,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        solo_patch,
        swing_drums: swing_drums && drums_ok,
        upright_bass_voice0: upright_bass,
        room_ambience: true,
        ..Default::default()
    };
    let buf = render_timeline(&tl, &cfg, &EqualTemperament::default());
    let midi_raw = encode_midi_bytes(
        &tl,
        &MidiOptions {
            bpm: eff_bpm,
            swing_ratio: swing,
            track_name: "barry-guided-tour".into(),
            ..Default::default()
        },
    )
    .unwrap_or_default();

    let obj = js_sys::Object::new();
    let pcm = js_sys::Float32Array::from(buf.samples.as_slice());
    let midi_js = js_sys::Uint8Array::from(midi_raw.as_slice());
    let cues_js = serde_wasm_bindgen::to_value(&cues).map_err(to_js_err)?;
    js_sys::Reflect::set(&obj, &JsValue::from_str("pcm"), &pcm)?;
    js_sys::Reflect::set(&obj, &JsValue::from_str("midiBytes"), &midi_js)?;
    js_sys::Reflect::set(&obj, &JsValue::from_str("cues"), &cues_js)?;
    js_sys::Reflect::set(&obj, &JsValue::from_str("durationSec"), &JsValue::from_f64(buf.duration_seconds()))?;
    Ok(obj.into())
}

type StoryStepSpec = (&'static str, &'static str, &'static str, &'static [&'static str], &'static [&'static str], &'static [&'static str], i64);
type StoryLevelSpec = (&'static str, &'static str, &'static str, &'static [&'static str], &'static [&'static str], &'static [&'static str]);
type StoryBlockSpec = (&'static str, &'static str, &'static [&'static str], &'static [&'static str], i64);
type StoryRootlessBar = (&'static str, &'static str, &'static str, [&'static str; 2], &'static [&'static str], &'static [&'static str], i64);
type StoryFourBeatBar = (&'static str, &'static [&'static str], &'static [(&'static str, &'static str, i64, i64)]);
type StoryCompBar = (&'static str, &'static str, [&'static str; 2], &'static [&'static str], &'static [&'static str]);
type StoryWalkStep = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str], Option<&'static str>, i64);
type StoryBalladBar = (&'static str, &'static str, [&'static str; 2], &'static [&'static str], &'static [(&'static str, i64, i64)]);
type StoryTurnStep = (&'static str, &'static str, &'static str, &'static [&'static str], &'static [&'static str], i64);
type StoryPitchStep = (&'static str, &'static str, &'static str, Vec<&'static str>, Vec<Pitch>, i64);

/// Chapter 1 (~17s): "All of Music From One Spooky Chord"
/// Plays B°7, then moves 1 or 2 fingers at a time through G7, Dm6, G6, Quartal, G7b9, and resolves warmly to C6.
#[wasm_bindgen(js_name = "storyChapter1Genesis")]
pub fn story_chapter1_genesis(piano: bool) -> Result<JsValue, JsValue> {
    let bpm = 76.0;
    let sec_per_beat = 60.0 / bpm;
    let steps: [StoryStepSpec; 7] = [
        (
            "1. The Spooky Starting Chord (B°7)",
            "Start with four evenly spaced notes: B, D, F, Ab. It sounds suspended and mysterious—like an old silent movie.",
            "Origin",
            &[],
            &["B3", "D4", "F4", "Ab4"],
            &["B3", "D4", "F4", "Ab4"],
            3,
        ),
        (
            "2. Drop ONE Finger Down (Ab → G) = Instant Blues/Jazz!",
            "We moved JUST ONE finger down a single key (Ab → G). Instantly the mystery snaps into a warm, soulful G7 chord!",
            "−1 finger",
            &["G2"],
            &["B3", "D4", "F4", "G4"],
            &["G4"],
            3,
        ),
        (
            "3. Back to Spooky, Now Move That Finger UP (Ab → A) = Soulful Minor!",
            "Instead of going down, nudge that same note UP one notch (Ab → A). Suddenly it's a velvety, moody D minor 6th chord.",
            "+1 finger",
            &["D2"],
            &["B3", "D4", "F4", "A4"],
            &["A4"],
            3,
        ),
        (
            "4. Move Two Neighbors Down = Warm Sunny Major 6th",
            "Lower two adjacent fingers together (F → E and Ab → G). Now all the tension melts into a bright, cozy G6 chord.",
            "−2 fingers",
            &["G2"],
            &["B3", "D4", "E4", "G4"],
            &["E4", "G4"],
            3,
        ),
        (
            "5. Move Two Fingers in OPPOSITE Directions = Modern Film-Score Magic",
            "Pull one finger down (Ab → G) and push another up (B → C). You just invented the wide, floating 'quartal' sound of modern jazz!",
            "+1 / −1 contrary",
            &["G2"],
            &["C4", "D4", "F4", "G4"],
            &["C4", "G4"],
            3,
        ),
        (
            "6. Lean Into Tension (G7♭9)...",
            "Bring back that spooky B°7 over a low G bass—your ear immediately feels the magnetic pull wanting to come home...",
            "Magnetic Pull",
            &["G2", "F3"],
            &["B3", "D4", "F4", "Ab4"],
            &["Ab4"],
            2,
        ),
        (
            "7. ...And Breathe Home (C Major 6th)!",
            "Every voice glides just one tiny step into a glowing, resolved C6 chord. Almost all of jazz harmony lives right inside those moves.",
            "Home!",
            &["C2", "G2"],
            &["C4", "E4", "G4", "A4"],
            &["C4", "E4"],
            4,
        ),
    ];

    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let mut beat = 0i64;
    for (title, caption, badge, lh, rh, acc, dur_beats) in steps {
        let onset = Rational::from_int(beat);
        let dur = Rational::from_int(dur_beats);
        for (i, s) in lh.iter().enumerate() {
            let p: Pitch = s.parse().map_err(to_js_err)?;
            evs.push(TimedEvent::new(onset, dur, NoteEvent::new(p, 84).with_voice(i)));
        }
        for (i, s) in rh.iter().enumerate() {
            let p: Pitch = s.parse().map_err(to_js_err)?;
            evs.push(TimedEvent::new(onset, dur, NoteEvent::new(p, 96).with_voice(4 + i)));
        }
        cues.push(StoryCue {
            start_sec: beat as f64 * sec_per_beat,
            end_sec: (beat + dur_beats) as f64 * sec_per_beat,
            title: title.into(),
            caption: caption.into(),
            lh_pitches: lh.iter().map(|s| (*s).into()).collect(),
            rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
            accent_pitches: acc.iter().map(|s| (*s).into()).collect(),
            badge: badge.into(),
        });
        beat += dur_beats;
    }
    build_story_response(evs, cues, bpm, 0.5, 16.0, piano)
}

/// Chapter 2 (~14–16s): "Turning One Boring Chord Into a Breathing Song"
/// Compare `"flat"` (static C major) vs `"breathing"` (full 16-step ascending & descending 6th-dim journey)
/// vs `"frozen"` (melody pinned on top while inner harmony glides underneath).
#[wasm_bindgen(js_name = "storyChapter2Breathing")]
pub fn story_chapter2_breathing(mode: &str, piano: bool) -> Result<JsValue, JsValue> {
    let sd = SixthDimScale::major6(SpelledPitchClass::C);
    let mut evs = Vec::new();
    let mut cues = Vec::new();

    match mode {
        "flat" => {
            let bpm = 96.0;
            let spb = 60.0 / bpm;
            let lh = ["C2", "G2"];
            let rh = ["C4", "E4", "G4", "C5"];
            for bar in 0..4i64 {
                let onset = Rational::from_int(bar * 4);
                let dur = Rational::from_int(4);
                for (i, s) in lh.iter().enumerate() {
                    evs.push(TimedEvent::new(onset, dur, NoteEvent::new(s.parse().unwrap(), 80).with_voice(i)));
                }
                for (i, s) in rh.iter().enumerate() {
                    evs.push(TimedEvent::new(onset, dur, NoteEvent::new(s.parse().unwrap(), 88).with_voice(4 + i)));
                }
                cues.push(StoryCue {
                    start_sec: (bar * 4) as f64 * spb,
                    end_sec: ((bar + 1) * 4) as f64 * spb,
                    title: format!("Bar {} of 4 — Static C Major Chord", bar + 1),
                    caption: "Same four notes hammered over and over. Technically 'correct', but nothing is moving or breathing.".into(),
                    lh_pitches: lh.iter().map(|s| (*s).into()).collect(),
                    rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
                    accent_pitches: vec![],
                    badge: "Static".into(),
                });
            }
            build_story_response(evs, cues, bpm, 0.5, 10.0, piano)
        }
        "frozen" => {
            let bpm = 82.0;
            let spb = 60.0 / bpm;
            let start = sd.chord_at(0, SpreadKind::Drop2, 4);
            let mut seq = move_under_melody(&start, &sd, 5, -1);
            // Come back up gently to resolve home!
            seq.push(sd.chord_at(0, SpreadKind::Drop2, 4));
            let top_str = start.top().to_string();
            for (idx, v) in seq.iter().enumerate() {
                let onset = Rational::from_int((idx * 2) as i64);
                let dur = if idx + 1 == seq.len() { Rational::from_int(4) } else { Rational::from_int(2) };
                let lh = if idx % 2 == 0 { vec!["C2", "G2"] } else { vec!["C2"] };
                for (i, s) in lh.iter().enumerate() {
                    evs.push(TimedEvent::new(onset, dur, NoteEvent::new(s.parse().unwrap(), 78).with_voice(i)));
                }
                for (i, &p) in v.pitches().iter().enumerate() {
                    let vel = if i + 1 == v.pitches().len() { 102 } else { 82 };
                    evs.push(TimedEvent::new(onset, dur, NoteEvent::new(p, vel).with_voice(4 + i)));
                }
                let is_home = idx == 0 || idx + 1 == seq.len();
                cues.push(StoryCue {
                    start_sec: (idx * 2) as f64 * spb,
                    end_sec: (idx * 2 + if idx + 1 == seq.len() { 4 } else { 2 }) as f64 * spb,
                    title: if is_home {
                        format!("Top Note {top_str} Frozen — Warm Home Chord")
                    } else {
                        format!("Step {idx} — Top Note {top_str} Stays Still, Inner Choir Glides Down!")
                    },
                    caption: format!(
                        "Watch the bright coral note ({top_str}) stay completely pinned on top while the lower voices shift smoothly through Barry's 6th-diminished scale."
                    ),
                    lh_pitches: lh.iter().map(|s| (*s).into()).collect(),
                    rh_pitches: v.pitches().iter().map(|p| p.to_string()).collect(),
                    accent_pitches: vec![top_str.clone()],
                    badge: if idx % 2 == 0 { "Home Color".into() } else { "Passing Glow".into() },
                });
            }
            build_story_response(evs, cues, bpm, 0.5, 14.0, piano)
        }
        _ => {
            // "breathing": Full 17-chord ascending & descending 6th-diminished journey (~15 seconds!)
            let bpm = 108.0;
            let spb = 60.0 / bpm;
            let mut cycle = sd.harmonized_cycle(SpreadKind::Drop2, 4);
            let mut down: Vec<_> = cycle.iter().rev().skip(1).cloned().collect();
            cycle.append(&mut down); // 17 lush steps up & back home!
            let mut beat = 0i64;
            for (idx, v) in cycle.iter().enumerate() {
                let dur_b = if idx + 1 == cycle.len() { 4 } else { 1 };
                let onset = Rational::from_int(beat);
                let dur = Rational::from_int(dur_b);
                let is_tonic = idx % 2 == 0;
                let lh: Vec<&str> = if idx % 4 == 0 || idx + 1 == cycle.len() {
                    vec!["C2", "G2"]
                } else {
                    vec![]
                };
                for (i, s) in lh.iter().enumerate() {
                    evs.push(TimedEvent::new(onset, Rational::from_int(4), NoteEvent::new(s.parse().unwrap(), 76).with_voice(i)));
                }
                for (i, &p) in v.pitches().iter().enumerate() {
                    evs.push(TimedEvent::new(onset, dur, NoteEvent::new(p, 92).with_voice(4 + i)));
                }
                let dir = if idx < 8 { "Climbing Up" } else if idx == 8 { "Top of the Arc!" } else { "Gliding Back Home" };
                cues.push(StoryCue {
                    start_sec: beat as f64 * spb,
                    end_sec: (beat + dur_b) as f64 * spb,
                    title: format!("{dir} · Step {} ({})", idx + 1, if is_tonic { "Warm Home C6" } else { "Tiny Tension B°7" }),
                    caption: if is_tonic {
                        "Every even step lands on a warm, glowing inversion of C6—still just ONE chord, yet it sounds like a whole orchestra."
                    } else {
                        "Every odd step slips in the tiny passing diminished chord—creating silky tension that immediately resolves on the next beat!"
                    }.into(),
                    lh_pitches: vec!["C2".into(), "G2".into()],
                    rh_pitches: v.pitches().iter().map(|p| p.to_string()).collect(),
                    accent_pitches: if is_tonic { vec![] } else { v.pitches().iter().map(|p| p.to_string()).collect() },
                    badge: if is_tonic { "Home (C6)".into() } else { "Passing (B°7)".into() },
                });
                beat += dur_b;
            }
            build_story_response(evs, cues, bpm, 0.56, 10.0, piano)
        }
    }
}

/// Chapter 3 (~16s): "The Monk Sea-Salt Crunch — Zooming Inside a 'Wrong' Note"
/// Plays clean F6 -> isolates the E4+F4 clash -> frames it in Monk's open 10th -> plays a full 4-chord Monk turnaround!
#[wasm_bindgen(js_name = "storyChapter3MonkZoom")]
pub fn story_chapter3_monk_zoom(piano: bool) -> Result<JsValue, JsValue> {
    let bpm = 76.0;
    let spb = 60.0 / bpm;
    let steps: [StoryStepSpec; 6] = [
        (
            "1. First, Hear the Smooth, 'Polite' Ending (F6)",
            "Warm, pretty, completely safe—like a classic Hollywood ending. Zero friction.",
            "Clean Barry",
            &["F2", "C3"],
            &["A3", "C4", "D4", "F4"],
            &[],
            3,
        ),
        (
            "2. Now Zoom Into JUST Two Next-Door Piano Keys (E + F)",
            "By themselves, two neighbors a half-step apart clash harshly—most beginners think they hit a wrong note!",
            "The Crunch",
            &[],
            &["E4", "F4"],
            &["E4", "F4"],
            2,
        ),
        (
            "3. Put That Exact Clash Inside Monk's Wide Open-10th Frame!",
            "Wrap that E+F clash over a deep, wide F–C–A bass. Suddenly the 'mistake' shimmers like stained glass—Monk's iconic Ruby, My Dear ending!",
            "Monk Magic!",
            &["F2", "C3", "A3"],
            &["D4", "E4", "F4"],
            &["E4", "F4"],
            4,
        ),
        (
            "4. Now Hear a Full Monk Turnaround: Minor-2nd Cluster (Gm9 → C7♭9)",
            "Over G minor and C7, Monk keeps the crunchy b9 and 4th right next to the 3rd—creating percussive, singing tension...",
            "Monk Bite",
            &["G2", "F3"],
            &["A3", "Bb3", "D4"],
            &["A3", "Bb3"],
            2,
        ),
        (
            "5. ...Into Monk's Famous C7(b9, 13) Crunch...",
            "B°7's diminished tension + root C retained as a tiny electric rub...",
            "Retained Borrow",
            &["C2", "Bb2"],
            &["Db3", "E3", "A3", "C4"],
            &["Db3", "C4"],
            2,
        ),
        (
            "6. ...Landing Right Back on That Shimmering Monk Halo!",
            "Not a single random note—every crunch is a Barry Harris passing diminished tone held right next to home!",
            "Theory Proved",
            &["F2", "C3", "A3"],
            &["D4", "E4", "F4"],
            &["E4", "F4"],
            4,
        ),
    ];

    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let mut beat = 0i64;
    for (title, caption, badge, lh, rh, acc, dur_b) in steps {
        let onset = Rational::from_int(beat);
        let dur = Rational::from_int(dur_b);
        for (i, s) in lh.iter().enumerate() {
            evs.push(TimedEvent::new(onset, dur, NoteEvent::new(s.parse().unwrap(), 86).with_voice(i)));
        }
        for (i, s) in rh.iter().enumerate() {
            evs.push(TimedEvent::new(onset, dur, NoteEvent::new(s.parse().unwrap(), 96).with_voice(4 + i)));
        }
        cues.push(StoryCue {
            start_sec: beat as f64 * spb,
            end_sec: (beat + dur_b) as f64 * spb,
            title: title.into(),
            caption: caption.into(),
            lh_pitches: lh.iter().map(|s| (*s).into()).collect(),
            rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
            accent_pitches: acc.iter().map(|s| (*s).into()).collect(),
            badge: badge.into(),
        });
        beat += dur_b;
    }
    build_story_response(evs, cues, bpm, 0.5, 14.0, piano)
}

/// Chapter 4 (~11s): "Why Bebop Swings — Foot-Tap Target Lock"
/// Compare `"clunky"` (plain 7-note scale — foot-taps drift off target!) vs `"barry"` (1 sneaky half-step locks 100% of foot-taps!).
#[wasm_bindgen(js_name = "storyChapter4SwingParity")]
pub fn story_chapter4_swing_parity(mode: &str, piano: bool) -> Result<JsValue, JsValue> {
    let bpm = 132.0;
    let spb = 60.0 / bpm;
    let chord: Chord = "G7".parse().unwrap();
    let ct_pcs = chord.pcset(); // G B D F

    let raw_notes: Vec<(&str, bool)> = if mode == "clunky" {
        // Plain 7-note Mixolydian descent over 2 octaves (16 eighths = 8 beats) — drifts off chord tones on beats 5-8!
        vec![
            ("G5", false), ("F5", false), ("E5", false), ("D5", false),
            ("C5", false), ("B4", false), ("A4", false), ("G4", false),
            ("F4", false), ("E4", false), ("D4", false), ("C4", false),
            ("B3", false), ("A3", false), ("G3", false), ("F3", false),
        ]
    } else {
        // Barry Harris 1-Half-Step rule: inserts sneaky Gb between G and F so EVERY SINGLE foot-tap lands on G, F, D, or B!
        vec![
            ("G5", false), ("Gb5", true), ("F5", false), ("E5", false),
            ("D5", false), ("C5", false), ("B4", false), ("A4", false),
            ("G4", false), ("Gb4", true), ("F4", false), ("E4", false),
            ("D4", false), ("C4", false), ("B3", false), ("G3", false),
        ]
    };

    let mut evs = Vec::new();
    let mut cues = Vec::new();
    // Soft swinging LH G7 shell on beats 1, 3, 5, 7
    for b in [0i64, 2, 4, 6] {
        for (vi, s) in ["G2", "F3", "B3"].iter().enumerate() {
            evs.push(TimedEvent::new(
                Rational::from_int(b),
                Rational::from_int(2),
                NoteEvent::new(s.parse().unwrap(), 62).with_voice(vi),
            ));
        }
    }

    for (idx, (ps, is_extra)) in raw_notes.iter().enumerate() {
        let p: Pitch = ps.parse().unwrap();
        let onset = Rational::from_int(idx as i64) * Rational::EIGHTH;
        let dur = if idx + 1 == raw_notes.len() { Rational::from_int(2) } else { Rational::EIGHTH };
        evs.push(TimedEvent::new(onset, dur, NoteEvent::new(p, 108).with_voice(5)));

        let on_beat = idx % 2 == 0;
        let beat_num = idx / 2 + 1;
        let hit_gold = ct_pcs.contains(p.chroma());
        let start_s = (idx as f64 * 0.5) * spb;
        let end_s = start_s + (if idx + 1 == raw_notes.len() { 2.0 } else { 0.5 }) * spb;

        let (title, caption, badge) = if *is_extra {
            (
                format!("Beat {beat_num}& · SNEAKY HALF-STEP ({ps})!"),
                "Barry slips this chromatic note onto the weak off-beat so the NEXT foot-tap lands right on F (chord tone)!".into(),
                "½-Step Magic".into(),
            )
        } else if on_beat && hit_gold {
            (
                format!("FOOT-TAP Beat {beat_num} · {ps} — LANDED ON GOLD!"),
                "Strong beat hits a core G7 chord tone (G, B, D, or F). Your ear hears effortless swing and clarity!".into(),
                "✓ GOLD".into(),
            )
        } else if on_beat {
            (
                format!("FOOT-TAP Beat {beat_num} · {ps} — MISSED THE TARGET!"),
                "Because there are 7 notes in a normal scale (odd number!), the strong beat drifted onto a weak passing note—sounds clunky!".into(),
                "✗ Missed".into(),
            )
        } else {
            (
                format!("Off-beat {beat_num}& · {ps}"),
                "Passing smoothly between foot-taps.".into(),
                "Passing".into(),
            )
        };

        cues.push(StoryCue {
            start_sec: start_s,
            end_sec: end_s,
            title,
            caption,
            lh_pitches: vec!["G2".into(), "F3".into(), "B3".into()],
            rh_pitches: vec![(*ps).into()],
            accent_pitches: if *is_extra || (on_beat && !hit_gold) { vec![(*ps).into()] } else { vec![] },
            badge,
        });
    }

    build_story_response_ex(evs, cues, bpm, 0.62, 0.0, piano, true, true)
}



/// Full-Length Concert Passage (~20–26s) with Synced Two-Hand Piano Cues!
#[wasm_bindgen(js_name = "storySoloConcert")]
pub fn story_solo_concert(slug: &str, style: &str, bpm: f64, piano: bool) -> Result<JsValue, JsValue> {
    let piece = lookup_solo_piece(slug).ok_or_else(|| JsValue::from_str("unknown solo piece"))?;
    let st = parse_solo_style(style);
    let arr = arrange_solo_piano(&piece, st);
    let spb = 60.0 / bpm;

    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let mut last_lh: Vec<String> = Vec::new();

    for sl in arr.slices {
        let lh_strs: Vec<String> = sl.lh_pitches.iter().map(|p| p.to_string()).collect();
        if !lh_strs.is_empty() {
            last_lh = lh_strs.clone();
        }
        let rh_strs: Vec<String> = sl.rh_pitches.iter().map(|p| p.to_string()).collect();
        for (i, p) in sl.lh_pitches.into_iter().enumerate() {
            evs.push(TimedEvent::new(sl.onset, sl.duration + Rational::EIGHTH, NoteEvent::new(p, 84).with_voice(i)));
        }
        let n = sl.rh_pitches.len();
        for (i, p) in sl.rh_pitches.into_iter().enumerate() {
            let vel = if i + 1 == n { 104 } else { 76 };
            evs.push(TimedEvent::new(sl.onset, sl.duration, NoteEvent::new(p, vel).with_voice(4 + i)));
        }

        let start_s = sl.onset.to_f64() * spb;
        let end_s = (sl.onset + sl.duration).to_f64() * spb;
        let is_rub = sl.technique.contains("Rub");
        let is_inner = sl.technique.contains("Inner Movement");
        let plain_caption = if is_rub {
            format!("Monk Bite on {}: keeping a next-door semitone clash right under the singing melody ({}) over a wide left-hand 10th!", sl.chord_symbol, sl.melody_pitch)
        } else if is_inner {
            format!("Breathing inner voices on {}: the melody ({}) stays frozen on top while the harmony underneath glides smoothly!", sl.chord_symbol, sl.melody_pitch)
        } else if st == SoloStyle::LockedHands {
            format!("Locked-Hands power on {}: both hands move together as one 5-note wall of harmony with {} doubled an octave below!", sl.chord_symbol, sl.melody_pitch)
        } else {
            format!("Warm two-hand jazz voicing on {} supporting melody note {} inside Barry's {}.", sl.chord_symbol, sl.melody_pitch, sl.scale_used)
        };

        let mut acc = vec![sl.melody_pitch.to_string()];
        if is_rub && rh_strs.len() >= 2 {
            acc.push(rh_strs[rh_strs.len() - 2].clone());
        }

        cues.push(StoryCue {
            start_sec: start_s,
            end_sec: end_s,
            title: format!("{} · Melody {}", sl.chord_symbol, sl.melody_pitch),
            caption: plain_caption,
            lh_pitches: last_lh.clone(),
            rh_pitches: rh_strs,
            accent_pitches: acc,
            badge: if is_rub { "Monk Crunch".into() } else if is_inner { "Inner Glide".into() } else { format!("{:?}", st) },
        });
    }

    build_story_response(evs, cues, bpm, piece.swing, 8.0, piano)
}

/// Full Swinging Jazz Standard (~16–24s) with Synced Piano & Plain-English Bar Captions
/// (works in either Single-Note Trio mode OR Roaring 5-Voice Locked-Hands Block-Chord mode!).
#[wasm_bindgen(js_name = "storyStandardConcert")]
pub fn story_standard_concert(
    slug: &str,
    locked_hands: bool,
    bpm: f64,
    seed: u32,
    piano: bool,
) -> Result<JsValue, JsValue> {
    let std = lookup_standard(slug).ok_or_else(|| JsValue::from_str("unknown standard"))?;
    let line = generate_bebop_line(&std.progression, Meter::COMMON, std.start_solo_pitch, seed as u64)
        .map_err(to_js_err)?;
    let trio = build_trio_arrangement(&std.progression, &line, SpreadKind::Drop2);
    let spb = 60.0 / bpm;

    let mut evs = Vec::new();
    for ev in trio.bass.events() {
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value, 86).with_voice(0)));
    }

    let mut cues = Vec::new();
    if locked_hands {
        let blocks = harmonize_line_locked_hands(&line, &std.progression);
        for (i, ev) in blocks.events().iter().enumerate() {
            let n = ev.value.pitches().len();
            for (vi, &p) in ev.value.pitches().iter().enumerate() {
                let vel = if vi + 1 == n { 104 } else { 72 };
                evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, vel).with_voice(1 + vi)));
            }
            // Emit cue on every quarter-note downbeat (every 2 eighths) so UI animates smoothly!
            if i % 2 == 0 {
                let chord = std
                    .progression
                    .events()
                    .iter()
                    .find(|c| ev.onset >= c.onset && ev.onset < c.end())
                    .map(|c| c.value.to_string())
                    .unwrap_or_default();
                let start_s = ev.onset.to_f64() * spb;
                let end_s = start_s + spb;
                let ps: Vec<String> = ev.value.pitches().iter().map(|p| p.to_string()).collect();
                let top = ps.last().cloned().unwrap_or_default();
                cues.push(StoryCue {
                    start_sec: start_s,
                    end_sec: end_s,
                    title: format!("{} · Locked-Hands Solo on {}", std.title, chord),
                    caption: format!("Every single note of the jazz solo ({top}) is wrapped in a giant 5-note two-hand block chord while the bass walks underneath!"),
                    lh_pitches: ps.iter().take(1).cloned().collect(),
                    rh_pitches: ps.iter().skip(1).cloned().collect(),
                    accent_pitches: vec![top],
                    badge: "5-Voice Block".into(),
                });
            }
        }
    } else {
        for ev in trio.comp.events() {
            for (vi, &p) in ev.value.pitches().iter().enumerate() {
                evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, 62).with_voice(1 + vi)));
            }
        }
        for (i, ev) in trio.melody.events().iter().enumerate() {
            evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(6)));
            if i % 2 == 0 {
                let chord = std
                    .progression
                    .events()
                    .iter()
                    .find(|c| ev.onset >= c.onset && ev.onset < c.end())
                    .map(|c| c.value.to_string())
                    .unwrap_or_default();
                let start_s = ev.onset.to_f64() * spb;
                let end_s = start_s + spb;
                let mel = ev.value.pitch.to_string();
                let bass = trio
                    .bass
                    .events()
                    .iter()
                    .find(|b| ev.onset >= b.onset && ev.onset < b.end())
                    .map(|b| vec![b.value.to_string()])
                    .unwrap_or_default();
                cues.push(StoryCue {
                    start_sec: start_s,
                    end_sec: end_s,
                    title: format!("{} · Swinging Trio on {}", std.title, chord),
                    caption: format!("Walking bass + soft chords comping underneath while the improvised solo hits {mel} right on the beat!"),
                    lh_pitches: bass,
                    rh_pitches: vec![mel.clone()],
                    accent_pitches: vec![mel],
                    badge: "Jazz Trio".into(),
                });
            }
        }
    }

    build_story_response_ex(evs, cues, bpm, 0.62, 0.0, piano, true, true)
}



// ============================================================================
// v0.4 Live Workshop Endpoints (True Chromatic Skip, Metric Starts, 2/3-Voice,
// 4 Resolutions to Home, Diminished Bridges, & Human-Phrased Bebop!)
// ============================================================================

#[wasm_bindgen(js_name = "workshopChromaticData")]
pub fn workshop_chromatic_data_js(
    tonic: &str,
    family: &str,
    ascending: bool,
    vault_skip: bool,
) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let style = if vault_skip {
        ChromaticSkipStyle::DiatonicVault
    } else {
        ChromaticSkipStyle::ChromaticNeighbor
    };
    let ph = barry_chromatic_scale(spc, parse_family(family)?, 4, ascending, style);
    #[derive(serde::Serialize)]
    struct Row {
        pitch: String,
        role: String,
        provenance: String,
        downbeat: bool,
    }
    let rows: Vec<Row> = ph
        .timeline
        .events()
        .iter()
        .enumerate()
        .map(|(i, e)| Row {
            pitch: e.value.pitch.to_string(),
            role: format!("{:?}", e.value.role),
            provenance: e.value.provenance.clone(),
            downbeat: i % 2 == 0,
        })
        .collect();
    serde_wasm_bindgen::to_value(&rows).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "storyWorkshopChromatic")]
pub fn story_workshop_chromatic(
    tonic: &str,
    family: &str,
    ascending: bool,
    vault_skip: bool,
    piano: bool,
) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let fam = parse_family(family)?;
    let style = if vault_skip {
        ChromaticSkipStyle::DiatonicVault
    } else {
        ChromaticSkipStyle::ChromaticNeighbor
    };
    let ph = barry_chromatic_scale(spc, fam, 4, ascending, style);
    let bpm = 112.0;
    let spb = 60.0 / bpm;

    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let lh_chord = [spc.in_octave(2), (spc.in_octave(2) + amadeus_core::Interval::P5)];
    for b in [0i64, 4] {
        for (vi, &p) in lh_chord.iter().enumerate() {
            evs.push(TimedEvent::new(Rational::from_int(b), Rational::from_int(4), NoteEvent::new(p, 64).with_voice(vi)));
        }
    }

    let n = ph.timeline.events().len();
    for (i, ev) in ph.timeline.events().iter().enumerate() {
        let dur = if i + 1 == n { Rational::from_int(2) } else { ev.duration };
        evs.push(TimedEvent::new(ev.onset, dur, NoteEvent::new(ev.value.pitch, 106).with_voice(5)));
        let start_s = ev.onset.to_f64() * spb;
        let end_s = start_s + dur.to_f64() * spb;
        let p_str = ev.value.pitch.to_string();
        let is_skip = ev.value.role == barry_core::ToneRole::PivotTone;
        let on_beat = i % 2 == 0;
        let (title, caption, badge) = if is_skip {
            (
                format!("NATURAL HALF-STEP SKIP → {p_str}!"),
                "No room for a chromatic note between E–F or B–C, so Barry vaults right past it—creating an instant Charlie Parker bebop leap!".into(),
                "Barry Skip!".into(),
            )
        } else if on_beat {
            (
                format!("Downbeat Scale Tone · {p_str}"),
                "100% of the real scale notes stay locked on heavy beats (1, 2, 3, 4) from bottom to top!".into(),
                "✓ Scale Tone".into(),
            )
        } else {
            (
                format!("Chromatic Passing Tone · {p_str}"),
                "Whole-step gap filled smoothly with a half-step on the off-beat.".into(),
                "½-Step".into(),
            )
        };
        cues.push(StoryCue {
            start_sec: start_s,
            end_sec: end_s,
            title,
            caption,
            lh_pitches: lh_chord.iter().map(|p| p.to_string()).collect(),
            rh_pitches: vec![p_str.clone()],
            accent_pitches: if is_skip { vec![p_str] } else { vec![] },
            badge,
        });
    }
    build_story_response(evs, cues, bpm, 0.58, 0.0, piano)
}

#[wasm_bindgen(js_name = "workshopMetricStart")]
pub fn workshop_metric_start_js(
    tonic: &str,
    family: &str,
    start_pitch: &str,
    metric_mode: &str,
) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let start: Pitch = start_pitch.parse().map_err(to_js_err)?;
    let ms = match metric_mode {
        "upbeat" => MetricStart::UpbeatAnd,
        "triplet" => MetricStart::TripletOrnament,
        _ => MetricStart::Downbeat,
    };
    let ph = descend_with_metric_start(spc, parse_family(family)?, start, ms, 9, None).map_err(to_js_err)?;
    #[derive(serde::Serialize)]
    struct Row {
        pitch: String,
        onset: f64,
        role: String,
        is_triplet: bool,
    }
    #[derive(serde::Serialize)]
    struct Out {
        device: String,
        downbeat_ratio: f64,
        notes: Vec<Row>,
    }
    let notes = ph
        .timeline
        .events()
        .iter()
        .map(|e| Row {
            pitch: e.value.pitch.to_string(),
            onset: e.onset.to_f64(),
            role: format!("{:?}", e.value.role),
            is_triplet: e.duration == Rational::new(1, 3).unwrap(),
        })
        .collect();
    serde_wasm_bindgen::to_value(&Out {
        device: ph.device,
        downbeat_ratio: ph.downbeat_chord_tone_ratio,
        notes,
    })
    .map_err(to_js_err)
}

#[wasm_bindgen(js_name = "renderMetricStartPcm")]
pub fn render_metric_start_pcm(
    tonic: &str,
    family: &str,
    start_pitch: &str,
    metric_mode: &str,
    bpm: f64,
    piano: bool,
) -> Result<js_sys::Float32Array, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let start: Pitch = start_pitch.parse().map_err(to_js_err)?;
    let ms = match metric_mode {
        "upbeat" => MetricStart::UpbeatAnd,
        "triplet" => MetricStart::TripletOrnament,
        _ => MetricStart::Downbeat,
    };
    let ph = descend_with_metric_start(spc, parse_family(family)?, start, ms, 9, None).map_err(to_js_err)?;
    let mut evs = Vec::new();
    // Subtle beat-1 chord anchor so you immediately feel Downbeat vs Upbeat "and" vs Triplet!
    let anchor: Chord = format!("{tonic}7").parse().unwrap_or_else(|_| "G7".parse().unwrap());
    for (vi, p) in anchor.default_voicing(3).into_iter().take(3).enumerate() {
        evs.push(TimedEvent::new(Rational::ZERO, Rational::from_int(4), NoteEvent::new(p, 58).with_voice(vi)));
    }
    for ev in ph.timeline.events() {
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(5)));
    }
    let cfg = AuditionConfig {
        bpm,
        swing_ratio: 0.62,
        strum_ms: 0.0,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(evs), &cfg, &EqualTemperament::default());
    Ok(js_sys::Float32Array::from(buf.samples.as_slice()))
}

#[wasm_bindgen(js_name = "workshopFourResolutions")]
pub fn workshop_four_resolutions_js(tonic: &str) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&four_resolutions_to_tonic(spc)).map_err(to_js_err)
}

#[wasm_bindgen(js_name = "storyWorkshopFourResolutions")]
pub fn story_workshop_four_resolutions(tonic: &str, piano: bool) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let res = four_resolutions_to_tonic(spc);
    let bpm = 76.0;
    let spb = 60.0 / bpm;
    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let mut beat = 0i64;

    for r in res {
        let ap: Vec<Pitch> = r.approach_voicing.iter().map(|s| s.parse().unwrap()).collect();
        let hm: Vec<Pitch> = r.home_voicing.iter().map(|s| s.parse().unwrap()).collect();
        let on1 = Rational::from_int(beat);
        let on2 = Rational::from_int(beat + 3);
        for (i, &p) in ap.iter().enumerate() {
            evs.push(TimedEvent::new(on1, Rational::from_int(3), NoteEvent::new(p, 92).with_voice(i)));
        }
        for (i, &p) in hm.iter().enumerate() {
            evs.push(TimedEvent::new(on2, Rational::from_int(3), NoteEvent::new(p, 94).with_voice(i)));
        }
        cues.push(StoryCue {
            start_sec: beat as f64 * spb,
            end_sec: (beat + 3) as f64 * spb,
            title: format!("{} ({})", r.name, r.approach_symbol),
            caption: r.rationale.clone(),
            lh_pitches: r.approach_voicing.iter().take(1).cloned().collect(),
            rh_pitches: r.approach_voicing.iter().skip(1).cloned().collect(),
            accent_pitches: r.approach_voicing.iter().skip(1).take(1).cloned().collect(),
            badge: "Approach".into(),
        });
        cues.push(StoryCue {
            start_sec: (beat + 3) as f64 * spb,
            end_sec: (beat + 6) as f64 * spb,
            title: format!("→ Resolving Home ({})", r.target_symbol),
            caption: format!("Every voice melts gently into {} — notice how all 4 approaches feel totally different yet land at the exact same home!", r.target_symbol),
            lh_pitches: r.home_voicing.iter().take(1).cloned().collect(),
            rh_pitches: r.home_voicing.iter().skip(1).cloned().collect(),
            accent_pitches: vec![],
            badge: "Home (I6)".into(),
        });
        beat += 6;
    }
    build_story_response(evs, cues, bpm, 0.5, 14.0, piano)
}

#[wasm_bindgen(js_name = "storyWorkshopCounterpoint")]
pub fn story_workshop_counterpoint(tonic: &str, mode: &str, piano: bool) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::major6(spc);
    let bpm = 96.0;
    let spb = 60.0 / bpm;

    let (seq, label, explain): (Vec<amadeus_core::Voicing>, &str, &str) = match mode {
        "sixths" => (
            sixth_dim_two_voice(sd, TwoVoiceMode::Sixths, MotionMode::Parallel, 4),
            "2-Voice Sixths (Monk / Barry Ballad Foundation)",
            "Barry makes every student master 2-note 6ths up and down the 6th-diminished scale before ever playing big chords!",
        ),
        "open_triads" => (
            sixth_dim_triads(sd, true, 4),
            "Open Drop-2 Triads ('Small Chords')",
            "Alternating glowing Major/Minor Open Triads with Diminished Triads — wide, orchestral, zero mud!",
        ),
        "three_up_one_down" => (
            contrary_split_cycle(sd, ContrarySplit::ThreeUpOneDown, SpreadKind::Drop2, 4, 5),
            "3 Voices Up, 1 Bass Voice Down",
            "Bass walks down the 6th-diminished scale while the upper 3-note choir climbs smoothly upward!",
        ),
        _ => (
            contrary_split_cycle(sd, ContrarySplit::TwoUpTwoDown, SpreadKind::Drop2, 4, 5),
            "Orchestral Wedge: 2 Voices Up, 2 Voices Down",
            "Top pair climbs while bottom pair descends symmetrically—pure cinema-orchestra contrary motion from one scale!",
        ),
    };

    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let mut beat = 0i64;
    for (idx, v) in seq.iter().enumerate() {
        let dur_b = if idx + 1 == seq.len() { 4 } else { 2 };
        let onset = Rational::from_int(beat);
        for (vi, &p) in v.pitches().iter().enumerate() {
            evs.push(TimedEvent::new(onset, Rational::from_int(dur_b), NoteEvent::new(p, 92).with_voice(vi)));
        }
        let ps: Vec<String> = v.pitches().iter().map(|p| p.to_string()).collect();
        let split_at = ps.len() / 2;
        cues.push(StoryCue {
            start_sec: beat as f64 * spb,
            end_sec: (beat + dur_b) as f64 * spb,
            title: format!("{label} · Step {}", idx + 1),
            caption: explain.into(),
            lh_pitches: ps[..split_at].to_vec(),
            rh_pitches: ps[split_at..].to_vec(),
            accent_pitches: vec![ps.last().cloned().unwrap_or_default()],
            badge: if idx % 2 == 0 { "Home".into() } else { "Passing".into() },
        });
        beat += dur_b;
    }
    build_story_response(evs, cues, bpm, 0.5, 12.0, piano)
}

#[wasm_bindgen(js_name = "workshopHarmonicTransform")]
pub fn workshop_harmonic_transform_js(chords: Vec<String>, mode: &str) -> Result<JsValue, JsValue> {
    let mut evs = Vec::new();
    for (i, sym) in chords.iter().enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int((i * 4) as i64),
            Rational::from_int(4),
            sym.parse::<Chord>().map_err(to_js_err)?,
        ));
    }
    let prog = Timeline::from_events(evs);
    let out_tl = match mode {
        "minor_before_dom" => put_minor_in_front_of_dominants(&prog),
        "collapse_ii_v" => collapse_ii_v_to_dominant(&prog),
        _ => insert_diminished_bridges(&prog),
    };
    let res: Vec<(String, f64)> = out_tl
        .events()
        .iter()
        .map(|e| (e.value.to_string(), e.duration.to_f64()))
        .collect();
    serde_wasm_bindgen::to_value(&res).map_err(to_js_err)
}

/// A/B Synced Concert: "Sewing Machine Continuous 8ths" vs "Human-Phrased Barry Harris Workshop Solo"
/// (with Upbeat 'and' launches, authentic eighth-note triplets, & breathing rests)!
#[wasm_bindgen(js_name = "storyPhrasedBebop")]
pub fn story_phrased_bebop(
    slug: &str,
    human_phrasing: bool,
    bpm: f64,
    seed: u32,
    piano: bool,
) -> Result<JsValue, JsValue> {
    let std = lookup_standard(slug).ok_or_else(|| JsValue::from_str("unknown standard"))?;
    let line = if human_phrasing {
        generate_phrased_bebop_line(&std.progression, Meter::COMMON, std.start_solo_pitch, seed as u64)
            .map_err(to_js_err)?
    } else {
        generate_bebop_line(&std.progression, Meter::COMMON, std.start_solo_pitch, seed as u64)
            .map_err(to_js_err)?
    };
    let trio = build_trio_arrangement(&std.progression, &line, SpreadKind::Drop2);
    let spb = 60.0 / bpm;

    let mut evs = Vec::new();
    for ev in trio.bass.events() {
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value, 86).with_voice(0)));
    }
    for ev in trio.comp.events() {
        for (vi, &p) in ev.value.pitches().iter().enumerate() {
            evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, 62).with_voice(1 + vi)));
        }
    }

    let mut cues = Vec::new();
    for (i, ev) in trio.melody.events().iter().enumerate() {
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(6)));
        let is_trip = ev.duration == Rational::new(1, 3).unwrap();
        if i % 2 == 0 || is_trip {
            let chord = std
                .progression
                .events()
                .iter()
                .find(|c| ev.onset >= c.onset && ev.onset < c.end())
                .map(|c| c.value.to_string())
                .unwrap_or_default();
            let start_s = ev.onset.to_f64() * spb;
            let end_s = start_s + spb.max(ev.duration.to_f64() * spb);
            let mel = ev.value.pitch.to_string();
            let bass = trio
                .bass
                .events()
                .iter()
                .find(|b| ev.onset >= b.onset && ev.onset < b.end())
                .map(|b| vec![b.value.to_string()])
                .unwrap_or_default();
            let (title, caption, badge) = if !human_phrasing {
                (
                    format!("Continuous 8ths ('Sewing Machine') · {chord}"),
                    "All chord tones lock accurately, yet notice there are zero rests, zero triplets, and zero upbeat starts—non-stop eighth notes.".into(),
                    "Continuous 8ths".into(),
                )
            } else if is_trip {
                (
                    format!("Barry Harris Triplet Turn! · {chord}"),
                    format!("A sparkling 3-note bebop triplet around {mel} launches the next phrase—pure Tuesday-night workshop phrasing!"),
                    "Triplet Turn!".into(),
                )
            } else if ev.value.provenance.starts_with("upbeat") {
                (
                    format!("Upbeat 'And-of-1' Launch · {chord}"),
                    "Starts off the beat with Barry's flipped upbeat parity rule—instantly human, conversational, and swinging!".into(),
                    "Upbeat Launch".into(),
                )
            } else {
                (
                    format!("Breathing Human Bebop · {chord}"),
                    format!("Phrase breathes with natural rests and resolves smoothly through {mel} over walking bass & Drop-2 comping."),
                    "Human Phrasing".into(),
                )
            };
            cues.push(StoryCue {
                start_sec: start_s,
                end_sec: end_s,
                title,
                caption,
                lh_pitches: bass,
                rh_pitches: vec![mel.clone()],
                accent_pitches: if is_trip { vec![mel] } else { vec![] },
                badge,
            });
        }
    }
    build_story_response_ex(evs, cues, bpm, 0.62, 0.0, piano, true, true)
}

/// Interactive "Monk Sea-Salt Dial" (3 tactile levels on F major ending: Polite -> Open 10th -> Full Monk Crunch!).
#[wasm_bindgen(js_name = "storyMonkDial")]
pub fn story_monk_dial(level: u8, piano: bool) -> Result<JsValue, JsValue> {
    let (title, caption, badge, lh, rh, acc): StoryLevelSpec = match level {
        0 => (
            "0% · Polite & Smooth (F6)",
            "Warm, balanced, zero friction. Pure home chord with every voice politely spaced apart.",
            "Smooth",
            &["F2", "C3"],
            &["A3", "C4", "D4", "F4"],
            &[],
        ),
        1 => (
            "50% · Wide Open-10th Frame",
            "Spread the left hand wide (F–C–A): suddenly the bass opens up like a cathedral, ready to hold dissonance cleanly.",
            "Open 10th",
            &["F2", "C3", "A3"],
            &["C4", "D4", "F4"],
            &["A3"],
        ),
        _ => (
            "100% · Full Monk Sea-Salt Crunch!",
            "Drop E4 right underneath F4 inside that wide open-10th frame—a next-door minor-2nd clash that shimmers instead of clashing!",
            "Monk Crunch!",
            &["F2", "C3", "A3"],
            &["D4", "E4", "F4"],
            &["E4", "F4"],
        ),
    };
    let mut evs = Vec::new();
    for (i, s) in lh.iter().enumerate() {
        evs.push(TimedEvent::new(Rational::ZERO, Rational::from_int(4), NoteEvent::new(s.parse().unwrap(), 86).with_voice(i)));
    }
    for (i, s) in rh.iter().enumerate() {
        evs.push(TimedEvent::new(Rational::ZERO, Rational::from_int(4), NoteEvent::new(s.parse().unwrap(), 96).with_voice(4 + i)));
    }
    let cues = vec![StoryCue {
        start_sec: 0.0,
        end_sec: 3.2,
        title: title.into(),
        caption: caption.into(),
        lh_pitches: lh.iter().map(|s| (*s).into()).collect(),
        rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
        accent_pitches: acc.iter().map(|s| (*s).into()).collect(),
        badge: badge.into(),
    }];
    build_story_response(evs, cues, 76.0, 0.5, 16.0, piano)
}

/// Chapter 6 (~13s): "One Song, Two Ways of Seeing Music" — Traditional School (`amadeus` lens)
/// vs. Barry Harris Horizontal Breath (`barry` lens) on the exact same jazz turnaround (`Dm7 -> G7 -> Cmaj7`)!
#[wasm_bindgen(js_name = "storyTwoLenses")]
pub fn story_two_lenses(mode: &str, piano: bool) -> Result<JsValue, JsValue> {
    let bpm = 86.0;
    let spb = 60.0 / bpm;
    let mut evs = Vec::new();
    let mut cues = Vec::new();

    if mode == "school" {
        let blocks: [StoryBlockSpec; 6] = [
            ("Traditional Lens · Chord 1: Dm7 (ii7)", "Textbooks treat this as a separate D Dorian scale chord.", &["D2"], &["F3", "A3", "C4", "E4"], 3),
            ("Traditional Lens · Chord 2: G7 (V7)", "Now switch mental gears to a second scale: G Mixolydian.", &["G2"], &["F3", "A3", "B3", "E4"], 3),
            ("Traditional Lens · Chord 3: Cmaj7 (Imaj7)", "Switch gears a third time: C Ionian major scale.", &["C2"], &["E3", "G3", "B3", "D4"], 4),
            ("Traditional Lens · Turnaround: A7 (V7/ii)", "Add a secondary dominant chord block...", &["A2"], &["G3", "B3", "C#4", "F#4"], 2),
            ("Traditional Lens · Dm7 → G7", "Separate vertical blocks stacked one after another...", &["D2", "G2"], &["F3", "A3", "B3", "D4"], 2),
            ("Traditional Lens · Resolve Cmaj7", "Clean and correct—like reading chords off a vertical spreadsheet.", &["C2", "G2"], &["E3", "G3", "B3", "D4"], 4),
        ];
        let mut beat = 0i64;
        for (t, cap, lh, rh, db) in blocks {
            let on = Rational::from_int(beat);
            let dur = Rational::from_int(db);
            for (i, s) in lh.iter().enumerate() {
                evs.push(TimedEvent::new(on, dur, NoteEvent::new(s.parse().unwrap(), 84).with_voice(i)));
            }
            for (i, s) in rh.iter().enumerate() {
                evs.push(TimedEvent::new(on, dur, NoteEvent::new(s.parse().unwrap(), 92).with_voice(4 + i)));
            }
            cues.push(StoryCue {
                start_sec: beat as f64 * spb,
                end_sec: (beat + db) as f64 * spb,
                title: t.into(),
                caption: cap.into(),
                lh_pitches: lh.iter().map(|s| (*s).into()).collect(),
                rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
                accent_pitches: vec![],
                badge: "Textbook Lens".into(),
            });
            beat += db;
        }
    } else {
        // Barry Harris Horizontal Breath: collapses Dm7-G7 into ONE flowing Important Minor (Dm6 Dim) breath -> B°7 -> C6 Dim -> Fm6 -> C6!
        let dm6 = SixthDimScale::minor6(SpelledPitchClass::D);
        let c6 = SixthDimScale::major6(SpelledPitchClass::C);
        let fm6 = SixthDimScale::minor6(SpelledPitchClass::F);
        let steps: Vec<StoryPitchStep> = vec![
            ("Barry Lens · One Unified Breath (Dm6 = ii & V Together!)", "Barry collapses Dm7 + G7 into ONE singing D minor 6th world—no mental gear-switching!", "Important Minor", vec!["D2"], dm6.chord_at(0, SpreadKind::Drop2, 4).pitches().to_vec(), 2),
            ("Barry Lens · Passing Dim7 Glide inside Dm6...", "...gliding smoothly through Dm6's passing diminished chord as the bass steps to G...", "Passing Dim", vec!["G2"], dm6.chord_at(1, SpreadKind::Drop2, 4).pitches().to_vec(), 2),
            ("Barry Lens · Upper Dm6 Inversion over G7...", "...floating up one step on the exact same chord-scale (giving a lush G13 sound)...", "G13 Glow", vec!["G2"], dm6.chord_at(2, SpreadKind::Drop2, 4).pitches().to_vec(), 2),
            ("Barry Lens · Breathe Into C6 Home...", "...landing effortlessly into C6...", "Home (C6)", vec!["C2", "G2"], c6.chord_at(0, SpreadKind::Drop2, 4).pitches().to_vec(), 2),
            ("Barry Lens · Passing B°7 Inside Home!", "...instead of sitting still on C, breathe through B°7...", "Passing B°7", vec!["C2"], c6.chord_at(1, SpreadKind::Drop2, 4).pitches().to_vec(), 2),
            ("Barry Lens · Gospel Plagal Minor (Fm6)...", "...borrow Barry's heart-melting F minor 6th on the 4th...", "Plagal Fm6", vec!["F2"], fm6.chord_at(0, SpreadKind::Drop2, 4).pitches().to_vec(), 3),
            ("Barry Lens · Warm Final C6 Resolution!", "One continuous horizontal song—every single chord moving like a choir!", "Home!", vec!["C2", "G2"], c6.chord_at(0, SpreadKind::Drop2, 4).pitches().to_vec(), 4),
        ];
        let mut beat = 0i64;
        for (t, cap, badge, lh, rh, db) in steps {
            let on = Rational::from_int(beat);
            let dur = Rational::from_int(db);
            for (i, s) in lh.iter().enumerate() {
                evs.push(TimedEvent::new(on, dur, NoteEvent::new(s.parse().unwrap(), 84).with_voice(i)));
            }
            for (i, &p) in rh.iter().enumerate() {
                evs.push(TimedEvent::new(on, dur, NoteEvent::new(p, 94).with_voice(4 + i)));
            }
            cues.push(StoryCue {
                start_sec: beat as f64 * spb,
                end_sec: (beat + db) as f64 * spb,
                title: t.into(),
                caption: cap.into(),
                lh_pitches: lh.into_iter().map(String::from).collect(),
                rh_pitches: rh.iter().map(|p| p.to_string()).collect(),
                accent_pitches: if badge.contains("Passing") || badge.contains("Fm6") {
                    rh.iter().take(1).map(|p| p.to_string()).collect()
                } else {
                    vec![]
                },
                badge: badge.into(),
            });
            beat += db;
        }
    }

    build_story_response(evs, cues, bpm, 0.56, 14.0, piano)
}

// ============================================================================
// Six Load-Bearing Jazz Piano Textures (Same Progression, Six Classic Worlds!)
// ============================================================================

/// Play the EXACT same classic jazz progression (`Dm7 | G7 | Cmaj7 | A7alt | Dm7 | G7 | C6 | G7`)
/// in 6 essential, load-bearing jazz piano voicing & comping architectures!
#[wasm_bindgen(js_name = "storyTextureShowcase")]
pub fn story_texture_showcase(texture: &str, piano: bool) -> Result<JsValue, JsValue> {
    let mut evs = Vec::new();
    let mut cues = Vec::new();

    match texture {
        "shells" => {
            // Lean 2-note LH shells (root + 7th / 3rd) punching rhythmically while a crisp bebop line sings on top!
            let bpm = 150.0;
            let spb = 60.0 / bpm;
            let prog = Timeline::from_events(vec![
                TimedEvent::new(Rational::from_int(0), Rational::from_int(4), "Dm7".parse().unwrap()),
                TimedEvent::new(Rational::from_int(4), Rational::from_int(4), "G7".parse().unwrap()),
                TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "Cmaj7".parse().unwrap()),
                TimedEvent::new(Rational::from_int(12), Rational::from_int(4), "A7alt".parse().unwrap()),
                TimedEvent::new(Rational::from_int(16), Rational::from_int(4), "Dm7".parse().unwrap()),
                TimedEvent::new(Rational::from_int(20), Rational::from_int(4), "G7".parse().unwrap()),
                TimedEvent::new(Rational::from_int(24), Rational::from_int(8), "C6".parse().unwrap()),
            ]);
            let line = generate_phrased_bebop_line(&prog, Meter::COMMON, "A4".parse().unwrap(), 7)
                .map_err(to_js_err)?;
            let trio = build_trio_arrangement(&prog, &line, SpreadKind::Drop2);

            // Walking upright bass
            for ev in trio.bass.events() {
                evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value, 84).with_voice(0)));
            }
            // Sparse, punchy 2-note LH shells (beat 1 & syncopated 2&!)
            let shells: [(i64, &str, [&str; 2]); 7] = [
                (0, "Dm7", ["D3", "C4"]),
                (4, "G7", ["G2", "F3"]),
                (8, "Cmaj7", ["C3", "B3"]),
                (12, "A7alt", ["A2", "G3"]),
                (16, "Dm7", ["D3", "C4"]),
                (20, "G7", ["G2", "F3"]),
                (24, "C6", ["C3", "A3"]),
            ];
            for &(bar_b, sym, sh) in &shells {
                for &(off_num, off_den, dur_num, dur_den) in &[(0, 1, 1, 1), (3, 2, 3, 2)] {
                    let on = Rational::from_int(bar_b) + Rational::new(off_num, off_den).unwrap();
                    let dr = Rational::new(dur_num, dur_den).unwrap();
                    for (vi, s) in sh.iter().enumerate() {
                        evs.push(TimedEvent::new(on, dr, NoteEvent::new(s.parse().unwrap(), 74).with_voice(1 + vi)));
                    }
                }
                cues.push(StoryCue {
                    start_sec: bar_b as f64 * spb,
                    end_sec: (bar_b + 4) as f64 * spb,
                    title: format!("Lean 2-Note Shell ({sym}: {} + {}) + Singing Line", sh[0], sh[1]),
                    caption: "Zero clutter in the left hand—just two razor-sharp anchor notes (root + 7th/6th) punching syncopated kicks so the right-hand line cuts like a horn!".into(),
                    lh_pitches: sh.iter().map(|s| (*s).into()).collect(),
                    rh_pitches: line
                        .timeline
                        .events()
                        .iter()
                        .find(|e| e.onset >= Rational::from_int(bar_b))
                        .map(|e| vec![e.value.pitch.to_string()])
                        .unwrap_or_default(),
                    accent_pitches: sh.iter().map(|s| (*s).into()).collect(),
                    badge: "Lean Shells".into(),
                });
            }
            for ev in line.timeline.events() {
                evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(6)));
            }
            build_story_response_ex(evs, cues, bpm, 0.62, 0.0, piano, true, true)
        }
        "rootless" => {
            // Floating Rootless Type A/B voicings (no roots in the hands—only 1–2 fingers move by half-step!) + Quartal shimmer over upright bass!
            let bpm = 92.0;
            let spb = 60.0 / bpm;
            let bars: [StoryRootlessBar; 8] = [
                ("Dm9 (Rootless Type A: F–A–C–E)", "No D in the hands! Notice F–A–C–E is literally Fmaj7 (1-note borrow from F6) floating over the upright bass.", "Rootless A", ["D2", "A2"], &["F3", "A3", "C4", "E4"], &["C4"], 4),
                ("G13 (Move ONE Finger: C → B!)", "Keep F, A, and E glued in place—slide ONLY C down a half-step to B! Instant velvety G13 (Barry's Dm6 + B)!", "1-Finger Move!", ["G2", "D2"], &["F3", "A3", "B3", "E4"], &["B3"], 4),
                ("Cmaj9 (Smooth Glide: E–G–B–D)", "Two fingers step down a half-step into E–G–B–D (Barry's Major 6th on the 5th: G6 color!).", "Watercolor Glide", ["C2", "G2"], &["E3", "G3", "B3", "D4"], &["E3", "D4"], 4),
                ("A7(b9,b13) (Dark Half-Step Shift)", "F# and C# shift gently into G–Bb–C#–F—tension without a single heavy jump.", "Altered Float", ["A2", "E2"], &["G3", "Bb3", "C#4", "F4"], &["Bb3", "F4"], 4),
                ("Dm11 (Dreamy Stacked-4ths Quartal!)", "Stack pure 4ths (F–Bb? No: E–A–D–G / D–G–C–F–A): modern modal shimmer born from contrary moves on the diminished parent!", "Quartal Shimmer", ["D2", "A2"], &["F3", "B3", "E4", "A4"], &["E4", "A4"], 4),
                ("G7alt (Rootless Tritone's Minor)", "Ab minor 6th tones (F–Ab–B–Eb) floating transparently over a deep walking G bass.", "Tritone's Minor", ["G2", "Db2"], &["F3", "Ab3", "B3", "Eb4"], &["Ab3", "Eb4"], 4),
                ("C6/9 (Open Stacked-4ths Home)", "E–A–D–G: pure stacked 4ths glowing warmly over low C—zero mud, infinite air.", "6/9 Quartal", ["C2", "G2"], &["E3", "A3", "D4", "G4"], &["A3", "D4"], 4),
                ("C6/9 Final Shimmer", "Notice how the pianist's hands barely moved 3 inches across the entire 8-bar progression!", "Effortless", ["C2", "C2"], &["E3", "G3", "A3", "D4"], &[], 4),
            ];
            let mut beat = 0i64;
            for (title, cap, badge, bass2, rh, acc, db) in bars {
                let on = Rational::from_int(beat);
                // Walking upright bass on beats 1 & 3 (half-note ballad feel)
                evs.push(TimedEvent::new(on, Rational::from_int(2), NoteEvent::new(bass2[0].parse().unwrap(), 86).with_voice(0)));
                evs.push(TimedEvent::new(on + Rational::from_int(2), Rational::from_int(2), NoteEvent::new(bass2[1].parse().unwrap(), 80).with_voice(0)));
                // Soft rootless piano comping on beat 1 and gentle breath re-strike on beat 3&
                for (vi, s) in rh.iter().enumerate() {
                    evs.push(TimedEvent::new(on, Rational::new(5, 2).unwrap(), NoteEvent::new(s.parse().unwrap(), 86).with_voice(1 + vi)));
                    evs.push(TimedEvent::new(on + Rational::new(5, 2).unwrap(), Rational::new(3, 2).unwrap(), NoteEvent::new(s.parse().unwrap(), 74).with_voice(1 + vi)));
                }
                cues.push(StoryCue {
                    start_sec: beat as f64 * spb,
                    end_sec: (beat + db) as f64 * spb,
                    title: title.into(),
                    caption: cap.into(),
                    lh_pitches: vec![bass2[0].into()],
                    rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
                    accent_pitches: acc.iter().map(|s| (*s).into()).collect(),
                    badge: badge.into(),
                });
                beat += db;
            }
            build_story_response_ex(evs, cues, bpm, 0.60, 14.0, piano, true, true)
        }
        "four_beat" => {
            // Steady 4-to-the-bar LH guitar-like pulse (`1-2-3-4`) + singing octave-and-6th RH melody floating behind the beat!
            let bpm = 124.0;
            let spb = 60.0 / bpm;
            let bars: [StoryFourBeatBar; 8] = [
                ("Dm7 · 4-to-the-Bar LH Pulse", &["D2", "F3", "C4"], &[("A4", "A5", 0, 2), ("F4", "F5", 2, 2)]),
                ("G7 · Strumming Quarter-Note Groove", &["G2", "F3", "B3"], &[("E4", "E5", 0, 2), ("D4", "D5", 2, 2)]),
                ("C6 · Singing Octave + 6th Block Melody", &["C2", "E3", "A3"], &[("G4", "G5", 0, 3), ("E4", "E5", 3, 1)]),
                ("A7 · Passing Diminished Lift", &["A2", "G3", "C#4"], &[("F4", "F5", 0, 2), ("E4", "E5", 2, 2)]),
                ("Dm7 · Climbing Back Up", &["D2", "F3", "C4"], &[("A4", "A5", 0, 2), ("C5", "C6", 2, 2)]),
                ("G7(b9) · Soulful Tension", &["G2", "F3", "Ab3"], &[("B4", "B5", 0, 2), ("Ab4", "Ab5", 2, 2)]),
                ("Fm6 · Gospel Plagal Pull", &["F2", "Ab3", "D4"], &[("A4", "A5", 0, 2), ("G4", "G5", 2, 2)]),
                ("C6 · Joyful Home Resolution!", &["C2", "E3", "A3"], &[("E4", "E5", 0, 4)]),
            ];
            let mut beat = 0i64;
            for (title, lh, rh_steps) in bars {
                // Steady 4-beat LH rhythm-guitar quarter-note pulse!
                for b in 0..4i64 {
                    let on = Rational::from_int(beat + b);
                    let vel = if b % 2 == 1 { 82 } else { 74 };
                    for (vi, s) in lh.iter().enumerate() {
                        evs.push(TimedEvent::new(on, Rational::new(3, 4).unwrap(), NoteEvent::new(s.parse().unwrap(), vel).with_voice(vi)));
                    }
                }
                // Singing RH octave + nested inner harmony tone slightly laid-back!
                for &(lo, hi, off_b, dur_b) in rh_steps {
                    let on = Rational::from_int(beat + off_b) + Rational::new(1, 16).unwrap(); // subtle behind-the-beat pocket!
                    let dur = Rational::from_int(dur_b) - Rational::new(1, 16).unwrap();
                    let p_lo: Pitch = lo.parse().unwrap();
                    let p_hi: Pitch = hi.parse().unwrap();
                    let mid = (p_lo + amadeus_core::Interval::MAJOR_3).simplify();
                    evs.push(TimedEvent::new(on, dur, NoteEvent::new(p_lo, 92).with_voice(4)));
                    evs.push(TimedEvent::new(on, dur, NoteEvent::new(mid, 80).with_voice(5)));
                    evs.push(TimedEvent::new(on, dur, NoteEvent::new(p_hi, 106).with_voice(6)));

                    cues.push(StoryCue {
                        start_sec: (beat + off_b) as f64 * spb,
                        end_sec: (beat + off_b + dur_b) as f64 * spb,
                        title: title.into(),
                        caption: "Feel the left hand strumming a joyful 1–2–3–4 pulse like a rhythm guitar while the right hand floats singing octave chords slightly behind the beat!".into(),
                        lh_pitches: lh.iter().map(|s| (*s).into()).collect(),
                        rh_pitches: vec![lo.into(), mid.to_string(), hi.into()],
                        accent_pitches: vec![hi.into()],
                        badge: "4-Beat Pulse".into(),
                    });
                }
                beat += 4;
            }
            build_story_response_ex(evs, cues, bpm, 0.60, 4.0, piano, true, false)
        }
        "upbeat_blocks" => {
            // Crisp two-hand 5-note block-chord comping kicking squarely on the upbeats (`& of 2` and `& of 4`)!
            let bpm = 138.0;
            let spb = 60.0 / bpm;
            let bars: [StoryCompBar; 8] = [
                ("Dm9 · Upbeat Block Kick!", "Left hand grips 3–7–9 while right hand doubles the melody in octaves with the 5th nested inside—bouncing on the upbeat!", ["D2", "F2"], &["F3", "A3", "C4"], &["E4", "A4", "E5"]),
                ("G13 · Silky 1-Finger Shift on the '&'!", "Same upbeat bounce—just drop C to B in the left hand and feel that classic hard-bop pocket!", ["G2", "B2"], &["F3", "A3", "B3"], &["E4", "G4", "E5"]),
                ("Cmaj9 · Bright Octave-Plus-Fifth Top", "Crisp, ringing upper octaves with the 5th locked inside—every upbeat lift makes your head nod!", ["C2", "E2"], &["E3", "G3", "B3"], &["D4", "G4", "D5"]),
                ("A7alt · Punchy Turnaround Push", "Leading chromatically right back into Dm9...", ["A2", "G2"], &["G3", "Bb3", "C#4"], &["F4", "A4", "F5"]),
                ("Dm9 · Climbing Higher!", "Lifting the octave top into the bright register!", ["D2", "A2"], &["F3", "A3", "C4"], &["G4", "C5", "G5"]),
                ("G13b9 · Diminished Upper Sparkle", "Parent diminished color glowing right inside the two-hand block!", ["G2", "D2"], &["F3", "Ab3", "B3"], &["E4", "A4", "E5"]),
                ("C6/9 · Warm Landing...", "...settling into Barry's Major 6/9 harmony...", ["C2", "G2"], &["E3", "A3", "D4"], &["G4", "C5", "G5"]),
                ("C6/9 · Final Upbeat Tag!", "Clean, swinging, effortless two-hand bounce!", ["C2", "C2"], &["E3", "G3", "A3"], &["E4", "A4", "E5"]),
            ];
            let mut beat = 0i64;
            for (title, cap, bass2, lh, rh) in bars {
                let on0 = Rational::from_int(beat);
                // Walking upright bass on all 4 quarter beats
                for b in 0..4i64 {
                    let bp = if b % 2 == 0 { bass2[0] } else { bass2[1] };
                    evs.push(TimedEvent::new(on0 + Rational::from_int(b), Rational::ONE, NoteEvent::new(bp.parse().unwrap(), 86).with_voice(0)));
                }
                // Classic upbeat block-chord hits: Beat 1 (short), Beat 2& (pop!), Beat 4& (anticipation!)
                for &(num, den, dnum, dden, vel) in &[(0, 1, 1, 2, 82u8), (3, 2, 1, 1, 96), (7, 2, 1, 2, 92)] {
                    let on = on0 + Rational::new(num, den).unwrap();
                    let dr = Rational::new(dnum, dden).unwrap();
                    for (vi, s) in lh.iter().enumerate() {
                        evs.push(TimedEvent::new(on, dr, NoteEvent::new(s.parse().unwrap(), vel - 12).with_voice(1 + vi)));
                    }
                    for (vi, s) in rh.iter().enumerate() {
                        evs.push(TimedEvent::new(on, dr, NoteEvent::new(s.parse().unwrap(), vel + 6).with_voice(4 + vi)));
                    }
                }
                cues.push(StoryCue {
                    start_sec: beat as f64 * spb,
                    end_sec: (beat + 4) as f64 * spb,
                    title: title.into(),
                    caption: cap.into(),
                    lh_pitches: lh.iter().map(|s| (*s).into()).collect(),
                    rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
                    accent_pitches: vec![(*rh.last().unwrap()).into()],
                    badge: "Upbeat Blocks".into(),
                });
                beat += 4;
            }
            build_story_response_ex(evs, cues, bpm, 0.62, 4.0, piano, true, true)
        }
        "blues_walk" => {
            // Joyful blues-inflected 6/9 comping + minor-3rd->major-3rd grace slides + chromatic diminished passing walk!
            let bpm = 136.0;
            let spb = 60.0 / bpm;
            let walk: [StoryWalkStep; 9] = [
                ("C6/9 · Blues Grace-Note Slide (Eb → E!)", "A tiny blues crush from Eb into E brightens up a warm C6/9 chord immediately!", "Blues Slide", "C2", &["E3", "A3", "D4", "G4"], Some("Eb4"), 3),
                ("C#°7 · Chromatic Diminished Bridge!", "Barry's 'Put a Diminished Between Every Two Chords' rule walks smoothly upward...", "Dim Bridge", "C#2", &["E3", "G3", "Bb3", "C#4"], None, 1),
                ("Dm7 · Walking Up the Scale", "...landing joyfully on D minor 7...", "Step Up", "D2", &["F3", "A3", "C4", "E4"], None, 3),
                ("D#°7 · Second Diminished Bridge!", "...another sparkling half-step diminished lift...", "Dim Bridge", "D#2", &["F#3", "A3", "C4", "D#4"], None, 1),
                ("Em7 · Bright Peak of the Walk", "...arriving at E minor 7 with sunny syncopation...", "Peak", "E2", &["G3", "B3", "D4", "G4"], None, 2),
                ("Eb°7 · Silky Chromatic Slide Back Down", "...sliding right down by half-step via Eb°7...", "Chromatic Slide", "Eb2", &["Gb3", "A3", "C4", "Eb4"], None, 2),
                ("Dm9 → G13 · Snappy Turnaround", "...into a crisp swinging ii–V turnaround...", "Turnaround", "D2", &["F3", "A3", "C4", "E4"], None, 2),
                ("G13 · Bright Bounce Into Home", "...kicking on the upbeat with a sparkling 13th on top...", "Upbeat Kick", "G2", &["F3", "A3", "B3", "E4"], Some("Bb3"), 2),
                ("C6/9 · Joyful Blues-Jazz Home!", "Pure swinging joy—blues slides + diminished passing chords + crisp 6/9 voicings!", "Home!", "C2", &["E3", "A3", "D4", "G4"], Some("Eb4"), 4),
            ];
            let mut beat = 0i64;
            for (title, cap, badge, bass, rh, grace, db) in walk {
                let on = Rational::from_int(beat);
                let dur = Rational::from_int(db);
                // Walking upright bass
                for b in 0..db {
                    evs.push(TimedEvent::new(on + Rational::from_int(b), Rational::ONE, NoteEvent::new(bass.parse().unwrap(), 86).with_voice(0)));
                }
                // Optional crisp 16th-note blues grace-note slide!
                if let Some(g) = grace {
                    evs.push(TimedEvent::new(on, Rational::new(1, 6).unwrap(), NoteEvent::new(g.parse().unwrap(), 86).with_voice(7)));
                }
                for (vi, s) in rh.iter().enumerate() {
                    evs.push(TimedEvent::new(on, dur, NoteEvent::new(s.parse().unwrap(), 92).with_voice(1 + vi)));
                }
                cues.push(StoryCue {
                    start_sec: beat as f64 * spb,
                    end_sec: (beat + db) as f64 * spb,
                    title: title.into(),
                    caption: cap.into(),
                    lh_pitches: vec![bass.into()],
                    rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
                    accent_pitches: grace.map(|g| vec![g.into()]).unwrap_or_default(),
                    badge: badge.into(),
                });
                beat += db;
            }
            build_story_response_ex(evs, cues, bpm, 0.62, 6.0, piano, true, true)
        }
        _ => {
            // "open_crunch": Wide open-10th cathedral left hand + luminous next-door Retained-Borrow crunches!
            let bpm = 80.0;
            let spb = 60.0 / bpm;
            let steps: [StoryStepSpec; 6] = [
                ("Dm9 · Wide Open 10th + Inner Rub", "A wide low D–A–F frame lets E and F shimmer warmly a half-step apart.", "Open 10th", &["D2", "A2", "F3"], &["C4", "E4", "F4"], &["E4", "F4"], 3),
                ("G7(b9,13) · Retained Root Crunch", "Parent B°7 (Ab–B–F) + 13th E with a spicy b9 rub against G.", "Semitone Rub", &["G2", "F3"], &["G3", "Ab3", "B3", "E4"], &["G3", "Ab3"], 3),
                ("Cmaj6(add4) · Major [3–4–6] Cluster", "C6 home with F from B°7 held right against E—tangy sea-salt crunch!", "Cluster Bite", &["C2", "G2"], &["E3", "F3", "A3", "D4"], &["E3", "F3"], 4),
                ("A7#9 · Angular Half-Step Bite", "Simultaneous minor 3rd (C) and major 3rd (C#) ringing together cleanly.", "#9 Clash", &["A2", "G3"], &["C4", "C#4", "E4"], &["C4", "C#4"], 2),
                ("Dm7 → G7b9 · Sparse Tritone Frame", "Stripped to bare essential intervals—space and silence do half the work.", "Sparse Frame", &["G2", "F3"], &["Ab3", "B3", "D4"], &["Ab3"], 2),
                ("Cmaj7 · Shimmering Top Halo!", "Wide open 10th (C–G–E) beneath B4 and C5 ringing together like stained glass!", "Halo!", &["C2", "G2", "E3"], &["A3", "B3", "C4"], &["B3", "C4"], 4),
            ];
            let mut beat = 0i64;
            for (t, cap, badge, lh, rh, acc, db) in steps {
                let on = Rational::from_int(beat);
                let dur = Rational::from_int(db);
                for (i, s) in lh.iter().enumerate() {
                    evs.push(TimedEvent::new(on, dur, NoteEvent::new(s.parse().unwrap(), 86).with_voice(i)));
                }
                for (i, s) in rh.iter().enumerate() {
                    evs.push(TimedEvent::new(on, dur, NoteEvent::new(s.parse().unwrap(), 96).with_voice(4 + i)));
                }
                cues.push(StoryCue {
                    start_sec: beat as f64 * spb,
                    end_sec: (beat + db) as f64 * spb,
                    title: t.into(),
                    caption: cap.into(),
                    lh_pitches: lh.iter().map(|s| (*s).into()).collect(),
                    rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
                    accent_pitches: acc.iter().map(|s| (*s).into()).collect(),
                    badge: badge.into(),
                });
                beat += db;
            }
            build_story_response(evs, cues, bpm, 0.5, 14.0, piano)
        }
    }
}

/// Concert Showcase (~21s): Floating Rootless Trio Ballad (Upright Bass + Watercolor Rootless Voicings + Lyrical Melody!)
#[wasm_bindgen(js_name = "storyRootlessBallad")]
pub fn story_rootless_ballad(piano: bool) -> Result<JsValue, JsValue> {
    let bpm = 78.0;
    let spb = 60.0 / bpm;
    let bars: [StoryBalladBar; 7] = [
        ("Fmaj9 · Floating Rootless Opening", "No F in the left hand—A–C–E–G floats weightlessly above the warm acoustic upright bass.", ["F2", "C3"], &["A3", "C4", "E4", "G4"], &[("A4", 0, 2), ("C5", 2, 2)]),
        ("Gm9 → C13 · One-Finger Inner Glide", "Watch the inner voices glide smoothly by half-steps while the melody breathes slowly overhead.", ["G2", "C2"], &["Bb3", "D4", "F4", "A4"], &[("F5", 0, 2), ("E5", 2, 1), ("D5", 3, 1)]),
        ("Am11 · Stacked-4ths Quartal Bloom", "Open fourths glow like watercolor—spacious, unhurried, and deeply lyrical.", ["A2", "D2"], &["G3", "C4", "F4", "A4"], &[("C5", 0, 3), ("Bb4", 3, 1)]),
        ("Gm9 · C7alt (Tritone's Minor)", "Db minor 6th colors float softly over low C before melting toward home...", ["G2", "C2"], &["Bb3", "Db4", "E4", "Ab4"], &[("A4", 0, 2), ("G4", 2, 2)]),
        ("Bbmaj9#11 · Luminous Lydian Lift", "Major 6th on the 5th (F6 over Bb!) creates a floating, sunlit stillness.", ["Bb2", "F2"], &["A3", "C4", "D4", "G4"], &[("A4", 0, 2), ("C5", 2, 2)]),
        ("Bbm6 · Heart-Melting Plagal Minor", "Barry's Minor 6th on the 4th—poignant, warm, and timeless.", ["Bb2", "Eb2"], &["Ab3", "Db4", "F4", "G4"], &[("Db5", 0, 2), ("C5", 2, 2)]),
        ("F6/9 · Weightless Stacked-4ths Home", "G–C–D–A–F ringing gently in concert-hall space as the upright bass settles home.", ["F2", "F2"], &["A3", "D4", "G4", "C5"], &[("F5", 0, 4)]),
    ];

    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let mut beat = 0i64;
    for (title, cap, bass2, lh, mel) in bars {
        let on = Rational::from_int(beat);
        evs.push(TimedEvent::new(on, Rational::from_int(2), NoteEvent::new(bass2[0].parse().unwrap(), 84).with_voice(0)));
        evs.push(TimedEvent::new(on + Rational::from_int(2), Rational::from_int(2), NoteEvent::new(bass2[1].parse().unwrap(), 78).with_voice(0)));
        for (vi, s) in lh.iter().enumerate() {
            evs.push(TimedEvent::new(on, Rational::from_int(4), NoteEvent::new(s.parse().unwrap(), 76).with_voice(1 + vi)));
        }
        for &(mp, off, dur) in mel {
            evs.push(TimedEvent::new(on + Rational::from_int(off), Rational::from_int(dur), NoteEvent::new(mp.parse().unwrap(), 102).with_voice(6)));
            cues.push(StoryCue {
                start_sec: (beat + off) as f64 * spb,
                end_sec: (beat + off + dur) as f64 * spb,
                title: format!("{title} · Melody {mp}"),
                caption: cap.into(),
                lh_pitches: vec![bass2[0].into()],
                rh_pitches: lh.iter().map(|s| (*s).into()).chain(std::iter::once(mp.into())).collect(),
                accent_pitches: vec![mp.into()],
                badge: "Rootless Trio".into(),
            });
        }
        beat += 4;
    }
    build_story_response_ex(evs, cues, bpm, 0.56, 12.0, piano, true, true)
}

/// Chapter 5A (~10–25s): Four Legendary Jazz Turnarounds ("The Art of Looping Home")!
/// Compare `"classic"`, `"ladybird"` (Four-Brothers), `"diminished"`, `"waterfall"` (Tritone-Sub), or `"all"` (~24s back-to-back)!
#[wasm_bindgen(js_name = "storyTurnarounds")]
pub fn story_turnarounds(kind: &str, piano: bool) -> Result<JsValue, JsValue> {
    let bpm = 104.0;
    let spb = 60.0 / bpm;
    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let mut beat = 0i64;

    let mut push_turn = |name: &str, badge: &str, steps: &[StoryTurnStep]| {
        for &(ch, cap, bass, rh, acc, db) in steps {
            let on = Rational::from_int(beat);
            let dur = Rational::from_int(db);
            evs.push(TimedEvent::new(on, dur, NoteEvent::new(bass.parse().unwrap(), 86).with_voice(0)));
            for (vi, s) in rh.iter().enumerate() {
                evs.push(TimedEvent::new(on, dur, NoteEvent::new(s.parse().unwrap(), 94).with_voice(1 + vi)));
            }
            cues.push(StoryCue {
                start_sec: beat as f64 * spb,
                end_sec: (beat + db) as f64 * spb,
                title: format!("{name} · {ch}"),
                caption: cap.into(),
                lh_pitches: vec![bass.into()],
                rh_pitches: rh.iter().map(|s| (*s).into()).collect(),
                accent_pitches: acc.iter().map(|s| (*s).into()).collect(),
                badge: badge.into(),
            });
            beat += db;
        }
    };

    let classic: [StoryTurnStep; 5] = [
        ("C6 (I)", "Start at warm C6 home...", "C2", &["E3", "G3", "A3", "C4"], &[], 2),
        ("Am7 (vi)", "...step gracefully to the relative minor...", "A2", &["G3", "B3", "C4", "E4"], &[], 2),
        ("Dm9 (ii)", "...lift to D minor 9...", "D2", &["F3", "A3", "C4", "E4"], &[], 2),
        ("G13 (V)", "...one finger drops C→B for classic V7 pull...", "G2", &["F3", "A3", "B3", "E4"], &["B3"], 2),
        ("C6/9 (Home!)", "...and land warmly back at home!", "C2", &["E3", "A3", "D4", "G4"], &[], 2),
    ];
    let ladybird: [StoryTurnStep; 5] = [
        ("C6 (I)", "Start on C6...", "C2", &["E3", "G3", "A3", "D4"], &[], 2),
        ("Eb9 (bIII7 — Brother Leap!)", "Surprise cinema lift to Eb9—a Barry Harris Four-Brothers jump!", "Eb2", &["G3", "Bb3", "Db4", "F4"], &["Db4"], 2),
        ("Abmaj9 (bVI)", "Warm dreamy landing a major third below home...", "Ab2", &["G3", "Bb3", "C4", "Eb4"], &["Eb4"], 2),
        ("Db13 (bII7 — Tritone Brother!)", "G7's tritone brother slides down by just ONE half-step...", "Db2", &["F3", "Ab3", "B3", "Eb4"], &["B3"], 2),
        ("C6/9 (Home!)", "...melting effortlessly back into C6/9!", "C2", &["E3", "A3", "D4", "G4"], &[], 2),
    ];
    let dim_glide: [StoryTurnStep; 6] = [
        ("C6", "Begin climbing on C6...", "C2", &["E3", "G3", "A3", "C4"], &[], 2),
        ("C#°7", "...Barry's chromatic diminished bridge steps up...", "C#2", &["E3", "G3", "Bb3", "C#4"], &["C#4"], 1),
        ("Dm7", "...arriving smoothly at Dm7...", "D2", &["F3", "A3", "C4", "E4"], &[], 2),
        ("D#°7 → Em7", "...second diminished bridge lifts to Em7...", "D#2", &["F#3", "A3", "C4", "D#4"], &["D#4"], 1),
        ("Eb°7 → Dm7 → G7b9", "...gliding down chromatically right into G7b9...", "Eb2", &["Gb3", "A3", "C4", "Eb4"], &["Eb4"], 2),
        ("C6 (Home!)", "...back to C6—every single bass note moved by half-step!", "C2", &["E3", "G3", "A3", "C4"], &[], 2),
    ];
    let waterfall: [StoryTurnStep; 5] = [
        ("C6/9", "Start on sparkling C6/9...", "C2", &["E3", "A3", "D4", "G4"], &[], 2),
        ("A7alt (VI7)", "Begin a smooth descending chromatic bass waterfall...", "A2", &["G3", "Bb3", "C#4", "F4"], &["C#4"], 2),
        ("Ab13 (bVI7)", "...replace Dm7 with its tritone dominant Ab13...", "Ab2", &["Gb3", "Bb3", "C4", "F4"], &["Gb3"], 2),
        ("G7alt → Gb7#11", "...cascading down G → Gb by pure half-steps...", "Gb2", &["E3", "Ab3", "Bb3", "C4"], &["C4"], 2),
        ("C6/9 (Home!)", "...landing on glowing C6/9 with silky chromatic gravity!", "C2", &["E3", "A3", "D4", "G4"], &[], 2),
    ];

    match kind {
        "classic" => push_turn("1. Classic Diatonic", "Diatonic", &classic),
        "ladybird" => push_turn("2. Four-Brothers Descent", "Four Brothers", &ladybird),
        "diminished" => push_turn("3. Chromatic Diminished Glide", "Dim Bridges", &dim_glide),
        "waterfall" => push_turn("4. Tritone-Sub Waterfall", "Waterfall", &waterfall),
        _ => {
            push_turn("1. Classic Diatonic", "Diatonic", &classic);
            push_turn("2. Four-Brothers Descent", "Four Brothers", &ladybird);
            push_turn("3. Chromatic Diminished Glide", "Dim Bridges", &dim_glide);
            push_turn("4. Tritone-Sub Waterfall", "Waterfall", &waterfall);
        }
    }
    build_story_response_ex(evs, cues, bpm, 0.60, 10.0, piano, true, true)
}

/// Chapter 5B (~26s): Complete 12-Bar Swinging Jazz Blues Trio Concert!
/// Walking upright bass + feathered kick & brushed ride + blues grace-note comping + human-phrased bebop solo!
#[wasm_bindgen(js_name = "storyFullBluesConcert")]
pub fn story_full_blues_concert(piano: bool) -> Result<JsValue, JsValue> {
    let bpm = 134.0;
    let spb = 60.0 / bpm;
    let prog = Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::from_int(4), "C7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(4), Rational::from_int(4), "F7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "C7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(12), Rational::from_int(2), "Gm7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(14), Rational::from_int(2), "C7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(16), Rational::from_int(4), "F7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(20), Rational::from_int(4), "F#dim7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(24), Rational::from_int(2), "C6".parse().unwrap()),
        TimedEvent::new(Rational::from_int(26), Rational::from_int(2), "A7alt".parse().unwrap()),
        TimedEvent::new(Rational::from_int(28), Rational::from_int(4), "Dm7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(32), Rational::from_int(4), "G7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(36), Rational::from_int(2), "C6".parse().unwrap()),
        TimedEvent::new(Rational::from_int(38), Rational::from_int(2), "A7alt".parse().unwrap()),
        TimedEvent::new(Rational::from_int(40), Rational::from_int(2), "Dm7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(42), Rational::from_int(2), "G7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(44), Rational::from_int(4), "C6".parse().unwrap()),
    ]);

    let line = generate_phrased_bebop_line(&prog, Meter::COMMON, "G4".parse().unwrap(), 19)
        .map_err(to_js_err)?;
    let trio = build_trio_arrangement(&prog, &line, SpreadKind::Drop2);

    let mut evs = Vec::new();
    for ev in trio.bass.events() {
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value, 88).with_voice(0)));
    }
    for ev in trio.comp.events() {
        for (vi, &p) in ev.value.pitches().iter().enumerate() {
            evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, 64).with_voice(1 + vi)));
        }
    }
    // Add crisp blues grace-note slides on bars 1, 5, and final tag!
    for &(b, g) in &[(0i64, "Eb4"), (16, "Ab4"), (44, "Eb4")] {
        evs.push(TimedEvent::new(Rational::from_int(b), Rational::new(1, 6).unwrap(), NoteEvent::new(g.parse().unwrap(), 90).with_voice(7)));
    }

    let bar_notes: [(i64, &str, &str, &str); 12] = [
        (0, "Bar 1 · C7 (Blues Opening)", "Upright bass walks in with feathered kick & brushed ride as a crisp blues grace-note kicks off the 12-bar chorus!", "Blues I7"),
        (4, "Bar 2 · F7 (Quick IV Lift)", "Smooth one-bar step to F7—classic jazz-blues motion instead of sitting still on C.", "Quick IV"),
        (8, "Bar 3 · C7 (Home Groove)", "Back to C7 with upbeat comping punches and breathing bebop phrasing.", "Swing Pocket"),
        (12, "Bar 4 · Gm7 → C7 (Put a Minor in Front!)", "Barry's rule in action: insert Gm7 right before C7 to pull magnetically into bar 5!", "ii–V Pull"),
        (16, "Bar 5 · F7 (Subdominant Peak)", "Arriving on F7 with a bright blues crush and swinging triplets!", "Bar 5 Peak"),
        (20, "Bar 6 · F#°7 (Chromatic Diminished Lift!)", "One half-step up from F7 into F#°7—the signature jazz-blues diminished surge into bar 7!", "Dim7 Lift!"),
        (24, "Bar 7 · C6/G → A7alt", "Warm C6 home sliding through dark altered A7 toward the turnaround...", "Home → VI7"),
        (28, "Bar 8 · Dm9 (Pre-Cadence)", "Relaxing into D minor 9 as the solo breathes and prepares the climax.", "ii9 Glide"),
        (32, "Bar 9 · G13 (Important Minor Tension)", "G13 / Dm6 singing brightly over walking bass and ride shimmer...", "V13 Tension"),
        (36, "Bar 10 · C6 → A7alt (Turnaround Loop)", "Classic I–VI–ii–V jazz turnaround keeping the momentum rolling!", "Turnaround"),
        (40, "Bar 11 · Dm7 → G7 (Final Approach)", "Crisp syncopated turnaround locking cleanly into the final bar...", "Final ii–V"),
        (44, "Bar 12 · C6/9 Tag Ending!", "Warm, resolved jazz-blues home—everything working together as one living trio!", "Home!"),
    ];

    for ev in trio.melody.events() {
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(6)));
    }

    let mut cues = Vec::new();
    for (idx, &(b, title, cap, badge)) in bar_notes.iter().enumerate() {
        let end_b = if idx + 1 < bar_notes.len() { bar_notes[idx + 1].0 } else { 48 };
        let bass_p = trio
            .bass
            .events()
            .iter()
            .find(|e| e.onset >= Rational::from_int(b))
            .map(|e| vec![e.value.to_string()])
            .unwrap_or_default();
        let comp_p = trio
            .comp
            .events()
            .iter()
            .find(|e| e.onset >= Rational::from_int(b))
            .map(|e| e.value.pitches().iter().map(|p| p.to_string()).collect::<Vec<_>>())
            .unwrap_or_default();
        let mel_p = trio
            .melody
            .events()
            .iter()
            .find(|e| e.onset >= Rational::from_int(b))
            .map(|e| vec![e.value.pitch.to_string()])
            .unwrap_or_default();
        cues.push(StoryCue {
            start_sec: b as f64 * spb,
            end_sec: end_b as f64 * spb,
            title: title.into(),
            caption: cap.into(),
            lh_pitches: bass_p,
            rh_pitches: comp_p,
            accent_pitches: mel_p,
            badge: badge.into(),
        });
    }

    build_story_response_ex(evs, cues, bpm, 0.62, 0.0, piano, true, true)
}


// ============================================================================
// Continuous Multi-Song Comping, Soloing & Crate-Digging Sampler Radio API
// ============================================================================

#[derive(serde::Serialize)]
struct JamSongMeta {
    slug: String,
    title: String,
    key_name: String,
    default_bpm: f64,
    total_beats: f64,
    bars: usize,
}

#[derive(serde::Serialize)]
struct JamOptionMeta {
    id: &'static str,
    label: &'static str,
}

#[derive(serde::Serialize)]
struct JamCatalogResponse {
    songs: Vec<JamSongMeta>,
    comp_styles: Vec<JamOptionMeta>,
    solo_modes: Vec<JamOptionMeta>,
}

/// Full catalog of built-in songs, comping styles, and solo/sampler modes for Continuous Radio.
#[wasm_bindgen(js_name = "jamCatalog")]
pub fn jam_catalog_js() -> Result<JsValue, JsValue> {
    let songs = builtin_standards()
        .into_iter()
        .map(|s| {
            let beats = s.progression.total_duration().to_f64();
            JamSongMeta {
                slug: s.slug,
                title: s.title,
                key_name: s.key_name,
                default_bpm: s.default_bpm,
                total_beats: beats,
                bars: (beats / 4.0).ceil() as usize,
            }
        })
        .collect();

    let comp_styles = vec![
        JamOptionMeta { id: "swing", label: "Swing Upbeat Comp" },
        JamOptionMeta { id: "four-beat", label: "4-to-the-Bar Pulse" },
        JamOptionMeta { id: "rootless", label: "Rootless Watercolor" },
        JamOptionMeta { id: "bossa", label: "Bossa Nova Clave" },
        JamOptionMeta { id: "boombap", label: "Dusty Boom-Bap Chops" },
        JamOptionMeta { id: "open-tenth", label: "Open-10th Halo" },
        JamOptionMeta { id: "ballad-rubato", label: "Ballad & Rubato Solo Piano" },
    ];

    let solo_modes = vec![
        JamOptionMeta { id: "lyrical", label: "Lyrical Singing Solo" },
        JamOptionMeta { id: "bebop", label: "Barry Harris Bebop Solo" },
        JamOptionMeta { id: "blues", label: "Blues & Soul Pocket" },
        JamOptionMeta { id: "locked", label: "5-Voice Locked-Hands Solo" },
        JamOptionMeta { id: "trading", label: "Trading 4s (Solo ↔ Rhythm)" },
        JamOptionMeta { id: "sampler", label: "8-Pad MPC Sample Chop" },
        JamOptionMeta { id: "comp", label: "Comping Only (Practice Band)" },
    ];

    serde_wasm_bindgen::to_value(&JamCatalogResponse {
        songs,
        comp_styles,
        solo_modes,
    })
    .map_err(to_js_err)
}

fn resolve_patch(patch_mode: &str, style: CompingStyle, mode: SoloMode) -> SynthPatch {
    match patch_mode.trim().to_ascii_lowercase().as_str() {
        "rhodes" | "ep" | "electric" => SynthPatch::ElectricPiano,
        "piano" | "concert" => SynthPatch::WarmPiano,
        _ => {
            if mode == SoloMode::SamplerChop
                || matches!(style, CompingStyle::BoomBapChops | CompingStyle::BossaClave)
            {
                SynthPatch::ElectricPiano
            } else {
                SynthPatch::WarmPiano
            }
        }
    }
}

fn resolve_groove(groove_name: &str) -> DrumGroove {
    match groove_name {
        "bossa" => DrumGroove::Bossa,
        "boombap" => DrumGroove::BoomBap,
        "brushes" => DrumGroove::BalladBrushes,
        _ => DrumGroove::Swing,
    }
}

thread_local! {
    static JAM_SWING_OVERRIDE: Cell<f64> = const { Cell::new(0.0) };
    /// `0` = AutoBuild across choruses, `1` = Inside, `2` = Develop, `3` = Stretch, `4` = GoHard
    static JAM_SOLO_STRETCH: Cell<u8> = const { Cell::new(0) };
    /// `0` = Auto Quartet (Sax/Guitar/Vibes), `1` = TenorSax, `2` = JazzGuitar, `3` = Vibraphone, `4` = PianoTrio, `5` = MutedTrumpet
    static JAM_SOLO_INSTRUMENT: Cell<u8> = const { Cell::new(0) };
    /// `0` = Storyteller (Rollins/Mobley), `1` = Minimalist (Miles), `2` = Architect (Motif Lab), `3` = Virtuoso (Bird/Trane)
    static JAM_SOLO_TASTE: Cell<u8> = const { Cell::new(0) };
    /// `0` = SingleSoloist, `1` = CounterpointDuet, `2` = TwoHornSoli, `3` = ThreeHornShout, `4` = DualSoloists, `5` = FiveHornSupersax
    static JAM_FRONTLINE_MODE: Cell<u8> = const { Cell::new(0) };
    /// `0` = ClassicMinor6, `1` = MelodicMinor6, `2` = HarmonicMinor6
    static JAM_MINOR_FLAVOR: Cell<u8> = const { Cell::new(0) };
    /// `0` = Auto/CompStyle default, `1` = BudPowell, `2` = BillEvans, `3` = RedGarland, `4` = BarryScaleOfChords
    static JAM_PIANO_MASTER: Cell<u8> = const { Cell::new(0) };
    /// `0` = FourWalk, `1` = TwoFeelToWalk, `2` = DominantPedalBuild, `3` = BrokenTimeConversational
    static JAM_BASS_FEEL: Cell<u8> = const { Cell::new(0) };
}

/// Select minor 6th-Diminished symmetry flavor (`"minor6"`, `"melodic-minor6"`, or `"harmonic-minor6"`).
#[wasm_bindgen(js_name = "setJamMinorFlavor")]
pub fn set_jam_minor_flavor_js(flavor: &str) {
    let code = match MinorSixthDimFlavor::from_str_loose(flavor) {
        MinorSixthDimFlavor::ClassicMinor6 => 0,
        MinorSixthDimFlavor::MelodicMinor6 => 1,
        MinorSixthDimFlavor::HarmonicMinor6 => 2,
    };
    JAM_MINOR_FLAVOR.with(|c| c.set(code));
}

/// Select two-handed Piano Master style (`"auto"`, `"bud-powell"`, `"bill-evans"`, `"red-garland"`, `"barry-scale"`).
#[wasm_bindgen(js_name = "setJamPianoMaster")]
pub fn set_jam_piano_master_js(style: &str) {
    let norm = style.trim().to_ascii_lowercase();
    let code = if norm.is_empty() || norm == "auto" || norm == "default" {
        0
    } else {
        match PianoMasterStyle::from_str_loose(&norm) {
            PianoMasterStyle::BudPowellShellLine => 1,
            PianoMasterStyle::BillEvansConversational => 2,
            PianoMasterStyle::RedGarlandBlockLock => 3,
            PianoMasterStyle::BarryScaleOfChords => 4,
        }
    };
    JAM_PIANO_MASTER.with(|c| c.set(code));
}

/// Select Upright Bass feel (`"four-walk"`, `"two-feel"`, `"dominant-pedal"`, `"broken-time"`).
#[wasm_bindgen(js_name = "setJamBassFeel")]
pub fn set_jam_bass_feel_js(feel: &str) {
    let code = match BassFeelMode::from_str_loose(feel) {
        BassFeelMode::FourWalk => 0,
        BassFeelMode::TwoFeelToWalk => 1,
        BassFeelMode::DominantPedalBuild => 2,
        BassFeelMode::BrokenTimeConversational => 3,
    };
    JAM_BASS_FEEL.with(|c| c.set(code));
}

fn current_jam_piano_master() -> Option<PianoMasterStyle> {
    match JAM_PIANO_MASTER.with(|c| c.get()) {
        1 => Some(PianoMasterStyle::BudPowellShellLine),
        2 => Some(PianoMasterStyle::BillEvansConversational),
        3 => Some(PianoMasterStyle::RedGarlandBlockLock),
        4 => Some(PianoMasterStyle::BarryScaleOfChords),
        _ => None,
    }
}

fn current_jam_bass_feel() -> BassFeelMode {
    match JAM_BASS_FEEL.with(|c| c.get()) {
        1 => BassFeelMode::TwoFeelToWalk,
        2 => BassFeelMode::DominantPedalBuild,
        3 => BassFeelMode::BrokenTimeConversational,
        _ => BassFeelMode::FourWalk,
    }
}

fn current_jam_minor_flavor() -> MinorSixthDimFlavor {
    match JAM_MINOR_FLAVOR.with(|c| c.get()) {
        1 => MinorSixthDimFlavor::MelodicMinor6,
        2 => MinorSixthDimFlavor::HarmonicMinor6,
        _ => MinorSixthDimFlavor::ClassicMinor6,
    }
}

/// Optional swing pocket override for Jam/Radio rendering:
/// `<= 0.0` = auto-match comping style, `0.50..=0.72` = explicit swing ratio (e.g. `0.58`, `0.62`, `0.66`).
#[wasm_bindgen(js_name = "setJamSwingOverride")]
pub fn set_jam_swing_override_js(ratio: f64) {
    if ratio <= 0.0 || !ratio.is_finite() {
        JAM_SWING_OVERRIDE.with(|c| c.set(0.0));
    } else {
        JAM_SWING_OVERRIDE.with(|c| c.set(ratio.clamp(0.50, 0.72)));
    }
}

/// Select soloist concept-extension level for Jam/Radio rendering:
/// `"auto"` (Auto-Build across choruses), `"inside"`, `"develop"`, `"stretch"`, or `"go-hard"`.
#[wasm_bindgen(js_name = "setJamSoloStretch")]
pub fn set_jam_solo_stretch_js(mode: &str) {
    let code = match SoloStretch::from_str_loose(mode) {
        SoloStretch::AutoBuild => 0,
        SoloStretch::Inside => 1,
        SoloStretch::Develop => 2,
        SoloStretch::Stretch => 3,
        SoloStretch::GoHard => 4,
    };
    JAM_SOLO_STRETCH.with(|c| c.set(code));
}

/// Select soloist artistic taste / solo-construction profile:
/// `"storyteller"` (Rollins/Mobley), `"minimalist"` (Miles/Space), `"architect"` (Motif Transform), or `"virtuoso"` (Narrative Fire).
#[wasm_bindgen(js_name = "setJamSoloTaste")]
pub fn set_jam_solo_taste_js(taste: &str) {
    let code = match TasteProfile::from_str_loose(taste) {
        TasteProfile::Storyteller => 0,
        TasteProfile::Minimalist => 1,
        TasteProfile::Architect => 2,
        TasteProfile::Virtuoso => 3,
    };
    JAM_SOLO_TASTE.with(|c| c.set(code));
}

/// Select front-line multi-voice ensemble arrangement:
/// `"single"`, `"duet"` (Counterpoint Duet), `"2horn"` (2-Horn Barry Soli), `"3horn"` (3-Horn Supersax Shout), `"5horn"` (5-Horn Supersax Block Soli), or `"dual"` (Dual Soloists).
#[wasm_bindgen(js_name = "setJamFrontline")]
pub fn set_jam_frontline_js(mode: &str) {
    let code = match FrontlineMode::from_str_loose(mode) {
        FrontlineMode::SingleSoloist => 0,
        FrontlineMode::CounterpointDuet => 1,
        FrontlineMode::TwoHornSoli => 2,
        FrontlineMode::ThreeHornShout => 3,
        FrontlineMode::DualSoloists => 4,
        FrontlineMode::FiveHornSupersax => 5,
    };
    JAM_FRONTLINE_MODE.with(|c| c.set(code));
}

/// Select front-line soloist instrument for Quartet vs Trio timbre separation:
/// `"auto"` (Auto Quartet: Sax/Trumpet/Guitar/Vibes), `"sax"`, `"trumpet"`, `"guitar"`, `"vibes"`, or `"piano"` (Piano Trio).
#[wasm_bindgen(js_name = "setJamSoloInstrument")]
pub fn set_jam_solo_instrument_js(name: &str) {
    let code = match name.trim().to_ascii_lowercase().as_str() {
        "sax" | "tenor" | "tenor-sax" | "horn" => 1,
        "guitar" | "archtop" | "jazz-guitar" => 2,
        "vibes" | "vibraphone" | "milt" => 3,
        "piano" | "trio" | "keys" => 4,
        "trumpet" | "muted-trumpet" | "miles" | "brass" | "flugel" => 5,
        _ => 0,
    };
    JAM_SOLO_INSTRUMENT.with(|c| c.set(code));
}

fn current_jam_swing_override() -> Option<f64> {
    let v = JAM_SWING_OVERRIDE.with(|c| c.get());
    if v >= 0.50 { Some(v) } else { None }
}

fn current_jam_solo_stretch() -> SoloStretch {
    match JAM_SOLO_STRETCH.with(|c| c.get()) {
        1 => SoloStretch::Inside,
        2 => SoloStretch::Develop,
        3 => SoloStretch::Stretch,
        4 => SoloStretch::GoHard,
        _ => SoloStretch::AutoBuild,
    }
}

fn current_jam_solo_taste() -> TasteProfile {
    match JAM_SOLO_TASTE.with(|c| c.get()) {
        1 => TasteProfile::Minimalist,
        2 => TasteProfile::Architect,
        3 => TasteProfile::Virtuoso,
        _ => TasteProfile::Storyteller,
    }
}

fn current_jam_frontline() -> FrontlineMode {
    match JAM_FRONTLINE_MODE.with(|c| c.get()) {
        1 => FrontlineMode::CounterpointDuet,
        2 => FrontlineMode::TwoHornSoli,
        3 => FrontlineMode::ThreeHornShout,
        4 => FrontlineMode::DualSoloists,
        5 => FrontlineMode::FiveHornSupersax,
        _ => FrontlineMode::SingleSoloist,
    }
}

thread_local! {
    static JAM_CUSTOM_CHART: RefCell<Option<String>> = const { RefCell::new(None) };
    static JAM_SOUNDFONT: RefCell<Option<(Vec<u8>, i32)>> = const { RefCell::new(None) };
}

/// Load an opt-in local SoundFont2 (`.sf2`) buffer into browser WASM memory for `renderJamChorus`
/// auditioning (pure-Rust `rustysynth`). Zero-asset DSP remains the default when no `.sf2` is loaded.
#[wasm_bindgen(js_name = "setJamSoundFont")]
pub fn set_jam_soundfont_js(sf2_bytes: &[u8], program: i32) -> Result<JsValue, JsValue> {
    if sf2_bytes.len() < 12 || &sf2_bytes[0..4] != b"RIFF" || &sf2_bytes[8..12] != b"sfbk" {
        return Err(JsValue::from_str(
            "invalid SoundFont2 file (expected RIFF/sfbk `.sf2` header)",
        ));
    }
    let prog = program.clamp(0, 127);
    // Validate SoundFont parses cleanly via `rustysynth` on a tiny empty timeline probe
    let probe_tl: Timeline<NoteEvent> = Timeline::from_events(Vec::new());
    let probe_cfg = AuditionConfig {
        sample_rate: 22_050,
        tail_seconds: 0.02,
        ..Default::default()
    };
    render_timeline_sf2(&probe_tl, sf2_bytes, &probe_cfg, prog).map_err(to_js_err)?;

    let byte_len = sf2_bytes.len();
    JAM_SOUNDFONT.with(|sf| *sf.borrow_mut() = Some((sf2_bytes.to_vec(), prog)));

    #[derive(serde::Serialize)]
    struct Sf2Status {
        loaded: bool,
        bytes: usize,
        program: i32,
    }
    serde_wasm_bindgen::to_value(&Sf2Status {
        loaded: true,
        bytes: byte_len,
        program: prog,
    })
    .map_err(to_js_err)
}

/// Clear any loaded local `.sf2` SoundFont and immediately return to zero-asset Rust/WASM DSP!
#[wasm_bindgen(js_name = "clearJamSoundFont")]
pub fn clear_jam_soundfont_js() {
    JAM_SOUNDFONT.with(|sf| *sf.borrow_mut() = None);
}

/// Set (or clear with empty string) the active user-authored custom chord chart for Jam Radio (`song_slug = "__custom__"`).
#[wasm_bindgen(js_name = "setJamCustomChart")]
pub fn set_jam_custom_chart_js(chart_text: &str) -> Result<JsValue, JsValue> {
    if chart_text.trim().is_empty() {
        JAM_CUSTOM_CHART.with(|c| *c.borrow_mut() = None);
        return Ok(JsValue::NULL);
    }
    let parsed = parse_custom_chart(chart_text).map_err(to_js_err)?;
    JAM_CUSTOM_CHART.with(|c| *c.borrow_mut() = Some(chart_text.to_string()));
    serde_wasm_bindgen::to_value(&parsed).map_err(to_js_err)
}

/// Parse any user-written jazz chord chart and return its bar-by-bar Barry Harris Harmonic X-Ray.
#[wasm_bindgen(js_name = "parseCustomChart")]
pub fn parse_custom_chart_js(chart_text: &str) -> Result<JsValue, JsValue> {
    let parsed = parse_custom_chart(chart_text).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&parsed).map_err(to_js_err)
}

/// Return the 6 built-in custom-chart starter templates (Blue Bossa, Satin Doll, Solar, Moment's Notice, etc.).
#[wasm_bindgen(js_name = "chartTemplates")]
pub fn chart_templates_js() -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(&builtin_chart_templates()).map_err(to_js_err)
}

fn active_custom_chart_for(song_slug: &str) -> Option<String> {
    if song_slug == "__custom__" {
        JAM_CUSTOM_CHART.with(|c| c.borrow().clone())
    } else {
        None
    }
}

/// Apply authentic eighth-note swing warping so Web MIDI Out matches the audio synth pocket.
#[inline]
fn swing_warp_beat(beat: f64, swing_ratio: f64) -> f64 {
    let whole = beat.floor();
    let frac = beat - whole;
    let sr = swing_ratio.clamp(0.50, 0.72);
    if frac <= 0.5 {
        whole + (frac / 0.5) * sr
    } else {
        whole + sr + ((frac - 0.5) / 0.5) * (1.0 - sr)
    }
}

/// Pack 10-channel Pro Mode live MIDI events as a flat stride-5 `Vec<f64>`:
/// `[start_sec, duration_sec, channel_0_15, midi_note, velocity, ...]`.
/// Channels: `0` Bass, `1` Comp, `2` Lead H1, `3` Counter H2, `4` Horn 3, `5` Horn 4,
/// `6` Bari Sax / Horn 5, `7` Guide-Tone Shell Pad, `8` Sampler Chops, `9` GM Jazz Drums.
fn build_live_midi_events(
    chorus: &JamChorus,
    bpm: f64,
    swing_ratio: f64,
    drums_enabled: bool,
) -> Vec<f64> {
    let spb = 60.0 / bpm;
    let mut events: Vec<(f64, f64, u8, u8, u8)> = Vec::with_capacity(chorus.notes.len() + 320);

    for n in &chorus.notes {
        let ch: u8 = midi_channel_for_voice(n.voice_index, chorus.solo_mode);
        let b0 = n.onset.to_f64();
        let b1 = (n.onset + n.duration).to_f64();
        let s0 = swing_warp_beat(b0, swing_ratio) * spb;
        let s1 = swing_warp_beat(b1, swing_ratio) * spb;
        let dur = (s1 - s0).max(0.035);
        let midi = (n.pitch.semitones() as i32 + 12).clamp(21, 108) as u8;
        events.push((s0, dur, ch, midi, n.velocity.clamp(1, 127)));
    }

    // Ch8 (`7`): Sustained Guide-Tone Shell Pad (3rd & 7th of each chord span) for lush DAW pads!
    for bar in &chorus.progression_bars {
        if let Ok(chord) = bar.chord_symbol.parse::<Chord>() {
            let s0 = bar.start_beat * spb;
            let dur = (bar.duration_beats * spb - 0.04).max(0.15);
            for gt in chord.guide_tones().into_iter().take(2) {
                let midi = (gt.in_octave(3).semitones() as i32 + 12).clamp(48, 72) as u8;
                events.push((s0, dur, 7, midi, 58));
            }
        }
    }

    if drums_enabled {
        let total_beats_int = chorus.total_beats.floor() as usize;
        let groove = chorus.groove_name.as_str();
        for beat_i in 0..total_beats_int {
            let b = beat_i as f64;
            let in_bar = beat_i % 4;
            let bar_idx = beat_i / 4;
            match groove {
                "bossa" => {
                    // Ride / closed hat 8ths + surdo kick (1, &2, 3, &4) + cross-stick clave
                    events.push((b * spb, 0.10, 9, 42, 62));
                    events.push(((b + 0.5) * spb, 0.10, 9, 42, 48));
                    if in_bar == 0 || in_bar == 2 {
                        events.push((b * spb, 0.12, 9, 36, 78));
                    }
                    if in_bar == 1 || in_bar == 3 {
                        events.push(((b + 0.5) * spb, 0.10, 9, 36, 56));
                    }
                    let clave = (bar_idx % 2 == 0 && matches!(in_bar, 0 | 2))
                        || (bar_idx % 2 == 1 && matches!(in_bar, 1 | 3));
                    if clave {
                        events.push((b * spb, 0.08, 9, 37, 74));
                    }
                }
                "boombap" => {
                    events.push((swing_warp_beat(b, swing_ratio) * spb, 0.09, 9, 42, 66));
                    events.push((swing_warp_beat(b + 0.5, swing_ratio) * spb, 0.09, 9, 42, 50));
                    if in_bar == 0 {
                        events.push((b * spb, 0.14, 9, 36, 98));
                    } else if in_bar == 2 {
                        events.push((swing_warp_beat(b + 0.5, swing_ratio) * spb, 0.14, 9, 36, 86));
                    }
                    if in_bar == 1 || in_bar == 3 {
                        events.push((b * spb, 0.12, 9, 38, 94));
                    }
                }
                _ => {
                    // Classic jazz spang-a-lang ride (51), hi-hat foot chick on 2 & 4 (44), feathered kick (36)
                    let ride_vel = if in_bar == 1 || in_bar == 3 { 80 } else { 70 };
                    events.push((b * spb, 0.16, 9, 51, ride_vel));
                    if in_bar == 1 || in_bar == 3 {
                        events.push((swing_warp_beat(b + 0.5, swing_ratio) * spb, 0.12, 9, 51, 62));
                        events.push((b * spb, 0.10, 9, 44, 72));
                    }
                    // Feathered 4-beat jazz kick
                    events.push((b * spb, 0.10, 9, 36, 44));
                    // Subtle snare comp ghost every 4th bar on &4
                    if bar_idx % 4 == 3 && in_bar == 3 {
                        events.push((swing_warp_beat(b + 0.5, swing_ratio) * spb, 0.09, 9, 38, 52));
                    }
                }
            }
        }
    }

    events.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut flat = Vec::with_capacity(events.len() * 5);
    for (s0, dur, ch, midi, vel) in events {
        flat.push(s0);
        flat.push(dur);
        flat.push(ch as f64);
        flat.push(midi as f64);
        flat.push(vel as f64);
    }
    flat
}

fn resolve_solo_patch(style: CompingStyle, mode: SoloMode, chorus_index: u32) -> (Option<SynthPatch>, &'static str) {
    if style == CompingStyle::BalladRubato {
        return (None, "🎹 Solo Piano (Ballad & Rubato)");
    }
    if matches!(mode, SoloMode::LockedHands | SoloMode::SamplerChop | SoloMode::CompOnly) {
        return (None, "🎹 Keyboard Ensemble");
    }
    match JAM_SOLO_INSTRUMENT.with(|c| c.get()) {
        1 => (Some(SynthPatch::TenorSax), "🎷 Tenor Sax Quartet"),
        2 => (Some(SynthPatch::JazzGuitar), "🎸 Archtop Guitar Quartet"),
        3 => (Some(SynthPatch::Vibraphone), "✨ Vibraphone Quartet"),
        4 => (None, "🎹 Piano Trio"),
        5 => (Some(SynthPatch::MutedTrumpet), "🎺 Muted Trumpet Quartet"),
        _ => match style {
            CompingStyle::BossaClave | CompingStyle::BoomBapChops => {
                (Some(SynthPatch::JazzGuitar), "🎸 Archtop Guitar Quartet")
            }
            CompingStyle::OpenTenthRub | CompingStyle::RootlessFloat => {
                (Some(SynthPatch::MutedTrumpet), "🎺 Muted Trumpet Quartet")
            }
            _ => match chorus_index % 4 {
                1 => (Some(SynthPatch::TenorSax), "🎷 Tenor Sax Quartet"),
                2 => (Some(SynthPatch::MutedTrumpet), "🎺 Muted Trumpet Quartet"),
                3 => (Some(SynthPatch::JazzGuitar), "🎸 Archtop Guitar Quartet"),
                _ => (Some(SynthPatch::Vibraphone), "✨ Vibraphone Quartet"),
            },
        },
    }
}

type FrontlineStagePlan = (Vec<(usize, SynthPatch)>, Vec<(usize, f32)>, String);

/// Stereo multi-voice stage assignment for 2-horn & 3-horn frontline ensembles:
/// pairs contrasting acoustic jazz timbres cleanly left & right so counterpoint & soli shine!
fn resolve_frontline_stage(
    lead_patch: Option<SynthPatch>,
    frontline: FrontlineMode,
) -> FrontlineStagePlan {
    if !frontline.is_multi_voice() {
        return (Vec::new(), Vec::new(), String::new());
    }
    let v5 = lead_patch.unwrap_or(SynthPatch::TenorSax);
    let (v6, v7, pair_name) = match v5 {
        SynthPatch::TenorSax => (
            SynthPatch::MutedTrumpet,
            SynthPatch::JazzGuitar,
            if frontline == FrontlineMode::ThreeHornShout {
                "🎷 Tenor + 🎺 Trumpet + 🎸 Guitar"
            } else {
                "🎷 Tenor ↔ 🎺 Muted Trumpet"
            },
        ),
        SynthPatch::MutedTrumpet => (
            SynthPatch::TenorSax,
            SynthPatch::Vibraphone,
            if frontline == FrontlineMode::ThreeHornShout {
                "🎺 Trumpet + 🎷 Tenor + ✨ Vibes"
            } else {
                "🎺 Muted Trumpet ↔ 🎷 Tenor Sax"
            },
        ),
        SynthPatch::JazzGuitar => (
            SynthPatch::Vibraphone,
            SynthPatch::TenorSax,
            if frontline == FrontlineMode::ThreeHornShout {
                "🎸 Guitar + ✨ Vibes + 🎷 Tenor"
            } else {
                "🎸 Archtop Guitar ↔ ✨ Vibes"
            },
        ),
        _ => (
            SynthPatch::TenorSax,
            SynthPatch::MutedTrumpet,
            if frontline == FrontlineMode::ThreeHornShout {
                "✨ Vibes + 🎷 Tenor + 🎺 Trumpet"
            } else {
                "✨ Vibes ↔ 🎷 Tenor Sax"
            },
        ),
    };
    let mut patches = vec![(5, v5), (6, v6)];
    let mut pans = vec![(5, -0.24_f32), (6, 0.26_f32)];
    if frontline == FrontlineMode::ThreeHornShout {
        patches.push((7, v7));
        pans.push((7, 0.04_f32));
    } else if frontline == FrontlineMode::FiveHornSupersax {
        patches.push((7, v7));
        patches.push((8, SynthPatch::TenorSax));
        patches.push((9, SynthPatch::TenorSax));
        pans = vec![
            (5, -0.34_f32),
            (6, -0.16_f32),
            (7, 0.04_f32),
            (8, 0.22_f32),
            (9, 0.36_f32),
        ];
        return (
            patches,
            pans,
            "🎷 5-Horn Supersax (Alto·Alto·Tenor·Tenor·Bari -8va)".into(),
        );
    }
    (patches, pans, pair_name.into())
}

/// Interactive Guided-Tour Concert: hear the EXACT same standard stretched across 4 progressive levels:
/// `"inside"` (Core Barry Throughline) -> `"develop"` (Motif Displacement & 4 Brothers) ->
/// `"stretch"` (Double-Time 16ths, 3-vs-4 Hemiola & Outside Sideslip) ->
/// `"go-hard"` (Coltrane Axis, Woody Shaw Quartals, Sheets of Sound & McCoy Polychords)!
#[wasm_bindgen(js_name = "storyConceptStretch")]
pub fn story_concept_stretch_js(
    slug: &str,
    level: &str,
    seed: u32,
    piano: bool,
) -> Result<JsValue, JsValue> {
    let stretch = match SoloStretch::from_str_loose(level) {
        SoloStretch::AutoBuild => SoloStretch::Stretch,
        other => other,
    };
    let chorus_idx = match stretch {
        SoloStretch::Inside => 1,
        SoloStretch::Develop => 2,
        SoloStretch::Stretch => 3,
        SoloStretch::GoHard => 4,
        SoloStretch::AutoBuild => 3,
    };
    let req = JamRequest {
        song_slug: slug.into(),
        comp_style: CompingStyle::SwingSyncopated,
        solo_mode: SoloMode::BebopSolo,
        solo_stretch: stretch,
        solo_taste: current_jam_solo_taste(),
        frontline_mode: FrontlineMode::SingleSoloist,
        chorus_index: chorus_idx,
        seed: seed as u64,
        transpose_semitones: 0,
        bpm_override: None,
        swing_override: None,
        bass_enabled: true,
        comp_enabled: true,
        solo_enabled: true,
        custom_chart: None,
        minor_sixth_dim_flavor: current_jam_minor_flavor(),
        piano_master_style: current_jam_piano_master(),
        bass_feel: current_jam_bass_feel(),
    };
    let chorus = generate_jam_chorus(&req).map_err(to_js_err)?;
    let bpm = chorus.bpm;
    let spb = 60.0 / bpm;

    let evs: Vec<TimedEvent<NoteEvent>> = chorus
        .notes
        .iter()
        .map(|n| {
            TimedEvent::new(
                n.onset,
                n.duration,
                NoteEvent::new(n.pitch, n.velocity).with_voice(n.voice_index),
            )
        })
        .collect();

    let cues: Vec<StoryCue> = chorus
        .cues
        .into_iter()
        .map(|c| StoryCue {
            start_sec: c.start_beat * spb,
            end_sec: c.end_beat * spb,
            title: format!(
                "Bar {} ({}) · {} · {}",
                c.bar_index + 1,
                c.section_label,
                c.chord_symbol,
                c.solo_device
            ),
            caption: format!(
                "Throughline: {} | {} | {} — {}",
                c.throughline_preview, c.extension_tag, c.comp_activity, c.solo_detail
            ),
            lh_pitches: c.lh_pitches,
            rh_pitches: c.rh_pitches,
            accent_pitches: c.solo_pitches,
            badge: c.extension_tag,
        })
        .collect();

    let (solo_patch, _) = resolve_solo_patch(CompingStyle::SwingSyncopated, SoloMode::BebopSolo, chorus_idx);
    build_story_response_with_solo(evs, cues, bpm, chorus.swing_ratio, 10.0, piano, solo_patch, true, true)
}

#[derive(serde::Serialize)]
struct JamCueJs {
    start_sec: f64,
    end_sec: f64,
    start_beat: f64,
    end_beat: f64,
    bar_index: usize,
    section_label: String,
    period_arc: String,
    comp_activity: String,
    extension_tag: String,
    throughline_preview: String,
    chord_symbol: String,
    scale_name: String,
    role_label: String,
    solo_device: String,
    solo_detail: String,
    lh_pitches: Vec<String>,
    rh_pitches: Vec<String>,
    solo_pitches: Vec<String>,
    counter_pitches: Vec<String>,
    pad_index: Option<u8>,
}

#[derive(serde::Serialize)]
struct SamplerPadJs {
    pad_index: u8,
    chord_symbol: String,
    scale_name: String,
    label: String,
    duration_beats: f64,
}

/// Render a bar-exact, gapless-ready chorus for continuous multi-song comping, soloing, or MPC sampling!
#[wasm_bindgen(js_name = "renderJamChorus")]
#[allow(clippy::too_many_arguments)]
pub fn render_jam_chorus_js(
    song_slug: &str,
    comp_style: &str,
    solo_mode: &str,
    chorus_index: u32,
    seed: u32,
    transpose_semitones: i8,
    tempo_scale: f64,
    patch_mode: &str,
    drums_enabled: bool,
    bass_enabled: bool,
    comp_enabled: bool,
    solo_enabled: bool,
) -> Result<JsValue, JsValue> {
    let style = CompingStyle::from_str_loose(comp_style);
    let mode = SoloMode::from_str_loose(solo_mode);
    let frontline = current_jam_frontline();
    let req = JamRequest {
        song_slug: song_slug.into(),
        comp_style: style,
        solo_mode: mode,
        solo_stretch: current_jam_solo_stretch(),
        solo_taste: current_jam_solo_taste(),
        frontline_mode: frontline,
        chorus_index: chorus_index.max(1),
        seed: seed as u64,
        transpose_semitones: transpose_semitones.clamp(-6, 6),
        bpm_override: None,
        swing_override: current_jam_swing_override(),
        bass_enabled,
        comp_enabled,
        solo_enabled,
        custom_chart: active_custom_chart_for(song_slug),
        minor_sixth_dim_flavor: current_jam_minor_flavor(),
        piano_master_style: current_jam_piano_master(),
        bass_feel: current_jam_bass_feel(),
    };
    let chorus = if style == CompingStyle::BalladRubato {
        generate_ballad_rubato(&req).map_err(to_js_err)?
    } else {
        generate_jam_chorus(&req).map_err(to_js_err)?
    };

    let bpm = (chorus.bpm * tempo_scale.clamp(0.55, 1.50)).clamp(55.0, 270.0);
    let spb = 60.0 / bpm;
    let patch = resolve_patch(patch_mode, style, mode);
    let (solo_patch, solo_inst_base) = resolve_solo_patch(style, mode, chorus.chorus_index);
    let (voice_patches, voice_pans, pair_label) = resolve_frontline_stage(solo_patch, frontline);
    let solo_inst_label = if !pair_label.is_empty() && solo_enabled && mode != SoloMode::CompOnly && mode != SoloMode::SamplerChop {
        pair_label
    } else {
        solo_inst_base.to_string()
    };
    let groove = resolve_groove(&chorus.groove_name);

    // 10-Channel Pro Mode DAW-ready MIDI routing via canonical `midi_channel_for_voice`
    let evs: Vec<TimedEvent<NoteEvent>> = chorus
        .notes
        .iter()
        .map(|n| {
            let midi_ch = midi_channel_for_voice(n.voice_index, chorus.solo_mode);
            TimedEvent::new(
                n.onset,
                n.duration,
                NoteEvent::new(n.pitch, n.velocity)
                    .with_voice(n.voice_index)
                    .with_channel(midi_ch),
            )
        })
        .collect();
    let tl = Timeline::from_events(evs);

    let cfg = AuditionConfig {
        bpm,
        swing_ratio: chorus.swing_ratio,
        strum_ms: if style == CompingStyle::BoomBapChops { 8.0 } else { 14.0 },
        melody_boost_db: 2.8,
        sample_rate: 32_000,
        patch,
        solo_patch,
        voice_patches,
        voice_pans,
        tail_seconds: 0.72,
        swing_drums: drums_enabled,
        drum_groove: groove,
        min_total_beats: Some(chorus.total_beats),
        upright_bass_voice0: true,
        room_ambience: true,
        ..Default::default()
    };

    // Opt-in local SoundFont2 (`.sf2`) rendering when loaded; zero-asset DSP stays the instant default!
    let sf2_buf = JAM_SOUNDFONT.with(|sf| {
        sf.borrow()
            .as_ref()
            .and_then(|(bytes, prog)| render_timeline_sf2(&tl, bytes, &cfg, *prog).ok())
    });
    let used_sf2 = sf2_buf.is_some();
    let buf = sf2_buf.unwrap_or_else(|| render_timeline(&tl, &cfg, &EqualTemperament::default()));
    let _ = used_sf2;
    let musical_duration_sec = chorus.total_beats * spb;

    let midi_bytes = encode_midi_bytes(
        &tl,
        &MidiOptions {
            bpm,
            swing_ratio: chorus.swing_ratio,
            ..Default::default()
        },
    )
    .unwrap_or_default();

    let live_midi_flat = build_live_midi_events(&chorus, bpm, chorus.swing_ratio, drums_enabled);
    let midi_events_arr = js_sys::Float64Array::from(live_midi_flat.as_slice());

    let cues: Vec<JamCueJs> = chorus
        .cues
        .into_iter()
        .map(|c| JamCueJs {
            start_sec: c.start_beat * spb,
            end_sec: c.end_beat * spb,
            start_beat: c.start_beat,
            end_beat: c.end_beat,
            bar_index: c.bar_index,
            section_label: c.section_label,
            period_arc: c.period_arc,
            comp_activity: c.comp_activity,
            extension_tag: c.extension_tag,
            throughline_preview: c.throughline_preview,
            chord_symbol: c.chord_symbol,
            scale_name: c.scale_name,
            role_label: c.role_label,
            solo_device: c.solo_device,
            solo_detail: c.solo_detail,
            lh_pitches: c.lh_pitches,
            rh_pitches: c.rh_pitches,
            solo_pitches: c.solo_pitches,
            counter_pitches: c.counter_pitches,
            pad_index: c.pad_index,
        })
        .collect();

    let pads: Vec<SamplerPadJs> = chorus
        .sampler_pads
        .into_iter()
        .map(|p| SamplerPadJs {
            pad_index: p.pad_index,
            chord_symbol: p.chord_symbol,
            scale_name: p.scale_name,
            label: p.label,
            duration_beats: p.duration_beats,
        })
        .collect();

    let obj = js_sys::Object::new();
    let pcm_arr = js_sys::Float32Array::from(buf.samples.as_slice());
    let midi_arr = js_sys::Uint8Array::from(midi_bytes.as_slice());
    let set = |k: &str, v: JsValue| -> Result<(), JsValue> {
        js_sys::Reflect::set(&obj, &JsValue::from_str(k), &v).map(|_| ())
    };

    set("pcm", pcm_arr.into())?;
    set("midiBytes", midi_arr.into())?;
    set("midiEvents", midi_events_arr.into())?;
    set("sampleRate", JsValue::from_f64(buf.sample_rate as f64))?;
    set("musicalDurationSec", JsValue::from_f64(musical_duration_sec))?;
    set("bufferDurationSec", JsValue::from_f64(buf.duration_seconds()))?;
    set("songSlug", JsValue::from_str(&chorus.song_slug))?;
    set("songTitle", JsValue::from_str(&chorus.song_title))?;
    set("keyLabel", JsValue::from_str(&chorus.key_label))?;
    set("compStyleLabel", JsValue::from_str(style.label()))?;
    set("soloModeLabel", JsValue::from_str(mode.label()))?;
    set("soloInstrumentLabel", JsValue::from_str(&solo_inst_label))?;
    set("soloTasteLabel", JsValue::from_str(chorus.solo_taste.label()))?;
    set("frontlineModeLabel", JsValue::from_str(chorus.frontline_mode.label()))?;
    set("ensembleTag", JsValue::from_str(&chorus.ensemble_tag))?;
    set("motifName", JsValue::from_str(&chorus.motif_name))?;
    set(
        "tasteCritique",
        serde_wasm_bindgen::to_value(&chorus.taste_critique).map_err(to_js_err)?,
    )?;
    set("grooveName", JsValue::from_str(&chorus.groove_name))?;
    set("bpm", JsValue::from_f64(bpm))?;
    set("swingRatio", JsValue::from_f64(chorus.swing_ratio))?;
    set("totalBeats", JsValue::from_f64(chorus.total_beats))?;
    set("totalBars", JsValue::from_f64(chorus.total_bars as f64))?;
    set("chorusIndex", JsValue::from_f64(chorus.chorus_index as f64))?;
    set("chorusArcLabel", JsValue::from_str(&chorus.chorus_arc_label))?;
    set(
        "extensionTechniques",
        serde_wasm_bindgen::to_value(&chorus.extension_techniques).map_err(to_js_err)?,
    )?;
    set("seed", JsValue::from_f64(chorus.seed as f64))?;
    set("cues", serde_wasm_bindgen::to_value(&cues).map_err(to_js_err)?)?;
    set(
        "progressionBars",
        serde_wasm_bindgen::to_value(&chorus.progression_bars).map_err(to_js_err)?,
    )?;
    set("pads", serde_wasm_bindgen::to_value(&pads).map_err(to_js_err)?)?;
    set(
        "padSequence",
        serde_wasm_bindgen::to_value(&chorus.pad_sequence).map_err(to_js_err)?,
    )?;
    Ok(obj.into())
}

/// Instantly render a single MPC Sampler Pad (0..7) so users can tap-audition live chops!
#[wasm_bindgen(js_name = "renderSamplerPad")]
#[allow(clippy::too_many_arguments)]
pub fn render_sampler_pad_js(
    song_slug: &str,
    comp_style: &str,
    seed: u32,
    transpose_semitones: i8,
    pad_index: u8,
    tempo_scale: f64,
    patch_mode: &str,
    drums_enabled: bool,
) -> Result<JsValue, JsValue> {
    let style = CompingStyle::from_str_loose(comp_style);
    let req = JamRequest {
        song_slug: song_slug.into(),
        comp_style: style,
        solo_mode: SoloMode::SamplerChop,
        solo_stretch: SoloStretch::AutoBuild,
        solo_taste: TasteProfile::Storyteller,
        frontline_mode: FrontlineMode::SingleSoloist,
        chorus_index: 1,
        seed: seed as u64,
        transpose_semitones: transpose_semitones.clamp(-6, 6),
        bpm_override: None,
        swing_override: current_jam_swing_override(),
        bass_enabled: true,
        comp_enabled: true,
        solo_enabled: true,
        custom_chart: active_custom_chart_for(song_slug),
        minor_sixth_dim_flavor: current_jam_minor_flavor(),
        piano_master_style: current_jam_piano_master(),
        bass_feel: current_jam_bass_feel(),
    };
    let chorus = generate_jam_chorus(&req).map_err(to_js_err)?;
    let pad = chorus
        .sampler_pads
        .get((pad_index as usize) % chorus.sampler_pads.len().max(1))
        .ok_or_else(|| JsValue::from_str("invalid pad index"))?;

    let bpm = (chorus.bpm * tempo_scale.clamp(0.55, 1.50)).clamp(60.0, 240.0);
    let patch = resolve_patch(patch_mode, style, SoloMode::SamplerChop);
    let evs: Vec<TimedEvent<NoteEvent>> = pad
        .notes
        .iter()
        .map(|n| {
            TimedEvent::new(
                n.onset,
                n.duration,
                NoteEvent::new(n.pitch, n.velocity).with_voice(n.voice_index),
            )
        })
        .collect();
    let tl = Timeline::from_events(evs);
    let cfg = AuditionConfig {
        bpm,
        swing_ratio: 0.60,
        strum_ms: 8.0,
        melody_boost_db: 2.8,
        sample_rate: 32_000,
        patch,
        tail_seconds: 0.45,
        swing_drums: drums_enabled,
        drum_groove: DrumGroove::BoomBap,
        min_total_beats: Some(pad.duration_beats),
        upright_bass_voice0: true,
        room_ambience: true,
        ..Default::default()
    };
    let buf = render_timeline(&tl, &cfg, &EqualTemperament::default());

    let lh: Vec<String> = pad
        .notes
        .iter()
        .filter(|n| n.voice_index == 0)
        .map(|n| n.pitch.to_string())
        .take(2)
        .collect();
    let rh: Vec<String> = pad
        .notes
        .iter()
        .filter(|n| (1..=4).contains(&n.voice_index))
        .map(|n| n.pitch.to_string())
        .take(5)
        .collect();
    let solo: Vec<String> = pad
        .notes
        .iter()
        .filter(|n| n.voice_index == 5)
        .map(|n| n.pitch.to_string())
        .take(4)
        .collect();

    let obj = js_sys::Object::new();
    let pcm_arr = js_sys::Float32Array::from(buf.samples.as_slice());
    let set = |k: &str, v: JsValue| -> Result<(), JsValue> {
        js_sys::Reflect::set(&obj, &JsValue::from_str(k), &v).map(|_| ())
    };
    set("pcm", pcm_arr.into())?;
    set("sampleRate", JsValue::from_f64(buf.sample_rate as f64))?;
    set("chordSymbol", JsValue::from_str(&pad.chord_symbol))?;
    set("scaleName", JsValue::from_str(&pad.scale_name))?;
    set("label", JsValue::from_str(&pad.label))?;
    set("lhPitches", serde_wasm_bindgen::to_value(&lh).map_err(to_js_err)?)?;
    set("rhPitches", serde_wasm_bindgen::to_value(&rh).map_err(to_js_err)?)?;
    set("soloPitches", serde_wasm_bindgen::to_value(&solo).map_err(to_js_err)?)?;
    Ok(obj.into())
}

/// Ultra-fast (<2 ms) metadata-only preview of a chorus (lead sheet, 8 sampler pads, pad sequence, BPM/key)
/// without rendering PCM—used for instant UI responsiveness while idle or browsing stations.
#[wasm_bindgen(js_name = "previewJamChorus")]
#[allow(clippy::too_many_arguments)]
pub fn preview_jam_chorus_js(
    song_slug: &str,
    comp_style: &str,
    solo_mode: &str,
    chorus_index: u32,
    seed: u32,
    transpose_semitones: i8,
    tempo_scale: f64,
) -> Result<JsValue, JsValue> {
    let style = CompingStyle::from_str_loose(comp_style);
    let mode = SoloMode::from_str_loose(solo_mode);
    let frontline = current_jam_frontline();
    let req = JamRequest {
        song_slug: song_slug.into(),
        comp_style: style,
        solo_mode: mode,
        solo_stretch: current_jam_solo_stretch(),
        solo_taste: current_jam_solo_taste(),
        frontline_mode: frontline,
        chorus_index: chorus_index.max(1),
        seed: seed as u64,
        transpose_semitones: transpose_semitones.clamp(-6, 6),
        bpm_override: None,
        swing_override: current_jam_swing_override(),
        bass_enabled: true,
        comp_enabled: true,
        solo_enabled: true,
        custom_chart: active_custom_chart_for(song_slug),
        minor_sixth_dim_flavor: current_jam_minor_flavor(),
        piano_master_style: current_jam_piano_master(),
        bass_feel: current_jam_bass_feel(),
    };
    let chorus = generate_jam_chorus(&req).map_err(to_js_err)?;
    let (solo_patch, solo_inst_base) = resolve_solo_patch(style, mode, chorus.chorus_index);
    let (_, _, pair_label) = resolve_frontline_stage(solo_patch, frontline);
    let solo_inst_label = if !pair_label.is_empty() && mode != SoloMode::CompOnly && mode != SoloMode::SamplerChop {
        pair_label
    } else {
        solo_inst_base.to_string()
    };
    let bpm = (chorus.bpm * tempo_scale.clamp(0.55, 1.50)).clamp(55.0, 270.0);
    let pads: Vec<SamplerPadJs> = chorus
        .sampler_pads
        .into_iter()
        .map(|p| SamplerPadJs {
            pad_index: p.pad_index,
            chord_symbol: p.chord_symbol,
            scale_name: p.scale_name,
            label: p.label,
            duration_beats: p.duration_beats,
        })
        .collect();

    let obj = js_sys::Object::new();
    let set = |k: &str, v: JsValue| -> Result<(), JsValue> {
        js_sys::Reflect::set(&obj, &JsValue::from_str(k), &v).map(|_| ())
    };
    set("songSlug", JsValue::from_str(&chorus.song_slug))?;
    set("songTitle", JsValue::from_str(&chorus.song_title))?;
    set("keyLabel", JsValue::from_str(&chorus.key_label))?;
    set("compStyleLabel", JsValue::from_str(style.label()))?;
    set("soloModeLabel", JsValue::from_str(mode.label()))?;
    set("soloInstrumentLabel", JsValue::from_str(&solo_inst_label))?;
    set("soloTasteLabel", JsValue::from_str(chorus.solo_taste.label()))?;
    set("frontlineModeLabel", JsValue::from_str(chorus.frontline_mode.label()))?;
    set("ensembleTag", JsValue::from_str(&chorus.ensemble_tag))?;
    set("motifName", JsValue::from_str(&chorus.motif_name))?;
    set(
        "tasteCritique",
        serde_wasm_bindgen::to_value(&chorus.taste_critique).map_err(to_js_err)?,
    )?;
    set("grooveName", JsValue::from_str(&chorus.groove_name))?;
    set("bpm", JsValue::from_f64(bpm))?;
    set("swingRatio", JsValue::from_f64(chorus.swing_ratio))?;
    set("totalBeats", JsValue::from_f64(chorus.total_beats))?;
    set("totalBars", JsValue::from_f64(chorus.total_bars as f64))?;
    set("chorusIndex", JsValue::from_f64(chorus.chorus_index as f64))?;
    set("chorusArcLabel", JsValue::from_str(&chorus.chorus_arc_label))?;
    set(
        "extensionTechniques",
        serde_wasm_bindgen::to_value(&chorus.extension_techniques).map_err(to_js_err)?,
    )?;
    set("seed", JsValue::from_f64(chorus.seed as f64))?;
    set(
        "progressionBars",
        serde_wasm_bindgen::to_value(&chorus.progression_bars).map_err(to_js_err)?,
    )?;
    set("pads", serde_wasm_bindgen::to_value(&pads).map_err(to_js_err)?)?;
    set(
        "padSequence",
        serde_wasm_bindgen::to_value(&chorus.pad_sequence).map_err(to_js_err)?,
    )?;
    Ok(obj.into())
}

// ============================================================================
// Barry Harris "Theory of Theories" Rosetta Stone WASM Endpoints
// ============================================================================

/// Complete Barry Harris Unified Theory Rosetta Stone bundle for any root/key:
/// 14 Berklee Modes, 7 Classical Chromatic Chords, Dual Genesis (`A0..A3` + `D_a ∪ D_b`),
/// 4 Essential Arpeggios (`Dominant`, `Major`, `Minor`), and 8-Step Pretty Chords Waterfall!
#[wasm_bindgen(js_name = "rosettaBundle")]
pub fn rosetta_bundle_js(tonic: &str) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;

    #[derive(serde::Serialize)]
    struct AugSummary {
        id: String,
        label: String,
        whole_tone: String,
        pcs: [u8; 3],
        majors: Vec<String>,
        minors: Vec<String>,
    }

    let augmented_parents: Vec<AugSummary> = AugmentedParent::ALL
        .into_iter()
        .map(|ap| AugSummary {
            id: format!("{ap:?}"),
            label: ap.label(),
            whole_tone: format!("{:?}", ap.whole_tone_parent()),
            pcs: ap.pcs(),
            majors: augmented_three_majors(ap, 4)
                .into_iter()
                .map(|c| c.symbol)
                .collect(),
            minors: augmented_three_minors(ap, 4)
                .into_iter()
                .map(|c| c.symbol)
                .collect(),
        })
        .collect();

    let double_diminished = vec![
        double_diminished_scale(DiminishedParent::D0, DiminishedParent::D1),
        double_diminished_scale(DiminishedParent::D1, DiminishedParent::D2),
        double_diminished_scale(DiminishedParent::D0, DiminishedParent::D2),
    ];

    #[derive(serde::Serialize)]
    struct ModalRow {
        id: String,
        textbook_mode: String,
        example_chord: String,
        barry_formula: String,
        barry_scale_name: String,
        lh: Vec<String>,
        rh: Vec<String>,
        scale_pitches: Vec<String>,
        insight: String,
    }
    let modal_catalog: Vec<ModalRow> = modal_rosetta_catalog(spc)
        .into_iter()
        .map(|m| ModalRow {
            id: m.id,
            textbook_mode: m.textbook_mode,
            example_chord: m.example_chord,
            barry_formula: m.barry_formula,
            barry_scale_name: m.barry_scale_name,
            lh: m.demo_lh.iter().map(|p| p.to_string()).collect(),
            rh: m.demo_rh.iter().map(|p| p.to_string()).collect(),
            scale_pitches: m.demo_scale_pitches.iter().map(|p| p.to_string()).collect(),
            insight: m.insight,
        })
        .collect();

    #[derive(serde::Serialize)]
    struct ClassicalRow {
        id: String,
        classical_name: String,
        composer_reference: String,
        key_label: String,
        barry_derivation: String,
        parent_dim: String,
        step_labels: Vec<String>,
        insight: String,
    }
    let classical_catalog: Vec<ClassicalRow> = classical_rosetta_catalog(spc)
        .into_iter()
        .map(|c| ClassicalRow {
            id: c.id,
            classical_name: c.classical_name,
            composer_reference: c.composer_reference,
            key_label: c.key_label,
            barry_derivation: c.barry_derivation,
            parent_dim: c.parent_dim.to_string(),
            step_labels: c.cadence_steps.iter().map(|(l, _, _)| l.clone()).collect(),
            insight: c.insight,
        })
        .collect();

    #[derive(serde::Serialize)]
    struct ArpRow {
        degree: u8,
        degree_label: String,
        chord_symbol: String,
        role_insight: String,
        up: Vec<String>,
        down: Vec<String>,
    }
    let map_arps = |fam: &str| -> Vec<ArpRow> {
        essential_scale_arpeggios(spc, fam)
            .into_iter()
            .map(|a| ArpRow {
                degree: a.degree,
                degree_label: a.degree_label,
                chord_symbol: a.chord_symbol,
                role_insight: a.role_insight,
                up: a.chord_up_pitches.iter().map(|p| p.to_string()).collect(),
                down: a.scale_down_pitches.iter().map(|p| p.to_string()).collect(),
            })
            .collect()
    };

    #[derive(serde::Serialize)]
    struct PrettyRow {
        step_index: usize,
        label: String,
        barry_move: String,
        moved_voices_hint: String,
        lh: Vec<String>,
        rh: Vec<String>,
    }
    let pretty_chords: Vec<PrettyRow> = pretty_chord_waterfall(spc)
        .into_iter()
        .map(|s| PrettyRow {
            step_index: s.step_index,
            label: s.label,
            barry_move: s.barry_move,
            moved_voices_hint: s.moved_voices_hint,
            lh: s.lh_pitches.iter().map(|p| p.to_string()).collect(),
            rh: s.rh_pitches.iter().map(|p| p.to_string()).collect(),
        })
        .collect();

    #[derive(serde::Serialize)]
    struct Bundle {
        tonic: String,
        modal_catalog: Vec<ModalRow>,
        classical_catalog: Vec<ClassicalRow>,
        augmented_parents: Vec<AugSummary>,
        double_diminished: Vec<barry_core::DoubleDiminishedScale>,
        arpeggios_dominant: Vec<ArpRow>,
        arpeggios_major: Vec<ArpRow>,
        arpeggios_minor: Vec<ArpRow>,
        pretty_chords: Vec<PrettyRow>,
    }

    serde_wasm_bindgen::to_value(&Bundle {
        tonic: spc.to_string(),
        modal_catalog,
        classical_catalog,
        augmented_parents,
        double_diminished,
        arpeggios_dominant: map_arps("dominant"),
        arpeggios_major: map_arps("major"),
        arpeggios_minor: map_arps("minor"),
        pretty_chords,
    })
    .map_err(to_js_err)
}

/// Audition any of the 14 Berklee → Barry Harris Modal Rosetta entries (warm voicing + scale sweep!).
#[wasm_bindgen(js_name = "renderModalRosetta")]
pub fn render_modal_rosetta_js(tonic: &str, mode_id: &str, piano: bool) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let entry = modal_rosetta_catalog(spc)
        .into_iter()
        .find(|m| m.id == mode_id)
        .ok_or_else(|| JsValue::from_str("unknown modal rosetta id"))?;

    let bpm = 104.0;
    let spb = 60.0 / bpm;
    let mut evs = Vec::new();
    let mut cues = Vec::new();

    // 1. Warm Barry voicing cushion (Beats 0..3)
    for (i, &p) in entry.demo_lh.iter().enumerate() {
        evs.push(TimedEvent::new(Rational::ZERO, Rational::from_int(3), NoteEvent::new(p, 82).with_voice(i)));
    }
    for (i, &p) in entry.demo_rh.iter().enumerate() {
        evs.push(TimedEvent::new(Rational::ZERO, Rational::from_int(3), NoteEvent::new(p, 90).with_voice(2 + i)));
    }
    cues.push(StoryCue {
        start_sec: 0.0,
        end_sec: 3.0 * spb,
        title: format!("{} ({}) = {}", entry.textbook_mode, entry.example_chord, entry.barry_scale_name),
        caption: format!("{} — {}", entry.barry_formula, entry.insight),
        lh_pitches: entry.demo_lh.iter().map(|p| p.to_string()).collect(),
        rh_pitches: entry.demo_rh.iter().map(|p| p.to_string()).collect(),
        accent_pitches: Vec::new(),
        badge: "Barry Voicing".into(),
    });

    // 2. Singing ascending scale sweep over soft LH root pad!
    let r1_2 = Rational::new(1, 2).unwrap();
    let total_scale_beats = entry.demo_scale_pitches.len() as i64;
    for (i, &p) in entry.demo_lh.iter().enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int(3),
            Rational::from_int((total_scale_beats / 2).max(4)),
            NoteEvent::new(p, 72).with_voice(i),
        ));
    }
    for (idx, &p) in entry.demo_scale_pitches.iter().enumerate() {
        let on = Rational::from_int(3) + Rational::from_int(idx as i64) * r1_2;
        evs.push(TimedEvent::new(on, r1_2, NoteEvent::new(p, 98).with_voice(5)));
        cues.push(StoryCue {
            start_sec: on.to_f64() * spb,
            end_sec: (on.to_f64() + 0.55) * spb,
            title: format!("{} · Scale Note {}", entry.barry_scale_name, p),
            caption: entry.insight.clone(),
            lh_pitches: entry.demo_lh.iter().map(|x| x.to_string()).collect(),
            rh_pitches: entry.demo_rh.iter().map(|x| x.to_string()).collect(),
            accent_pitches: vec![p.to_string()],
            badge: entry.textbook_mode.clone(),
        });
    }

    build_story_response_ex(evs, cues, bpm, 0.56, 12.0, piano, false, false)
}

/// Audition any of the 7 Classical Chromatic Harmony → Barry Harris Cadences (`Fr+6`, `Ger+6`, `It+6`, `Neapolitan`, `ct°7`, `iv6`, `Bach`)!
#[wasm_bindgen(js_name = "renderClassicalRosetta")]
pub fn render_classical_rosetta_js(tonic: &str, entry_id: &str, piano: bool) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let entry = classical_rosetta_catalog(spc)
        .into_iter()
        .find(|c| c.id == entry_id)
        .ok_or_else(|| JsValue::from_str("unknown classical rosetta id"))?;

    let bpm = 74.0;
    let spb = 60.0 / bpm;
    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let mut beat = 0_i64;

    for (idx, (lbl, lh, rh)) in entry.cadence_steps.iter().enumerate() {
        let dur_b = if idx + 1 == entry.cadence_steps.len() { 4 } else { 3 };
        let on = Rational::from_int(beat);
        let dur = Rational::from_int(dur_b);
        for (i, &p) in lh.iter().enumerate() {
            evs.push(TimedEvent::new(on, dur, NoteEvent::new(p, 84).with_voice(i)));
        }
        for (i, &p) in rh.iter().enumerate() {
            evs.push(TimedEvent::new(on, dur, NoteEvent::new(p, 94).with_voice(2 + i)));
        }
        cues.push(StoryCue {
            start_sec: beat as f64 * spb,
            end_sec: (beat + dur_b) as f64 * spb,
            title: format!("{} — {}", entry.classical_name, lbl),
            caption: format!("{} ({}) | {}", entry.barry_derivation, entry.composer_reference, entry.insight),
            lh_pitches: lh.iter().map(|p| p.to_string()).collect(),
            rh_pitches: rh.iter().map(|p| p.to_string()).collect(),
            accent_pitches: if idx == 1 { rh.iter().map(|p| p.to_string()).collect() } else { Vec::new() },
            badge: entry.parent_dim.to_string(),
        });
        beat += dur_b;
    }

    build_story_response_ex(evs, cues, bpm, 0.50, 14.0, piano, false, false)
}

/// Audition Barry Harris's 8-step "Pretty Chords" Chopin/Bill Evans Cross-Parent Pedal Waterfall!
#[wasm_bindgen(js_name = "renderPrettyChords")]
pub fn render_pretty_chords_js(tonic: &str, piano: bool) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let steps = pretty_chord_waterfall(spc);
    let bpm = 72.0;
    let spb = 60.0 / bpm;
    let mut evs = Vec::new();
    let mut cues = Vec::new();
    let mut beat = 0_i64;

    for (idx, s) in steps.iter().enumerate() {
        let dur_b = if idx + 1 == steps.len() { 4 } else { 3 };
        let on = Rational::from_int(beat);
        let dur = Rational::from_int(dur_b);
        for (i, &p) in s.lh_pitches.iter().enumerate() {
            evs.push(TimedEvent::new(on, dur, NoteEvent::new(p, 78).with_voice(i)));
        }
        for (i, &p) in s.rh_pitches.iter().enumerate() {
            evs.push(TimedEvent::new(on, dur, NoteEvent::new(p, 92).with_voice(2 + i)));
        }
        cues.push(StoryCue {
            start_sec: beat as f64 * spb,
            end_sec: (beat + dur_b) as f64 * spb,
            title: s.label.clone(),
            caption: format!("{} — {}", s.barry_move, s.moved_voices_hint),
            lh_pitches: s.lh_pitches.iter().map(|p| p.to_string()).collect(),
            rh_pitches: s.rh_pitches.iter().map(|p| p.to_string()).collect(),
            accent_pitches: Vec::new(),
            badge: format!("Step {}/8", idx + 1),
        });
        beat += dur_b;
    }

    build_story_response_ex(evs, cues, bpm, 0.50, 16.0, piano, false, false)
}

/// Audition any of Barry Harris's 4 Essential Arpeggios (`Chord Up, Scale Down` on degree `1, 3, 5, 7`)!
#[wasm_bindgen(js_name = "renderEssentialArpeggio")]
pub fn render_essential_arpeggio_js(
    tonic: &str,
    family: &str,
    degree: u8,
    piano: bool,
) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let arps = essential_scale_arpeggios(spc, family);
    let arp = arps
        .into_iter()
        .find(|a| a.degree == degree)
        .ok_or_else(|| JsValue::from_str("degree must be 1, 3, 5, or 7"))?;

    let bpm = 128.0;
    let spb = 60.0 / bpm;
    let r1_2 = Rational::new(1, 2).unwrap();
    let mut evs = Vec::new();
    let mut cues = Vec::new();

    // Soft LH tonic root-5th shell sustaining underneath
    let lh_root = spc.in_octave(3);
    let lh_fifth = Pitch::from_midi((lh_root.midi().unwrap_or(48) + 7).min(96), amadeus_core::SpellingPreference::Flat)
        .unwrap_or(lh_root);
    evs.push(TimedEvent::new(Rational::ZERO, Rational::from_int(6), NoteEvent::new(lh_root, 72).with_voice(0)));
    evs.push(TimedEvent::new(Rational::ZERO, Rational::from_int(6), NoteEvent::new(lh_fifth, 66).with_voice(1)));

    let all_mel: Vec<(Pitch, &str)> = arp
        .chord_up_pitches
        .iter()
        .map(|&p| (p, "Chord Up"))
        .chain(arp.scale_down_pitches.iter().map(|&p| (p, "Scale Down")))
        .collect();

    for (i, (p, phase)) in all_mel.iter().enumerate() {
        let on = Rational::from_int(i as i64) * r1_2;
        let dur = if i + 1 == all_mel.len() { Rational::from_int(2) } else { r1_2 };
        let vel = if i % 2 == 1 { 104 } else { 94 };
        evs.push(TimedEvent::new(on, dur, NoteEvent::new(*p, vel).with_voice(5)));
        cues.push(StoryCue {
            start_sec: on.to_f64() * spb,
            end_sec: (on + dur).to_f64() * spb,
            title: format!("{} ({}) · {}", arp.degree_label, arp.chord_symbol, phase),
            caption: arp.role_insight.clone(),
            lh_pitches: vec![lh_root.to_string(), lh_fifth.to_string()],
            rh_pitches: arp.chord_up_pitches.iter().map(|x| x.to_string()).collect(),
            accent_pitches: vec![p.to_string()],
            badge: (*phase).into(),
        });
    }

    build_story_response_with_solo(evs, cues, bpm, 0.62, 8.0, piano, Some(SynthPatch::TenorSax), true, true)
}

/// Audition Barry's "Rhythm Before Notes" 4-Way Meter Lab WITH live swing drums & walking bass!
#[wasm_bindgen(js_name = "renderRhythmLab")]
pub fn render_rhythm_lab_js(
    tonic: &str,
    kind: &str,
    mode: &str,
    bpm: f64,
    piano: bool,
) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd_kind = parse_kind(kind)?;
    let rmode = RhythmLabMode::from_str_loose(mode);
    let tl = rhythm_before_notes_demo(spc, sd_kind, rmode);
    let eff_bpm = bpm.clamp(70.0, 210.0);
    let spb = 60.0 / eff_bpm;

    let mut evs = Vec::new();
    let mut cues = Vec::new();

    // 2-bar walking upright bass so the listener FEELS every metric shift against Beat 1–2–3–4!
    let base_m = 36 + spc.chroma() as i32;
    let walk = [base_m, base_m + 2, base_m + 4, base_m + 5, base_m + 7, base_m + 9, base_m + 7, base_m + 11];
    for (bi, &m) in walk.iter().enumerate() {
        let p = Pitch::from_midi(m as u8, amadeus_core::SpellingPreference::Flat).unwrap_or_else(|_| spc.in_octave(2));
        evs.push(TimedEvent::new(
            Rational::from_int(bi as i64),
            Rational::new(95, 100).unwrap(),
            NoteEvent::new(p, 92).with_voice(0),
        ));
    }

    for ev in tl.events() {
        let (p, vel) = ev.value;
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, vel).with_voice(5)));
        cues.push(StoryCue {
            start_sec: ev.onset.to_f64() * spb,
            end_sec: ev.end().to_f64() * spb,
            title: format!("{} · Note {}", rmode.label(), p),
            caption: format!("Exact same {spc} {} notes — completely transformed by metric placement against walking bass & ride!", sd_kind.name()),
            lh_pitches: vec![spc.in_octave(2).to_string()],
            rh_pitches: Vec::new(),
            accent_pitches: vec![p.to_string()],
            badge: if vel >= 104 { "ACCENT!".into() } else { "Flow".into() },
        });
    }

    build_story_response_with_solo(evs, cues, eff_bpm, 0.62, 6.0, piano, Some(SynthPatch::TenorSax), true, true)
}

// ============================================================================
// Dual-Lens Comparative Engine (`amadeus` vs `barry`) + MIDI / MusicXML X-Ray
// ============================================================================

/// Return all 6 curated cross-genre benchmark pieces (Giant Steps, Chopin Em, Bach Chorale, ATTYA, 'Round Midnight, Gospel).
#[wasm_bindgen(js_name = "dualLensBenchmarks")]
pub fn dual_lens_benchmarks_js() -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(&builtin_dual_lens_benchmarks()).map_err(to_js_err)
}

/// Compare ANY custom chord chart through BOTH `amadeus` and `barry` simultaneously.
#[wasm_bindgen(js_name = "compareChartDualLens")]
pub fn compare_chart_dual_lens_js(chart_text: &str) -> Result<JsValue, JsValue> {
    let report = compare_chart_dual_lens(chart_text).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&report).map_err(to_js_err)
}

/// Render warm voice-led stereo piano audio + per-bar timings for a Dual-Lens chord chart!
#[wasm_bindgen(js_name = "renderDualLensChartAudio")]
pub fn render_dual_lens_chart_audio_js(
    chart_text: &str,
    bpm_override: Option<f64>,
    piano: bool,
) -> Result<JsValue, JsValue> {
    let parsed = parse_custom_chart(chart_text).map_err(to_js_err)?;
    let report = compare_chart_dual_lens(chart_text).map_err(to_js_err)?;
    let bpm = bpm_override.unwrap_or(parsed.default_bpm).clamp(52.0, 240.0);
    let spb = 60.0 / bpm;

    let chords: Vec<Chord> = parsed.progression.events().iter().map(|e| e.value.clone()).collect();
    let vl_cfg = amadeus_core::VoiceLeadConfig::default();
    let voiced = amadeus_core::voice_lead_progression(&chords, &vl_cfg).ok();

    let mut evs: Vec<TimedEvent<NoteEvent>> = Vec::new();
    for (idx, ev) in parsed.progression.events().iter().enumerate() {
        // Warm LH root bass anchor
        let bass_p = ev.value.root.in_octave(2);
        evs.push(TimedEvent::new(
            ev.onset,
            ev.duration,
            NoteEvent::new(bass_p, 82).with_voice(0),
        ));
        let rh_pitches: Vec<Pitch> = voiced
            .as_ref()
            .and_then(|vp| vp.voicings.get(idx))
            .map(|v| v.pitches().to_vec())
            .unwrap_or_else(|| ev.value.default_voicing(3));
        for (vi, &p) in rh_pitches.iter().enumerate() {
            evs.push(TimedEvent::new(
                ev.onset,
                ev.duration,
                NoteEvent::new(p, 88).with_voice(1 + vi),
            ));
        }
    }

    let tl = Timeline::from_events(evs);
    let cfg = AuditionConfig {
        bpm,
        swing_ratio: 0.50,
        strum_ms: 14.0,
        sample_rate: 32_000,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        tail_seconds: 0.9,
        room_ambience: true,
        upright_bass_voice0: false,
        ..Default::default()
    };
    let buf = render_timeline(&tl, &cfg, &EqualTemperament::default());

    let obj = js_sys::Object::new();
    let set = |k: &str, v: JsValue| -> Result<(), JsValue> {
        js_sys::Reflect::set(&obj, &JsValue::from_str(k), &v).map(|_| ())
    };
    set("pcm", js_sys::Float32Array::from(buf.samples.as_slice()).into())?;
    set("sampleRate", JsValue::from_f64(buf.sample_rate as f64))?;
    set("bpm", JsValue::from_f64(bpm))?;
    set("durationSec", JsValue::from_f64(parsed.total_beats * spb))?;
    set("report", serde_wasm_bindgen::to_value(&report).map_err(to_js_err)?)?;
    Ok(obj.into())
}

/// Drop ANY Standard MIDI File (`.mid`) bytes → decode, segment chords, run BOTH `amadeus` & `barry` lenses,
/// AND render instant stereo audio of the actual MIDI file!
#[wasm_bindgen(js_name = "compareMidiDualLens")]
pub fn compare_midi_dual_lens_js(
    midi_bytes: &[u8],
    title: &str,
    window_beats: Option<u32>,
    piano: bool,
) -> Result<JsValue, JsValue> {
    let (bpm, note_tl) = decode_midi_pitched(midi_bytes).map_err(to_js_err)?;
    let pitch_tl = note_tl.map_values(|n| n.pitch);
    let win = Rational::from_int(window_beats.unwrap_or(2).clamp(1, 8) as i64);
    let report = compare_notes_dual_lens(title, "MIDI File (.mid)", &pitch_tl, win, None);

    // Cap playback render to 64 bars (256 beats) so giant symphonic MIDIs stay snappy in the browser
    let clamped_evs: Vec<TimedEvent<NoteEvent>> = note_tl
        .events()
        .iter()
        .filter(|e| e.onset.to_f64() < 256.0)
        .cloned()
        .collect();
    let render_tl = Timeline::from_events(clamped_evs);
    let eff_bpm = bpm.clamp(45.0, 240.0);
    let cfg = AuditionConfig {
        bpm: eff_bpm,
        swing_ratio: 0.50,
        strum_ms: 0.0,
        sample_rate: 32_000,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        tail_seconds: 0.8,
        room_ambience: true,
        ..Default::default()
    };
    let buf = render_timeline(&render_tl, &cfg, &EqualTemperament::default());
    let spb = 60.0 / eff_bpm;

    let obj = js_sys::Object::new();
    let set = |k: &str, v: JsValue| -> Result<(), JsValue> {
        js_sys::Reflect::set(&obj, &JsValue::from_str(k), &v).map(|_| ())
    };
    set("pcm", js_sys::Float32Array::from(buf.samples.as_slice()).into())?;
    set("sampleRate", JsValue::from_f64(buf.sample_rate as f64))?;
    set("bpm", JsValue::from_f64(eff_bpm))?;
    set("durationSec", JsValue::from_f64(render_tl.total_duration().to_f64() * spb))?;
    set("noteCount", JsValue::from_f64(note_tl.len() as f64))?;
    set("report", serde_wasm_bindgen::to_value(&report).map_err(to_js_err)?)?;
    Ok(obj.into())
}

/// Drop ANY MusicXML (`.musicxml`/`.xml`) text → decode with exact enharmonics, segment chords,
/// run BOTH `amadeus` & `barry` lenses, AND render instant stereo audio!
#[wasm_bindgen(js_name = "compareMusicXmlDualLens")]
pub fn compare_musicxml_dual_lens_js(
    xml_text: &str,
    window_beats: Option<u32>,
    piano: bool,
) -> Result<JsValue, JsValue> {
    let decoded = decode_musicxml(xml_text).map_err(to_js_err)?;
    let pitch_tl = decoded.timeline.map_values(|n| n.pitch);
    let win = Rational::from_int(window_beats.unwrap_or(2).clamp(1, 8) as i64);
    let report = compare_notes_dual_lens(&decoded.title, "MusicXML Score", &pitch_tl, win, None);

    let clamped_evs: Vec<TimedEvent<NoteEvent>> = decoded
        .timeline
        .events()
        .iter()
        .filter(|e| e.onset.to_f64() < 256.0)
        .cloned()
        .collect();
    let render_tl = Timeline::from_events(clamped_evs);
    let eff_bpm = decoded.bpm.clamp(45.0, 240.0);
    let cfg = AuditionConfig {
        bpm: eff_bpm,
        swing_ratio: 0.50,
        strum_ms: 0.0,
        sample_rate: 32_000,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        tail_seconds: 0.8,
        room_ambience: true,
        ..Default::default()
    };
    let buf = render_timeline(&render_tl, &cfg, &EqualTemperament::default());
    let spb = 60.0 / eff_bpm;

    let obj = js_sys::Object::new();
    let set = |k: &str, v: JsValue| -> Result<(), JsValue> {
        js_sys::Reflect::set(&obj, &JsValue::from_str(k), &v).map(|_| ())
    };
    set("pcm", js_sys::Float32Array::from(buf.samples.as_slice()).into())?;
    set("sampleRate", JsValue::from_f64(buf.sample_rate as f64))?;
    set("bpm", JsValue::from_f64(eff_bpm))?;
    set("durationSec", JsValue::from_f64(render_tl.total_duration().to_f64() * spb))?;
    set("noteCount", JsValue::from_f64(decoded.timeline.len() as f64))?;
    set("report", serde_wasm_bindgen::to_value(&report).map_err(to_js_err)?)?;
    Ok(obj.into())
}

// ============================================================================
// Interactive Trading-4s Practice Partner & Live Barry Coach API
// ============================================================================

/// Audit the player's live 4-bar MIDI/keyboard solo and render Barry's reactive 4-bar
/// answering solo (quoting & developing the player's own motif!) ready for instant playback!
#[wasm_bindgen(js_name = "tradeFoursRespond")]
#[allow(clippy::too_many_arguments)]
pub fn trade_fours_respond_js(
    song_slug: &str,
    custom_chart: &str,
    player_notes_js: JsValue,
    user_start_bar: u32,
    trade_bars: u32,
    bpm: f64,
    swing_ratio: f64,
    solo_instrument: &str,
    seed: u32,
) -> Result<JsValue, JsValue> {
    let player_notes: Vec<PlayerNote> =
        serde_wasm_bindgen::from_value(player_notes_js).map_err(to_js_err)?;

    let progression = if song_slug == "__custom__" && !custom_chart.trim().is_empty() {
        parse_custom_chart(custom_chart)
            .map_err(to_js_err)?
            .progression
    } else {
        lookup_standard(song_slug)
            .or_else(|| builtin_standards().into_iter().next())
            .ok_or_else(|| JsValue::from_str("no standard found"))?
            .progression
    };

    let resp = respond_to_player_fours(
        &player_notes,
        &progression,
        user_start_bar as usize,
        (trade_bars as usize).clamp(2, 8),
        seed as u64,
    );

    let eff_bpm = bpm.clamp(60.0, 240.0);
    let eff_swing = swing_ratio.clamp(0.50, 0.70);
    let spb = 60.0 / eff_bpm;

    let solo_patch = match solo_instrument.trim().to_ascii_lowercase().as_str() {
        "trumpet" | "muted-trumpet" => Some(SynthPatch::MutedTrumpet),
        "guitar" => Some(SynthPatch::JazzGuitar),
        "vibes" => Some(SynthPatch::Vibraphone),
        "piano" => None,
        _ => Some(SynthPatch::TenorSax),
    };

    let evs: Vec<TimedEvent<NoteEvent>> = resp
        .answer_notes
        .iter()
        .map(|n| {
            TimedEvent::new(
                n.onset,
                n.duration,
                NoteEvent::new(n.pitch, n.velocity).with_voice(5),
            )
        })
        .collect();
    let tl = Timeline::from_events(evs);
    let cfg = AuditionConfig {
        bpm: eff_bpm,
        swing_ratio: eff_swing,
        strum_ms: 0.0,
        melody_boost_db: 3.0,
        sample_rate: 32_000,
        patch: SynthPatch::WarmPiano,
        solo_patch,
        tail_seconds: 0.55,
        swing_drums: false,
        min_total_beats: Some((resp.answer_bar_count as f64) * 4.0),
        room_ambience: true,
        ..Default::default()
    };
    let buf = render_timeline(&tl, &cfg, &EqualTemperament::default());

    #[derive(serde::Serialize)]
    struct AnsCue {
        start_sec: f64,
        end_sec: f64,
        pitch: String,
        midi: u8,
    }
    let answer_cues: Vec<AnsCue> = resp
        .answer_notes
        .iter()
        .map(|n| AnsCue {
            start_sec: swing_warp_beat(n.onset.to_f64(), eff_swing) * spb,
            end_sec: swing_warp_beat((n.onset + n.duration).to_f64(), eff_swing) * spb,
            pitch: n.pitch.to_string(),
            midi: (n.pitch.semitones() as i32 + 12).clamp(21, 108) as u8,
        })
        .collect();

    let obj = js_sys::Object::new();
    let set = |k: &str, v: JsValue| -> Result<(), JsValue> {
        js_sys::Reflect::set(&obj, &JsValue::from_str(k), &v).map(|_| ())
    };
    set("pcm", js_sys::Float32Array::from(buf.samples.as_slice()).into())?;
    set("sampleRate", JsValue::from_f64(buf.sample_rate as f64))?;
    set("durationSec", JsValue::from_f64((resp.answer_bar_count as f64 * 4.0) * spb))?;
    set("audit", serde_wasm_bindgen::to_value(&resp.audit).map_err(to_js_err)?)?;
    set("weimar", serde_wasm_bindgen::to_value(&resp.weimar_profile).map_err(to_js_err)?)?;
    set("answerStartBar", JsValue::from_f64(resp.answer_start_bar as f64))?;
    set("answerBarCount", JsValue::from_f64(resp.answer_bar_count as f64))?;
    set("answerStrategy", JsValue::from_str(&resp.answer_strategy))?;
    set("answerBarSummaries", serde_wasm_bindgen::to_value(&resp.answer_bar_summaries).map_err(to_js_err)?)?;
    set("answerCues", serde_wasm_bindgen::to_value(&answer_cues).map_err(to_js_err)?)?;
    Ok(obj.into())
}

// ============================================================================
// Clear Wins WASM Endpoints: iReal / Impro-Visor Interop, Weimar Solo Profile,
// PCFG Jazz Grammars & Cell Vault, Voice-Led Jazz Dictionary, Movement DSL
// ============================================================================

/// Parse an `irealb://` or `irealbook://` URL (single song or playlist) into `CustomChart[]`.
#[wasm_bindgen(js_name = "parseIrealUrl")]
pub fn parse_ireal_url_js(url: &str) -> Result<JsValue, JsValue> {
    let charts = parse_ireal_url(url).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&charts).map_err(to_js_err)
}

/// Export any custom chart text into a shareable `irealb://` URL (with `obfusc50`).
#[wasm_bindgen(js_name = "exportIrealUrl")]
pub fn export_ireal_url_js(chart_text: &str, composer: &str) -> Result<String, JsValue> {
    let chart = parse_custom_chart(chart_text).map_err(to_js_err)?;
    Ok(export_ireal_url(&chart, composer))
}

/// Parse an Impro-Visor `.ls` S-expression leadsheet into a `CustomChart` with Barry X-Ray.
#[wasm_bindgen(js_name = "parseImprovisorLs")]
pub fn parse_improvisor_ls_js(text: &str) -> Result<JsValue, JsValue> {
    let chart = parse_improvisor_ls(text).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&chart).map_err(to_js_err)
}

/// Export any custom chart text into an Impro-Visor `.ls` S-expression leadsheet.
#[wasm_bindgen(js_name = "exportImprovisorLs")]
pub fn export_improvisor_ls_js(chart_text: &str, composer: &str) -> Result<String, JsValue> {
    let chart = parse_custom_chart(chart_text).map_err(to_js_err)?;
    Ok(export_improvisor_ls(&chart, composer))
}

/// Compute Weimar / Jazzomat empirical solo fingerprint & Midlevel Units from raw `PlayerNote[]`.
#[wasm_bindgen(js_name = "analyzeSoloWeimar")]
pub fn analyze_solo_weimar_js(notes_js: JsValue, total_beats: f64) -> Result<JsValue, JsValue> {
    let notes: Vec<PlayerNote> = serde_wasm_bindgen::from_value(notes_js).map_err(to_js_err)?;
    let prof = analyze_solo_weimar(&notes, total_beats);
    serde_wasm_bindgen::to_value(&prof).map_err(to_js_err)
}

/// Generate a Barry Harris solo on a built-in standard and return its Weimar Jazzomat profile.
#[wasm_bindgen(js_name = "weimarProfileForStandard")]
pub fn weimar_profile_for_standard_js(slug: &str, seed: u32) -> Result<JsValue, JsValue> {
    let std = lookup_standard(slug).ok_or_else(|| JsValue::from_str("unknown standard"))?;
    let solo = improvise_barry_solo_with_taste(
        &std.progression,
        std.start_solo_pitch,
        SoloistStyle::Bebop,
        SoloStretch::Develop,
        TasteProfile::Storyteller,
        2,
        seed as u64,
    );
    let prof = analyze_chorus_weimar(&solo, std.progression.total_duration().to_f64());
    serde_wasm_bindgen::to_value(&prof).map_err(to_js_err)
}

/// List all curated built-in Probabilistic Jazz Grammars (`BarryBebop`, `BirdParker`, `MilesSpace`, `ColtraneDigital`).
#[wasm_bindgen(js_name = "listJazzGrammars")]
pub fn list_jazz_grammars_js() -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(&builtin_jazz_grammars()).map_err(to_js_err)
}

/// List all 12 curated Bebop & Jazz melodic idiom cells.
#[wasm_bindgen(js_name = "listBebopCells")]
pub fn list_bebop_cells_js() -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(&builtin_bebop_cells()).map_err(to_js_err)
}

#[derive(serde::Serialize)]
struct SoloistNoteJs {
    onset_beat: f64,
    duration_beats: f64,
    pitch: String,
    midi: u8,
    velocity: u8,
    device: String,
    detail: String,
    period_role: String,
    extension_tag: String,
}

fn to_soloist_notes_js(notes: Vec<barry_core::SoloistNote>) -> Vec<SoloistNoteJs> {
    notes
        .into_iter()
        .map(|n| SoloistNoteJs {
            onset_beat: n.onset.to_f64(),
            duration_beats: n.duration.to_f64(),
            pitch: n.pitch.to_string(),
            midi: (n.pitch.semitones() as i32 + 12).clamp(21, 108) as u8,
            velocity: n.velocity,
            device: n.device,
            detail: n.detail,
            period_role: n.period_role,
            extension_tag: n.extension_tag,
        })
        .collect()
}

/// Generate a deterministic PCFG solo over `chords` using a named built-in jazz grammar.
#[wasm_bindgen(js_name = "generatePcfgSolo")]
pub fn generate_pcfg_solo_js(
    grammar_name: &str,
    chords: Vec<String>,
    beats_per_chord: i32,
    start_pitch: &str,
    seed: u32,
) -> Result<JsValue, JsValue> {
    let grammar = builtin_jazz_grammars()
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(grammar_name))
        .unwrap_or_else(|| builtin_jazz_grammars().into_iter().next().unwrap());
    let dur = Rational::from_int(beats_per_chord.max(1) as i64);
    let mut evs = Vec::with_capacity(chords.len());
    for (i, sym) in chords.iter().enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int(i as i64) * dur,
            dur,
            sym.parse::<Chord>().map_err(to_js_err)?,
        ));
    }
    let prog = Timeline::from_events(evs);
    let start: Pitch = start_pitch.parse().map_err(to_js_err)?;
    let notes = generate_pcfg_solo(&grammar, &prog, start, seed as u64).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&to_soloist_notes_js(notes)).map_err(to_js_err)
}

/// Realize a named Bebop Cell (`id`) over any chord symbol & anchor pitch.
#[wasm_bindgen(js_name = "realizeBebopCell")]
pub fn realize_bebop_cell_js(
    cell_id: &str,
    chord_symbol: &str,
    anchor_pitch: &str,
) -> Result<JsValue, JsValue> {
    let cell = builtin_bebop_cells()
        .into_iter()
        .find(|c| c.id.eq_ignore_ascii_case(cell_id))
        .ok_or_else(|| JsValue::from_str(&format!("unknown bebop cell `{cell_id}`")))?;
    let chord: Chord = chord_symbol.parse().map_err(to_js_err)?;
    let anchor: Pitch = anchor_pitch.parse().map_err(to_js_err)?;
    let notes = realize_cell_over_chord(&cell, &chord, anchor);
    serde_wasm_bindgen::to_value(&to_soloist_notes_js(notes)).map_err(to_js_err)
}

/// Learn an empirical PCFG `JazzGrammar` from a player's live MIDI take over `chords`.
#[wasm_bindgen(js_name = "learnGrammarFromTake")]
pub fn learn_grammar_from_take_js(
    name: &str,
    notes_js: JsValue,
    chords: Vec<String>,
    beats_per_chord: i32,
) -> Result<JsValue, JsValue> {
    let notes: Vec<PlayerNote> = serde_wasm_bindgen::from_value(notes_js).map_err(to_js_err)?;
    let dur = Rational::from_int(beats_per_chord.max(1) as i64);
    let mut evs = Vec::with_capacity(chords.len());
    for (i, sym) in chords.iter().enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int(i as i64) * dur,
            dur,
            sym.parse::<Chord>().map_err(to_js_err)?,
        ));
    }
    let prog = Timeline::from_events(evs);
    let learned = learn_grammar_from_notes(name, &notes, &prog);
    serde_wasm_bindgen::to_value(&learned).map_err(to_js_err)
}

/// Voice-lead a chord progression in any canonical jazz piano style (`rootless-ab`, `rootless-a`,
/// `rootless-b`, `shell`, `so-what`, `kenny-barron`, `barry-drop2`, `barry-drop3`, `upper-structure`).
#[wasm_bindgen(js_name = "voiceLeadProgression")]
pub fn voice_lead_progression_js(
    chords: Vec<String>,
    style: &str,
    beats_per_chord: Option<i32>,
    low_midi: Option<u8>,
    high_midi: Option<u8>,
) -> Result<JsValue, JsValue> {
    let dur = Rational::from_int(beats_per_chord.unwrap_or(4).max(1) as i64);
    let mut evs = Vec::with_capacity(chords.len());
    for (i, sym) in chords.iter().enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int(i as i64) * dur,
            dur,
            sym.parse::<Chord>().map_err(to_js_err)?,
        ));
    }
    let prog = Timeline::from_events(evs);
    let slices = voice_lead_progression_style(
        &prog,
        JazzVoicingStyle::from_str_loose(style),
        low_midi.unwrap_or(48),
        high_midi.unwrap_or(76),
    );
    #[derive(serde::Serialize)]
    struct VoicedSliceJs {
        onset_beat: f64,
        duration_beats: f64,
        chord_symbol: String,
        style_used: String,
        pitches: Vec<String>,
        guide_tones: Vec<String>,
        vl_l1_from_prev: u32,
        barry_scale_hint: String,
    }
    let rows: Vec<VoicedSliceJs> = slices
        .into_iter()
        .map(|s| VoicedSliceJs {
            onset_beat: s.onset.to_f64(),
            duration_beats: s.duration.to_f64(),
            chord_symbol: s.chord_symbol,
            style_used: s.style_used,
            pitches: s.pitches.into_iter().map(|p| p.to_string()).collect(),
            guide_tones: s.guide_tones.into_iter().map(|p| p.to_string()).collect(),
            vl_l1_from_prev: s.vl_l1_from_prev,
            barry_scale_hint: s.barry_scale_hint,
        })
        .collect();
    serde_wasm_bindgen::to_value(&rows).map_err(to_js_err)
}

/// Evaluate a Strudel/Alda-inspired Barry Movement Mini-DSL pattern into rational-timed voicings.
#[wasm_bindgen(js_name = "evalMovementPattern")]
pub fn eval_movement_pattern_js(
    tonic: &str,
    kind: &str,
    spread: &str,
    octave: i16,
    dsl: &str,
) -> Result<JsValue, JsValue> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_js_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let start = sd.chord_at(0, parse_spread(spread), octave);
    let tl = eval_movement_pattern(&start, &sd, dsl).map_err(to_js_err)?;
    #[derive(serde::Serialize)]
    struct Row {
        onset_beat: f64,
        duration_beats: f64,
        pitches: Vec<String>,
    }
    let rows: Vec<Row> = tl
        .events()
        .iter()
        .map(|ev| Row {
            onset_beat: ev.onset.to_f64(),
            duration_beats: ev.duration.to_f64(),
            pitches: ev.value.pitches().iter().map(|p| p.to_string()).collect(),
        })
        .collect();
    serde_wasm_bindgen::to_value(&rows).map_err(to_js_err)
}

/// Convert a generated `JamChorus` into a valid multi-part MusicXML 4.0 full score
/// (`P1` Frontline Horns, `P2` Barry Comping Piano, `P3` Walking Upright Bass) via `amadeus-score`.
fn jam_chorus_to_musicxml(chorus: &JamChorus, bpm: f64) -> String {
    let mut score_evs: Vec<TimedEvent<ScoreNote>> = Vec::with_capacity(chorus.notes.len());
    for n in &chorus.notes {
        let (part_id, voice_id) = match n.voice_index {
            0 => ("P3-Bass", "1"),
            1..=4 => ("P2-Comp", "1"),
            5 => ("P1-Frontline", "1"),
            6 => ("P1-Frontline", "2"),
            7 => ("P1-Frontline", "3"),
            8 => ("P1-Frontline", "4"),
            _ => ("P1-Frontline", "5"),
        };
        score_evs.push(TimedEvent::new(
            n.onset,
            n.duration,
            ScoreNote::new(n.pitch, n.velocity)
                .with_part(part_id)
                .with_voice(voice_id),
        ));
    }
    let tl = Timeline::from_events(score_evs);
    let score = Score::from_timeline(&chorus.song_title, &tl, Meter::COMMON, 0, bpm);
    encode_musicxml_score(&score)
}

/// Export a full Barry Harris ensemble jam chorus as valid multi-part MusicXML 4.0 (ADR-012).
#[wasm_bindgen(js_name = "exportJamMusicXml")]
#[allow(clippy::too_many_arguments)]
pub fn export_jam_musicxml_js(
    song_slug: &str,
    comp_style: &str,
    solo_mode: &str,
    chorus_index: u32,
    seed: u32,
    transpose_semitones: i8,
    tempo_scale: f64,
) -> Result<String, JsValue> {
    let req = JamRequest {
        song_slug: song_slug.into(),
        comp_style: CompingStyle::from_str_loose(comp_style),
        solo_mode: SoloMode::from_str_loose(solo_mode),
        solo_stretch: current_jam_solo_stretch(),
        solo_taste: current_jam_solo_taste(),
        frontline_mode: current_jam_frontline(),
        chorus_index: chorus_index.max(1),
        seed: seed as u64,
        transpose_semitones: transpose_semitones.clamp(-6, 6),
        bpm_override: None,
        swing_override: current_jam_swing_override(),
        bass_enabled: true,
        comp_enabled: true,
        solo_enabled: true,
        custom_chart: active_custom_chart_for(song_slug),
        minor_sixth_dim_flavor: current_jam_minor_flavor(),
        piano_master_style: current_jam_piano_master(),
        bass_feel: current_jam_bass_feel(),
    };
    let chorus = generate_jam_chorus(&req).map_err(to_js_err)?;
    let bpm = (chorus.bpm * tempo_scale.clamp(0.55, 1.50)).clamp(55.0, 270.0);
    Ok(jam_chorus_to_musicxml(&chorus, bpm))
}

/// Export any custom chord chart (`| Dm7 | G7 | Cmaj7 |`, `irealb://`, or `.ls`) as a
/// voice-led two-part (RH Comp + LH Bass) MusicXML 4.0 score for full-score engraving!
#[wasm_bindgen(js_name = "exportChartMusicXml")]
pub fn export_chart_musicxml_js(chart_text: &str) -> Result<String, JsValue> {
    let parsed = parse_custom_chart(chart_text).map_err(to_js_err)?;
    let slices = voice_lead_progression_style(
        &parsed.progression,
        JazzVoicingStyle::BarrySixthDimDrop2,
        48,
        74,
    );
    let mut score_evs: Vec<TimedEvent<ScoreNote>> = Vec::new();
    for (ev, sl) in parsed.progression.events().iter().zip(slices.iter()) {
        // LH Root Bass
        score_evs.push(TimedEvent::new(
            ev.onset,
            ev.duration,
            ScoreNote::new(ev.value.root.in_octave(2), 84)
                .with_part("P2-Bass")
                .with_voice("1"),
        ));
        // RH Barry Drop-2 voicing
        for &p in &sl.pitches {
            score_evs.push(TimedEvent::new(
                ev.onset,
                ev.duration,
                ScoreNote::new(p, 90)
                    .with_part("P1-Chords")
                    .with_voice("1"),
            ));
        }
    }
    let tl = Timeline::from_events(score_evs);
    let score = Score::from_timeline(&parsed.title, &tl, Meter::COMMON, 0, parsed.default_bpm);
    Ok(encode_musicxml_score(&score))
}

// ============================================================================
// Horizon 2: Guitar Fretboard Solver, Spaced-Repetition Trainer, Concert Arc & Benchmark
// ============================================================================

/// Alan Kingstone Barry Harris 6-string Guitar Fretboard Solver (`Drop-2`, `Drop-3`, `Drop-2+4`).
///
/// Returns JSON `{ chord, family, scale_name, drop_type, string_set, voicings: [{ inversion,
/// is_diminished, label, frets, midi_notes, note_names, roles, min_fret, max_fret, span,
/// playability_score }] }`.
#[wasm_bindgen(js_name = "guitarBarryVoicings")]
pub fn guitar_barry_voicings_js(
    chord_symbol: &str,
    drop_type: Option<String>,
    string_set: Option<String>,
) -> Result<String, JsValue> {
    let dt = drop_type
        .as_deref()
        .map(GuitarDropType::from_str_loose)
        .unwrap_or_default();
    let ss = GuitarStringSet::from_str_for_drop(string_set.as_deref(), dt);
    let study = solve_barry_guitar_voicings(chord_symbol, dt, ss).map_err(to_js_err)?;
    serde_json::to_string(&study).map_err(to_js_err)
}

/// Deterministic Barry Harris Spaced-Repetition Trainer drill generator across 5 categories:
/// `"sixth_dim_inversion"`, `"borrow_chord"`, `"half_step_parity"`, `"dim_parent_ear"`, `"upper_structure"`.
#[wasm_bindgen(js_name = "generateBarryDrill")]
pub fn generate_barry_drill_js(
    category: &str,
    difficulty: u8,
    seed: u32,
) -> Result<String, JsValue> {
    let drill = generate_barry_drill(category, difficulty, seed);
    serde_json::to_string(&drill).map_err(to_js_err)
}

/// SM-2 Spaced-Repetition drill grader accepting either a multiple-choice `answer_value` or
/// JSON array of live MIDI/Mic note numbers `played_midi_json` (e.g. `"[60,64,67,69]"`).
#[wasm_bindgen(js_name = "gradeBarryDrill")]
pub fn grade_barry_drill_js(
    drill_json: &str,
    answer_value: &str,
    played_midi_json: &str,
    prev_ease: f64,
    prev_interval_days: f64,
    prev_reps: u32,
) -> Result<String, JsValue> {
    let drill: BarryDrill = serde_json::from_str(drill_json).map_err(to_js_err)?;
    let played_midi: Vec<u8> = if played_midi_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(played_midi_json).unwrap_or_default()
    };
    let grade = grade_barry_drill(
        &drill,
        answer_value,
        &played_midi,
        prev_ease,
        prev_interval_days,
        prev_reps,
    )
    .map_err(to_js_err)?;
    serde_json::to_string(&grade).map_err(to_js_err)
}

/// Generate a complete 6-section Multi-Chorus Narrative Concert Arc JSON:
/// Intro -> Head -> Solo Build -> Trading 4s -> 5-Horn Supersax Shout Chorus -> Tag Ending!
#[wasm_bindgen(js_name = "generateConcertArrangement")]
pub fn generate_concert_arrangement_js(
    song_slug: &str,
    comp_style: &str,
    seed: u32,
    transpose_semitones: i8,
) -> Result<String, JsValue> {
    let req = JamRequest {
        song_slug: song_slug.into(),
        comp_style: CompingStyle::from_str_loose(comp_style),
        solo_mode: SoloMode::BebopSolo,
        solo_stretch: current_jam_solo_stretch(),
        solo_taste: current_jam_solo_taste(),
        frontline_mode: current_jam_frontline(),
        chorus_index: 1,
        seed: seed as u64,
        transpose_semitones: transpose_semitones.clamp(-6, 6),
        bpm_override: None,
        swing_override: current_jam_swing_override(),
        bass_enabled: true,
        comp_enabled: true,
        solo_enabled: true,
        custom_chart: active_custom_chart_for(song_slug),
        minor_sixth_dim_flavor: current_jam_minor_flavor(),
        piano_master_style: current_jam_piano_master(),
        bass_feel: current_jam_bass_feel(),
    };
    let concert = generate_concert_arrangement(&req).map_err(to_js_err)?;
    serde_json::to_string(&concert).map_err(to_js_err)
}

/// Run the empirical 5-idiom Dual-Lens (`amadeus` vs `barry`) corpus benchmark and return JSON.
#[wasm_bindgen(js_name = "benchmarkCorpusJson")]
pub fn benchmark_corpus_json_js() -> Result<String, JsValue> {
    let report = run_dual_lens_corpus_benchmark();
    serde_json::to_string(&report).map_err(to_js_err)
}

/// Run the empirical 5-idiom Dual-Lens (`amadeus` vs `barry`) corpus benchmark and return Markdown.
#[wasm_bindgen(js_name = "benchmarkCorpusMarkdown")]
pub fn benchmark_corpus_markdown_js() -> String {
    run_dual_lens_corpus_benchmark().to_markdown()
}

// ============================================================================
// Horizon 3: Dual-Geometry Snapshot Engine, Adaptive Swing, Reactive Band & MIDI 2.0 UMP
// ============================================================================

/// Compute a synchronized Dual-Geometry snapshot (`amadeus` Tonnetz + Chew 3D Spiral Array ↔
/// `barry` 4D `Q4` Diminished Hypercube + Bipolar Borrow Vectors) for a single chord.
#[wasm_bindgen(js_name = "dualGeometryFrame")]
pub fn dual_geometry_frame_js(
    chord_symbol: &str,
    key_str: &str,
    prev_chord: Option<String>,
) -> Result<String, JsValue> {
    let frame =
        dual_geometry_frame(chord_symbol, key_str, prev_chord.as_deref()).map_err(to_js_err)?;
    serde_json::to_string(&frame).map_err(to_js_err)
}

/// Compute a synchronized Dual-Geometry progression across a built-in standard ID or custom chord chart.
#[wasm_bindgen(js_name = "dualGeometryProgression")]
pub fn dual_geometry_progression_js(chart_text: &str) -> Result<String, JsValue> {
    let prog = dual_geometry_progression(chart_text).map_err(to_js_err)?;
    serde_json::to_string(&prog).map_err(to_js_err)
}

/// ReaLJam-style reactive accompaniment solver returning live pocket swing ratio, comping sparsity,
/// answer density, register shift, mode label, advice text, and instrument micro-groove offsets.
#[wasm_bindgen(js_name = "computeReactiveBandAdvice")]
pub fn compute_reactive_band_advice_js(
    player_density: f64,
    player_syncopation: f64,
    player_avg_midi: f64,
    tempo_bpm: f64,
) -> String {
    let advice = compute_reactive_comping(
        player_density,
        player_syncopation,
        player_avg_midi,
        tempo_bpm,
    );
    serde_json::to_string(&advice).unwrap_or_else(|_| "{}".to_string())
}

/// Empirical tempo-adaptive swing ratio & instrument-role micro-groove offsets (`<50 KB` lookup curve).
#[wasm_bindgen(js_name = "adaptiveSwingProfile")]
pub fn adaptive_swing_profile_js(tempo_bpm: f64) -> String {
    let profile = instrument_groove_profile(tempo_bpm);
    serde_json::to_string(&profile).unwrap_or_else(|_| "{}".to_string())
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Midi2JamSpec {
    #[serde(alias = "songSlug", alias = "slug")]
    song_slug: Option<String>,
    #[serde(alias = "compStyle", alias = "comp")]
    comp_style: Option<String>,
    #[serde(alias = "soloMode", alias = "solo")]
    solo_mode: Option<String>,
    #[serde(alias = "chorusIndex", alias = "chorus")]
    chorus_index: Option<u32>,
    seed: Option<u64>,
    #[serde(alias = "transposeSemitones")]
    transpose: Option<i8>,
    #[serde(alias = "bpmOverride")]
    bpm: Option<f64>,
    #[serde(alias = "swingOverride")]
    swing: Option<f64>,
    #[serde(alias = "adaptiveSwing")]
    adaptive_swing: Option<bool>,
    #[serde(alias = "customChart")]
    custom_chart: Option<String>,
    #[serde(alias = "minorFlavor")]
    minor_flavor: Option<String>,
}

/// Export a Barry Harris jam chorus directly as a native MIDI 2.0 UMP Clip (`SMF2CLIP` / `.midi2`)
/// with 16-bit velocity, Pitch 7.25 microtonal precision, and optional adaptive empirical swing.
#[wasm_bindgen(js_name = "exportJamMidi2Clip")]
pub fn export_jam_midi2_clip_js(spec_json: &str) -> Result<Vec<u8>, JsValue> {
    let spec: Midi2JamSpec = if spec_json.trim().is_empty() {
        Midi2JamSpec::default()
    } else {
        serde_json::from_str(spec_json).map_err(to_js_err)?
    };
    let song_slug = spec
        .song_slug
        .unwrap_or_else(|| "autumn-leaves".to_string());
    let adaptive = spec.adaptive_swing.unwrap_or(true);
    let eff_swing = if let Some(sw) = spec.swing {
        Some(sw)
    } else if adaptive {
        spec.bpm.map(empirical_swing_ratio)
    } else {
        current_jam_swing_override()
    };

    let req = JamRequest {
        song_slug: song_slug.clone(),
        comp_style: spec
            .comp_style
            .as_deref()
            .map(CompingStyle::from_str_loose)
            .unwrap_or(CompingStyle::SwingSyncopated),
        solo_mode: spec
            .solo_mode
            .as_deref()
            .map(SoloMode::from_str_loose)
            .unwrap_or(SoloMode::BebopSolo),
        solo_stretch: current_jam_solo_stretch(),
        solo_taste: current_jam_solo_taste(),
        frontline_mode: current_jam_frontline(),
        chorus_index: spec.chorus_index.unwrap_or(1).max(1),
        seed: spec.seed.unwrap_or(1),
        transpose_semitones: spec.transpose.unwrap_or(0).clamp(-6, 6),
        bpm_override: spec.bpm,
        swing_override: eff_swing,
        bass_enabled: true,
        comp_enabled: true,
        solo_enabled: true,
        custom_chart: spec
            .custom_chart
            .or_else(|| active_custom_chart_for(&song_slug)),
        minor_sixth_dim_flavor: spec
            .minor_flavor
            .as_deref()
            .map(MinorSixthDimFlavor::from_str_loose)
            .unwrap_or_else(current_jam_minor_flavor),
        piano_master_style: current_jam_piano_master(),
        bass_feel: current_jam_bass_feel(),
    };

    let chorus = generate_jam_chorus(&req).map_err(to_js_err)?;
    let swing_ratio = if adaptive && spec.swing.is_none() {
        empirical_swing_ratio(chorus.bpm)
    } else {
        chorus.swing_ratio
    };

    let evs: Vec<TimedEvent<NoteEvent>> = chorus
        .notes
        .iter()
        .map(|n| {
            let ch = midi_channel_for_voice(n.voice_index, req.solo_mode);
            TimedEvent::new(
                n.onset,
                n.duration,
                NoteEvent::new(n.pitch, n.velocity)
                    .with_voice(n.voice_index)
                    .with_channel(ch),
            )
        })
        .collect();
    let tl = Timeline::from_events(evs);
    let opts = Midi2Options {
        bpm: chorus.bpm,
        ppq: 480,
        swing_ratio,
        group: 0,
    };
    encode_midi2_clip_bytes(&tl, &EqualTemperament::default(), &opts).map_err(to_js_err)
}

// ============================================================================
// Horizon 4 (v0.4.0): 6-Bus Beat-Lookahead Bar Slice Streamer & Polyphonic Voicing X-Ray Coach
// ============================================================================

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct BarSliceSpec {
    #[serde(alias = "songSlug", alias = "slug")]
    song_slug: Option<String>,
    #[serde(alias = "compStyle", alias = "comp")]
    comp_style: Option<String>,
    #[serde(alias = "soloMode", alias = "solo")]
    solo_mode: Option<String>,
    #[serde(alias = "frontlineMode", alias = "frontline")]
    frontline_mode: Option<String>,
    #[serde(alias = "chorusIndex", alias = "chorus")]
    chorus_index: Option<u32>,
    seed: Option<u64>,
    #[serde(alias = "transposeSemitones")]
    transpose: Option<i8>,
    #[serde(alias = "bpmOverride")]
    bpm: Option<f64>,
    #[serde(alias = "swingOverride")]
    swing: Option<f64>,
    #[serde(alias = "bassEnabled")]
    bass_enabled: Option<bool>,
    #[serde(alias = "compEnabled")]
    comp_enabled: Option<bool>,
    #[serde(alias = "soloEnabled")]
    solo_enabled: Option<bool>,
    #[serde(alias = "customChart")]
    custom_chart: Option<String>,
    #[serde(alias = "minorFlavor")]
    minor_flavor: Option<String>,
    #[serde(alias = "pianoMaster", alias = "pianoMasterStyle")]
    piano_master: Option<String>,
    #[serde(alias = "bassFeel")]
    bass_feel: Option<String>,
}

/// Generate a single `<0.5 ms` 6-bus streaming bar slice for `amadeus-worklet` v2 (`bus: 0..=5`)
/// with stateful `MotifMemory` callbacks, two-handed Piano Masters, and expressive Upright Bass feels.
#[wasm_bindgen(js_name = "generateJamBarSlice")]
pub fn generate_jam_bar_slice_js(
    spec_json: &str,
    bar_index: u32,
    motif_state_json: Option<String>,
) -> Result<String, JsValue> {
    let spec: BarSliceSpec = if spec_json.trim().is_empty() {
        BarSliceSpec::default()
    } else {
        serde_json::from_str(spec_json).map_err(to_js_err)?
    };
    let song_slug = spec
        .song_slug
        .unwrap_or_else(|| "autumn-leaves".to_string());
    let piano_master = match spec.piano_master.as_deref() {
        Some(s) if !s.trim().is_empty() && !s.eq_ignore_ascii_case("auto") => {
            Some(PianoMasterStyle::from_str_loose(s))
        }
        _ => current_jam_piano_master(),
    };
    let bass_feel = spec
        .bass_feel
        .as_deref()
        .map(BassFeelMode::from_str_loose)
        .unwrap_or_else(current_jam_bass_feel);
    let frontline = spec
        .frontline_mode
        .as_deref()
        .map(FrontlineMode::from_str_loose)
        .unwrap_or_else(current_jam_frontline);

    let req = JamRequest {
        song_slug: song_slug.clone(),
        comp_style: spec
            .comp_style
            .as_deref()
            .map(CompingStyle::from_str_loose)
            .unwrap_or(CompingStyle::SwingSyncopated),
        solo_mode: spec
            .solo_mode
            .as_deref()
            .map(SoloMode::from_str_loose)
            .unwrap_or(SoloMode::BebopSolo),
        solo_stretch: current_jam_solo_stretch(),
        solo_taste: current_jam_solo_taste(),
        frontline_mode: frontline,
        chorus_index: spec.chorus_index.unwrap_or(1).max(1),
        seed: spec.seed.unwrap_or(1),
        transpose_semitones: spec.transpose.unwrap_or(0).clamp(-6, 6),
        bpm_override: spec.bpm,
        swing_override: spec.swing.or_else(current_jam_swing_override),
        bass_enabled: spec.bass_enabled.unwrap_or(true),
        comp_enabled: spec.comp_enabled.unwrap_or(true),
        solo_enabled: spec.solo_enabled.unwrap_or(true),
        custom_chart: spec
            .custom_chart
            .or_else(|| active_custom_chart_for(&song_slug)),
        minor_sixth_dim_flavor: spec
            .minor_flavor
            .as_deref()
            .map(MinorSixthDimFlavor::from_str_loose)
            .unwrap_or_else(current_jam_minor_flavor),
        piano_master_style: piano_master,
        bass_feel,
    };

    let prev_motif: Option<MotifState> = motif_state_json
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .and_then(|s| serde_json::from_str(s).ok());

    let mut slice =
        generate_jam_bar_slice(&req, bar_index, prev_motif.as_ref()).map_err(to_js_err)?;
    slice.motif_state_json =
        serde_json::to_string(&slice.motif_state).unwrap_or_else(|_| "{}".to_string());
    serde_json::to_string(&slice).map_err(to_js_err)
}

/// Polyphonic Voicing X-Ray Coach: decomposes any 2–10 note MIDI voicing JSON (e.g. `"[53,57,60,64]"`)
/// into Barry Harris 6th-Dim scale, Diminished Parent (`D0`/`D1`/`D2`), borrow provenance, Bipolar vector,
/// voicing geometry, and minimal-`L1` clickable voice-leading resolution cards.
#[wasm_bindgen(js_name = "xrayPolyphonicVoicing")]
pub fn xray_polyphonic_voicing_js(
    midi_notes_json: &str,
    context_chord: Option<String>,
    next_chord: Option<String>,
) -> Result<String, JsValue> {
    let midi_notes: Vec<u8> = serde_json::from_str(midi_notes_json).map_err(to_js_err)?;
    let report = xray_polyphonic_voicing(
        &midi_notes,
        context_chord.as_deref(),
        next_chord.as_deref(),
    );
    serde_json::to_string(&report).map_err(to_js_err)
}

// ============================================================================
// Horizon 4 Wave 4C + 4D (v0.5.0): Dual-Lens GTTM Reduction, ABC/MEI & BarryPlug GUI SVG
// ============================================================================

/// Dual-Lens Hierarchical Reduction comparing Classical GTTM / Schenkerian prolongation pillars
/// against Barry Harris 3-Parent (`D0`/`D1`/`D2`) genesis stability at retention `threshold` (`0.05..=1.0`).
#[wasm_bindgen(js_name = "reduceDualLensHierarchy")]
pub fn reduce_dual_lens_hierarchy_js(
    input_text: &str,
    threshold: f64,
) -> Result<String, JsValue> {
    let report = reduce_dual_lens_hierarchy(input_text, threshold).map_err(to_js_err)?;
    serde_json::to_string(&report).map_err(to_js_err)
}

fn key_from_fifths(fifths: i16) -> Key {
    let spc = SpelledPitchClass::from_fifths(fifths.clamp(-7, 7));
    Key::new(spc, KeyMode::Major)
}

/// Auto-detect and parse `.abc` (ABC Notation with repeats/voltas), `.mei` (MEI 5.0 XML), or
/// `.musicxml`, unroll all repeats/voltas via `Score::unroll_repeats`, and return synchronized
/// Dual-Lens analysis, GTTM vs. Barry hierarchical reduction, and MusicXML 4.0 engraving XML.
#[wasm_bindgen(js_name = "parseAbcOrMeiToDualLens")]
pub fn parse_abc_or_mei_to_dual_lens_js(
    content: &str,
    format_hint: Option<String>,
) -> Result<String, JsValue> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err(JsValue::from_str("Empty score content"));
    }
    let hint = format_hint
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let lower_head: String = trimmed.chars().take(240).collect::<String>().to_ascii_lowercase();
    let fmt = if hint == "mei" || lower_head.contains("<mei") {
        "mei"
    } else if hint == "musicxml"
        || hint == "xml"
        || lower_head.contains("<score-partwise")
        || lower_head.contains("<score-timewise")
    {
        "musicxml"
    } else {
        "abc"
    };

    let (title, key, meter, unrolled_score, pitch_tl, explicit_chords): (
        String,
        Key,
        Meter,
        Score,
        Timeline<Pitch>,
        Vec<String>,
    ) = match fmt {
        "mei" => {
            let dec = decode_mei(trimmed).map_err(to_js_err)?;
            let unrolled = dec.score.unroll_repeats();
            let tl_from_unrolled = unrolled.to_timeline().map_values(|sn| sn.pitch);
            let ptl = if tl_from_unrolled.is_empty() {
                dec.timeline.map_values(|n| n.pitch)
            } else {
                tl_from_unrolled
            };
            (
                dec.title,
                key_from_fifths(dec.key_fifths),
                dec.meter,
                unrolled,
                ptl,
                Vec::new(),
            )
        }
        "musicxml" => {
            let dec = decode_musicxml(trimmed).map_err(to_js_err)?;
            let ptl = dec.timeline.map_values(|n| n.pitch);
            let score = Score::from_timeline(
                &dec.title,
                &dec.timeline.map_values(|n| ScoreNote::new(n.pitch, n.velocity)),
                dec.meter,
                dec.key_fifths,
                120.0,
            );
            (
                dec.title,
                key_from_fifths(dec.key_fifths),
                dec.meter,
                score,
                ptl,
                Vec::new(),
            )
        }
        _ => {
            let dec = decode_abc(trimmed).map_err(to_js_err)?;
            let unrolled = dec.unrolled_score.clone();
            let tl_from_unrolled = unrolled.to_timeline().map_values(|sn| sn.pitch);
            let ptl = if tl_from_unrolled.is_empty() {
                dec.timeline.map_values(|n| n.pitch)
            } else {
                tl_from_unrolled
            };
            let chs: Vec<String> = dec.chord_symbols.into_iter().map(|(_, s)| s).collect();
            (dec.title, dec.key, dec.meter, unrolled, ptl, chs)
        }
    };

    let unrolled_measures = unrolled_score
        .parts
        .first()
        .map(|p| p.measures.len())
        .unwrap_or(0);
    let win = Rational::from_int(2);
    let dl = compare_notes_dual_lens(&title, fmt, &pitch_tl, win, None);
    let chord_chart = if !explicit_chords.is_empty() {
        explicit_chords.join(" | ")
    } else {
        dl.bars
            .iter()
            .map(|b| b.chord_symbol.as_str())
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let reduction = reduce_dual_lens_timeline(&title, &pitch_tl, &key, meter, 0.55);
    let dual_lens_json = serde_json::to_string(&dl).map_err(to_js_err)?;
    let reduction_json = serde_json::to_string(&reduction).map_err(to_js_err)?;
    let musicxml = encode_musicxml_score(&unrolled_score);

    #[derive(serde::Serialize)]
    struct Out {
        format: String,
        title: String,
        key_label: String,
        unrolled_measures: usize,
        chord_chart: String,
        dual_lens_json: String,
        reduction_json: String,
        musicxml: String,
    }
    serde_json::to_string(&Out {
        format: fmt.to_string(),
        title,
        key_label: key.to_string(),
        unrolled_measures,
        chord_chart,
        dual_lens_json,
        reduction_json,
        musicxml,
    })
    .map_err(to_js_err)
}

/// Render the live interactive `barry-plug` CLAP/VST3 DAW Plugin GUI vector SVG showing the
/// 4D `Q4` Diminished Hypercube, 8-degree 6th-Dim scale pills, and 2-octave incoming → harmonized keyboard.
#[wasm_bindgen(js_name = "renderBarryPlugGuiSvg")]
pub fn render_barry_plug_gui_svg_js(
    root_pc: u8,
    scale_idx: u8,
    mode_idx: u8,
    active_midi_json: &str,
) -> String {
    let active_midi: Vec<u8> = if active_midi_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(active_midi_json).unwrap_or_default()
    };
    let snap = barry_plug_gui_snapshot(root_pc, scale_idx, mode_idx, &active_midi, None);
    render_barry_plug_gui_svg(&snap)
}

// ============================================================================
// Horizon 5 (v0.7.0 — Waves 5A & 5B): Agentic MCP, Constrained Sidecar & WAV-to-Score X-Ray
// ============================================================================

/// Execute any MCP (`2024-11-05`) JSON-RPC 2.0 request (`initialize`, `tools/list`, `tools/call`,
/// `resources/list`, `resources/read`, `prompts/list`, `prompts/get`) directly inside WebAssembly!
#[wasm_bindgen(js_name = "callBarryMcpJson")]
pub fn call_barry_mcp_json_js(jsonrpc_request: &str) -> String {
    barry_mcp::handle_barry_mcp_jsonrpc(jsonrpc_request).unwrap_or_default()
}

/// Propose a hard-masked Markov-attention bebop phrase via `barry-ml` (ADR-010) verified at every
/// decoding step by `barry-core`'s 6th-Dim scale lattice and `validate_sidecar_output` guard.
#[wasm_bindgen(js_name = "proposeConstrainedSidecarPhrase")]
pub fn propose_constrained_sidecar_phrase_js(
    chord_symbol: &str,
    next_chord: Option<String>,
    tempo_bpm: f64,
    temperature: f64,
    seed: u32,
) -> Result<String, JsValue> {
    let report = barry_ml::propose_constrained_sidecar_phrase(
        chord_symbol,
        next_chord.as_deref(),
        tempo_bpm,
        temperature,
        seed,
    )
    .map_err(to_js_err)?;
    serde_json::to_string(&report).map_err(to_js_err)
}

/// Transcribe raw `.wav` audio bytes through `amadeus-ml` (CQT + Klapuri overtone peeling +
/// `PS13s1` spelling + `VoSA` voice separation) into Barry Voicing X-Rays, Dual-Lens audit,
/// and engraved MusicXML 4.0.
#[wasm_bindgen(js_name = "transcribeWavBytesToDualLens")]
pub fn transcribe_wav_bytes_to_dual_lens_js(wav_bytes: &[u8]) -> Result<String, JsValue> {
    let report = barry_mcp::transcribe_wav_bytes_to_dual_lens(wav_bytes).map_err(to_js_err)?;
    serde_json::to_string(&report).map_err(to_js_err)
}

/// Synthesize a crisp 4-bar polyphonic jazz progression to 16-bit PCM `.wav` bytes directly in WASM
/// so users in `dual-lens.html` can test audio-to-score transcription with one click!
#[wasm_bindgen(js_name = "synthesizeDemoChordProgressionWav")]
pub fn synthesize_demo_chord_progression_wav_js(
    chart_text: &str,
    bpm: f64,
) -> Result<Vec<u8>, JsValue> {
    barry_mcp::synthesize_demo_chord_progression_wav(chart_text, bpm).map_err(to_js_err)
}

// ============================================================================
// Horizon 5 Grand Finale (v1.0.0 GA — Waves 5C & 5D):
// Collaborative Jam Room Director & 32-Work Four-Century Monograph
// ============================================================================

/// Compute a deterministic, shared-seed collaborative Jam Room bar frame (`Wave 5C.2`).
///
/// Coordinates shared-seed backing tracks (`buses 0..=4`), round-robin Trading-4s/8s spotlights
/// across connected peers + Barry AI (`bus 5`), and synchronized Tonnetz / Chew Spiral / `Q4` HUD metadata.
#[wasm_bindgen(js_name = "jamRoomBarFrame")]
pub fn jam_room_bar_frame_js(
    room_seed: u32,
    chart_text: &str,
    bar_index: u32,
    tempo_bpm: f64,
    trade_bars: u32,
    peers_json: &str,
) -> Result<String, JsValue> {
    let peers: Vec<barry_core::JamRoomPeer> = if peers_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(peers_json).map_err(to_js_err)?
    };
    let frame = barry_core::jam_room_bar_frame(
        room_seed, chart_text, bar_index, tempo_bpm, trade_bars, &peers,
    )
    .map_err(to_js_err)?;
    serde_json::to_string(&frame).map_err(to_js_err)
}

/// Export a collaborative Jam Room session's recorded multi-peer symbolic notes + chart into
/// a multi-part MusicXML 4.0 score (`Wave 5C.2`).
#[wasm_bindgen(js_name = "exportJamRoomMusicXml")]
pub fn export_jam_room_musicxml_js(
    recorded_events_json: &str,
    chart_text: &str,
    tempo_bpm: f64,
) -> Result<String, JsValue> {
    barry_mcp::export_jam_room_musicxml(recorded_events_json, chart_text, tempo_bpm)
        .map_err(to_js_err)
}

/// Run the 32-work Four-Century *Theory of Theories* Monograph across 5 simultaneous lenses
/// (Functional Roman, Neo-Riemannian PLR, Chew 3D Spiral Array, GTTM 50%-Middleground, and
/// Barry 6th-Dim / 3-Parent + Drop-2 L1 + Weimar MLU Entropy), returning structured JSON (`Wave 5D.2`).
#[wasm_bindgen(js_name = "corpusMonographJson")]
pub fn corpus_monograph_json_js(byo_works_json_or_csv: Option<String>) -> Result<String, JsValue> {
    let extra = match byo_works_json_or_csv.as_deref() {
        Some(raw) if !raw.trim().is_empty() => {
            barry_core::parse_byo_corpus_works(raw).map_err(to_js_err)?
        }
        _ => Vec::new(),
    };
    let report = barry_core::run_monograph_with_extra(&extra).map_err(to_js_err)?;
    serde_json::to_string(&report).map_err(to_js_err)
}

/// Run the 32-work Four-Century *Theory of Theories* Monograph and render publication-ready
/// 4-Era × 5-Lens Markdown tables (`Wave 5D.2`).
#[wasm_bindgen(js_name = "corpusMonographMarkdown")]
pub fn corpus_monograph_markdown_js(
    byo_works_json_or_csv: Option<String>,
) -> Result<String, JsValue> {
    let extra = match byo_works_json_or_csv.as_deref() {
        Some(raw) if !raw.trim().is_empty() => {
            barry_core::parse_byo_corpus_works(raw).map_err(to_js_err)?
        }
        _ => Vec::new(),
    };
    let report = barry_core::run_monograph_with_extra(&extra).map_err(to_js_err)?;
    Ok(report.to_markdown())
}
