//! Single-import Python superset bindings (`PyO3` `abi3-py311`) for `barry`.
//! Re-exports all `amadeus` types directly in the same extension module (zero cross-cdylib downcast issues!).

use amadeus_audio::{play_buffer, render_timeline, AuditionConfig, DrumGroove, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline,
};
use amadeus_io::{decode_midi_pitched, decode_musicxml, encode_midi_bytes, MidiOptions, NoteEvent};
use barry_core::{
    all_borrows, analyze_chorus_weimar, analyze_solo_weimar, arrange_solo_piano,
    barry_chromatic_scale, build_trio_arrangement, builtin_bebop_cells, builtin_chart_templates,
    builtin_dual_lens_benchmarks, builtin_jazz_grammars, builtin_standards,
    classical_rosetta_catalog, compare_chart_dual_lens, compare_notes_dual_lens,
    contrary_motion_cycle, descend_with_half_steps, dominant_eight_triads, dominant_four_minors,
    eval_movement_pattern, explain_any_voicing, explain_as_borrow, explain_chord_via_rosetta,
    export_improvisor_ls, export_ireal_url, four_brothers as core_four_brothers,
    four_resolutions_to_tonic, generate_bebop_line, generate_jam_chorus, generate_pcfg_solo,
    generate_phrased_bebop_line, guitar_drop_cycle, improvise_barry_solo_with_taste,
    learn_grammar_from_notes, lookup_solo_piece, lookup_standard, map_chord_to_scales,
    modal_rosetta_catalog, monk_voicing_corpus, move_under_melody, parse_custom_chart,
    parse_improvisor_ls, parse_ireal_url, realize_cell_over_chord, reharmonize_progression,
    voice_lead_progression_style, BebopScaleFamily, ChromaticSkipStyle, CompingStyle,
    FrontlineMode, JamRequest, JazzVoicingStyle, PlayerNote, SixthDimKind, SixthDimScale, SoloMode,
    SoloStretch, SoloStyle, SoloistStyle, SpreadKind, TasteProfile,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

fn to_py_err(e: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(e.to_string())
}

fn parse_kind(kind: &str) -> PyResult<SixthDimKind> {
    SixthDimKind::from_str_loose(kind)
        .ok_or_else(|| PyValueError::new_err(format!("unknown kind `{kind}`")))
}

fn parse_spread(spread: &str) -> SpreadKind {
    match spread.to_ascii_lowercase().as_str() {
        "close" => SpreadKind::Close,
        "drop3" => SpreadKind::Drop3,
        "drop24" => SpreadKind::Drop24,
        _ => SpreadKind::Drop2,
    }
}

fn parse_family(family: &str) -> PyResult<BebopScaleFamily> {
    match family.to_ascii_lowercase().as_str() {
        "dominant" | "dom" => Ok(BebopScaleFamily::Dominant),
        "major" | "maj" => Ok(BebopScaleFamily::Major),
        "minor6" | "min6" => Ok(BebopScaleFamily::Minor6),
        "dorian" | "m7" => Ok(BebopScaleFamily::Dorian),
        _ => Err(PyValueError::new_err(format!("unknown family `{family}`"))),
    }
}

#[pyfunction]
fn four_brothers(symbol: &str) -> PyResult<Option<Vec<String>>> {
    let chord: Chord = symbol.parse().map_err(to_py_err)?;
    Ok(core_four_brothers(&chord).map(|arr| arr.iter().map(|c| c.to_string()).collect()))
}

#[pyfunction]
fn map_chord(symbol: &str) -> PyResult<Vec<(String, String, String)>> {
    let chord: Chord = symbol.parse().map_err(to_py_err)?;
    Ok(map_chord_to_scales(&chord)
        .into_iter()
        .map(|m| (m.scale.to_string(), format!("{:?}", m.role), m.rationale))
        .collect())
}

#[pyfunction]
#[pyo3(signature = (tonic, kind="major6", spread="drop2", octave=4))]
fn harmonized_cycle(tonic: &str, kind: &str, spread: &str, octave: i16) -> PyResult<Vec<Vec<String>>> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    Ok(sd
        .harmonized_cycle(parse_spread(spread), octave)
        .into_iter()
        .map(|v| v.pitches().iter().map(|p| p.to_string()).collect())
        .collect())
}

#[pyfunction]
#[pyo3(signature = (tonic, kind="major6", spread="drop2", octave=4, bpm=128.0))]
fn play_cycle(tonic: &str, kind: &str, spread: &str, octave: i16, bpm: f64) -> PyResult<()> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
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
    play_buffer(&buf).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (chord_symbol, tonic, kind="major6"))]
fn explain_borrow(chord_symbol: &str, tonic: &str, kind: &str) -> PyResult<Option<(String, u8)>> {
    let chord: Chord = chord_symbol.parse().map_err(to_py_err)?;
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    Ok(explain_as_borrow(chord.pcset(), &sd).map(|e| (format!("{:?}", e.base_role), e.borrow_count)))
}

#[pyfunction]
#[pyo3(signature = (tonic, kind="major6", count=1, spread="drop2", octave=4))]
fn borrows(tonic: &str, kind: &str, count: u8, spread: &str, octave: i16) -> PyResult<Vec<(Vec<String>, Option<String>)>> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let base = sd.chord_at(0, parse_spread(spread), octave);
    Ok(all_borrows(&base, &sd, count)
        .into_iter()
        .map(|b| (b.voicing.pitches().iter().map(|p| p.to_string()).collect(), b.detected_symbol))
        .collect())
}

#[pyfunction]
#[pyo3(signature = (tonic, family, start_pitch, num_notes=9, hs_count=None))]
fn descend_half_steps(
    tonic: &str,
    family: &str,
    start_pitch: &str,
    num_notes: usize,
    hs_count: Option<u8>,
) -> PyResult<(Vec<String>, f64, String)> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    let start: Pitch = start_pitch.parse().map_err(to_py_err)?;
    let phrase = descend_with_half_steps(spc, parse_family(family)?, start, num_notes, hs_count).map_err(to_py_err)?;
    let notes = phrase.timeline.events().iter().map(|e| e.value.pitch.to_string()).collect();
    Ok((notes, phrase.downbeat_chord_tone_ratio, phrase.device))
}

