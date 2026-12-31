use std::path::PathBuf;

use amadeus_audio::{play_buffer, render_timeline, AuditionConfig, DrumGroove, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpelledPitchClass, TimedEvent, Timeline,
};
use amadeus_io::{
    decode_midi_pitched, decode_musicxml, encode_lilypond, encode_midi2_clip_bytes,
    encode_midi_bytes, encode_musicxml, encode_musicxml_score, write_wav_file, Midi2Options,
    MidiOptions, NoteEvent,
};
use amadeus_score::{Score, ScoreNote};
use barry_core::{
    all_borrows, analyze_chorus_weimar, analyze_progression, arrange_solo_piano, audit_melody,
    build_trio_arrangement, builtin_bebop_cells, builtin_chart_templates,
    builtin_dual_lens_benchmarks, builtin_jazz_grammars, builtin_solo_pieces, builtin_standards,
    classical_rosetta_catalog, compare_chart_dual_lens, compare_notes_dual_lens,
    contrary_motion_cycle, descend_with_half_steps, dominant_eight_triads, dominant_four_minors,
    eval_movement_pattern, explain_any_voicing, explain_chord_via_rosetta, export_improvisor_ls,
    export_ireal_url, four_brothers, generate_bebop_line, generate_jam_chorus, generate_pcfg_solo,
    guitar_drop_cycle, harmonize_melody, improvise_barry_solo_with_taste, lookup_solo_piece,
    lookup_standard, map_chord_to_scales, modal_rosetta_catalog, monk_voicing_corpus,
    move_under_melody, parse_custom_chart, parse_ireal_url, realize_cell_over_chord,
    nocturnal_reharm, reharmonize_progression, voice_lead_progression_style, BassNote,
    BebopScaleFamily, ClashSeverity, CompingStyle, LeadMelodyNote, NocturnalMood,
    NocturnalReharmRequest, PluckPattern,
    FrontlineMode, HarmonizeConfig, JamRequest, JazzVoicingStyle, LensRelation, SixthDimKind,
    SixthDimScale, SoloMode, SoloStretch, SoloStyle, SoloistStyle, SpreadKind, TasteProfile,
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
    MelodicMinor6,
    HarmonicMinor6,
    Dom7,
    Dom7b5,
}

