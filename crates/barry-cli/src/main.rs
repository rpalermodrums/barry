use std::path::PathBuf;

use amadeus_audio::{play_buffer, render_timeline, AuditionConfig, DrumGroove, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline,
};
use amadeus_io::{
    decode_midi_pitched, decode_musicxml, encode_lilypond, encode_midi_bytes, encode_musicxml,
    write_wav_file, MidiOptions, NoteEvent,
};
use barry_core::{
    all_borrows, analyze_progression, arrange_solo_piano, audit_melody, build_trio_arrangement,
    builtin_chart_templates, builtin_dual_lens_benchmarks, builtin_solo_pieces, builtin_standards,
    classical_rosetta_catalog, compare_chart_dual_lens, compare_notes_dual_lens,
    contrary_motion_cycle, descend_with_half_steps, dominant_eight_triads, dominant_four_minors,
    explain_any_voicing, explain_chord_via_rosetta, four_brothers, generate_bebop_line,
    generate_jam_chorus, guitar_drop_cycle, harmonize_melody, lookup_solo_piece, lookup_standard,
    map_chord_to_scales, modal_rosetta_catalog, monk_voicing_corpus, move_under_melody,
    parse_custom_chart, reharmonize_progression, BebopScaleFamily, CompingStyle, FrontlineMode,
    HarmonizeConfig, JamRequest, LensRelation, SixthDimKind, SixthDimScale, SoloMode, SoloStretch,
    SoloStyle, SpreadKind, TasteProfile,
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
    /// Theory of Theories Universal Voicing X-Ray: decompose ANY 2-10 note voicing via Barry Harris Genesis & Monk Retained Borrows
    Xray {
        #[arg(required = true)]
        pitches: Vec<String>,
        #[arg(long)]
        play: bool,
    },
    /// Inspect (and audition) all 10 canonical Thelonious Monk solo voicings proved inside Barry Harris's Theory of Theories
    Monk {
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        play: bool,
    },
    /// Show all 4 Minor-6th Scales and all 8 Upper-Structure Triads derived from a Dominant 7th's Diminished Parent
    Lattice {
        symbol: String,
    },
    /// Arrange & play a two-hand solo piano chord-melody study (`ruby-ballad`, `midnight-study`, `coltrane-lattice`)
    Solo {
        piece: Option<String>,
        #[arg(long, default_value = "monk")]
        style: String,
        #[arg(long)]
        play: bool,
        #[arg(long)]
        bpm: Option<f64>,
    },
    /// Parse ANY custom jazz chord chart (Real Book / iReal style), print Barry Harmonic X-Ray, and optionally jam/export WAV or 5-channel MIDI!
    Chart {
        /// Inline chord chart string (e.g. `| Dm7 | G7 | Cmaj7 | A7alt |`), or omit with `--file` / `--template`
        text: Option<String>,
        /// Read chart text from a file
        #[arg(long)]
        file: Option<PathBuf>,
        /// Load a built-in starter template (`blue-bossa`, `satin-doll`, `solar`, `moments-notice`, `another-you`, `c-minor-blues`)
        #[arg(long)]
        template: Option<String>,
        /// List available chart starter templates
        #[arg(long)]
        list_templates: bool,
        #[arg(long, default_value = "swing")]
        comp: String,
        #[arg(long, default_value = "bebop")]
        solo: String,
        #[arg(long, default_value = "storyteller")]
        taste: String,
        #[arg(long, default_value = "single")]
        frontline: String,
        #[arg(long, default_value = "auto")]
        stretch: String,
        #[arg(long, default_value_t = 1)]
        chorus: u32,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long)]
        bpm: Option<f64>,
        #[arg(long)]
        play: bool,
        #[arg(long)]
        wav: Option<PathBuf>,
        #[arg(long)]
        midi: Option<PathBuf>,
    },
    /// Full v6/v7 Barry Ensemble Jam (Taste Critic, 5 Frontline Modes, GO HARD, 5-channel DAW MIDI & WAV)
    Jam {
        #[arg(default_value = "autumn-leaves")]
        slug: String,
        #[arg(long, default_value = "swing")]
        comp: String,
        #[arg(long, default_value = "bebop")]
        solo: String,
        #[arg(long, default_value = "storyteller")]
        taste: String,
        #[arg(long, default_value = "single")]
        frontline: String,
        #[arg(long, default_value = "auto")]
        stretch: String,
        #[arg(long, default_value_t = 1)]
        chorus: u32,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value_t = 0)]
        transpose: i8,
        #[arg(long)]
        bpm: Option<f64>,
        #[arg(long)]
        play: bool,
        #[arg(long)]
        wav: Option<PathBuf>,
        #[arg(long)]
        midi: Option<PathBuf>,
    },
    /// Barry Harris "Theory of Theories" Rosetta Stone: translate Berklee modes, classical cadences, or any chord
    Rosetta {
        #[arg(long, default_value = "C")]
        tonic: String,
        /// Explain any chord symbol via Barry's Rosetta Stone (e.g. `G7alt`, `Dm7b5`, `Fmaj7#11`)
        #[arg(long)]
        chord: Option<String>,
        /// Show all 14 Berklee Modes -> Barry Harris translations
        #[arg(long)]
        modes: bool,
        /// Show all 7 Classical Chromatic Harmony -> Barry Harris cadences (Fr+6, Ger+6, Neapolitan, etc.)
        #[arg(long)]
        classical: bool,
    },
    /// Dual-Lens Head-to-Head Comparison (`amadeus` Functional/Tonnetz vs. `barry` 6th-Dim/Parents) on any MIDI, MusicXML, chart, or benchmark
    Compare {
        /// Built-in benchmark (`giant-steps`, `chopin-em-prelude`, `bach-chromatic-chorale`, `all-the-things-16`, `round-midnight`, `gospel-backdoor`)
        #[arg(long)]
        benchmark: Option<String>,
        /// Analyze any `.mid`, `.musicxml`, `.xml`, or `.txt` chart file
        #[arg(long)]
        file: Option<PathBuf>,
        /// Inline chord chart string (e.g. `| Cm7 | F7 | Bbmaj7 | Ebmaj7 |`)
        chart: Option<String>,
        /// Window size in beats when segmenting raw MIDI/MusicXML notes
        #[arg(long, default_value_t = 2)]
        window_beats: i64,
        /// List all 6 cross-genre Dual-Lens benchmarks
        #[arg(long)]
        list: bool,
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
        Command::Xray { pitches, play } => {
            let parsed: Vec<Pitch> = pitches.iter().map(|s| s.parse()).collect::<Result<_, _>>()?;
            let proof = explain_any_voicing(&parsed);
            println!("Voicing:       [ {} ]", proof.input_pitches.join(" "));
            println!("Detected:      {}", proof.detected_chord.as_deref().unwrap_or("Color Voicing"));
            println!("Signature:     {}", proof.style_signature);
            println!("LH Anchor:     {:?} [ {} ] | RH [ {} ]", proof.lh_anchor, proof.lh_pitches.join(" "), proof.rh_pitches.join(" "));
            println!("Best Scale:    {} ({}% coverage)", proof.best_scale, proof.scale_coverage_pct);
            println!("Bipolar Proof: {}", proof.bipolar_origin.explanation);
            println!("WT Split:      W0={} / W1={} (pure={})", proof.whole_tone_split.0, proof.whole_tone_split.1, proof.is_pure_whole_tone);
            for rub in &proof.retained_borrows {
                println!("  [MONK RUB] {}", rub.explanation);
            }
            println!("Clean Barry:   [ {} ]", proof.clean_barry_counterpart.join(" "));
            if play {
                let evs = parsed.into_iter().enumerate()
                    .map(|(i, p)| TimedEvent::new(Rational::ZERO, Rational::from_int(3), NoteEvent::new(p, 94).with_voice(i)))
                    .collect();
                emit(&Timeline::from_events(evs), 90.0, 0.5, 14.0, true, None, None, None, None, "xray")?;
            }
        }
        Command::Monk { id, play } => {
            let corpus = monk_voicing_corpus();
            if let Some(target_id) = id {
                let item = corpus.into_iter().find(|c| c.id == target_id)
                    .ok_or_else(|| format!("unknown Monk study `{target_id}`"))?;
                println!("{} ({})", item.title, item.tune_inspiration);
                println!("  Pitches:    [ {} ]", item.pitches.join(" "));
                println!("  Insight:    {}", item.monk_insight);
                println!("  Proof:      {}", item.proof.summary);
                if play {
                    let parsed: Vec<Pitch> = item.pitches.iter().map(|s| s.parse()).collect::<Result<_, _>>()?;
                    let evs = parsed.into_iter().enumerate()
                        .map(|(i, p)| TimedEvent::new(Rational::ZERO, Rational::from_int(3), NoteEvent::new(p, 94).with_voice(i)))
                        .collect();
                    emit(&Timeline::from_events(evs), 86.0, 0.5, 14.0, true, None, None, None, None, &item.id)?;
                }
            } else {
                println!("=== Canonical Thelonious Monk Solo Voicings (Barry Harris Proofs) ===");
                for item in corpus {
                    println!("  {:<25} | {:<18} | {}", item.id, item.tune_inspiration, item.proof.style_signature);
                }
            }
        }
        Command::Lattice { symbol } => {
            let chord: Chord = symbol.parse()?;
            println!("=== Barry Harris 4 Minors for {chord} ===");
            for m in dominant_four_minors(&chord) {
                println!("  {:<8} ({:?}): {}", m.minor6_symbol, m.role, m.tensions_over_dom);
            }
            println!("\n=== 8 Upper-Structure Triads from Single Diminished Parent ===");
            for t in dominant_eight_triads(&chord) {
                println!("  {:<4} ({:?}): {}", t.symbol, t.direction, t.upper_structure_label);
            }
        }
        Command::Solo { piece, style, play, bpm } => {
            let Some(slug) = piece else {
                println!("Built-in two-hand solo piano studies:");
                for p in builtin_solo_pieces() {
                    println!("  {:<18} | {} ({})", p.slug, p.title, p.key_name);
                }
                return Ok(());
            };
            let p = lookup_solo_piece(&slug).ok_or_else(|| format!("unknown solo piece `{slug}`"))?;
            let st = match style.to_ascii_lowercase().as_str() {
                "monk" => SoloStyle::MonkBite,
                "locked" => SoloStyle::LockedHands,
                _ => SoloStyle::CleanBarry,
            };
            let arr = arrange_solo_piano(&p, st);
            println!("{} — Style: {:?} (rubs={}, inner_motion={})", p.title, arr.style, arr.retained_rub_count, arr.inner_motion_count);
            let mut evs = Vec::new();
            for sl in &arr.slices {
                println!("  beat {:>4.1} [{:<9}] mel={:<4} | LH={:?} RH={:?} | {}", sl.onset.to_f64(), sl.chord_symbol, sl.melody_pitch.to_string(),
                    sl.lh_pitches.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
                    sl.rh_pitches.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
                    sl.technique);
                for (i, &pt) in sl.lh_pitches.iter().enumerate() {
                    evs.push(TimedEvent::new(sl.onset, sl.duration + Rational::EIGHTH, NoteEvent::new(pt, 84).with_voice(i)));
                }
                let n = sl.rh_pitches.len();
                for (i, &pt) in sl.rh_pitches.iter().enumerate() {
                    let vel = if i + 1 == n { 104 } else { 76 };
                    evs.push(TimedEvent::new(sl.onset, sl.duration, NoteEvent::new(pt, vel).with_voice(4 + i)));
                }
            }
            if play {
                emit(&Timeline::from_events(evs), bpm.unwrap_or(p.default_bpm), p.swing, 8.0, true, None, None, None, None, &p.slug)?;
            }
        }
        Command::Chart {
            text,
            file,
            template,
            list_templates,
            comp,
            solo,
            taste,
            frontline,
            stretch,
            chorus,
            seed,
            bpm,
            play,
            wav,
            midi,
        } => {
            let templates = builtin_chart_templates();
            if list_templates {
                println!("Built-in Custom Chart Starter Templates:");
                for t in &templates {
                    println!("  {:<18} {:<34} ({:.0} BPM · {})", t.slug, t.title, t.bpm, t.groove);
                }
                return Ok(());
            }
            let raw_text = if let Some(tpl_slug) = template {
                templates
                    .into_iter()
                    .find(|t| t.slug.eq_ignore_ascii_case(&tpl_slug))
                    .ok_or_else(|| format!("unknown template `{tpl_slug}` — use `--list-templates`"))?
                    .chart_text
            } else if let Some(path) = file {
                std::fs::read_to_string(&path)?
            } else if let Some(inline) = text {
                inline
            } else {
                return Err("provide an inline chart string, `--file <path>`, or `--template <slug>`".into());
            };

            let parsed = parse_custom_chart(&raw_text)?;
            println!(
                "Chart: {} | Key: {} | {} bars ({:.0} beats) | {:.0} BPM",
                parsed.title, parsed.key_label, parsed.total_bars, parsed.total_beats, parsed.default_bpm
            );
            println!("Barry Harris Harmonic X-Ray:");
            for b in &parsed.bars {
                println!(
                    "  Bar {:>2} [{:<3}] {:<10} ({:.0}b) → {:<22} | {:<18} | {}",
                    b.bar_index + 1,
                    b.section_label,
                    b.chord_symbol,
                    b.duration_beats,
                    b.scale_name,
                    b.movement_hint,
                    b.barry_tip
                );
            }

            if play || wav.is_some() || midi.is_some() {
                let eff_comp = if comp == "swing" && parsed.suggested_comp_style != "swing" {
                    CompingStyle::from_str_loose(&parsed.suggested_comp_style)
                } else {
                    CompingStyle::from_str_loose(&comp)
                };
                let req = JamRequest {
                    song_slug: "__custom__".into(),
                    comp_style: eff_comp,
                    solo_mode: SoloMode::from_str_loose(&solo),
                    solo_stretch: SoloStretch::from_str_loose(&stretch),
                    solo_taste: TasteProfile::from_str_loose(&taste),
                    frontline_mode: FrontlineMode::from_str_loose(&frontline),
                    chorus_index: chorus.max(1),
                    seed,
                    transpose_semitones: 0,
                    bpm_override: bpm,
                    swing_override: None,
                    bass_enabled: true,
                    comp_enabled: true,
                    solo_enabled: true,
                    custom_chart: Some(raw_text),
                };
                run_jam_request(&req, play, wav, midi)?;
            }
        }
        Command::Jam {
            slug,
            comp,
            solo,
            taste,
            frontline,
            stretch,
            chorus,
            seed,
            transpose,
            bpm,
            play,
            wav,
            midi,
        } => {
            let req = JamRequest {
                song_slug: slug,
                comp_style: CompingStyle::from_str_loose(&comp),
                solo_mode: SoloMode::from_str_loose(&solo),
                solo_stretch: SoloStretch::from_str_loose(&stretch),
                solo_taste: TasteProfile::from_str_loose(&taste),
                frontline_mode: FrontlineMode::from_str_loose(&frontline),
                chorus_index: chorus.max(1),
                seed,
                transpose_semitones: transpose.clamp(-6, 6),
                bpm_override: bpm,
                swing_override: None,
                bass_enabled: true,
                comp_enabled: true,
                solo_enabled: true,
                custom_chart: None,
            };
            run_jam_request(&req, play, wav, midi)?;
        }
        Command::Rosetta {
            tonic,
            chord,
            modes,
            classical,
        } => {
            let spc: SpelledPitchClass = tonic.parse()?;
            if let Some(sym) = chord {
                let ch: Chord = sym.parse()?;
                let m = explain_chord_via_rosetta(&ch);
                println!("Barry Rosetta Stone for {sym}:");
                println!("  Textbook Mode:  {} ({})", m.textbook_mode, m.example_chord);
                println!("  Barry Scale:    {}", m.barry_scale_name);
                println!("  Barry Formula:  {}", m.barry_formula);
                println!("  Insight:        {}", m.insight);
                return Ok(());
            }
            let show_modes = modes || !classical;
            let show_classical = classical || !modes;
            if show_modes {
                println!("14 Berklee Modes → Barry Harris Rosetta Stone (Tonic: {spc}):");
                for m in modal_rosetta_catalog(spc) {
                    println!(
                        "  {:<24} ({:<10}) = {:<24} | {}",
                        m.textbook_mode, m.example_chord, m.barry_scale_name, m.barry_formula
                    );
                }
            }
            if show_classical {
                println!("\n7 Classical Chromatic Harmony Cadences → Barry Harris (Key: {spc}):");
                for c in classical_rosetta_catalog(spc) {
                    println!(
                        "  {:<30} [{}] → {} ({})",
                        c.classical_name, c.parent_dim, c.barry_derivation, c.composer_reference
                    );
                }
            }
        }
        Command::Compare {
            benchmark,
            file,
            chart,
            window_beats,
            list,
        } => {
            let bms = builtin_dual_lens_benchmarks();
            if list {
                println!("Cross-Genre Dual-Lens Benchmarks (`amadeus` vs. `barry`):");
                for b in &bms {
                    println!("  {:<24} {:<38} ({})", b.slug, b.title, b.composer);
                }
                return Ok(());
            }
            let report = if let Some(slug) = benchmark {
                let bm = bms
                    .into_iter()
                    .find(|b| b.slug.eq_ignore_ascii_case(&slug))
                    .ok_or_else(|| format!("unknown benchmark `{slug}` — use `--list`"))?;
                compare_chart_dual_lens(&bm.chart_text)?
            } else if let Some(path) = file {
                let ext = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let win = Rational::from_int(window_beats.clamp(1, 8));
                if ext == "mid" || ext == "midi" {
                    let bytes = std::fs::read(&path)?;
                    let (_, tl) = decode_midi_pitched(&bytes)?;
                    compare_notes_dual_lens(&path.display().to_string(), "MIDI File", &tl.map_values(|n| n.pitch), win, None)
                } else if ext == "xml" || ext == "musicxml" {
                    let xml = std::fs::read_to_string(&path)?;
                    let dec = decode_musicxml(&xml)?;
                    compare_notes_dual_lens(&dec.title, "MusicXML", &dec.timeline.map_values(|n| n.pitch), win, None)
                } else {
                    let txt = std::fs::read_to_string(&path)?;
                    compare_chart_dual_lens(&txt)?
                }
            } else if let Some(inline) = chart {
                compare_chart_dual_lens(&inline)?
            } else {
                compare_chart_dual_lens(&bms[0].chart_text)?
            };

            println!(
                "DUAL-LENS COMPARISON: {} [{}]\nKey: {} (r={:.2}) | {} bars ({} chord spans)\nVerdict: {}\n",
                report.title,
                report.source_kind,
                report.key_label,
                report.key_correlation,
                report.total_bars,
                report.bars.len(),
                report.parsimony.overall_verdict
            );
            println!(
                "Parsimony: amadeus = {} chord-scales, {} chromatic exceptions, avg L1 {:.2}st | barry = {} Dim Parents, {} collapsed moves\n",
                report.parsimony.amadeus_distinct_scales,
                report.parsimony.amadeus_chromatic_exceptions,
                report.parsimony.amadeus_avg_vl_l1,
                report.parsimony.barry_distinct_parents,
                report.parsimony.barry_collapsed_moves
            );
            for b in &report.bars {
                let rel = match b.relation {
                    LensRelation::BarryCollapse => "★ BARRY COLLAPSE",
                    LensRelation::AmadeusInsight => "◆ AMADEUS INSIGHT",
                    LensRelation::Convergent => "• CONVERGENT",
                };
                println!(
                    "  Bar {:>2} {:<9} | AMADEUS: {:<7} ({:<18} PLR:{:<4} L1:{:>2}st) | BARRY: {:<22} [{}] | {}",
                    b.bar_index + 1,
                    b.chord_symbol,
                    b.amadeus_roman,
                    b.amadeus_chord_scale,
                    b.amadeus_tonnetz_ops.as_deref().unwrap_or("—"),
                    b.amadeus_vl_l1,
                    b.barry_scale_name,
                    b.barry_parent_dim.split(' ').next().unwrap_or("D?"),
                    rel
                );
            }
            println!("\nWhere BARRY shines:");
            for w in &report.parsimony.barry_wins {
                println!("  + {w}");
            }
            println!("Where AMADEUS shines:");
            for w in &report.parsimony.amadeus_wins {
                println!("  + {w}");
            }
        }
    }
    Ok(())
}