#[pyfunction]
#[pyo3(signature = (chords, start_pitch="A4", beats_per_chord=4, bpm=185.0, swing=0.62, seed=1))]
fn play_bebop_line(
    chords: Vec<String>,
    start_pitch: &str,
    beats_per_chord: i64,
    bpm: f64,
    swing: f64,
    seed: u64,
) -> PyResult<Vec<String>> {
    let dur = Rational::from_int(beats_per_chord.max(1));
    let mut prog_evs = Vec::new();
    for (i, sym) in chords.iter().enumerate() {
        prog_evs.push(TimedEvent::new(Rational::from_int(i as i64) * dur, dur, sym.parse::<Chord>().map_err(to_py_err)?));
    }
    let prog = Timeline::from_events(prog_evs);
    let start: Pitch = start_pitch.parse().map_err(to_py_err)?;
    let line = generate_bebop_line(&prog, Meter::COMMON, start, seed).map_err(to_py_err)?;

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
    play_buffer(&buf).map_err(to_py_err)?;
    Ok(line.timeline.events().iter().map(|e| e.value.pitch.to_string()).collect())
}

#[pyfunction]
#[pyo3(signature = (chords, beats_per_chord=4))]
fn reharmonize(chords: Vec<String>, beats_per_chord: i64) -> PyResult<Vec<(String, Vec<String>)>> {
    let dur = Rational::from_int(beats_per_chord.max(1));
    let mut prog_evs = Vec::new();
    for (i, sym) in chords.iter().enumerate() {
        prog_evs.push(TimedEvent::new(Rational::from_int(i as i64) * dur, dur, sym.parse::<Chord>().map_err(to_py_err)?));
    }
    let prog = Timeline::from_events(prog_evs);
    Ok(reharmonize_progression(&prog)
        .into_iter()
        .map(|c| {
            let syms = c.progression.events().iter().map(|e| e.value.to_string()).collect();
            (c.label, syms)
        })
        .collect())
}

#[pyfunction]
fn list_standards() -> Vec<(String, String, String, f64)> {
    builtin_standards()
        .into_iter()
        .map(|s| (s.slug, s.title, s.key_name, s.default_bpm))
        .collect()
}

#[pyfunction]
#[pyo3(signature = (slug, solo_voice="all", bpm=None, swing=0.62, seed=1))]
fn play_standard(slug: &str, solo_voice: &str, bpm: Option<f64>, swing: f64, seed: u64) -> PyResult<()> {
    let std = lookup_standard(slug).ok_or_else(|| PyValueError::new_err("unknown standard"))?;
    let line = generate_bebop_line(&std.progression, Meter::COMMON, std.start_solo_pitch, seed)
        .map_err(to_py_err)?;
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
    let cfg = AuditionConfig {
        bpm: bpm.unwrap_or(std.default_bpm),
        swing_ratio: swing,
        strum_ms: 0.0,
        patch: SynthPatch::ElectricPiano,
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(combined), &cfg, &EqualTemperament::default());
    play_buffer(&buf).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (tonic, kind="major6", spread="drop2", octave=3))]
fn guitar_cycle(tonic: &str, kind: &str, spread: &str, octave: i16) -> PyResult<Vec<(Vec<String>, Option<String>)>> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    Ok(guitar_drop_cycle(&sd, parse_spread(spread), octave, 4)
        .into_iter()
        .map(|(v, f)| (v.pitches().iter().map(|p| p.to_string()).collect(), f.map(|x| x.chord_box)))
        .collect())
}

#[pyfunction]
#[pyo3(signature = (tonic, kind="major6", spread="drop2", steps=4))]
fn contrary_cycle(tonic: &str, kind: &str, spread: &str, steps: usize) -> PyResult<Vec<Vec<String>>> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    Ok(contrary_motion_cycle(&sd, parse_spread(spread), 4, steps, true)
        .into_iter()
        .map(|v| v.pitches().iter().map(|p| p.to_string()).collect())
        .collect())
}

#[pyfunction]
#[pyo3(signature = (tonic, kind="major6", spread="drop2", steps=4))]
fn under_melody(tonic: &str, kind: &str, spread: &str, steps: usize) -> PyResult<Vec<Vec<String>>> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let start = sd.chord_at(0, parse_spread(spread), 4);
    Ok(move_under_melody(&start, &sd, steps, -1)
        .into_iter()
        .map(|v| v.pitches().iter().map(|p| p.to_string()).collect())
        .collect())
}

#[pyfunction]
fn explain_voicing(pitches: Vec<String>) -> PyResult<String> {
    let parsed: Vec<Pitch> = pitches
        .iter()
        .map(|s| s.parse())
        .collect::<Result<_, _>>()
        .map_err(to_py_err)?;
    Ok(explain_any_voicing(&parsed).summary)
}

#[pyfunction]
fn monk_corpus() -> Vec<(String, String, Vec<String>, String)> {
    monk_voicing_corpus()
        .into_iter()
        .map(|c| (c.id, c.tune_inspiration, c.pitches, c.proof.style_signature))
        .collect()
}

#[pyfunction]
fn dominant_minors(symbol: &str) -> PyResult<Vec<(String, String, String)>> {
    let chord: Chord = symbol.parse().map_err(to_py_err)?;
    Ok(dominant_four_minors(&chord)
        .into_iter()
        .map(|m| (m.minor6_symbol, format!("{:?}", m.role), m.tensions_over_dom))
        .collect())
}

#[pyfunction]
fn dominant_triads(symbol: &str) -> PyResult<Vec<(String, String, String)>> {
    let chord: Chord = symbol.parse().map_err(to_py_err)?;
    Ok(dominant_eight_triads(&chord)
        .into_iter()
        .map(|t| (t.symbol, format!("{:?}", t.direction), t.upper_structure_label))
        .collect())
}

#[pyfunction]
#[pyo3(signature = (slug="ruby-ballad", style="monk", bpm=None, piano=true))]
fn play_solo_piece(slug: &str, style: &str, bpm: Option<f64>, piano: bool) -> PyResult<()> {
    let piece = lookup_solo_piece(slug).ok_or_else(|| PyValueError::new_err("unknown solo piece"))?;
    let st = match style.to_ascii_lowercase().as_str() {
        "monk" => SoloStyle::MonkBite,
        "locked" => SoloStyle::LockedHands,
        _ => SoloStyle::CleanBarry,
    };
    let arr = arrange_solo_piano(&piece, st);
    let mut evs = Vec::new();
    for sl in arr.slices {
        for (i, p) in sl.lh_pitches.into_iter().enumerate() {
            evs.push(TimedEvent::new(sl.onset, sl.duration + Rational::EIGHTH, NoteEvent::new(p, 84).with_voice(i)));
        }
        let n = sl.rh_pitches.len();
        for (i, p) in sl.rh_pitches.into_iter().enumerate() {
            let vel = if i + 1 == n { 104 } else { 76 };
            evs.push(TimedEvent::new(sl.onset, sl.duration, NoteEvent::new(p, vel).with_voice(4 + i)));
        }
    }
    let cfg = AuditionConfig {
        bpm: bpm.unwrap_or(piece.default_bpm),
        swing_ratio: piece.swing,
        strum_ms: 8.0,
        patch: if piano { SynthPatch::WarmPiano } else { SynthPatch::ElectricPiano },
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(evs), &cfg, &EqualTemperament::default());
    play_buffer(&buf).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (tonic="C", family="major", ascending=true, vault_skip=true))]
