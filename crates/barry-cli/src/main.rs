use std::path::PathBuf;

use amadeus_audio::{play_buffer, render_timeline, AuditionConfig, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline,
};
use amadeus_io::{
    encode_lilypond, encode_midi_bytes, encode_musicxml, write_wav_file, MidiOptions, NoteEvent,
};
use barry_core::{
    all_borrows, analyze_progression, audit_melody, build_trio_arrangement, builtin_standards,
    contrary_motion_cycle, descend_with_half_steps, four_brothers, generate_bebop_line,
    guitar_drop_cycle, harmonize_melody, lookup_standard, map_chord_to_scales, move_under_melody,
    reharmonize_progression, BebopScaleFamily, HarmonizeConfig, SixthDimKind, SixthDimScale,
    SpreadKind,
};
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum SpreadArg {
    Close,
    Drop2,
    Drop3,
    Drop24,
}

impl From<SpreadArg> for SpreadKind {
    fn from(s: SpreadArg) -> Self {
        match s {
            SpreadArg::Close => SpreadKind::Close,
            SpreadArg::Drop2 => SpreadKind::Drop2,
            SpreadArg::Drop3 => SpreadKind::Drop3,
            SpreadArg::Drop24 => SpreadKind::Drop24,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ScaleKindArg {
    Major6,
    Minor6,
    Dom7,
    Dom7b5,
}

impl From<ScaleKindArg> for SixthDimKind {
    fn from(k: ScaleKindArg) -> Self {
        match k {
            ScaleKindArg::Major6 => SixthDimKind::Major6Dim,
            ScaleKindArg::Minor6 => SixthDimKind::Minor6Dim,
            ScaleKindArg::Dom7 => SixthDimKind::Dom7Dim,
            ScaleKindArg::Dom7b5 => SixthDimKind::Dom7b5Dim,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum BebopFamilyArg {
    Dominant,
    Major,
    Minor6,
    Dorian,
}

impl From<BebopFamilyArg> for BebopScaleFamily {
    fn from(f: BebopFamilyArg) -> Self {
        match f {
            BebopFamilyArg::Dominant => BebopScaleFamily::Dominant,
            BebopFamilyArg::Major => BebopScaleFamily::Major,
            BebopFamilyArg::Minor6 => BebopScaleFamily::Minor6,
            BebopFamilyArg::Dorian => BebopScaleFamily::Dorian,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum SoloVoiceArg {
    All,
    Melody,
    Comp,
    Bass,
}

#[derive(Debug, Parser)]
#[command(name = "barry", about = "Barry Harris 6th-diminished & bebop theory CLI with instant jazz trio audio")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Inspect and play one of Barry Harris's 4 Scales of Chords (alternating Tonic <-> Dim7 inversions)
    Cycle {
        tonic: String,
        #[arg(long, value_enum, default_value_t = ScaleKindArg::Major6)]
        kind: ScaleKindArg,
        #[arg(long, value_enum, default_value_t = SpreadArg::Drop2)]
        spread: SpreadArg,
        #[arg(long, default_value_t = 4)]
        octave: i16,
        #[arg(long)]
        play: bool,
        #[arg(long, default_value_t = 128.0)]
        bpm: f64,
        #[arg(long)]
        wav: Option<PathBuf>,
        #[arg(long)]
        midi: Option<PathBuf>,
        #[arg(long)]
        musicxml: Option<PathBuf>,
        #[arg(long)]
        lilypond: Option<PathBuf>,
    },
    /// Show Alan Kingstone–style playable guitar Drop-2/Drop-3 chord boxes for a 6th-diminished cycle
    FretCycle {
        tonic: String,
        #[arg(long, value_enum, default_value_t = ScaleKindArg::Major6)]
        kind: ScaleKindArg,
        #[arg(long, value_enum, default_value_t = SpreadArg::Drop2)]
        spread: SpreadArg,
        #[arg(long, default_value_t = 3)]
        octave: i16,
        #[arg(long, default_value_t = 4)]
        max_span: u8,
    },
    /// Expand or contract voices in contrary motion through a 6th-diminished scale
    Contrary {
        tonic: String,
        #[arg(long, value_enum, default_value_t = ScaleKindArg::Major6)]
        kind: ScaleKindArg,
        #[arg(long, value_enum, default_value_t = SpreadArg::Drop2)]
        spread: SpreadArg,
        #[arg(long, default_value_t = 4)]
        steps: usize,
        #[arg(long)]
        play: bool,
        #[arg(long, default_value_t = 112.0)]
        bpm: f64,
    },
    /// Static-melody inner-voice movement: keep melody fixed while 3 lower voices move through 6th-dim
    UnderMelody {
        tonic: String,
        #[arg(long, value_enum, default_value_t = ScaleKindArg::Major6)]
        kind: ScaleKindArg,
        #[arg(long, value_enum, default_value_t = SpreadArg::Drop2)]
        spread: SpreadArg,
        #[arg(long, default_value_t = 4)]
        steps: usize,
        #[arg(long)]
        play: bool,
        #[arg(long, default_value_t = 104.0)]
        bpm: f64,
    },
    /// Show Barry Harris chord-to-6th-diminished mappings (Important Minor, Tritone's Minor, Four Brothers)
    Map { symbol: String },
    /// Enumerate (and optionally play) 1/2/3-note borrowings inside a 6th-diminished scale
    Borrow {
        tonic: String,
        #[arg(long, value_enum, default_value_t = ScaleKindArg::Major6)]
        kind: ScaleKindArg,
        #[arg(long, default_value_t = 1)]
        count: u8,
        #[arg(long, value_enum, default_value_t = SpreadArg::Drop2)]
        spread: SpreadArg,
        #[arg(long)]
        play: bool,
        #[arg(long, default_value_t = 110.0)]
        bpm: f64,
    },
    /// Run Barry Harris's descending half-step rule and verify downbeat chord-tone parity
    Descend {
        tonic: String,
        #[arg(long, value_enum, default_value_t = BebopFamilyArg::Dominant)]
        family: BebopFamilyArg,
        #[arg(long)]
        start: String,
        #[arg(long, default_value_t = 9)]
        notes: usize,
        #[arg(long)]
        hs: Option<u8>,
        #[arg(long)]
        play: bool,
        #[arg(long, default_value_t = 180.0)]
        bpm: f64,
        #[arg(long, default_value_t = 0.62)]
        swing: f64,
    },
    /// Generate, audit, and play a 3-part jazz trio (walking bass + Drop-2 comp + bebop solo) over changes
    Line {
        #[arg(required = true)]
        chords: Vec<String>,
        #[arg(long, default_value = "A4")]
        start: String,
        #[arg(long, default_value_t = 4)]
        beats_per_chord: i64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, value_enum, default_value_t = SoloVoiceArg::All)]
        solo_voice: SoloVoiceArg,
        #[arg(long)]
        play: bool,
        #[arg(long, default_value_t = 185.0)]
        bpm: f64,
        #[arg(long, default_value_t = 0.62)]
        swing: f64,
        #[arg(long)]
        wav: Option<PathBuf>,
        #[arg(long)]
        midi: Option<PathBuf>,
        #[arg(long)]
        musicxml: Option<PathBuf>,
        #[arg(long)]
        lilypond: Option<PathBuf>,
    },
    /// Play, analyze, harmonize, or solo over built-in Barry Harris standards (autumn-leaves, rhythm-changes, all-the-things, jazz-blues, cherokee-bridge)
    Standard {
        name: Option<String>,
        #[arg(long)]
        list: bool,
        #[arg(long)]
        harmonize: bool,
        #[arg(long)]
        reharm: bool,
        #[arg(long, value_enum, default_value_t = SoloVoiceArg::All)]
        solo_voice: SoloVoiceArg,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long)]
        bpm: Option<f64>,
        #[arg(long, default_value_t = 0.62)]
        swing: f64,
        #[arg(long)]
        play: bool,
        #[arg(long)]
        wav: Option<PathBuf>,
        #[arg(long)]
        midi: Option<PathBuf>,
        #[arg(long)]
        musicxml: Option<PathBuf>,
        #[arg(long)]
        lilypond: Option<PathBuf>,
    },
    /// Show Barry Harris progression analysis and competing reharmonization candidates
    Reharm {
        #[arg(required = true)]
        chords: Vec<String>,
        #[arg(long, default_value_t = 4)]
        beats_per_chord: i64,
    },
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Command::Cycle {
            tonic,
            kind,
            spread,
            octave,
            play,
            bpm,
            wav,
            midi,
            musicxml,
            lilypond,
        } => {
            let spc: SpelledPitchClass = tonic.parse()?;
            let sd = SixthDimScale::new(spc, kind.into());
            let cycle = sd.harmonized_cycle(spread.into(), octave);
            println!("Scale:     {sd}");
            println!("Tonic:     {}   |   Passing Dim7: {}", sd.tonic_chord(), sd.diminished_chord());
            let mut events = Vec::new();
            for (i, v) in cycle.iter().enumerate() {
                let role = if i % 2 == 0 { "Tonic" } else { "Dim7 " };
                println!("  step {i} [{role}]: {v}");
                let onset = Rational::from_int(i as i64);
                for (vi, &p) in v.pitches().iter().enumerate() {
                    events.push(TimedEvent::new(onset, Rational::ONE, NoteEvent::new(p, 92).with_voice(vi)));
                }
            }
            if play || wav.is_some() || midi.is_some() || musicxml.is_some() || lilypond.is_some() {
                let tl = Timeline::from_events(events);
                emit(&tl, bpm, 0.5, 18.0, play, wav, midi, musicxml, lilypond, &sd.to_string())?;
            }
        }
        Command::FretCycle {
            tonic,
            kind,
            spread,
            octave,
            max_span,
        } => {
            let spc: SpelledPitchClass = tonic.parse()?;
            let sd = SixthDimScale::new(spc, kind.into());
            println!("Guitar {:?} Cycle for {sd}:", spread);
            for (i, (v, fing)) in guitar_drop_cycle(&sd, spread.into(), octave, max_span)
                .into_iter()
                .enumerate()
            {
                let role = if i % 2 == 0 { "Tonic" } else { "Dim7 " };
                let f_str = fing
                    .map(|f| f.to_string())
                    .unwrap_or_else(|| "(out of span)".into());
                println!("  step {i} [{role}]: {:<22}  ->  {f_str}", v.to_string());
            }
        }
        Command::Contrary {
            tonic,
            kind,
            spread,
            steps,
            play,
            bpm,
        } => {
            let spc: SpelledPitchClass = tonic.parse()?;
            let sd = SixthDimScale::new(spc, kind.into());
            let seq = contrary_motion_cycle(&sd, spread.into(), 4, steps, true);
            println!("Contrary-Motion Expansion ({sd}):");
            let mut events = Vec::new();
            for (i, v) in seq.iter().enumerate() {
                println!("  step {i}: {v}  (span = {} semitones)", v.span_semitones());
                let onset = Rational::from_int((i * 2) as i64);
                for (vi, &p) in v.pitches().iter().enumerate() {
                    events.push(TimedEvent::new(onset, Rational::from_int(2), NoteEvent::new(p, 92).with_voice(vi)));
                }
            }
            if play {
                emit(&Timeline::from_events(events), bpm, 0.5, 20.0, true, None, None, None, None, "contrary")?;
            }
        }
        Command::UnderMelody {
            tonic,
            kind,
            spread,
            steps,
            play,
            bpm,
        } => {
            let spc: SpelledPitchClass = tonic.parse()?;
            let sd = SixthDimScale::new(spc, kind.into());
            let start = sd.chord_at(0, spread.into(), 4);
            let seq = move_under_melody(&start, &sd, steps, -1);
            println!("Static-Melody Inner Movement (pinned top = {}) in {sd}:", start.top());
            let mut events = Vec::new();
            for (i, v) in seq.iter().enumerate() {
                println!("  step {i}: {v}");
                let onset = Rational::from_int((i * 2) as i64);
                for (vi, &p) in v.pitches().iter().enumerate() {
                    events.push(TimedEvent::new(onset, Rational::from_int(2), NoteEvent::new(p, 92).with_voice(vi)));
                }
            }
            if play {
                emit(&Timeline::from_events(events), bpm, 0.5, 22.0, true, None, None, None, None, "under-melody")?;
            }
        }
        Command::Map { symbol } => {
            let chord: Chord = symbol.parse()?;
            println!("Barry Harris Mappings for {chord}:");
            for (i, m) in map_chord_to_scales(&chord).iter().enumerate() {
                println!("  {}. {:<28} [{:?}] — {}", i + 1, m.scale.to_string(), m.role, m.rationale);
            }
            if let Some(brothers) = four_brothers(&chord) {
                let names: Vec<String> = brothers.iter().map(|c| c.to_string()).collect();
                println!("Four Brothers: {}", names.join("  ·  "));
            }
        }
        Command::Borrow {
            tonic,
            kind,
            count,
            spread,
            play,
            bpm,
        } => {
            let spc: SpelledPitchClass = tonic.parse()?;
            let sd = SixthDimScale::new(spc, kind.into());
            let base = sd.chord_at(0, spread.into(), 4);
            let borrows = all_borrows(&base, &sd, count);
            println!("Base voicing ({sd}): {base}");
            let mut events = Vec::new();
            for (i, b) in borrows.iter().take(8).enumerate() {
                let sym = b.detected_symbol.as_deref().unwrap_or("color");
                println!("  borrow #{:<2} ({} note(s)) -> {}  [{}]", i + 1, b.borrow_count, b.voicing, sym);
                let onset = Rational::from_int((i * 2) as i64);
                for (vi, &p) in b.voicing.pitches().iter().enumerate() {
                    events.push(TimedEvent::new(onset, Rational::from_int(2), NoteEvent::new(p, 92).with_voice(vi)));
                }
            }
            if play && !events.is_empty() {
                emit(&Timeline::from_events(events), bpm, 0.5, 22.0, true, None, None, None, None, "borrow")?;
            }
        }
        Command::Descend {
            tonic,
            family,
            start,
            notes,
            hs,
            play,
            bpm,
            swing,
        } => {
            let spc: SpelledPitchClass = tonic.parse()?;
            let start_p: Pitch = start.parse()?;
            let phrase = descend_with_half_steps(spc, family.into(), start_p, notes, hs)?;
            println!("Device: {}", phrase.device);
            println!("Downbeat chord-tone lock: {:.0}%", phrase.downbeat_chord_tone_ratio * 100.0);
            let line: Vec<String> = phrase
                .timeline
                .events()
                .iter()
                .map(|e| format!("{}({:?})", e.value.pitch, e.value.role))
                .collect();
            println!("Line: {}", line.join(" -> "));
            if play {
                let tl = phrase.timeline.map_values(|ap| NoteEvent::new(ap.pitch, 98));
                emit(&tl, bpm, swing, 0.0, true, None, None, None, None, "descend")?;
            }
        }
        Command::Line {
            chords,
            start,
            beats_per_chord,
            seed,
            solo_voice,
            play,
            bpm,
            swing,
            wav,
            midi,
            musicxml,
            lilypond,
        } => {
            let prog = build_prog(&chords, beats_per_chord)?;
            let start_p: Pitch = start.parse()?;
            run_trio_line(&prog, start_p, seed, solo_voice, bpm, swing, play, wav, midi, musicxml, lilypond, "bebop-line")?;
        }
        Command::Standard {
            name,
            list,
            harmonize,
            reharm,
            solo_voice,
            seed,
            bpm,
            swing,
            play,
            wav,
            midi,
            musicxml,
            lilypond,
        } => {
            if list || name.is_none() {
                println!("Built-in Barry Harris Pedagogical Standards:");
                for s in builtin_standards() {
                    let has_mel = if s.melody.is_some() { " + melody" } else { "" };
                    println!(
                        "  {:<18} {:<40} ({}, {:.0} BPM{})",
                        s.slug, s.title, s.key_name, s.default_bpm, has_mel
                    );
                }
                return Ok(());
            }
            let std = lookup_standard(name.as_deref().unwrap())
                .ok_or("unknown standard; run `barry standard --list`")?;
            let tempo = bpm.unwrap_or(std.default_bpm);
            println!("=== {} ({}, {:.0} BPM) ===", std.title, std.key_name, tempo);

            if reharm {
                for cand in reharmonize_progression(&std.progression) {
                    let syms: Vec<String> = cand.progression.events().iter().map(|e| e.value.to_string()).collect();
                    println!("  [{:?}] {}", cand.technique, cand.label);
                    println!("      {}", syms.join(" | "));
                }
                return Ok(());
            }

            if harmonize {
                let mel = std.melody.as_ref().ok_or("this standard does not include a built-in head melody; omit --harmonize to generate a bebop trio")?;
                let res = harmonize_melody(mel, &std.progression, &HarmonizeConfig::default())?;
                println!(
                    "Drop-2 6th-Diminished Harmonization | L1={} semitones | contrary pairs={}",
                    res.total_l1_motion, res.total_contrary_pairs
                );
                let mut evs = Vec::new();
                for slice in res.timeline.events() {
                    println!(
                        "  beat {:>4}: top {:<4} -> {}  ({})",
                        slice.onset, slice.value.melody_pitch, slice.value.voicing, slice.value.scale
                    );
                    for (vi, &p) in slice.value.voicing.pitches().iter().enumerate() {
                        evs.push(TimedEvent::new(slice.onset, slice.duration, NoteEvent::new(p, 92).with_voice(vi)));
                    }
                }
                if play || wav.is_some() || midi.is_some() || musicxml.is_some() || lilypond.is_some() {
                    emit(&Timeline::from_events(evs), tempo, swing, 18.0, play, wav, midi, musicxml, lilypond, &std.slug)?;
                }
                return Ok(());
            }

            run_trio_line(
                &std.progression,
                std.start_solo_pitch,
                seed,
                solo_voice,
                tempo,
                swing,
                play,
                wav,
                midi,
                musicxml,
                lilypond,
                &std.slug,
            )?;
        }
        Command::Reharm { chords, beats_per_chord } => {
            let prog = build_prog(&chords, beats_per_chord)?;
            let analysis = analyze_progression(&prog);
            println!("=== Barry Harris Progression Analysis ===");
            for sp in &analysis.spans {
                println!(
                    "  beat {:>2}: {:<8} | parent: {:?} | scale: {}",
                    sp.onset, sp.chord, sp.diminished_parent, sp.primary_scale.scale
                );
            }
            println!("\n=== Competing Reharmonization Candidates ===");
            for cand in reharmonize_progression(&prog) {
                let syms: Vec<String> = cand.progression.events().iter().map(|e| e.value.to_string()).collect();
                println!("  [{:?}] {}", cand.technique, cand.label);
                println!("      {}", syms.join(" | "));
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_trio_line(
    prog: &Timeline<Chord>,
    start_p: Pitch,
    seed: u64,
    solo_voice: SoloVoiceArg,
    bpm: f64,
    swing: f64,
    play: bool,
    wav: Option<PathBuf>,
    midi: Option<PathBuf>,
    musicxml: Option<PathBuf>,
    lilypond: Option<PathBuf>,
    title: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let line = generate_bebop_line(prog, Meter::COMMON, start_p, seed)?;
    let mel_tl = line.timeline.map_values(|ap| ap.pitch);
    let audit = audit_melody(&mel_tl, prog, Meter::COMMON);
    println!(
        "Bebop Solo: {} eighth notes | Downbeat chord-tone alignment: {:.0}% ({}/{})",
        line.timeline.len(),
        audit.downbeat_chord_tone_ratio * 100.0,
        audit.chord_tone_downbeats,
        audit.total_downbeats
    );
    for d in line.devices_used.iter().take(12) {
        println!("  • {d}");
    }

    if play || wav.is_some() || midi.is_some() || musicxml.is_some() || lilypond.is_some() {
        let trio = build_trio_arrangement(prog, &line, SpreadKind::Drop2);
        let mut combined = Vec::new();
        if matches!(solo_voice, SoloVoiceArg::All | SoloVoiceArg::Melody) {
            for ev in trio.melody.events() {
                combined.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value.pitch, 108).with_voice(5)));
            }
        }
        if matches!(solo_voice, SoloVoiceArg::All | SoloVoiceArg::Comp) {
            for ev in trio.comp.events() {
                for (vi, &p) in ev.value.pitches().iter().enumerate() {
                    combined.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(p, 64).with_voice(1 + vi)));
                }
            }
        }
        if matches!(solo_voice, SoloVoiceArg::All | SoloVoiceArg::Bass) {
            for ev in trio.bass.events() {
                combined.push(TimedEvent::new(ev.onset, ev.duration, NoteEvent::new(ev.value, 86).with_voice(0)));
            }
        }
        emit(&Timeline::from_events(combined), bpm, swing, 0.0, play, wav, midi, musicxml, lilypond, title)?;
    }
    Ok(())
}

fn build_prog(symbols: &[String], beats_per_chord: i64) -> Result<Timeline<Chord>, Box<dyn std::error::Error>> {
    let mut events = Vec::new();
    let dur = Rational::from_int(beats_per_chord.max(1));
    for (i, s) in symbols.iter().enumerate() {
        events.push(TimedEvent::new(Rational::from_int(i as i64) * dur, dur, s.parse::<Chord>()?));
    }
    Ok(Timeline::from_events(events))
}

#[allow(clippy::too_many_arguments)]
fn emit(
    timeline: &Timeline<NoteEvent>,
    bpm: f64,
    swing_ratio: f64,
    strum_ms: f64,
    do_play: bool,
    wav_path: Option<PathBuf>,
    midi_path: Option<PathBuf>,
    musicxml_path: Option<PathBuf>,
    lilypond_path: Option<PathBuf>,
    track_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(mp) = midi_path {
        let bytes = encode_midi_bytes(
            timeline,
            &MidiOptions {
                bpm,
                swing_ratio,
                track_name: track_name.to_string(),
                ..Default::default()
            },
        )?;
        std::fs::write(&mp, bytes)?;
        println!("Wrote MIDI:     {}", mp.display());
    }
    if let Some(xp) = musicxml_path {
        std::fs::write(&xp, encode_musicxml(timeline, track_name, Meter::COMMON, 0))?;
        println!("Wrote MusicXML: {}", xp.display());
    }
    if let Some(lp) = lilypond_path {
        std::fs::write(&lp, encode_lilypond(timeline, track_name, Meter::COMMON, bpm.round() as u16))?;
        println!("Wrote LilyPond: {}", lp.display());
    }
    if do_play || wav_path.is_some() {
        let cfg = AuditionConfig {
            bpm,
            swing_ratio,
            strum_ms,
            patch: SynthPatch::ElectricPiano,
            ..Default::default()
        };
        let buf = render_timeline(timeline, &cfg, &EqualTemperament::default());
        if let Some(wp) = wav_path {
            write_wav_file(&wp, &buf.samples, buf.sample_rate, 2)?;
            println!("Wrote WAV:      {} ({:.2}s)", wp.display(), buf.duration_seconds());
        }
        if do_play {
            play_buffer(&buf)?;
        }
    }
    Ok(())
}