impl From<ScaleKindArg> for SixthDimKind {
    fn from(k: ScaleKindArg) -> Self {
        match k {
            ScaleKindArg::Major6 => SixthDimKind::Major6Dim,
            ScaleKindArg::Minor6 => SixthDimKind::Minor6Dim,
            ScaleKindArg::MelodicMinor6 => SixthDimKind::MelodicMinor6Dim,
            ScaleKindArg::HarmonicMinor6 => SixthDimKind::HarmonicMinor6Dim,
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
        #[arg(long)]
        musicxml: Option<PathBuf>,
    },
    /// Full v6/v7 Barry Ensemble Jam (Taste Critic, 5 Frontline Modes, GO HARD, 10-channel DAW MIDI, MusicXML & WAV)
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
        #[arg(long)]
        musicxml: Option<PathBuf>,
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
    /// Import an iReal Pro URL (`irealb://` / `irealbook://`), Impro-Visor `.ls`, or custom text chart
    ImportChart {
        /// Inline `irealb://` URL, `.ls` text, or chart text (omit if using `--file`)
        input: Option<String>,
        /// Read chart/URL from a file
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Export a chart (inline, `--file`, or `--template`) to `irealb://` URL or Impro-Visor `.ls`
    ExportChart {
        /// Output format: `ireal` or `ls`
        #[arg(long, default_value = "ireal")]
        format: String,
        /// Inline chart string
        text: Option<String>,
        /// Read input chart from file
        #[arg(long)]
        file: Option<PathBuf>,
        /// Export a built-in template (e.g. `blue-bossa`, `solar`)
        #[arg(long)]
        template: Option<String>,
        /// Composer metadata field
        #[arg(long, default_value = "Barry Export")]
        composer: String,
    },
    /// Weimar / Jazzomat empirical solo fingerprint & Midlevel Unit analysis over a built-in standard
    Weimar {
        #[arg(default_value = "autumn-leaves")]
        standard: String,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Declarative Impro-Visor-style Probabilistic Jazz Grammar (PCFG) solo generator
    Grammar {
        /// Grammar name (`BarryBebop`, `BirdParker`, `MilesSpace`, `ColtraneDigital`)
        #[arg(long, default_value = "BarryBebop")]
        name: String,
        /// List available built-in grammars
        #[arg(long)]
        list: bool,
        /// Chord progression symbols (default: `Dm7 G7 Cmaj7 A7alt`)
        chords: Vec<String>,
        #[arg(long, default_value = "A4")]
        start: String,
        #[arg(long, default_value_t = 4)]
        beats_per_chord: i64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Browse and realize Barry Harris / Bebop idiom cells over any chord
    Cells {
        /// Realize a specific cell by id (omit to list all 12 cells)
        #[arg(long)]
        id: Option<String>,
        #[arg(long, default_value = "G7")]
        chord: String,
        #[arg(long, default_value = "B4")]
        anchor: String,
    },
    /// Voice-lead a jazz chord progression (`rootless-ab`, `shell`, `so-what`, `kenny-barron`, `drop2`, `drop3`, `ust`)
    VoiceProg {
        #[arg(long, default_value = "rootless-ab")]
        style: String,
        #[arg(long, default_value_t = 48)]
        low_midi: u8,
        #[arg(long, default_value_t = 76)]
        high_midi: u8,
        #[arg(required = true)]
        chords: Vec<String>,
    },
    /// Evaluate a Strudel/Alda-inspired Barry Movement Mini-DSL pattern (`"+1 +1 c(+1,-1) [-1 -1] b1"`)
    Pattern {
        tonic: String,
        dsl: String,
        #[arg(long, value_enum, default_value_t = ScaleKindArg::Major6)]
        kind: ScaleKindArg,
        #[arg(long, value_enum, default_value_t = SpreadArg::Drop2)]
        spread: SpreadArg,
        #[arg(long, default_value_t = 4)]
        octave: i16,
    },
    /// Run the empirical 5-idiom Dual-Lens (`amadeus` vs. `barry`) corpus benchmark (`markdown` or `json`)
    BenchmarkCorpus {
        #[arg(long, default_value = "markdown")]
        format: String,
    },
    /// Alan Kingstone Barry Harris 6-string guitar fretboard solver (`drop2`, `drop3`, `drop24`)
    Guitar {
        chord: String,
        #[arg(long, default_value = "drop2")]
        drop: String,
        #[arg(long)]
        strings: Option<String>,
    },
    /// Generate a deterministic Daily Barry Trainer drill (`sixth_dim_inversion`, `borrow_chord`, `half_step_parity`, `dim_parent_ear`, `upper_structure`)
    Drill {
        #[arg(long, default_value = "sixth_dim_inversion")]
        category: String,
        #[arg(long, default_value_t = 1)]
        difficulty: u8,
        #[arg(long, default_value_t = 42)]
        seed: u32,
    },
    /// Generate a cohesive 6-section Multi-Chorus Concert Arc (Intro -> Head -> Solo -> Trading 4s -> 5-Horn Shout -> Tag)
    Concert {
        #[arg(default_value = "autumn-leaves")]
        slug: String,
        #[arg(long, default_value = "swing")]
        comp: String,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value_t = 0)]
        transpose: i8,
    },
    /// Dual-Geometry Snapshot Engine (amadeus Tonnetz + Chew 3D Spiral Array <-> barry Q4 Hypercube)
    Geometry {
        /// Standard slug (e.g. `autumn-leaves`, `giant-steps`), chord symbol (e.g. `Cmaj6`), or progression text
        input: String,
        /// Optional tonal key for single-chord inspection (e.g. `"C major"`)
        #[arg(long)]
        key: Option<String>,
        /// Optional previous chord symbol for Neo-Riemannian P/L/R computation
        #[arg(long)]
        prev: Option<String>,
        /// Emit raw JSON instead of human-readable table
        #[arg(long)]
        json: bool,
    },
    /// Export a Barry Harris jam chorus as a native MIDI 2.0 UMP Clip (`SMF2CLIP` / `.midi2`)
    ExportMidi2 {
        #[arg(default_value = "autumn-leaves")]
        slug: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "swing")]
        comp: String,
        #[arg(long, default_value = "bebop")]
        solo: String,
        #[arg(long)]
        bpm: Option<f64>,
        #[arg(long, default_value_t = true)]
        adaptive_swing: bool,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Compute ReaLJam-style reactive accompaniment advice & adaptive swing micro-groove
    Reactive {
        #[arg(long, default_value_t = 0.5)]
        density: f64,
        #[arg(long, default_value_t = 0.4)]
        syncopation: f64,
        #[arg(long, default_value_t = 68.0)]
        avg_midi: f64,
        #[arg(long, default_value_t = 148.0)]
        bpm: f64,
    },
    /// Polyphonic Voicing X-Ray Coach (accepts comma-separated MIDI numbers like `53,57,60,64`)
    XrayVoicing {
        /// Comma-separated MIDI note numbers (e.g. `53,57,60,64` or `59,62,65,68`)
        midi: String,
        #[arg(long)]
        context: Option<String>,
        #[arg(long)]
        next: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Generate a single `<0.5 ms` 6-bus streaming bar slice (`amadeus-worklet` v2 buses 0..=5)
    BarSlice {
        #[arg(default_value = "autumn-leaves")]
        slug: String,
        #[arg(long, default_value_t = 0)]
        bar: u32,
        #[arg(long)]
        piano_master: Option<String>,
        #[arg(long, default_value = "four-walk")]
        bass_feel: String,
        #[arg(long)]
        json: bool,
    },
    /// Dual-Lens GTTM / Schenkerian vs. Barry 3-Parent hierarchical structural reduction
    Reduce {
        /// Standard slug, Dual-Lens benchmark slug, or chord chart text
        input: String,
        /// Retention depth threshold (`1.0` = all surface notes, `0.55` = middleground, `0.15` = Ursatz)
        #[arg(long, default_value_t = 0.55)]
        threshold: f64,
        #[arg(long)]
        json: bool,
    },
    /// Import `.abc` (with repeat/volta unrolling) or `.mei` 5.0 score into Dual-Lens & GTTM reduction
    ImportAbc {
        file: PathBuf,
        #[arg(long, default_value_t = 0.55)]
        threshold: f64,
        #[arg(long)]
        json: bool,
    },
    /// Transcribe a polyphonic `.wav` audio file via `amadeus-ml` into Barry Voicing X-Ray + Dual-Lens + MusicXML
    TranscribeWav {
        file: PathBuf,
        #[arg(long)]
        musicxml: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Melody-led nocturnal reharmonization: clash-audited sixth-diminished / Phrygian / extended-dominant voicings over a fixed melody (and optional bassline), vocal-pocket scoring and `ee-and-ah` / `two-step` pluck patterns
    Nocturnal {
        /// Melody as `onset:duration:midi` triples, comma-separated; suffix `p` marks a passing tone (e.g. `0:2:69,2:2:72,3.75:0.25:68p`)
        #[arg(long)]
        melody: Option<String>,
        /// Read a full JSON request (same schema as the `barry_nocturnal_reharm` MCP tool) from a file
        #[arg(long)]
        request: Option<PathBuf>,
        #[arg(long, default_value = "A")]
        tonic: String,
        /// nocturnal_minor | minor_sixth_dim | phrygian_turnaround | extended_dominant | major
        #[arg(long, default_value = "nocturnal_minor")]
        mood: String,
        #[arg(long, default_value_t = 4.0)]
        window_beats: f64,
        /// Fixed bassline as `onset:midi` pairs, comma-separated (e.g. `0:33,4:35,8:36`)
        #[arg(long)]
        bass: Option<String>,
        /// ee-and-ah | two-step
        #[arg(long)]
        pattern: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Invoke a `barry-mcp` JSON-RPC 2.0 request (or shorthand tool name + `--args '{...}'`)
    McpCall {
        /// Either a full JSON-RPC 2.0 string (starting with `{`) or a `barry-mcp` tool name (e.g. `barry_xray_voicing`)
        request: String,
        #[arg(long, default_value = "{}")]
        args: String,
    },
    /// Run the 32-Work Four-Century *Theory of Theories* Monograph across 5 simultaneous lenses (`markdown` or `json`)
    Monograph {
        #[arg(long, default_value = "markdown")]
        format: String,
        /// Optional path to Bring-Your-Own (BYO) JSON or CSV corpus works to append
        #[arg(long)]
        byo: Option<PathBuf>,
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
            musicxml,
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

            if play || wav.is_some() || midi.is_some() || musicxml.is_some() {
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
                    ..JamRequest::default()
                };
                run_jam_request(&req, play, wav, midi, musicxml)?;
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
            musicxml,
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
                ..JamRequest::default()
            };
            run_jam_request(&req, play, wav, midi, musicxml)?;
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
        Command::ImportChart { input, file } => {
            let raw = if let Some(p) = file {
                std::fs::read_to_string(&p)?
            } else if let Some(s) = input {
                s
            } else {
                return Err("provide an inline `irealb://` URL / chart string or `--file <path>`".into());
            };
            let trimmed = raw.trim();
            let lower_head: String = trimmed.chars().take(16).collect::<String>().to_ascii_lowercase();
            let charts = if lower_head.starts_with("irealb://") || lower_head.starts_with("irealbook://") {
                parse_ireal_url(trimmed)?
            } else {
                vec![parse_custom_chart(trimmed)?]
            };
            println!("Decoded {} chart(s):", charts.len());
            for (ci, c) in charts.iter().enumerate() {
                println!(
                    "\n[{}] {} | Key: {} | {} bars ({:.0} beats) | {:.0} BPM",
                    ci + 1,
                    c.title,
                    c.key_label,
                    c.total_bars,
                    c.total_beats,
                    c.default_bpm
                );
                for b in c.bars.iter().take(16) {
                    println!(
                        "  Bar {:>2} [{}] {:<10} -> {:<22} | {}",
                        b.bar_index + 1,
                        b.section_label,
                        b.chord_symbol,
                        b.scale_name,
                        b.movement_hint
                    );
                }
            }
        }
        Command::ExportChart {
            format,
            text,
            file,
            template,
            composer,
        } => {
            let raw = if let Some(slug) = template {
                builtin_chart_templates()
                    .into_iter()
                    .find(|t| t.slug.eq_ignore_ascii_case(&slug))
                    .ok_or_else(|| format!("unknown template `{slug}`"))?
                    .chart_text
            } else if let Some(p) = file {
                std::fs::read_to_string(&p)?
            } else if let Some(s) = text {
                s
            } else {
                builtin_chart_templates()[0].chart_text.clone()
            };
            let chart = parse_custom_chart(&raw)?;
            let out = match format.to_ascii_lowercase().as_str() {
                "ls" | "improvisor" | "impro-visor" => export_improvisor_ls(&chart, &composer),
                _ => export_ireal_url(&chart, &composer),
            };
            println!("{out}");
        }
        Command::Weimar { standard, seed } => {
            let std = lookup_standard(&standard)
                .ok_or_else(|| format!("unknown standard `{standard}`"))?;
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
            println!("=== Weimar / Jazzomat Solo Fingerprint: {} ===", std.title);
            println!(
                "Notes: {} | Density: {:.2} notes/beat | Offbeat: {:.1}% | Syncopation: {:.2}",
                prof.note_count,
                prof.notes_per_beat,
                prof.offbeat_ratio * 100.0,
                prof.syncopation_index
            );
            println!(
                "Stepwise: {:.1}% | Leap: {:.1}% | Interval Entropy: {:.2} bits | Contour: {:?}",
                prof.stepwise_ratio * 100.0,
                prof.leap_ratio * 100.0,
                prof.interval_entropy_bits,
                prof.global_contour
            );
            println!("Beat-Class Histogram [1, 1&, 2, 2&, 3, 3&, 4, 4&]: {:?}",
                prof.beat_class_histogram.map(|v| (v * 100.0).round() / 100.0)
            );
            println!("Midlevel Units ({}):", prof.midlevel_units.len());
            for (cat, share) in &prof.mlu_category_shares {
                println!("  {:<15} {:.1}%", cat.label(), share * 100.0);
            }
            println!("Closest Historical Archetypes:");
            for a in &prof.closest_archetypes {
                println!("  {:.1}%  {:<38} ({}) — {}", a.similarity, a.archetype, a.era, a.rationale);
            }
        }
        Command::Grammar {
            name,
            list,
            chords,
            start,
            beats_per_chord,
            seed,
        } => {
            let grammars = builtin_jazz_grammars();
            if list {
                println!("Built-in Probabilistic Jazz Grammars (PCFG):");
                for g in grammars {
                    println!("  {:<18} ({} rules) — {}", g.name, g.rules.len(), g.description);
                }
                return Ok(());
            }
            let grammar = grammars
                .into_iter()
                .find(|g| g.name.eq_ignore_ascii_case(&name))
                .ok_or_else(|| format!("unknown grammar `{name}`; use `--list`"))?;
            let syms = if chords.is_empty() {
                vec!["Dm7".into(), "G7".into(), "Cmaj7".into(), "A7alt".into()]
            } else {
                chords
            };
            let prog = build_prog(&syms, beats_per_chord)?;
            let start_p: Pitch = start.parse()?;
            let notes = generate_pcfg_solo(&grammar, &prog, start_p, seed)?;
            println!("PCFG Solo [{}] ({} notes over {}):", grammar.name, notes.len(), syms.join(" | "));
            for n in notes.iter().take(24) {
                println!(
                    "  beat {:>5.2} (dur {:>4.2}): {:<4} [{}] {}",
                    n.onset.to_f64(),
                    n.duration.to_f64(),
                    n.pitch,
                    n.detail,
                    n.period_role
                );
            }
        }
        Command::Cells { id, chord, anchor } => {
            let cells = builtin_bebop_cells();
            if let Some(cid) = id {
                let cell = cells
                    .into_iter()
                    .find(|c| c.id.eq_ignore_ascii_case(&cid))
                    .ok_or_else(|| format!("unknown cell `{cid}`"))?;
                let ch: Chord = chord.parse()?;
                let anc: Pitch = anchor.parse()?;
                let realized = realize_cell_over_chord(&cell, &ch, anc);
                println!("Cell: {} ({}) over {ch}:", cell.name, cell.origin);
                for n in realized {
                    println!("  beat {:>4.2} (dur {:>4.2}): {}", n.onset.to_f64(), n.duration.to_f64(), n.pitch);
                }
            } else {
                println!("Curated 12-Cell Bebop & Jazz Idiom Vault:");
                for c in cells {
                    println!("  {:<24} [{:?}] {:<36} ({})", c.id, c.context, c.name, c.origin);
                }
            }
        }
        Command::VoiceProg {
            style,
            low_midi,
            high_midi,
            chords,
        } => {
            let prog = build_prog(&chords, 4)?;
            let st = JazzVoicingStyle::from_str_loose(&style);
            let slices = voice_lead_progression_style(&prog, st, low_midi, high_midi);
            println!("Voice-Led Jazz Progression ({}):", st.label());
            for sl in slices {
                let ps: Vec<String> = sl.pitches.iter().map(|p| p.to_string()).collect();
                println!(
                    "  {:<9} [{:<20}] -> [ {} ]  (L1={}st | Barry: {})",
                    sl.chord_symbol,
                    sl.style_used,
                    ps.join(" "),
                    sl.vl_l1_from_prev,
                    sl.barry_scale_hint
                );
            }
        }
        Command::Pattern {
            tonic,
            dsl,
            kind,
            spread,
            octave,
        } => {
            let spc: SpelledPitchClass = tonic.parse()?;
            let sd = SixthDimScale::new(spc, kind.into());
            let start = sd.chord_at(0, spread.into(), octave);
            let tl = eval_movement_pattern(&start, &sd, &dsl)?;
            println!("Barry Movement Pattern `{dsl}` in {sd} (start = {start}):");
            for ev in tl.events() {
                println!(
                    "  beat {:>5.2} (dur {:>4.2}): {}",
                    ev.onset.to_f64(),
                    ev.duration.to_f64(),
                    ev.value
                );
            }
        }
        Command::BenchmarkCorpus { format } => {
            let report = barry_core::run_dual_lens_corpus_benchmark();
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("{}", report.to_markdown());
            }
        }
        Command::Guitar {
            chord,
            drop,
            strings,
        } => {
            let dt = barry_core::GuitarDropType::from_str_loose(&drop);
            let ss = barry_core::GuitarStringSet::from_str_for_drop(strings.as_deref(), dt);
            let study = barry_core::solve_barry_guitar_voicings(&chord, dt, ss)?;
            println!(
                "Alan Kingstone Barry Guitar Study: {} ({}) | {} on strings {}",
                study.chord, study.scale_name, study.drop_type, study.string_set
            );
            for v in &study.voicings {
                let frets_str: Vec<String> = v
                    .frets
                    .iter()
                    .map(|f| f.map(|n| n.to_string()).unwrap_or_else(|| "x".into()))
                    .collect();
                println!(
                    "  {:28} frets [{}]  notes [{}]  span={}  playability={:.1}",
                    v.label,
                    frets_str.join("-"),
                    v.note_names.join(" "),
                    v.span,
                    v.playability_score
                );
            }
        }
        Command::Drill {
            category,
            difficulty,
            seed,
        } => {
            let drill = barry_core::generate_barry_drill(&category, difficulty, seed);
            println!("{}", serde_json::to_string_pretty(&drill)?);
        }
        Command::Concert {
            slug,
            comp,
            seed,
            transpose,
        } => {
            let req = JamRequest {
                song_slug: slug,
                comp_style: CompingStyle::from_str_loose(&comp),
                seed,
                transpose_semitones: transpose.clamp(-6, 6),
                ..JamRequest::default()
            };
            let concert = barry_core::generate_concert_arrangement(&req)?;
            println!(
                "Concert Arc: {} ({}) @ {:.0} BPM · {} bars · {} notes across {} sections:",
                concert.song_title,
                concert.key_label,
                concert.bpm,
                concert.total_bars,
                concert.notes.len(),
                concert.sections.len()
            );
            for sec in &concert.sections {
                println!(
                    "  [bars {:>3}..{:>3}] {:32} intensity={:.2}  frontline={:?}",
                    sec.start_bar + 1,
                    sec.start_bar + sec.bar_count,
                    sec.label,
                    sec.intensity,
                    sec.frontline_mode
                );
            }
        }
        Command::Geometry {
            input,
            key,
            prev,
            json,
        } => {
            if let Some(k) = key {
                let frame = barry_core::dual_geometry_frame(&input, &k, prev.as_deref())?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&frame)?);
                } else {
                    println!("{}", frame.summary);
                    println!(
                        "  Tonnetz: {}  centroid=({:.2}, {:.2})  PLR={}",
                        frame.tonnetz.triad_symbol,
                        frame.tonnetz.centroid[0],
                        frame.tonnetz.centroid[1],
                        frame.tonnetz.plr_transform.as_deref().unwrap_or("Origin")
                    );
                    println!(
                        "  Spiral:  CE=({:.3}, {:.3}, {:.3})  Strain={:.3}  CloudDiam={:.3}  Nearest={}",
                        frame.spiral.chord_ce[0],
                        frame.spiral.chord_ce[1],
                        frame.spiral.chord_ce[2],
                        frame.spiral.tensile_strain,
                        frame.spiral.cloud_diameter,
                        frame.spiral.closest_key
                    );
                    println!(
                        "  Barry Q4: bits={} ({})  parent={}  bipolar={:?}  scale={}",
                        frame.q4.vertex_bit_label,
                        frame.q4.vertex_class,
                        frame.q4.parent_dim,
                        frame.q4.bipolar_vector,
                        frame.q4.scale_family
                    );
                }
            } else {
                let prog = barry_core::dual_geometry_progression(&input)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&prog)?);
                } else {
                    println!(
                        "Dual-Geometry Progression: {} ({}) · {} chords · mean Spiral Strain={:.3} · PLR steps={} · Barry parent switches={}",
                        prog.title,
                        prog.key_label,
                        prog.frames.len(),
                        prog.mean_tensile_strain,
                        prog.total_plr_steps,
                        prog.parent_switches
                    );
                    for (i, f) in prog.frames.iter().enumerate() {
                        println!(
                            "  {:>2}. {:<9} | Tonnetz {:<4} PLR:{:<10} | Spiral Strain:{:.3} | Q4[{}] {} parent={} bipolar={:?}",
                            i + 1,
                            f.chord_symbol,
                            f.tonnetz.triad_symbol,
                            f.tonnetz.plr_transform.as_deref().unwrap_or("—"),
                            f.spiral.tensile_strain,
                            f.q4.vertex_bit_label,
                            f.q4.vertex_class,
                            f.q4.parent_dim,
                            f.q4.bipolar_vector
                        );
                    }
                }
            }
        }
        Command::ExportMidi2 {
            slug,
            out,
            comp,
            solo,
            bpm,
            adaptive_swing,
            seed,
        } => {
            let eff_swing = if adaptive_swing {
                bpm.map(barry_core::empirical_swing_ratio)
            } else {
                None
            };
            let req = JamRequest {
                song_slug: slug,
                comp_style: CompingStyle::from_str_loose(&comp),
                solo_mode: SoloMode::from_str_loose(&solo),
                bpm_override: bpm,
                swing_override: eff_swing,
                seed,
                ..JamRequest::default()
            };
            let chorus = generate_jam_chorus(&req)?;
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
            let tl = Timeline::from_events(evs);
            let bytes = encode_midi2_clip_bytes(
                &tl,
                &EqualTemperament::default(),
                &Midi2Options {
                    bpm: chorus.bpm,
                    ppq: 480,
                    swing_ratio,
                    group: 0,
                },
            )?;
            std::fs::write(&out, &bytes)?;
            println!(
                "Wrote MIDI 2.0 UMP Clip (.midi2): {} ({} bytes, {} notes, {:.0} BPM, swing={})",
                out.display(),
                bytes.len(),
                chorus.notes.len(),
                chorus.bpm,
                barry_core::format_swing_ratio(swing_ratio)
            );
        }
        Command::Reactive {
            density,
            syncopation,
            avg_midi,
            bpm,
        } => {
            let adv = barry_core::compute_reactive_comping(density, syncopation, avg_midi, bpm);
            println!("{}", serde_json::to_string_pretty(&adv)?);
        }
        Command::XrayVoicing {
            midi,
            context,
            next,
            json,
        } => {
            let notes: Vec<u8> = midi
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|t| !t.is_empty())
                .map(|t| t.parse::<u8>())
                .collect::<Result<Vec<u8>, _>>()?;
            let report = barry_core::xray_polyphonic_voicing(
                &notes,
                context.as_deref(),
                next.as_deref(),
            );
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("{}", report.coach_headline);
                println!("  Notes:   {}  |  Roles: [{}]", report.note_names.join(" "), report.roles.join(", "));
                println!("  Parent:  {}  bipolar={:?}  borrow_order={}  drop={}", report.dim_parent, report.bipolar_vector, report.borrow_order, report.drop_kind);
                println!("  Detail:  {}", report.coach_detail);
                for r in &report.resolutions {
                    println!(
                        "  → {:<24} {:<10} [{}]  L1={} st  — {}",
                        r.label,
                        r.target_chord,
                        r.note_names.join(" "),
                        r.l1_distance,
                        r.explanation
                    );
                }
            }
        }
        Command::BarSlice {
            slug,
            bar,
            piano_master,
            bass_feel,
            json,
        } => {
            let req = JamRequest {
                song_slug: slug,
                piano_master_style: piano_master
                    .as_deref()
                    .map(barry_core::PianoMasterStyle::from_str_loose),
                bass_feel: barry_core::BassFeelMode::from_str_loose(&bass_feel),
                ..JamRequest::default()
            };
            let mut slice = barry_core::generate_jam_bar_slice(&req, bar, None)?;
            slice.motif_state_json = serde_json::to_string(&slice.motif_state)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&slice)?);
            } else {
                println!(
                    "Bar {}/{} [{}] {} @ {:.0} BPM (swing {:.3}) · {} events across 6 buses",
                    slice.bar_index + 1,
                    slice.total_bars,
                    slice.section_label,
                    slice.chord_symbol,
                    slice.bpm,
                    slice.swing_ratio,
                    slice.events.len()
                );
                if let Some(badge) = &slice.active_motif_badge {
                    println!("  MotifMemory: {} — {}", badge.transform_label, badge.description);
                }
            }
        }
        Command::Reduce {
            input,
            threshold,
            json,
        } => {
            let report = barry_core::reduce_dual_lens_hierarchy(&input, threshold)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("Dual-Lens Structural Reduction: {} ({})", report.title, report.key_label);
                println!("  {}", report.ursatz_summary);
                println!(
                    "  Urlinie: {}  |  Classical Pillars: {}  |  Barry D0/D1/D2 Switches: {}  |  Agreement: {:.0}%",
                    report.urlinie_degrees.join("-"),
                    report.barry_comparison.functional_pillars,
                    report.barry_comparison.barry_parent_switches,
                    report.barry_comparison.agreement_rate * 100.0
                );
                println!("  {}", report.barry_comparison.commentary);
                for n in report.tree_nodes.iter().filter(|n| n.retained) {
                    println!(
                        "    [b.{:>4.1}] {:<8} {:<4} sal={:.2} {:<20} ({:<18}) | Barry {} ({})",
                        n.beat + 1.0,
                        n.chord_symbol,
                        n.pitch,
                        n.salience,
                        n.level_label,
                        n.branch_kind,
                        n.barry_parent_dim,
                        n.barry_role
                    );
                }
            }
        }
        Command::ImportAbc {
            file,
            threshold,
            json,
        } => {
            let text = std::fs::read_to_string(&file)?;
            let ext = file
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let (title, key, meter, unrolled_measures, ptl) = if ext == "mei" || text.contains("<mei") {
                let dec = amadeus_io::decode_mei(&text)?;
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
                (dec.title, k, dec.meter, um, ptl)
            } else {
                let dec = amadeus_io::decode_abc(&text)?;
                let um = dec.unrolled_score.parts.first().map(|p| p.measures.len()).unwrap_or(0);
                let tl = dec.unrolled_score.to_timeline().map_values(|sn| sn.pitch);
                let ptl = if tl.is_empty() {
                    dec.timeline.map_values(|n| n.pitch)
                } else {
                    tl
                };
                (dec.title, dec.key, dec.meter, um, ptl)
            };
            let report = barry_core::reduce_dual_lens_timeline(&title, &ptl, &key, meter, threshold);
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "Imported `{}` ({}) · {} unrolled measures · {}",
                    title, key, unrolled_measures, report.ursatz_summary
                );
                println!("  {}", report.barry_comparison.commentary);
            }
        }
        Command::TranscribeWav {
            file,
            musicxml,
            json,
        } => {
            let bytes = std::fs::read(&file)?;
            let rep = barry_mcp::transcribe_wav_bytes_to_dual_lens(&bytes)?;
            if let Some(xp) = musicxml {
                std::fs::write(&xp, &rep.musicxml)?;
                println!("Wrote MusicXML: {}", xp.display());
            }
            if json {
                println!("{}", serde_json::to_string_pretty(&rep)?);
            } else {
                println!(
                    "Transcribed `{}` ({:.2}s) · {} notes · {} VoSA voices · key {}",
                    file.display(),
                    rep.duration_sec,
                    rep.detected_notes_count,
                    rep.voices_count,
                    rep.estimated_key
                );
                println!("  Inferred Chart: {}", rep.chord_chart);
                for (i, x) in rep.voicing_xrays.iter().take(6).enumerate() {
                    println!("  Win {:>2}: {}", i + 1, x.coach_headline);
                }
            }
        }
        Command::Nocturnal {
            melody,
            request,
            tonic,
            mood,
            window_beats,
            bass,
            pattern,
            json,
        } => {
            let req: NocturnalReharmRequest = if let Some(path) = request {
                serde_json::from_str(&std::fs::read_to_string(&path)?)?
            } else {
                let text = melody.ok_or("provide `--melody` or `--request <file>`")?;
                let mood = NocturnalMood::from_str_loose(&mood)
                    .ok_or_else(|| format!("unknown mood `{mood}`"))?;
                let mut req = NocturnalReharmRequest::new(parse_nocturnal_melody(&text)?, tonic, mood);
                req.window_beats = window_beats;
                if let Some(b) = bass {
                    req.bass = parse_nocturnal_bass(&b)?;
                }
                if let Some(p) = pattern {
                    req.pattern = Some(
                        PluckPattern::from_str_loose(&p)
                            .ok_or_else(|| format!("unknown pattern `{p}` (ee-and-ah | two-step)"))?,
                    );
                }
                req
            };
            let report = nocturnal_reharm(&req)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "Nocturnal reharm in {} ({}): {}",
                    report.tonic,
                    report.mood.label(),
                    report.chord_chart
                );
                for w in &report.windows {
                    match &w.selected {
                        Some(s) => println!(
                            "  beat {:>5.2} +{:<4} {:<28} voicing {:?}  pocket {:>5.1}  clashes {}",
                            w.start_beats,
                            w.duration_beats,
                            s.label,
                            s.voicing,
                            s.pocket.score,
                            s.clash_findings
                                .iter()
                                .filter(|f| f.severity == ClashSeverity::Hard)
                                .count()
                        ),
                        None => println!(
                            "  beat {:>5.2} +{:<4} UNRESOLVED: all {} candidates rubbed the melody",
                            w.start_beats, w.duration_beats, w.rejected_count
                        ),
                    }
                }
                println!(
                    "  hard clashes: {} · unresolved windows: {} · mean vocal-pocket clarity: {:.1}",
                    report.hard_clash_count, report.unresolved_windows, report.mean_pocket_clarity
                );
                if !report.pluck_events.is_empty() {
                    println!("  {} pluck events (use --json for the full list)", report.pluck_events.len());
                }
            }
        }
        Command::McpCall { request, args } => {
            let rpc = if request.trim().starts_with('{') {
                request
            } else {
                let parsed_args: serde_json::Value = serde_json::from_str(&args)?;
                serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "tools/call",
                    "params": { "name": request.trim(), "arguments": parsed_args }
                })
                .to_string()
            };
            if let Some(reply) = barry_mcp::handle_barry_mcp_jsonrpc(&rpc) {
                println!("{reply}");
            }
        }
        Command::Monograph { format, byo } => {
            let extra = if let Some(path) = byo {
                let text = std::fs::read_to_string(&path)?;
                barry_core::parse_byo_corpus_works(&text)?
            } else {
                Vec::new()
            };
            let report = barry_core::run_monograph_with_extra(&extra)?;
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", report.to_markdown());
            }
        }
    }
    Ok(())
}