fn chromatic_scale(tonic: &str, family: &str, ascending: bool, vault_skip: bool) -> PyResult<Vec<String>> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    let style = if vault_skip { ChromaticSkipStyle::DiatonicVault } else { ChromaticSkipStyle::ChromaticNeighbor };
    let ph = barry_chromatic_scale(spc, parse_family(family)?, 4, ascending, style);
    Ok(ph.timeline.events().iter().map(|e| e.value.pitch.to_string()).collect())
}

#[pyfunction]
#[pyo3(signature = (tonic="C"))]
fn four_resolutions(tonic: &str) -> PyResult<Vec<(String, String, String)>> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    Ok(four_resolutions_to_tonic(spc)
        .into_iter()
        .map(|r| (r.name, r.approach_symbol, r.rationale))
        .collect())
}

#[pyfunction]
#[pyo3(signature = (slug="autumn-leaves", bpm=None, seed=3))]
fn play_phrased_standard(slug: &str, bpm: Option<f64>, seed: u64) -> PyResult<()> {
    let std = lookup_standard(slug).ok_or_else(|| PyValueError::new_err("unknown standard"))?;
    let line = generate_phrased_bebop_line(&std.progression, Meter::COMMON, std.start_solo_pitch, seed)
        .map_err(to_py_err)?;
    let trio = build_trio_arrangement(&std.progression, &line, SpreadKind::Drop2);
    let mut evs = Vec::new();
    for ev in trio.bass.events() {
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value, 86).with_voice(0)));
    }
    for ev in trio.comp.events() {
        for (vi, &p) in ev.value.pitches().iter().enumerate() {
            evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, 62).with_voice(1 + vi)));
        }
    }
    for ev in trio.melody.events() {
        evs.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(6)));
    }
    let cfg = AuditionConfig {
        bpm: bpm.unwrap_or(std.default_bpm),
        swing_ratio: 0.62,
        strum_ms: 0.0,
        patch: SynthPatch::WarmPiano,
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(evs), &cfg, &EqualTemperament::default());
    play_buffer(&buf).map_err(to_py_err)
}

#[pyfunction]
fn parse_chart_json(chart_text: &str) -> PyResult<String> {
    let parsed = parse_custom_chart(chart_text).map_err(to_py_err)?;
    serde_json::to_string(&parsed).map_err(to_py_err)
}

#[pyfunction]
fn chart_templates_json() -> PyResult<String> {
    serde_json::to_string(&builtin_chart_templates()).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (
    slug="autumn-leaves",
    comp="swing",
    solo="bebop",
    taste="storyteller",
    frontline="single",
    stretch="auto",
    chorus=1,
    seed=1,
    transpose=0,
    bpm=None,
    custom_chart=None
))]
#[allow(clippy::too_many_arguments)]
fn jam_chorus_json(
    slug: &str,
    comp: &str,
    solo: &str,
    taste: &str,
    frontline: &str,
    stretch: &str,
    chorus: u32,
    seed: u64,
    transpose: i8,
    bpm: Option<f64>,
    custom_chart: Option<String>,
) -> PyResult<String> {
    let req = JamRequest {
        song_slug: slug.into(),
        comp_style: CompingStyle::from_str_loose(comp),
        solo_mode: SoloMode::from_str_loose(solo),
        solo_stretch: SoloStretch::from_str_loose(stretch),
        solo_taste: TasteProfile::from_str_loose(taste),
        frontline_mode: FrontlineMode::from_str_loose(frontline),
        chorus_index: chorus.max(1),
        seed,
        transpose_semitones: transpose.clamp(-6, 6),
        bpm_override: bpm,
        swing_override: None,
        bass_enabled: true,
        comp_enabled: true,
        solo_enabled: true,
        custom_chart,
        ..JamRequest::default()
    };
    let out = generate_jam_chorus(&req).map_err(to_py_err)?;
    serde_json::to_string(&out).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (
    slug="autumn-leaves",
    comp="swing",
    solo="bebop",
    taste="storyteller",
    frontline="single",
    stretch="auto",
    chorus=1,
    seed=1,
    transpose=0,
    bpm=None,
    custom_chart=None
))]
#[allow(clippy::too_many_arguments)]
fn jam_midi_bytes(
    slug: &str,
    comp: &str,
    solo: &str,
    taste: &str,
    frontline: &str,
    stretch: &str,
    chorus: u32,
    seed: u64,
    transpose: i8,
    bpm: Option<f64>,
    custom_chart: Option<String>,
) -> PyResult<Vec<u8>> {
    let req = JamRequest {
        song_slug: slug.into(),
        comp_style: CompingStyle::from_str_loose(comp),
        solo_mode: SoloMode::from_str_loose(solo),
        solo_stretch: SoloStretch::from_str_loose(stretch),
        solo_taste: TasteProfile::from_str_loose(taste),
        frontline_mode: FrontlineMode::from_str_loose(frontline),
        chorus_index: chorus.max(1),
        seed,
        transpose_semitones: transpose.clamp(-6, 6),
        bpm_override: bpm,
        swing_override: None,
        bass_enabled: true,
        comp_enabled: true,
        solo_enabled: true,
        custom_chart,
        ..JamRequest::default()
    };
    let ch = generate_jam_chorus(&req).map_err(to_py_err)?;
    let evs: Vec<TimedEvent<NoteEvent>> = ch
        .notes
        .iter()
        .map(|n| {
            let midi_ch = match n.voice_index {
                0 => 0,
                1..=4 => 1,
                5 => 2,
                6 => 3,
                7 => 4,
                8 => 5,
                _ => 6,
            };
            TimedEvent::new(
                n.onset,
                n.duration,
                NoteEvent::new(n.pitch, n.velocity)
                    .with_voice(n.voice_index)
                    .with_channel(midi_ch),
            )
        })
        .collect();
    encode_midi_bytes(
        &Timeline::from_events(evs),
        &MidiOptions {
            bpm: ch.bpm,
            swing_ratio: ch.swing_ratio,
            track_name: ch.song_title,
            ..Default::default()
        },
    )
    .map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (
    slug="autumn-leaves",
    comp="swing",
    solo="bebop",
    taste="storyteller",
    frontline="single",
    stretch="auto",
    chorus=1,
    seed=1,
    bpm=None,
    custom_chart=None
))]
#[allow(clippy::too_many_arguments)]
fn play_jam(
    slug: &str,
    comp: &str,
    solo: &str,
    taste: &str,
    frontline: &str,
    stretch: &str,
    chorus: u32,
    seed: u64,
    bpm: Option<f64>,
    custom_chart: Option<String>,
) -> PyResult<()> {
    let req = JamRequest {
        song_slug: slug.into(),
        comp_style: CompingStyle::from_str_loose(comp),
        solo_mode: SoloMode::from_str_loose(solo),
        solo_stretch: SoloStretch::from_str_loose(stretch),
        solo_taste: TasteProfile::from_str_loose(taste),
        frontline_mode: FrontlineMode::from_str_loose(frontline),
        chorus_index: chorus.max(1),
        seed,
        transpose_semitones: 0,
        bpm_override: bpm,
        swing_override: None,
        bass_enabled: true,
        comp_enabled: true,
        solo_enabled: true,
        custom_chart,
        ..JamRequest::default()
    };
    let ch = generate_jam_chorus(&req).map_err(to_py_err)?;
    let evs: Vec<TimedEvent<NoteEvent>> = ch
        .notes
        .iter()
        .map(|n| TimedEvent::new(n.onset, n.duration, NoteEvent::new(n.pitch, n.velocity).with_voice(n.voice_index)))
        .collect();
    let groove = match ch.groove_name.as_str() {
        "bossa" => DrumGroove::Bossa,
        "boombap" => DrumGroove::BoomBap,
        "brushes" => DrumGroove::BalladBrushes,
        _ => DrumGroove::Swing,
    };
    let cfg = AuditionConfig {
        bpm: ch.bpm,
        swing_ratio: ch.swing_ratio,
        patch: SynthPatch::WarmPiano,
        solo_patch: Some(SynthPatch::TenorSax),
        swing_drums: true,
        drum_groove: groove,
        min_total_beats: Some(ch.total_beats),
        upright_bass_voice0: true,
        room_ambience: true,
        ..Default::default()
    };
    let buf = render_timeline(&Timeline::from_events(evs), &cfg, &EqualTemperament::default());
    play_buffer(&buf).map_err(to_py_err)
}