fn run_jam_request(
    req: &JamRequest,
    play: bool,
    wav: Option<PathBuf>,
    midi: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    let chorus = generate_jam_chorus(req)?;
    println!(
        "\nJam: {} ({}) | {} | {} | {} | {:.0} BPM",
        chorus.song_title,
        chorus.key_label,
        chorus.comp_style.label(),
        chorus.solo_mode.label(),
        chorus.ensemble_tag,
        chorus.bpm
    );
    println!("  Arc:   {}", chorus.chorus_arc_label);
    println!("  Motif: {} | Notes: {}", chorus.motif_name, chorus.notes.len());
    if let Some(ref tc) = chorus.taste_critique {
        println!(
            "  Taste Critic ({}): {:.0}/100 — Space {:.0}, Climax {:.0} (Bar {}), Motif {:.0}, Rhythm {:.0}, Singability {:.0}, Tension {:.0}",
            chorus.solo_taste.label(),
            tc.overall_score,
            tc.space_balance,
            tc.climax_architecture,
            tc.climax_bar,
            tc.motivic_cohesion,
            tc.rhythmic_variety,
            tc.melodic_singability,
            tc.tension_release
        );
    }

    if play || wav.is_some() || midi.is_some() {
        let evs: Vec<TimedEvent<NoteEvent>> = chorus
            .notes
            .iter()
            .map(|n| {
                let ch = match n.voice_index {
                    0 => 0,
                    1..=4 => 1,
                    5 => 2,
                    6 => 3,
                    _ => 4,
                };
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
        if let Some(mp) = midi {
            let bytes = encode_midi_bytes(
                &tl,
                &MidiOptions {
                    bpm: chorus.bpm,
                    swing_ratio: chorus.swing_ratio,
                    track_name: chorus.song_title.clone(),
                    ..Default::default()
                },
            )?;
            std::fs::write(&mp, bytes)?;
            println!("Wrote 5-ch MIDI: {}", mp.display());
        }
        if play || wav.is_some() {
            let groove = match chorus.groove_name.as_str() {
                "bossa" => DrumGroove::Bossa,
                "boombap" => DrumGroove::BoomBap,
                "brushes" => DrumGroove::BalladBrushes,
                _ => DrumGroove::Swing,
            };
            let cfg = AuditionConfig {
                bpm: chorus.bpm,
                swing_ratio: chorus.swing_ratio,
                strum_ms: 14.0,
                melody_boost_db: 2.8,
                patch: SynthPatch::WarmPiano,
                solo_patch: Some(SynthPatch::TenorSax),
                swing_drums: true,
                drum_groove: groove,
                min_total_beats: Some(chorus.total_beats),
                upright_bass_voice0: true,
                room_ambience: true,
                ..Default::default()
            };
            let buf = render_timeline(&tl, &cfg, &EqualTemperament::default());
            if let Some(wp) = wav {
                write_wav_file(&wp, &buf.samples, buf.sample_rate, 2)?;
                println!("Wrote WAV:      {} ({:.2}s)", wp.display(), buf.duration_seconds());
            }
            if play {
                play_buffer(&buf)?;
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
