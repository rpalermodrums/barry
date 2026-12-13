use std::path::PathBuf;

use amadeus_audio::{play_buffer, render_timeline, AuditionConfig, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline,
};
use amadeus_io::{encode_midi_bytes, write_wav_file, MidiOptions, NoteEvent};
use barry_core::{
    all_borrows, analyze_progression, audit_melody, descend_with_half_steps, four_brothers,
    generate_bebop_line, map_chord_to_scales, reharmonize_progression, BebopScaleFamily,
    SixthDimKind, SixthDimScale, SpreadKind,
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

#[derive(Debug, Parser)]
#[command(name = "barry", about = "Barry Harris 6th-diminished & bebop theory CLI with instant audio")]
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
    },
    /// Show Barry Harris chord-to-6th-diminished mappings (Important Minor, Tritone's Minor, Four Brothers)
    Map {
        symbol: String,
    },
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
    /// Generate, audit, and play a swinging multi-bar Barry Harris bebop line over chord changes
    Line {
        #[arg(required = true)]
        chords: Vec<String>,
        #[arg(long, default_value = "A4")]
        start: String,
        #[arg(long, default_value_t = 4)]
        beats_per_chord: i64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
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
            if play || wav.is_some() || midi.is_some() {
                let tl = Timeline::from_events(events);
                emit(&tl, bpm, 0.5, 18.0, play, wav, midi, &sd.to_string())?;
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
                let tl = Timeline::from_events(events);
                emit(&tl, bpm, 0.5, 22.0, true, None, None, "borrow")?;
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
                emit(&tl, bpm, swing, 0.0, true, None, None, "descend")?;
            }
        }
        Command::Line {
            chords,
            start,
            beats_per_chord,
            seed,
            play,
            bpm,
            swing,
            wav,
            midi,
        } => {
            let prog = build_prog(&chords, beats_per_chord)?;
            let start_p: Pitch = start.parse()?;
            let line = generate_bebop_line(&prog, Meter::COMMON, start_p, seed)?;
            let mel_tl = line.timeline.map_values(|ap| ap.pitch);
            let audit = audit_melody(&mel_tl, &prog, Meter::COMMON);
            println!("Generated {} eighth notes | Downbeat chord-tone alignment: {:.0}%", line.timeline.len(), audit.downbeat_chord_tone_ratio * 100.0);
            for d in &line.devices_used {
                println!("  • {d}");
            }
            let notes: Vec<String> = line.timeline.events().iter().map(|e| e.value.pitch.to_string()).collect();
            println!("Notes: {}", notes.join(" "));
            if play || wav.is_some() || midi.is_some() {
                // Layer subtle comping chords underneath the bebop line so you hear harmony + line together!
                let mut combined = Vec::new();
                for ev in line.timeline.events() {
                    combined.push(TimedEvent::new(
                        ev.onset,
                        ev.duration,
                        NoteEvent::new(ev.value.pitch, 108).with_voice(4),
                    ));
                }
                for c_ev in prog.events() {
                    for (vi, p) in c_ev.value.default_voicing(3).into_iter().take(4).enumerate() {
                        combined.push(TimedEvent::new(
                            c_ev.onset,
                            c_ev.duration,
                            NoteEvent::new(p, 64).with_voice(vi),
                        ));
                    }
                }
                let tl = Timeline::from_events(combined);
                emit(&tl, bpm, swing, 0.0, play, wav, midi, "bebop-line")?;
            }
        }
        Command::Reharm { chords, beats_per_chord } => {
            let prog = build_prog(&chords, beats_per_chord)?;
            let analysis = analyze_progression(&prog);
            println!("=== Barry Harris Progression Analysis ===");
            for sp in &analysis.spans {
                println!(
                    "  beat {:>2}: {:<8} | parent: {:?} | scale: {}",
                    sp.onset,
                    sp.chord,
                    sp.diminished_parent,
                    sp.primary_scale.scale
                );
            }
            println!("\n=== Competing Reharmonization Candidates ===");
            for cand in reharmonize_progression(&prog) {
                let syms: Vec<String> = cand
                    .progression
                    .events()
                    .iter()
                    .map(|e| e.value.to_string())
                    .collect();
                println!("  [{:?}] {}", cand.technique, cand.label);
                println!("      {}", syms.join(" | "));
            }
        }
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
        println!("Wrote MIDI: {}", mp.display());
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
            println!("Wrote WAV:  {} ({:.2}s)", wp.display(), buf.duration_seconds());
        }
        if do_play {
            play_buffer(&buf)?;
        }
    }
    Ok(())
}