#[pyfunction]
fn rosetta_explain_chord(symbol: &str) -> PyResult<String> {
    let ch: Chord = symbol.parse().map_err(to_py_err)?;
    serde_json::to_string(&explain_chord_via_rosetta(&ch)).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (tonic="C"))]
fn rosetta_modes_json(tonic: &str) -> PyResult<String> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    serde_json::to_string(&modal_rosetta_catalog(spc)).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (tonic="C"))]
fn rosetta_classical_json(tonic: &str) -> PyResult<String> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    serde_json::to_string(&classical_rosetta_catalog(spc)).map_err(to_py_err)
}

#[pyfunction]
fn dual_lens_benchmarks_json() -> PyResult<String> {
    serde_json::to_string(&builtin_dual_lens_benchmarks()).map_err(to_py_err)
}

#[pyfunction]
fn compare_chart_json(chart_text: &str) -> PyResult<String> {
    let rep = compare_chart_dual_lens(chart_text).map_err(to_py_err)?;
    serde_json::to_string(&rep).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (midi_bytes, title="MIDI Score", window_beats=2))]
fn compare_midi_json(midi_bytes: &[u8], title: &str, window_beats: i64) -> PyResult<String> {
    let (_, tl) = decode_midi_pitched(midi_bytes).map_err(to_py_err)?;
    let win = Rational::from_int(window_beats.clamp(1, 8));
    let rep = compare_notes_dual_lens(title, "MIDI File", &tl.map_values(|n| n.pitch), win, None);
    serde_json::to_string(&rep).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (xml_text, window_beats=2))]
fn compare_musicxml_json(xml_text: &str, window_beats: i64) -> PyResult<String> {
    let dec = decode_musicxml(xml_text).map_err(to_py_err)?;
    let win = Rational::from_int(window_beats.clamp(1, 8));
    let rep = compare_notes_dual_lens(&dec.title, "MusicXML", &dec.timeline.map_values(|n| n.pitch), win, None);
    serde_json::to_string(&rep).map_err(to_py_err)
}

#[pyfunction]
fn parse_ireal_url_json(url: &str) -> PyResult<String> {
    let charts = parse_ireal_url(url).map_err(to_py_err)?;
    serde_json::to_string(&charts).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (chart_text, composer="Barry Export"))]
fn export_ireal_url_str(chart_text: &str, composer: &str) -> PyResult<String> {
    let chart = parse_custom_chart(chart_text).map_err(to_py_err)?;
    Ok(export_ireal_url(&chart, composer))
}

#[pyfunction]
fn parse_improvisor_ls_json(text: &str) -> PyResult<String> {
    let chart = parse_improvisor_ls(text).map_err(to_py_err)?;
    serde_json::to_string(&chart).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (chart_text, composer="Barry Export"))]
fn export_improvisor_ls_str(chart_text: &str, composer: &str) -> PyResult<String> {
    let chart = parse_custom_chart(chart_text).map_err(to_py_err)?;
    Ok(export_improvisor_ls(&chart, composer))
}

#[pyfunction]
fn analyze_solo_weimar_json(notes_json: &str, total_beats: f64) -> PyResult<String> {
    let notes: Vec<PlayerNote> = serde_json::from_str(notes_json).map_err(to_py_err)?;
    let prof = analyze_solo_weimar(&notes, total_beats);
    serde_json::to_string(&prof).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (slug="autumn-leaves", seed=1))]
