//! Single-import Python superset bindings (`PyO3` `abi3-py311`) for `barry`.
//! Re-exports all `amadeus` types directly in the same extension module (zero cross-cdylib downcast issues!).

use amadeus_audio::{play_buffer, render_timeline, AuditionConfig, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline,
};
use amadeus_io::NoteEvent;
use barry_core::{
    all_borrows, arrange_solo_piano, barry_chromatic_scale, build_trio_arrangement,
    builtin_standards, contrary_motion_cycle, descend_with_half_steps, dominant_eight_triads,
    dominant_four_minors, explain_any_voicing, explain_as_borrow,
    four_brothers as core_four_brothers, four_resolutions_to_tonic, generate_bebop_line,
    generate_phrased_bebop_line, guitar_drop_cycle, lookup_solo_piece, lookup_standard,
    map_chord_to_scales, monk_voicing_corpus, move_under_melody, reharmonize_progression,
    BebopScaleFamily, ChromaticSkipStyle, SixthDimKind, SixthDimScale, SoloStyle, SpreadKind,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

fn to_py_err(e: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(e.to_string())
}

fn parse_kind(kind: &str) -> PyResult<SixthDimKind> {
    match kind.to_ascii_lowercase().as_str() {
        "major6" | "maj6" => Ok(SixthDimKind::Major6Dim),
        "minor6" | "min6" => Ok(SixthDimKind::Minor6Dim),
        "dom7" | "dominant7" => Ok(SixthDimKind::Dom7Dim),
        "dom7b5" | "7b5" => Ok(SixthDimKind::Dom7b5Dim),
        _ => Err(PyValueError::new_err(format!("unknown kind `{kind}`"))),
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
    Ok(())
}