fn parse_nocturnal_melody(text: &str) -> Result<Vec<LeadMelodyNote>, Box<dyn std::error::Error>> {
    let mut out = Vec::new();
    for tok in text.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let (body, passing) = match tok.strip_suffix('p') {
            Some(b) => (b, true),
            None => (tok, false),
        };
        let parts: Vec<&str> = body.split(':').collect();
        if parts.len() != 3 {
            return Err(format!("melody note `{tok}` must be `onset:duration:midi`").into());
        }
        let mut n = LeadMelodyNote::new(parts[0].parse()?, parts[1].parse()?, parts[2].parse()?);
        n.passing = passing;
        out.push(n);
    }
    Ok(out)
}

fn parse_nocturnal_bass(text: &str) -> Result<Vec<BassNote>, Box<dyn std::error::Error>> {
    let mut out = Vec::new();
    for tok in text.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let parts: Vec<&str> = tok.split(':').collect();
        if parts.len() != 2 {
            return Err(format!("bass note `{tok}` must be `onset:midi`").into());
        }
        out.push(BassNote {
            onset_beats: parts[0].parse()?,
            midi_pitch: parts[1].parse()?,
        });
    }
    Ok(out)
}

fn run_jam_request(
    req: &JamRequest,
    play: bool,
    wav: Option<PathBuf>,
    midi: Option<PathBuf>,
    musicxml: Option<PathBuf>,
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

    if let Some(xp) = musicxml {
        let score_evs: Vec<TimedEvent<ScoreNote>> = chorus
            .notes
            .iter()
            .map(|n| {
                let (part_id, voice_id) = match n.voice_index {
                    0 => ("P3-Bass", "1"),
                    1..=4 => ("P2-Comp", "1"),
                    5 => ("P1-Frontline", "1"),
                    6 => ("P1-Frontline", "2"),
                    7 => ("P1-Frontline", "3"),
                    8 => ("P1-Frontline", "4"),
                    _ => ("P1-Frontline", "5"),
                };
                TimedEvent::new(
                    n.onset,
                    n.duration,
                    ScoreNote::new(n.pitch, n.velocity)
                        .with_part(part_id)
                        .with_voice(voice_id),
                )
            })
            .collect();
        let score = Score::from_timeline(
            &chorus.song_title,
            &Timeline::from_events(score_evs),
            Meter::COMMON,
            0,
            chorus.bpm,
        );
        std::fs::write(&xp, encode_musicxml_score(&score))?;
        println!("Wrote MusicXML 4.0: {}", xp.display());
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
                    7 => 4,
                    8 => 5,
                    _ => 6,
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