fn weimar_standard_json(slug: &str, seed: u64) -> PyResult<String> {
    let std = lookup_standard(slug).ok_or_else(|| PyValueError::new_err("unknown standard"))?;
    let solo = improvise_barry_solo_with_taste(
        &std.progression,
        std.start_solo_pitch,
        SoloistStyle::Bebop,
        SoloStretch::Develop,
        TasteProfile::Storyteller,
        2,
        seed,
    );
    let prof = analyze_chorus_weimar(&solo, std.progression.total_duration().to_f64());
    serde_json::to_string(&prof).map_err(to_py_err)
}

#[pyfunction]
fn list_jazz_grammars_json() -> PyResult<String> {
    serde_json::to_string(&builtin_jazz_grammars()).map_err(to_py_err)
}

#[pyfunction]
fn list_bebop_cells_json() -> PyResult<String> {
    serde_json::to_string(&builtin_bebop_cells()).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (grammar_name="BarryBebop", chords=vec!["Dm7".into(), "G7".into(), "Cmaj7".into(), "A7alt".into()], beats_per_chord=4, start_pitch="A4", seed=1))]
fn generate_pcfg_solo_json(
    grammar_name: &str,
    chords: Vec<String>,
    beats_per_chord: i64,
    start_pitch: &str,
    seed: u64,
) -> PyResult<String> {
    let grammar = builtin_jazz_grammars()
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(grammar_name))
        .unwrap_or_else(|| builtin_jazz_grammars().into_iter().next().unwrap());
    let dur = Rational::from_int(beats_per_chord.max(1));
    let mut evs = Vec::with_capacity(chords.len());
    for (i, sym) in chords.iter().enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int(i as i64) * dur,
            dur,
            sym.parse::<Chord>().map_err(to_py_err)?,
        ));
    }
    let prog = Timeline::from_events(evs);
    let start: Pitch = start_pitch.parse().map_err(to_py_err)?;
    let notes = generate_pcfg_solo(&grammar, &prog, start, seed).map_err(to_py_err)?;
    serde_json::to_string(&notes).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (cell_id, chord_symbol="G7", anchor_pitch="B4"))]
fn realize_bebop_cell_json(cell_id: &str, chord_symbol: &str, anchor_pitch: &str) -> PyResult<String> {
    let cell = builtin_bebop_cells()
        .into_iter()
        .find(|c| c.id.eq_ignore_ascii_case(cell_id))
        .ok_or_else(|| PyValueError::new_err(format!("unknown bebop cell `{cell_id}`")))?;
    let chord: Chord = chord_symbol.parse().map_err(to_py_err)?;
    let anchor: Pitch = anchor_pitch.parse().map_err(to_py_err)?;
    let notes = realize_cell_over_chord(&cell, &chord, anchor);
    serde_json::to_string(&notes).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (name, notes_json, chords, beats_per_chord=4))]
fn learn_grammar_from_take_json(
    name: &str,
    notes_json: &str,
    chords: Vec<String>,
    beats_per_chord: i64,
) -> PyResult<String> {
    let notes: Vec<PlayerNote> = serde_json::from_str(notes_json).map_err(to_py_err)?;
    let dur = Rational::from_int(beats_per_chord.max(1));
    let mut evs = Vec::with_capacity(chords.len());
    for (i, sym) in chords.iter().enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int(i as i64) * dur,
            dur,
            sym.parse::<Chord>().map_err(to_py_err)?,
        ));
    }
    let prog = Timeline::from_events(evs);
    let g = learn_grammar_from_notes(name, &notes, &prog);
    serde_json::to_string(&g).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (chords, style="rootless-ab", beats_per_chord=4, low_midi=48, high_midi=76))]
fn voice_lead_progression_json(
    chords: Vec<String>,
    style: &str,
    beats_per_chord: i64,
    low_midi: u8,
    high_midi: u8,
) -> PyResult<String> {
    let dur = Rational::from_int(beats_per_chord.max(1));
    let mut evs = Vec::with_capacity(chords.len());
    for (i, sym) in chords.iter().enumerate() {
        evs.push(TimedEvent::new(
            Rational::from_int(i as i64) * dur,
            dur,
            sym.parse::<Chord>().map_err(to_py_err)?,
        ));
    }
    let prog = Timeline::from_events(evs);
    let slices = voice_lead_progression_style(
        &prog,
        JazzVoicingStyle::from_str_loose(style),
        low_midi,
        high_midi,
    );
    serde_json::to_string(&slices).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (tonic, dsl, kind="major6", spread="drop2", octave=4))]
fn eval_movement_pattern_json(
    tonic: &str,
    dsl: &str,
    kind: &str,
    spread: &str,
    octave: i16,
) -> PyResult<String> {
    let spc: SpelledPitchClass = tonic.parse().map_err(to_py_err)?;
    let sd = SixthDimScale::new(spc, parse_kind(kind)?);
    let start = sd.chord_at(0, parse_spread(spread), octave);
    let tl = eval_movement_pattern(&start, &sd, dsl).map_err(to_py_err)?;
    let rows: Vec<(f64, f64, Vec<String>)> = tl
        .events()
        .iter()
        .map(|ev| {
            (
                ev.onset.to_f64(),
                ev.duration.to_f64(),
                ev.value.pitches().iter().map(|p| p.to_string()).collect(),
            )
        })
        .collect();
    serde_json::to_string(&rows).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (chord_symbol, drop_type="drop2", string_set=None))]
fn guitar_barry_voicings_json(
    chord_symbol: &str,
    drop_type: &str,
    string_set: Option<&str>,
) -> PyResult<String> {
    let dt = barry_core::GuitarDropType::from_str_loose(drop_type);
    let ss = barry_core::GuitarStringSet::from_str_for_drop(string_set, dt);
    let study = barry_core::solve_barry_guitar_voicings(chord_symbol, dt, ss).map_err(to_py_err)?;
    serde_json::to_string(&study).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (category="sixth_dim_inversion", difficulty=1, seed=42))]
fn generate_barry_drill_json(category: &str, difficulty: u8, seed: u32) -> PyResult<String> {
    let drill = barry_core::generate_barry_drill(category, difficulty, seed);
    serde_json::to_string(&drill).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (drill_json, answer_value="", played_midi_json="[]", prev_ease=2.5, prev_interval_days=0.0, prev_reps=0))]
fn grade_barry_drill_json(
    drill_json: &str,
    answer_value: &str,
    played_midi_json: &str,
    prev_ease: f64,
    prev_interval_days: f64,
    prev_reps: u32,
) -> PyResult<String> {
    let drill: barry_core::BarryDrill = serde_json::from_str(drill_json).map_err(to_py_err)?;
    let played_midi: Vec<u8> = serde_json::from_str(played_midi_json).unwrap_or_default();
    let grade = barry_core::grade_barry_drill(
        &drill,
        answer_value,
        &played_midi,
        prev_ease,
        prev_interval_days,
        prev_reps,
    )
    .map_err(to_py_err)?;
    serde_json::to_string(&grade).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (slug="autumn-leaves", comp="swing", seed=1, transpose=0))]
fn generate_concert_arrangement_json(
    slug: &str,
    comp: &str,
    seed: u64,
    transpose: i8,
) -> PyResult<String> {
    let req = JamRequest {
        song_slug: slug.into(),
        comp_style: CompingStyle::from_str_loose(comp),
        seed,
        transpose_semitones: transpose.clamp(-6, 6),
        ..JamRequest::default()
    };
    let concert = barry_core::generate_concert_arrangement(&req).map_err(to_py_err)?;
    serde_json::to_string(&concert).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (slug="autumn-leaves", seed=1, transpose=0))]
fn generate_ballad_rubato_json(slug: &str, seed: u64, transpose: i8) -> PyResult<String> {
    let req = JamRequest {
        song_slug: slug.into(),
        seed,
        transpose_semitones: transpose.clamp(-6, 6),
        ..JamRequest::default()
    };
    let chorus = barry_core::generate_ballad_rubato(&req).map_err(to_py_err)?;
    serde_json::to_string(&chorus).map_err(to_py_err)
}

#[pyfunction]
fn benchmark_corpus_json() -> PyResult<String> {
    let report = barry_core::run_dual_lens_corpus_benchmark();
    serde_json::to_string(&report).map_err(to_py_err)
}

#[pyfunction]
fn benchmark_corpus_markdown() -> String {
    barry_core::run_dual_lens_corpus_benchmark().to_markdown()
}

#[pyfunction]
#[pyo3(signature = (chord_symbol, key_str="C major", prev_chord=None))]
fn dual_geometry_frame_json(
    chord_symbol: &str,
    key_str: &str,
    prev_chord: Option<&str>,
) -> PyResult<String> {
    let frame = barry_core::dual_geometry_frame(chord_symbol, key_str, prev_chord)
        .map_err(to_py_err)?;
    serde_json::to_string(&frame).map_err(to_py_err)
}

#[pyfunction]
fn dual_geometry_progression_json(chart_text: &str) -> PyResult<String> {
    let prog = barry_core::dual_geometry_progression(chart_text).map_err(to_py_err)?;
    serde_json::to_string(&prog).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (player_density=0.5, player_syncopation=0.4, player_avg_midi=68.0, tempo_bpm=148.0))]
fn compute_reactive_band_advice_json(
    player_density: f64,
    player_syncopation: f64,
    player_avg_midi: f64,
    tempo_bpm: f64,
) -> PyResult<String> {
    let adv = barry_core::compute_reactive_comping(
        player_density,
        player_syncopation,
        player_avg_midi,
        tempo_bpm,
    );
    serde_json::to_string(&adv).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (tempo_bpm=148.0))]
fn adaptive_swing_profile_json(tempo_bpm: f64) -> PyResult<String> {
    let prof = barry_core::instrument_groove_profile(tempo_bpm);
    serde_json::to_string(&prof).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (slug="autumn-leaves", comp="swing", solo="bebop", seed=1, bpm=None, adaptive_swing=true))]
fn export_jam_midi2_bytes(
    slug: &str,
    comp: &str,
    solo: &str,
    seed: u64,
    bpm: Option<f64>,
    adaptive_swing: bool,
) -> PyResult<Vec<u8>> {
    let eff_swing = if adaptive_swing {
        bpm.map(barry_core::empirical_swing_ratio)
    } else {
        None
    };
    let req = JamRequest {
        song_slug: slug.into(),
        comp_style: CompingStyle::from_str_loose(comp),
        solo_mode: SoloMode::from_str_loose(solo),
        seed,
        bpm_override: bpm,
        swing_override: eff_swing,
        ..JamRequest::default()
    };
    let chorus = generate_jam_chorus(&req).map_err(to_py_err)?;
    let swing_ratio = if adaptive_swing {
        barry_core::empirical_swing_ratio(chorus.bpm)
    } else {
        chorus.swing_ratio
    };
    let evs: Vec<TimedEvent<NoteEvent>> = chorus
        .notes
        .iter()
        .map(|n| {
            let ch = barry_core::midi_channel_for_voice(n.voice_index, req.solo_mode);
            TimedEvent::new(
                n.onset,
                n.duration,
                NoteEvent::new(n.pitch, n.velocity)
                    .with_voice(n.voice_index)
                    .with_channel(ch),
            )
        })
        .collect();
    amadeus_io::encode_midi2_clip_bytes(
        &Timeline::from_events(evs),
        &EqualTemperament::default(),
        &amadeus_io::Midi2Options {
            bpm: chorus.bpm,
            ppq: 480,
            swing_ratio,
            group: 0,
        },
    )
    .map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (midi_notes, context_chord=None, next_chord=None))]
fn xray_polyphonic_voicing_json(
    midi_notes: Vec<u8>,
    context_chord: Option<&str>,
    next_chord: Option<&str>,
) -> PyResult<String> {
    let report = barry_core::xray_polyphonic_voicing(&midi_notes, context_chord, next_chord);
    serde_json::to_string(&report).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (slug="autumn-leaves", bar_index=0, piano_master=None, bass_feel="four-walk", motif_state_json=None, seed=1))]
fn generate_jam_bar_slice_json(
    slug: &str,
    bar_index: u32,
    piano_master: Option<&str>,
    bass_feel: &str,
    motif_state_json: Option<&str>,
    seed: u64,
) -> PyResult<String> {
    let req = JamRequest {
        song_slug: slug.into(),
        piano_master_style: piano_master.map(barry_core::PianoMasterStyle::from_str_loose),
        bass_feel: barry_core::BassFeelMode::from_str_loose(bass_feel),
        seed,
        ..JamRequest::default()
    };
    let prev: Option<barry_core::MotifState> = motif_state_json
        .filter(|s| !s.trim().is_empty())
        .and_then(|s| serde_json::from_str(s).ok());
    let mut slice =
        barry_core::generate_jam_bar_slice(&req, bar_index, prev.as_ref()).map_err(to_py_err)?;
    slice.motif_state_json = serde_json::to_string(&slice.motif_state).map_err(to_py_err)?;
    serde_json::to_string(&slice).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (input_text, threshold=0.55))]
fn reduce_dual_lens_hierarchy_json(input_text: &str, threshold: f64) -> PyResult<String> {
    let report = barry_core::reduce_dual_lens_hierarchy(input_text, threshold).map_err(to_py_err)?;
    serde_json::to_string(&report).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (content, format_hint=None))]
fn parse_abc_or_mei_to_dual_lens_json(
    content: &str,
    format_hint: Option<&str>,
) -> PyResult<String> {
    let trimmed = content.trim();
    let hint = format_hint.unwrap_or("").to_ascii_lowercase();
    let is_mei = hint == "mei" || trimmed.contains("<mei");
    let (fmt, title, key, meter, unrolled_measures, ptl) = if is_mei {
        let dec = amadeus_io::decode_mei(trimmed).map_err(to_py_err)?;
        let unrolled = dec.score.unroll_repeats();
        let um = unrolled.parts.first().map(|p| p.measures.len()).unwrap_or(0);
        let tl = unrolled.to_timeline().map_values(|sn| sn.pitch);
        let ptl = if tl.is_empty() {
            dec.timeline.map_values(|n| n.pitch)
        } else {
            tl
        };
        let k = amadeus_core::Key::new(
            SpelledPitchClass::from_fifths(dec.key_fifths.clamp(-7, 7)),
            amadeus_core::KeyMode::Major,
        );
        ("mei", dec.title, k, dec.meter, um, ptl)
    } else {
        let dec = amadeus_io::decode_abc(trimmed).map_err(to_py_err)?;
        let um = dec.unrolled_score.parts.first().map(|p| p.measures.len()).unwrap_or(0);
        let tl = dec.unrolled_score.to_timeline().map_values(|sn| sn.pitch);
        let ptl = if tl.is_empty() {
            dec.timeline.map_values(|n| n.pitch)
        } else {
            tl
        };
        ("abc", dec.title, dec.key, dec.meter, um, ptl)
    };
    let dl = compare_notes_dual_lens(&title, fmt, &ptl, Rational::from_int(2), None);
    let reduction = barry_core::reduce_dual_lens_timeline(&title, &ptl, &key, meter, 0.55);
    let payload = serde_json::json!({
        "format": fmt,
        "title": title,
        "key_label": key.to_string(),
        "unrolled_measures": unrolled_measures,
        "dual_lens": dl,
        "reduction": reduction,
    });
    serde_json::to_string(&payload).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (root_pc=0, scale_idx=0, mode_idx=0, active_midi=vec![]))]
fn render_barry_plug_gui_svg(
    root_pc: u8,
    scale_idx: u8,
    mode_idx: u8,
    active_midi: Vec<u8>,
) -> String {
    let snap = barry_core::barry_plug_gui_snapshot(root_pc, scale_idx, mode_idx, &active_midi, None);
    barry_core::render_barry_plug_gui_svg(&snap)
}

#[pyfunction]
fn call_barry_mcp_json(jsonrpc_request: &str) -> String {
    barry_mcp::handle_barry_mcp_jsonrpc(jsonrpc_request).unwrap_or_default()
}

#[pyfunction]
#[pyo3(signature = (chord_symbol, next_chord=None, tempo_bpm=152.0, temperature=0.85, seed=1))]
fn propose_constrained_sidecar_phrase_json(
    chord_symbol: &str,
    next_chord: Option<&str>,
    tempo_bpm: f64,
    temperature: f64,
    seed: u32,
) -> PyResult<String> {
    let rep = barry_ml::propose_constrained_sidecar_phrase(
        chord_symbol,
        next_chord,
        tempo_bpm,
        temperature,
        seed,
    )
    .map_err(to_py_err)?;
    serde_json::to_string(&rep).map_err(to_py_err)
}

#[pyfunction]
fn transcribe_wav_bytes_to_dual_lens_json(wav_bytes: &[u8]) -> PyResult<String> {
    let rep = barry_mcp::transcribe_wav_bytes_to_dual_lens(wav_bytes).map_err(to_py_err)?;
    serde_json::to_string(&rep).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (chart_text="Dm7 | G7 | Cmaj6 | A7", bpm=112.0))]
fn synthesize_demo_chord_progression_wav(chart_text: &str, bpm: f64) -> PyResult<Vec<u8>> {
    barry_mcp::synthesize_demo_chord_progression_wav(chart_text, bpm).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (room_seed=42, chart_text="autumn-leaves", bar_index=0, tempo_bpm=144.0, trade_bars=4, peers_json="[]"))]
fn jam_room_bar_frame_json(
    room_seed: u32,
    chart_text: &str,
    bar_index: u32,
    tempo_bpm: f64,
    trade_bars: u32,
    peers_json: &str,
) -> PyResult<String> {
    let peers: Vec<barry_core::JamRoomPeer> = if peers_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(peers_json).map_err(to_py_err)?
    };
    let frame = barry_core::jam_room_bar_frame(
        room_seed, chart_text, bar_index, tempo_bpm, trade_bars, &peers,
    )
    .map_err(to_py_err)?;
    serde_json::to_string(&frame).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (recorded_events_json, chart_text="| Cm7 | F7 | Bbmaj7 | Ebmaj7 |", tempo_bpm=136.0))]
fn export_jam_room_musicxml(
    recorded_events_json: &str,
    chart_text: &str,
    tempo_bpm: f64,
) -> PyResult<String> {
    barry_mcp::export_jam_room_musicxml(recorded_events_json, chart_text, tempo_bpm)
        .map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (byo_works=None))]
fn corpus_monograph_json(byo_works: Option<&str>) -> PyResult<String> {
    let extra = match byo_works {
        Some(raw) if !raw.trim().is_empty() => {
            barry_core::parse_byo_corpus_works(raw).map_err(to_py_err)?
        }
        _ => Vec::new(),
    };
    let report = barry_core::run_monograph_with_extra(&extra).map_err(to_py_err)?;
    serde_json::to_string(&report).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (byo_works=None))]
fn corpus_monograph_markdown(byo_works: Option<&str>) -> PyResult<String> {
    let extra = match byo_works {
        Some(raw) if !raw.trim().is_empty() => {
            barry_core::parse_byo_corpus_works(raw).map_err(to_py_err)?
        }
        _ => Vec::new(),
    };
    let report = barry_core::run_monograph_with_extra(&extra).map_err(to_py_err)?;
    Ok(report.to_markdown())
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Re-export the entire `amadeus` API inside the `barry` superset!
    amadeus_py::register_amadeus(m)?;
    m.add_function(wrap_pyfunction!(four_brothers, m)?)?;
    m.add_function(wrap_pyfunction!(map_chord, m)?)?;
    m.add_function(wrap_pyfunction!(harmonized_cycle, m)?)?;
    m.add_function(wrap_pyfunction!(play_cycle, m)?)?;
    m.add_function(wrap_pyfunction!(explain_borrow, m)?)?;
    m.add_function(wrap_pyfunction!(borrows, m)?)?;
    m.add_function(wrap_pyfunction!(descend_half_steps, m)?)?;
    m.add_function(wrap_pyfunction!(play_bebop_line, m)?)?;
    m.add_function(wrap_pyfunction!(reharmonize, m)?)?;
    m.add_function(wrap_pyfunction!(list_standards, m)?)?;
    m.add_function(wrap_pyfunction!(play_standard, m)?)?;
    m.add_function(wrap_pyfunction!(guitar_cycle, m)?)?;
    m.add_function(wrap_pyfunction!(contrary_cycle, m)?)?;
    m.add_function(wrap_pyfunction!(under_melody, m)?)?;
    m.add_function(wrap_pyfunction!(explain_voicing, m)?)?;
    m.add_function(wrap_pyfunction!(monk_corpus, m)?)?;
    m.add_function(wrap_pyfunction!(dominant_minors, m)?)?;
    m.add_function(wrap_pyfunction!(dominant_triads, m)?)?;
    m.add_function(wrap_pyfunction!(play_solo_piece, m)?)?;
    m.add_function(wrap_pyfunction!(chromatic_scale, m)?)?;
    m.add_function(wrap_pyfunction!(four_resolutions, m)?)?;
    m.add_function(wrap_pyfunction!(play_phrased_standard, m)?)?;
    m.add_function(wrap_pyfunction!(parse_chart_json, m)?)?;
    m.add_function(wrap_pyfunction!(chart_templates_json, m)?)?;
    m.add_function(wrap_pyfunction!(jam_chorus_json, m)?)?;
    m.add_function(wrap_pyfunction!(jam_midi_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(play_jam, m)?)?;
    m.add_function(wrap_pyfunction!(rosetta_explain_chord, m)?)?;
    m.add_function(wrap_pyfunction!(rosetta_modes_json, m)?)?;
    m.add_function(wrap_pyfunction!(rosetta_classical_json, m)?)?;
    m.add_function(wrap_pyfunction!(dual_lens_benchmarks_json, m)?)?;
    m.add_function(wrap_pyfunction!(compare_chart_json, m)?)?;
    m.add_function(wrap_pyfunction!(compare_midi_json, m)?)?;
    m.add_function(wrap_pyfunction!(compare_musicxml_json, m)?)?;
    m.add_function(wrap_pyfunction!(parse_ireal_url_json, m)?)?;
    m.add_function(wrap_pyfunction!(export_ireal_url_str, m)?)?;
    m.add_function(wrap_pyfunction!(parse_improvisor_ls_json, m)?)?;
    m.add_function(wrap_pyfunction!(export_improvisor_ls_str, m)?)?;
    m.add_function(wrap_pyfunction!(analyze_solo_weimar_json, m)?)?;
    m.add_function(wrap_pyfunction!(weimar_standard_json, m)?)?;
    m.add_function(wrap_pyfunction!(list_jazz_grammars_json, m)?)?;
    m.add_function(wrap_pyfunction!(list_bebop_cells_json, m)?)?;
    m.add_function(wrap_pyfunction!(generate_pcfg_solo_json, m)?)?;
    m.add_function(wrap_pyfunction!(realize_bebop_cell_json, m)?)?;
    m.add_function(wrap_pyfunction!(learn_grammar_from_take_json, m)?)?;
    m.add_function(wrap_pyfunction!(voice_lead_progression_json, m)?)?;
    m.add_function(wrap_pyfunction!(eval_movement_pattern_json, m)?)?;
    m.add_function(wrap_pyfunction!(guitar_barry_voicings_json, m)?)?;
    m.add_function(wrap_pyfunction!(generate_barry_drill_json, m)?)?;
    m.add_function(wrap_pyfunction!(grade_barry_drill_json, m)?)?;
    m.add_function(wrap_pyfunction!(generate_concert_arrangement_json, m)?)?;
    m.add_function(wrap_pyfunction!(generate_ballad_rubato_json, m)?)?;
    m.add_function(wrap_pyfunction!(benchmark_corpus_json, m)?)?;
    m.add_function(wrap_pyfunction!(benchmark_corpus_markdown, m)?)?;
    m.add_function(wrap_pyfunction!(dual_geometry_frame_json, m)?)?;
    m.add_function(wrap_pyfunction!(dual_geometry_progression_json, m)?)?;
    m.add_function(wrap_pyfunction!(compute_reactive_band_advice_json, m)?)?;
    m.add_function(wrap_pyfunction!(adaptive_swing_profile_json, m)?)?;
    m.add_function(wrap_pyfunction!(export_jam_midi2_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(xray_polyphonic_voicing_json, m)?)?;
    m.add_function(wrap_pyfunction!(generate_jam_bar_slice_json, m)?)?;
    m.add_function(wrap_pyfunction!(reduce_dual_lens_hierarchy_json, m)?)?;
    m.add_function(wrap_pyfunction!(parse_abc_or_mei_to_dual_lens_json, m)?)?;
    m.add_function(wrap_pyfunction!(render_barry_plug_gui_svg, m)?)?;
    m.add_function(wrap_pyfunction!(call_barry_mcp_json, m)?)?;
    m.add_function(wrap_pyfunction!(propose_constrained_sidecar_phrase_json, m)?)?;
    m.add_function(wrap_pyfunction!(transcribe_wav_bytes_to_dual_lens_json, m)?)?;
    m.add_function(wrap_pyfunction!(synthesize_demo_chord_progression_wav, m)?)?;
    m.add_function(wrap_pyfunction!(jam_room_bar_frame_json, m)?)?;
    m.add_function(wrap_pyfunction!(export_jam_room_musicxml, m)?)?;
    m.add_function(wrap_pyfunction!(corpus_monograph_json, m)?)?;
    m.add_function(wrap_pyfunction!(corpus_monograph_markdown, m)?)?;
    Ok(())
}
