//! `barry-mcp` — Official Model Context Protocol (MCP `2024-11-05`) JSON-RPC 2.0 Server (Wave 5A).
//!
//! Exposes 11 deterministic Barry Harris & Dual-Lens tools, 3 curated MCP resources
//! (`barry://adrs/summary`, `barry://benchmark/dual-lens`, `barry://curriculum/overview`),
//! and 2 pedagogical prompts (`barry_harmonize_standard`, `barry_coach_voicing`).
//!
//! Pure Rust (`#![forbid(unsafe_code)]`), WASM-safe, and zero-network: runs identically
//! inside the `barry-mcp` stdio CLI binary, `barry-ml-sidecar` HTTP endpoint, and
//! browser WebAssembly (`callBarryMcpJson`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::str::FromStr;

use amadeus_audio::{render_timeline, AuditionConfig, SynthPatch};
use amadeus_core::{
    Chord, EqualTemperament, Meter, Pitch, Rational, SpellingPreference, TimedEvent, Timeline,
};
use amadeus_io::{decode_abc, encode_musicxml_score, encode_wav_bytes, NoteEvent};
use amadeus_ml::{transcribe_wav_bytes_to_score, TranscribeConfig};
use barry_core::{
    analyze_chorus_weimar, audit_melody, builtin_dual_lens_benchmarks, builtin_standards,
    compare_chart_dual_lens, compare_notes_dual_lens, dual_geometry_frame,
    dual_geometry_progression, export_improvisor_ls, export_ireal_url, generate_barry_drill,
    generate_bebop_line, generate_concert_arrangement, improvise_barry_solo_with_taste,
    lookup_standard, parse_custom_chart, run_dual_lens_corpus_benchmark,
    solve_barry_guitar_voicings, voice_chord_style, xray_polyphonic_voicing, CompingStyle,
    GuitarDropType, GuitarStringSet, JamRequest, JazzVoicingStyle, SoloStretch, SoloistStyle,
    TasteProfile, VoicingXrayReport,
};
use barry_core::{nocturnal_reharm, NocturnalReharmRequest};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Single transcribed note exposed by [`WavDualLensReport`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranscribedNoteSummary {
    /// MIDI pitch number (`0..=127`).
    pub midi: u8,
    /// Enharmonically spelled pitch (`PS13s1`), e.g. `"Eb4"`.
    pub pitch: String,
    /// Onset in quarter-note beats.
    pub onset_beats: f64,
    /// Duration in quarter-note beats.
    pub duration_beats: f64,
    /// `VoSA`-assigned polyphonic voice stream index.
    pub voice: usize,
}

/// Complete `.wav` → `amadeus-ml` polyphonic transcription → Barry Voicing X-Ray + Dual-Lens report
/// matching the `#106` WASM/UI contract verbatim.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WavDualLensReport {
    /// Total audio duration in seconds.
    pub duration_sec: f64,
    /// Count of detected polyphonic notes.
    pub detected_notes_count: usize,
    /// Estimated tonal key from `PS13s1`/Viterbi key tracking.
    pub estimated_key: String,
    /// Number of `VoSA`-separated polyphonic voices.
    pub voices_count: usize,
    /// Inferred chord progression chart string (`" | "`-separated).
    pub chord_chart: String,
    /// Spelled, voice-separated notes.
    pub notes: Vec<TranscribedNoteSummary>,
    /// Per-bar/window Barry Harris Polyphonic Voicing X-Ray analyses.
    pub voicing_xrays: Vec<VoicingXrayReport>,
    /// Serialized `DualLensReport` JSON comparing `amadeus` vs. `barry`.
    pub dual_lens_json: String,
    /// Engraved MusicXML 4.0 full score string.
    pub musicxml: String,
}

/// Transcribe raw `.wav` audio bytes through `amadeus-ml` (CQT + Klapuri overtone peeling +
/// `PS13s1` spelling + `VoSA` voice separation) into Barry Voicing X-Rays, Dual-Lens audit,
/// and engraved MusicXML 4.0!
pub fn transcribe_wav_bytes_to_dual_lens(wav_bytes: &[u8]) -> Result<WavDualLensReport, String> {
    let cfg = TranscribeConfig::default();
    let rep = transcribe_wav_bytes_to_score(wav_bytes, &cfg).map_err(|e| e.to_string())?;

    let mut notes = Vec::with_capacity(rep.notes.len());
    let mut tl_events: Vec<TimedEvent<Pitch>> = Vec::with_capacity(rep.notes.len());
    let mut windows: BTreeMap<usize, Vec<u8>> = BTreeMap::new();

    for tn in &rep.notes {
        notes.push(TranscribedNoteSummary {
            midi: tn.midi,
            pitch: tn.pitch.clone(),
            onset_beats: (tn.onset_beats * 1000.0).round() / 1000.0,
            duration_beats: (tn.duration_beats * 1000.0).round() / 1000.0,
            voice: tn.voice_index,
        });
        let p = Pitch::from_str(&tn.pitch)
            .or_else(|_| Pitch::from_midi(tn.midi, SpellingPreference::Flat))
            .unwrap_or_else(|_| Pitch::from_coords(0, 4));
        let onset_r = Rational::new((tn.onset_beats.max(0.0) * 16.0).round() as i64, 16)
            .unwrap_or(Rational::ZERO);
        let dur_r = Rational::new((tn.duration_beats.max(0.125) * 16.0).round() as i64, 16)
            .unwrap_or(Rational::new(1, 2).unwrap());
        tl_events.push(TimedEvent::new(onset_r, dur_r, p));

        // Group notes into 2-beat harmonic windows for Barry Voicing X-Ray
        let win_idx = (tn.onset_beats.max(0.0) / 2.0).floor() as usize;
        windows.entry(win_idx).or_default().push(tn.midi);
    }

    let ptl = Timeline::from_events(tl_events);
    let dl = compare_notes_dual_lens(
        "Transcribed Audio (.wav)",
        "wav-transcription",
        &ptl,
        Rational::from_int(2),
        None,
    );

    let mut voicing_xrays: Vec<VoicingXrayReport> = Vec::new();
    for (idx, (_, midis)) in windows.into_iter().take(16).enumerate() {
        let ctx_chord = dl.bars.get(idx).map(|b| b.chord_symbol.as_str());
        let next_chord = dl.bars.get(idx + 1).map(|b| b.chord_symbol.as_str());
        voicing_xrays.push(xray_polyphonic_voicing(&midis, ctx_chord, next_chord));
    }

    let chord_chart = if !dl.bars.is_empty() {
        dl.bars
            .iter()
            .map(|b| b.chord_symbol.as_str())
            .collect::<Vec<_>>()
            .join(" | ")
    } else {
        voicing_xrays
            .iter()
            .map(|x| x.detected_symbol.as_str())
            .collect::<Vec<_>>()
            .join(" | ")
    };

    let dual_lens_json = serde_json::to_string(&dl).map_err(|e| e.to_string())?;

    Ok(WavDualLensReport {
        duration_sec: (rep.duration_seconds * 1000.0).round() / 1000.0,
        detected_notes_count: notes.len(),
        estimated_key: rep.detected_key,
        voices_count: rep.voices.len().max(1),
        chord_chart,
        notes,
        voicing_xrays,
        dual_lens_json,
        musicxml: rep.musicxml,
    })
}

/// Synthesize a crisp 4-bar polyphonic jazz chord progression directly to 16-bit PCM `.wav` bytes
/// using `amadeus-audio` so browser users & CLI tests can roundtrip audio-to-score transcription
/// with a single click (100% pure Rust, WASM-safe).
pub fn synthesize_demo_chord_progression_wav(
    chart_text: &str,
    bpm: f64,
) -> Result<Vec<u8>, String> {
    let eff_bpm = if bpm.is_finite() {
        bpm.clamp(60.0, 220.0)
    } else {
        112.0
    };
    let trimmed = chart_text.trim();
    let chords: Vec<Chord> = if trimmed.is_empty() {
        vec!["Dm7", "G7", "Cmaj6", "A7"]
            .into_iter()
            .filter_map(|s| Chord::from_str(s).ok())
            .collect()
    } else if let Ok(custom) = parse_custom_chart(trimmed) {
        custom
            .progression
            .events()
            .iter()
            .take(8)
            .map(|e| e.value.clone())
            .collect()
    } else {
        trimmed
            .split(|c: char| c == '|' || c == ',' || c == ';' || c.is_whitespace())
            .filter(|t| !t.is_empty() && *t != "%" && *t != "/")
            .filter_map(|t| Chord::from_str(t).ok())
            .take(8)
            .collect()
    };
    let chords = if chords.is_empty() {
        vec!["Dm7", "G7", "Cmaj6", "A7"]
            .into_iter()
            .filter_map(|s| Chord::from_str(s).ok())
            .collect()
    } else {
        chords
    };

    let mut evs: Vec<TimedEvent<NoteEvent>> = Vec::new();
    let beats_per_chord = Rational::from_int(2);
    let dur = Rational::new(7, 4).unwrap();
    for (idx, ch) in chords.iter().enumerate() {
        let onset = Rational::from_int(idx as i64) * beats_per_chord;
        let v = voice_chord_style(ch, JazzVoicingStyle::RootlessA, 60);
        for (vi, &p) in v.pitches().iter().take(4).enumerate() {
            evs.push(TimedEvent::new(
                onset,
                dur,
                NoteEvent::new(p, 96).with_voice(vi),
            ));
        }
    }

    let tl = Timeline::from_events(evs);
    let cfg = AuditionConfig {
        bpm: eff_bpm,
        swing_ratio: 0.5,
        strum_ms: 0.0,
        patch: SynthPatch::ElectricPiano,
        sample_rate: 22_050,
        room_ambience: false,
        ..Default::default()
    };
    let buf = render_timeline(&tl, &cfg, &EqualTemperament::default());
    encode_wav_bytes(&buf.samples, buf.sample_rate, 2).map_err(|e| e.to_string())
}

/// Zero-dependency RFC 4648 base64 encoder (used in tests and MCP tool helpers).
pub fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 { u32::from(chunk[1]) } else { 0 };
        let b2 = if chunk.len() > 2 { u32::from(chunk[2]) } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// MCP protocol version advertised during `initialize`.
pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

/// Zero-dependency RFC 4648 base64 decoder for `.wav` payloads in `barry_transcribe_wav_xray`.
pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity((input.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in input.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return Err(format!("invalid base64 byte 0x{b:02x}")),
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

/// Complete catalog of all 11 deterministic `barry-mcp` tool definitions with JSON Schemas.
pub fn barry_mcp_tool_definitions() -> Value {
    json!([
        {
            "name": "barry_xray_voicing",
            "description": "Decompose any 2–10 note MIDI chord voicing through Barry Harris's 6th-Diminished scale, Diminished Parent (D0/D1/D2), Bipolar {-1,0,+1}^4 borrow vector, voicing geometry, and minimal-L1 resolution cards.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "midi_notes": { "type": "array", "items": { "type": "integer" }, "description": "MIDI note numbers, e.g. [53, 57, 60, 64]" },
                    "context_chord": { "type": "string", "description": "Optional harmonic context chord symbol, e.g. Dm7" },
                    "next_chord": { "type": "string", "description": "Optional next chord target for minimal-L1 voice leading, e.g. G7" }
                },
                "required": ["midi_notes"]
            }
        },
        {
            "name": "barry_solve_guitar_fretboard",
            "description": "Alan Kingstone 6-string guitar Barry Harris fretboard solver for Drop-2, Drop-3, and Drop-2&4 across all 7 string sets with fret span & playability scoring.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "chord": { "type": "string", "description": "Chord symbol, e.g. Cmaj6, Dm6, G7" },
                    "drop_type": { "type": "string", "enum": ["drop2", "drop3", "drop24"], "default": "drop2" },
                    "string_set": { "type": "string", "description": "Optional string set (6543, 5432, 4321, 6432, 5321, 6532, 5421)" }
                },
                "required": ["chord"]
            }
        },
        {
            "name": "barry_audit_bebop_parity",
            "description": "Generate and audit a Barry Harris bebop eighth-note line over a chord progression, verifying downbeat chord-tone rhythmic parity and half-step rule placement.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "chords": { "type": "array", "items": { "type": "string" }, "description": "Chord symbols (4 beats each), e.g. ['Dm7','G7','Cmaj6','A7']" },
                    "start_pitch": { "type": "string", "default": "A4" },
                    "seed": { "type": "integer", "default": 1 }
                },
                "required": ["chords"]
            }
        },
        {
            "name": "barry_compose_concert_arrangement",
            "description": "Compose a cohesive 6-section Multi-Chorus Narrative Concert Arc (Intro -> Head -> Solo Build -> Trading 4s -> 5-Horn Supersax Shout -> Tag Ending) for any jazz standard.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "slug": { "type": "string", "default": "autumn-leaves" },
                    "comp_style": { "type": "string", "default": "swing" },
                    "seed": { "type": "integer", "default": 1 },
                    "transpose": { "type": "integer", "default": 0 }
                }
            }
        },
        {
            "name": "barry_dual_lens_compare",
            "description": "Run a side-by-side Dual-Lens harmonic audit comparing amadeus (Classical Roman numerals, Tonnetz PLR, chord-scales) against barry (3 Diminished Parents, 6th-Dim compression).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "chart_text": { "type": "string", "description": "Chord progression text, e.g. 'Dm7 | G7 | Cmaj6 | A7'" },
                    "benchmark": { "type": "string", "description": "Optional built-in benchmark slug (bach-chorale, chopin-prelude, rhythm-changes, giant-steps, monk-blues)" }
                }
            }
        },
        {
            "name": "barry_dual_geometry_inspect",
            "description": "Inspect synchronized Dual-Geometry coordinates: amadeus Neo-Riemannian Tonnetz + Chew 3D Spiral Array alongside barry's 4D Q4 Diminished Hypercube & Bipolar borrow arrows.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "input": { "type": "string", "description": "Standard slug (autumn-leaves, giant-steps), chord chart, or single chord symbol when key is given" },
                    "key": { "type": "string", "description": "Optional tonal key for single-chord frame inspection" },
                    "prev_chord": { "type": "string", "description": "Optional previous chord for PLR calculation" }
                },
                "required": ["input"]
            }
        },
        {
            "name": "barry_weimar_solo_forensics",
            "description": "Compute Weimar Jazzomat-style MLU solo forensics (interval entropy, syncopation ratio, melodic contour archetypes, chord-tone targeting) for a generated Barry solo.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "slug": { "type": "string", "default": "autumn-leaves" },
                    "seed": { "type": "integer", "default": 1 }
                }
            }
        },
        {
            "name": "barry_import_convert_chart",
            "description": "Import and convert jazz charts across Real Book text, irealb:// URLs, Impro-Visor .ls leadsheets, and ABC notation with repeat unrolling.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "content": { "type": "string", "description": "Chart text, irealb:// URL, Impro-Visor .ls, or ABC notation" },
                    "export_format": { "type": "string", "enum": ["summary", "ireal", "improvisor", "musicxml"], "default": "summary" }
                },
                "required": ["content"]
            }
        },
        {
            "name": "barry_generate_drill",
            "description": "Generate a deterministic Spaced-Repetition Daily Barry Trainer drill across 5 theory & ear categories.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "category": {
                        "type": "string",
                        "enum": ["sixth_dim_inversion", "borrow_chord", "half_step_parity", "dim_parent_ear", "upper_structure"],
                        "default": "sixth_dim_inversion"
                    },
                    "difficulty": { "type": "integer", "default": 1 },
                    "seed": { "type": "integer", "default": 42 }
                }
            }
        },
        {
            "name": "barry_nocturnal_reharm",
            "description": "Melody-led nocturnal / triadic-over-bass reharmonization: Barry Harris sixth-diminished, borrowed-diminished, Phrygian bII/V and extended-dominant upper structures per harmonic window, each voiced as sub bass + chest anchor + open upper triad. Voicings that put a semitone or b9 (13 semitones) under a sustained/strong-beat melody note are rejected (notes marked `passing` are allowed). Honors an optional fixed bass per window, scores vocal-pocket clarity (300-2500 Hz), and can realize the result as `ee_and_ah` (+0.25/+0.50/+0.75 16ths, downbeat silent except phrase beat 0) or `two_step` (+0.0/+1.5/+3.0) pluck events.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "melody": {
                        "type": "array",
                        "description": "Lead melody notes.",
                        "items": {
                            "type": "object",
                            "properties": {
                                "onset_beats": { "type": "number" },
                                "duration_beats": { "type": "number" },
                                "midi_pitch": { "type": "integer" },
                                "passing": { "type": "boolean", "default": false }
                            },
                            "required": ["onset_beats", "duration_beats", "midi_pitch"]
                        }
                    },
                    "tonic": { "type": "string", "description": "Key tonic, e.g. A, F#, Bb" },
                    "mood": { "type": "string", "enum": ["nocturnal_minor", "minor_sixth_dim", "phrygian_turnaround", "extended_dominant", "major"], "default": "nocturnal_minor" },
                    "window_beats": { "type": "number", "default": 4.0 },
                    "windows": { "type": "array", "description": "Optional explicit windows {start_beats, duration_beats, bass_pitch?}", "items": { "type": "object" } },
                    "total_beats": { "type": "number" },
                    "bass": { "type": "array", "description": "Optional fixed bassline [{onset_beats, midi_pitch}]", "items": { "type": "object" } },
                    "vocal_midi_range": { "type": "array", "items": { "type": "integer" }, "minItems": 2, "maxItems": 2 },
                    "pattern": { "type": "string", "enum": ["ee_and_ah", "two_step"] },
                    "pluck": { "type": "object", "description": "{phrase_anchor, phrase_length_beats, gate_beats}" }
                },
                "required": ["melody", "tonic"]
            }
        },
        {
            "name": "barry_transcribe_wav_xray",
            "description": "Decode a base64-encoded polyphonic .wav audio file through amadeus-ml CQT/Klapuri transcription -> PS13s1 spelling -> VoSA voice separation -> Barry Voicing X-Ray + Dual-Lens report + MusicXML.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "wav_base64": { "type": "string", "description": "Base64-encoded PCM .wav file bytes" }
                },
                "required": ["wav_base64"]
            }
        }
    ])
}

/// Optional callback hook invoked by `barry_transcribe_wav_xray` once `amadeus-ml` is linked.
pub type WavTranscribeHook = fn(&[u8]) -> Result<Value, String>;

fn execute_tool(name: &str, args: &Value, wav_hook: Option<WavTranscribeHook>) -> Result<Value, String> {
    match name {
        "barry_xray_voicing" => {
            let midi: Vec<u8> = args
                .get("midi_notes")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "missing array argument `midi_notes`".to_string())?
                .iter()
                .filter_map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok()))
                .collect();
            if midi.is_empty() {
                return Err("`midi_notes` must contain at least 1 valid MIDI note (0..=127)".into());
            }
            let ctx = args.get("context_chord").and_then(|v| v.as_str());
            let nxt = args.get("next_chord").and_then(|v| v.as_str());
            let report = xray_polyphonic_voicing(&midi, ctx, nxt);
            serde_json::to_value(report).map_err(|e| e.to_string())
        }
        "barry_solve_guitar_fretboard" => {
            let chord = args
                .get("chord")
                .and_then(|v| v.as_str())
                .unwrap_or("Cmaj6");
            let dt = args
                .get("drop_type")
                .and_then(|v| v.as_str())
                .map(GuitarDropType::from_str_loose)
                .unwrap_or_default();
            let ss = GuitarStringSet::from_str_for_drop(
                args.get("string_set").and_then(|v| v.as_str()),
                dt,
            );
            let study = solve_barry_guitar_voicings(chord, dt, ss).map_err(|e| e.to_string())?;
            serde_json::to_value(study).map_err(|e| e.to_string())
        }
        "barry_audit_bebop_parity" => {
            let syms: Vec<String> = args
                .get("chords")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(ToString::to_string))
                        .collect()
                })
                .filter(|v: &Vec<String>| !v.is_empty())
                .unwrap_or_else(|| vec!["Dm7".into(), "G7".into(), "Cmaj6".into(), "A7".into()]);
            let mut evs = Vec::with_capacity(syms.len());
            let dur = Rational::from_int(4);
            for (i, s) in syms.iter().enumerate() {
                let c = Chord::from_str(s).map_err(|e| e.to_string())?;
                evs.push(TimedEvent::new(Rational::from_int(i as i64) * dur, dur, c));
            }
            let prog = Timeline::from_events(evs);
            let start_p: Pitch = args
                .get("start_pitch")
                .and_then(|v| v.as_str())
                .unwrap_or("A4")
                .parse()
                .map_err(|e: amadeus_core::TheoryError| e.to_string())?;
            let seed = args.get("seed").and_then(|v| v.as_u64()).unwrap_or(1);
            let line =
                generate_bebop_line(&prog, Meter::COMMON, start_p, seed).map_err(|e| e.to_string())?;
            let mel_tl = line.timeline.map_values(|ap| ap.pitch);
            let audit = audit_melody(&mel_tl, &prog, Meter::COMMON);
            Ok(json!({
                "chords": syms,
                "note_count": line.timeline.len(),
                "downbeat_chord_tone_ratio": audit.downbeat_chord_tone_ratio,
                "chord_tone_downbeats": audit.chord_tone_downbeats,
                "total_downbeats": audit.total_downbeats,
                "devices_used": line.devices_used,
                "notes": line.timeline.events().iter().map(|e| json!({
                    "onset_beats": e.onset.to_f64(),
                    "pitch": e.value.pitch.to_string(),
                    "midi": e.value.pitch.midi().unwrap_or(60),
                    "role": format!("{:?}", e.value.role),
                })).collect::<Vec<_>>()
            }))
        }
        "barry_compose_concert_arrangement" => {
            let slug = args
                .get("slug")
                .and_then(|v| v.as_str())
                .unwrap_or("autumn-leaves");
            let comp = args
                .get("comp_style")
                .and_then(|v| v.as_str())
                .unwrap_or("swing");
            let seed = args.get("seed").and_then(|v| v.as_u64()).unwrap_or(1);
            let transpose = args
                .get("transpose")
                .and_then(|v| v.as_i64())
                .unwrap_or(0)
                .clamp(-6, 6) as i8;
            let req = JamRequest {
                song_slug: slug.into(),
                comp_style: CompingStyle::from_str_loose(comp),
                seed,
                transpose_semitones: transpose,
                ..JamRequest::default()
            };
            let concert = generate_concert_arrangement(&req).map_err(|e| e.to_string())?;
            Ok(json!({
                "song_slug": concert.song_slug,
                "song_title": concert.song_title,
                "key_label": concert.key_label,
                "bpm": concert.bpm,
                "total_bars": concert.total_bars,
                "total_beats": concert.total_beats,
                "total_notes": concert.notes.len(),
                "sections": concert.sections,
            }))
        }
        "barry_dual_lens_compare" => {
            let chart_text = if let Some(ct) = args.get("chart_text").and_then(|v| v.as_str()) {
                ct.to_string()
            } else if let Some(bm_slug) = args.get("benchmark").and_then(|v| v.as_str()) {
                builtin_dual_lens_benchmarks()
                    .into_iter()
                    .find(|b| b.slug.eq_ignore_ascii_case(bm_slug))
                    .map(|b| b.chart_text)
                    .ok_or_else(|| format!("unknown benchmark `{bm_slug}`"))?
            } else {
                "Dm7 | G7 | Cmaj6 | A7 | Dm7 | G7 | C6".to_string()
            };
            let report = compare_chart_dual_lens(&chart_text).map_err(|e| e.to_string())?;
            serde_json::to_value(report).map_err(|e| e.to_string())
        }
        "barry_dual_geometry_inspect" => {
            let input = args
                .get("input")
                .and_then(|v| v.as_str())
                .unwrap_or("autumn-leaves");
            if let Some(key) = args.get("key").and_then(|v| v.as_str()) {
                let prev = args.get("prev_chord").and_then(|v| v.as_str());
                let frame = dual_geometry_frame(input, key, prev).map_err(|e| e.to_string())?;
                serde_json::to_value(frame).map_err(|e| e.to_string())
            } else {
                let prog = dual_geometry_progression(input).map_err(|e| e.to_string())?;
                serde_json::to_value(prog).map_err(|e| e.to_string())
            }
        }
        "barry_weimar_solo_forensics" => {
            let slug = args
                .get("slug")
                .and_then(|v| v.as_str())
                .unwrap_or("autumn-leaves");
            let seed = args.get("seed").and_then(|v| v.as_u64()).unwrap_or(1);
            let std = lookup_standard(slug)
                .unwrap_or_else(|| builtin_standards().remove(0));
            let solo = improvise_barry_solo_with_taste(
                &std.progression,
                std.start_solo_pitch,
                SoloistStyle::Bebop,
                SoloStretch::Develop,
                TasteProfile::Storyteller,
                1,
                seed,
            );
            let profile = analyze_chorus_weimar(&solo, std.progression.total_duration().to_f64());
            serde_json::to_value(profile).map_err(|e| e.to_string())
        }
        "barry_import_convert_chart" => {
            let content = args
                .get("content")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing string argument `content`".to_string())?;
            let export_fmt = args
                .get("export_format")
                .and_then(|v| v.as_str())
                .unwrap_or("summary");
            if content.contains("X:") && content.contains("K:") {
                let dec = decode_abc(content).map_err(|e| e.to_string())?;
                let unrolled = dec.unrolled_score;
                let ptl = unrolled.to_timeline().map_values(|sn| sn.pitch);
                let dl = compare_notes_dual_lens(
                    &dec.title,
                    "abc",
                    &ptl,
                    Rational::from_int(2),
                    None,
                );
                let xml = if export_fmt == "musicxml" {
                    Some(encode_musicxml_score(&unrolled))
                } else {
                    None
                };
                Ok(json!({
                    "source_format": "abc",
                    "title": dec.title,
                    "key": dec.key.to_string(),
                    "unrolled_measures": unrolled.parts.first().map(|p| p.measures.len()).unwrap_or(0),
                    "chord_symbols": dec.chord_symbols.into_iter().map(|(_, s)| s).collect::<Vec<_>>(),
                    "dual_lens_verdict": dl.parsimony.overall_verdict,
                    "musicxml": xml,
                }))
            } else {
                let chart = parse_custom_chart(content).map_err(|e| e.to_string())?;
                let exported = match export_fmt {
                    "ireal" => Some(export_ireal_url(&chart, "Barry Harris")),
                    "improvisor" => Some(export_improvisor_ls(&chart, "Barry Harris")),
                    _ => None,
                };
                Ok(json!({
                    "source_format": "chart",
                    "title": chart.title,
                    "key_label": chart.key_label,
                    "total_bars": chart.total_bars,
                    "default_bpm": chart.default_bpm,
                    "export_format": export_fmt,
                    "exported": exported,
                }))
            }
        }
        "barry_generate_drill" => {
            let cat = args
                .get("category")
                .and_then(|v| v.as_str())
                .unwrap_or("sixth_dim_inversion");
            let diff = args.get("difficulty").and_then(|v| v.as_u64()).unwrap_or(1) as u8;
            let seed = args.get("seed").and_then(|v| v.as_u64()).unwrap_or(42) as u32;
            let drill = generate_barry_drill(cat, diff, seed);
            serde_json::to_value(drill).map_err(|e| e.to_string())
        }
        "barry_nocturnal_reharm" => {
            let req: NocturnalReharmRequest = serde_json::from_value(args.clone())
                .map_err(|e| format!("invalid nocturnal reharm request: {e}"))?;
            let report = nocturnal_reharm(&req).map_err(|e| e.to_string())?;
            serde_json::to_value(report).map_err(|e| e.to_string())
        }
        "barry_transcribe_wav_xray" => {
            let b64 = args
                .get("wav_base64")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing string argument `wav_base64`".to_string())?;
            let bytes = decode_base64(b64)?;
            if bytes.len() < 44 || &bytes[..4] != b"RIFF" {
                return Err("`wav_base64` did not decode to a valid RIFF/WAVE header".into());
            }
            if let Some(hook) = wav_hook {
                hook(&bytes)
            } else {
                let rep = transcribe_wav_bytes_to_dual_lens(&bytes)?;
                serde_json::to_value(rep).map_err(|e| e.to_string())
            }
        }
        other => Err(format!("unknown tool `{other}`")),
    }
}

fn resource_definitions() -> Value {
    json!([
        {
            "uri": "barry://adrs/summary",
            "name": "Barry & Amadeus Architecture Decision Records (ADR-001..ADR-014)",
            "description": "Summary of all 14 architectural decisions governing zero-unsafe pure Rust, WASM worklets, Strudel, DAW plugins, MIDI 2.0, and ADR-010 symbolic guards.",
            "mimeType": "text/markdown"
        },
        {
            "uri": "barry://benchmark/dual-lens",
            "name": "Empirical Dual-Lens Corpus Benchmark (amadeus vs. barry)",
            "description": "Live deterministic 5-idiom corpus benchmark measuring 3-Parent parsimony, Chew 3D Spiral Array tensile strain, and Drop-2 vs Rootless L1.",
            "mimeType": "text/markdown"
        },
        {
            "uri": "barry://curriculum/overview",
            "name": "Open Educator Curriculum Kits (6 Modules)",
            "description": "Overview of the 6 classroom curriculum kits spanning Barry 6th-Dim, Bebop Parity, Kingstone Guitar, Fux 5-Species, Dual Geometry, and Xenharmonic MOS/MIDI 2.0.",
            "mimeType": "text/markdown"
        }
    ])
}

fn read_resource_content(uri: &str) -> Result<(&'static str, String), String> {
    match uri {
        "barry://adrs/summary" => Ok((
            "text/markdown",
            "# Amadeus & Barry Architecture Decision Records (ADR-001..ADR-014)\n\n\
             - **ADR-001**: Pure Rust `#![forbid(unsafe_code)]` core compiling identically to native, WASM, Python, and CLAP/VST3.\n\
             - **ADR-002**: Zero-import, zero-allocation 6-bus Rust→WASM `amadeus-worklet` v2 (`<64 KB`).\n\
             - **ADR-003**: Official `@barry-jazz/strudel` live-coding combinators.\n\
             - **ADR-005**: Optional `amadeus-xenharmonic` crate keeping `amadeus-core` 12-bit `PCSet` untouched.\n\
             - **ADR-007**: Native `nih-plug` CLAP & VST3 DAW plugins with lock-free 60 FPS `Editor` GUIs.\n\
             - **ADR-008**: Native MIDI 2.0 UMP `SMF2CLIP` (`.midi2`) Pitch 7.25 (`<0.0001c`) + ODDSound `MTS-ESP` IPC.\n\
             - **ADR-010**: Out-of-core ML/sidecar crates (`amadeus-ml`, `barry-ml`) strictly verified by `barry-core` hard symbolic guards.\n"
                .to_string(),
        )),
        "barry://benchmark/dual-lens" => Ok((
            "text/markdown",
            run_dual_lens_corpus_benchmark().to_markdown(),
        )),
        "barry://curriculum/overview" => Ok((
            "text/markdown",
            "# Open Educator Curriculum Kits (`docs/curriculum/`)\n\n\
             1. `01-barry-sixth-dim-foundation.md` — Scales of Chords, Diminished Parents (`D0`/`D1`/`D2`), and 1/2/3-Note Borrowing.\n\
             2. `02-bebop-parity-and-solo-architecture.md` — Half-Step Rules, Downbeat Chord-Tone Parity, and Weimar MLU Forensics.\n\
             3. `03-alan-kingstone-barry-guitar.md` — 6-String Drop-2 / Drop-3 / Drop-2&4 Fretboard Voice Leading.\n\
             4. `04-fux-five-species-counterpoint.md` — Strict 1st–5th Florid Species Counterpoint & Viterbi Figured Bass.\n\
             5. `05-dual-geometry-tonnetz-spiral-q4.md` — Neo-Riemannian Tonnetz + Chew 3D Spiral Array ↔ Barry 4D `Q4` Hypercube.\n\
             6. `06-xenharmonic-mos-and-midi2.md` — Erv Wilson MOS, CPS Hexany/Eikosany, Regular Temperaments & MIDI 2.0 Pitch 7.25.\n"
                .to_string(),
        )),
        other => Err(format!("unknown resource URI `{other}`")),
    }
}

fn prompt_definitions() -> Value {
    json!([
        {
            "name": "barry_harmonize_standard",
            "description": "Guided workflow to analyze, harmonize, and arrange a jazz standard using Barry Harris 6th-Diminished voicings and 5-Horn Supersax.",
            "arguments": [
                { "name": "standard", "description": "Standard slug or chord progression (default: autumn-leaves)", "required": false }
            ]
        },
        {
            "name": "barry_coach_voicing",
            "description": "Guided workflow to diagnose a student's piano or guitar MIDI grip via Barry Voicing X-Ray and recommend minimal-L1 voice-leading resolutions.",
            "arguments": [
                { "name": "midi_notes", "description": "Comma-separated MIDI notes, e.g. 53,57,60,64", "required": true },
                { "name": "context_chord", "description": "Optional context chord symbol", "required": false }
            ]
        }
    ])
}

fn render_prompt(name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "barry_harmonize_standard" => {
            let std_name = args
                .get("standard")
                .and_then(|v| v.as_str())
                .unwrap_or("autumn-leaves");
            Ok(json!({
                "description": format!("Barry Harris harmonization plan for `{std_name}`"),
                "messages": [{
                    "role": "user",
                    "content": {
                        "type": "text",
                        "text": format!(
                            "Analyze `{std_name}` with `barry_dual_lens_compare` and `barry_dual_geometry_inspect`, \
                             then generate a 6-section concert arrangement with `barry_compose_concert_arrangement`. \
                             Explain every Diminished Parent (`D0`/`D1`/`D2`) shift and highlight 5-Horn Supersax shout voicings."
                        )
                    }
                }]
            }))
        }
        "barry_coach_voicing" => {
            let notes = args
                .get("midi_notes")
                .and_then(|v| v.as_str())
                .unwrap_or("53,57,60,64");
            let ctx = args
                .get("context_chord")
                .and_then(|v| v.as_str())
                .unwrap_or("Dm7");
            Ok(json!({
                "description": format!("Barry Harris voicing coaching for [{notes}] over {ctx}"),
                "messages": [{
                    "role": "user",
                    "content": {
                        "type": "text",
                        "text": format!(
                            "Call `barry_xray_voicing` on midi_notes=[{notes}] with context_chord=\"{ctx}\". \
                             Explain its Barry 6th-Diminished scale, Diminished Parent, Bipolar borrow vector, \
                             and recommend the lowest-L1 resolution card plus an Alan Kingstone guitar grip via `barry_solve_guitar_fretboard`."
                        )
                    }
                }]
            }))
        }
        other => Err(format!("unknown prompt `{other}`")),
    }
}

/// Handle a single MCP JSON-RPC 2.0 request line with an optional WAV transcription hook.
///
/// Returns `None` for JSON-RPC notifications (such as `notifications/initialized`) as required
/// by the MCP specification, and `Some(json_response)` for all requests with an `id`.
pub fn handle_barry_mcp_jsonrpc_with_hook(
    request_line: &str,
    wav_hook: Option<WavTranscribeHook>,
) -> Option<String> {
    let parsed: Value = match serde_json::from_str(request_line.trim()) {
        Ok(v) => v,
        Err(err) => {
            return Some(
                json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {err}") }
                })
                .to_string(),
            );
        }
    };

    let method = parsed.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let id = parsed.get("id").cloned();

    // JSON-RPC 2.0 notifications carry no `id` and expect no reply.
    if id.is_none() || method.starts_with("notifications/") {
        return None;
    }
    let id_val = id.unwrap_or(Value::Null);
    let params = parsed.get("params").cloned().unwrap_or_else(|| json!({}));

    let resp = match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false },
                    "prompts": { "listChanged": false }
                },
                "serverInfo": {
                    "name": "barry-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        }),
        "ping" => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {}
        }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "tools": barry_mcp_tool_definitions()
            }
        }),
        "tools/call" => {
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let tool_args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match execute_tool(tool_name, &tool_args, wav_hook) {
                Ok(payload) => {
                    let pretty = serde_json::to_string_pretty(&payload)
                        .unwrap_or_else(|_| payload.to_string());
                    json!({
                        "jsonrpc": "2.0",
                        "id": id_val,
                        "result": {
                            "content": [{ "type": "text", "text": pretty }],
                            "structuredContent": payload,
                            "isError": false
                        }
                    })
                }
                Err(msg) => json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "content": [{ "type": "text", "text": msg }],
                        "isError": true
                    }
                }),
            }
        }
        "resources/list" => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": { "resources": resource_definitions() }
        }),
        "resources/read" => {
            let uri = params.get("uri").and_then(|v| v.as_str()).unwrap_or("");
            match read_resource_content(uri) {
                Ok((mime, text)) => json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "contents": [{ "uri": uri, "mimeType": mime, "text": text }]
                    }
                }),
                Err(msg) => json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "error": { "code": -32602, "message": msg }
                }),
            }
        }
        "prompts/list" => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": { "prompts": prompt_definitions() }
        }),
        "prompts/get" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let pargs = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match render_prompt(name, &pargs) {
                Ok(result) => json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": result
                }),
                Err(msg) => json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "error": { "code": -32602, "message": msg }
                }),
            }
        }
        other => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "error": { "code": -32601, "message": format!("Method not found: {other}") }
        }),
    };

    Some(resp.to_string())
}

/// Handle a single MCP JSON-RPC 2.0 request line using the default `barry-mcp` runtime.
pub fn handle_barry_mcp_jsonrpc(request_line: &str) -> Option<String> {
    handle_barry_mcp_jsonrpc_with_hook(request_line, None)
}

/// Export a collaborative multi-peer Jam Room session (`RecordedRoomNote[]` JSON + chart + tempo)
/// into a valid multi-part **MusicXML 4.0** group score (`<score-partwise>`).
pub fn export_jam_room_musicxml(
    recorded_events_json: &str,
    chart_text: &str,
    tempo_bpm: f64,
) -> Result<String, String> {
    use std::collections::BTreeMap;
    use amadeus_core::SpellingPreference;
    use amadeus_score::{Score, ScoreNote};
    use barry_core::{
        beats_to_rational, lookup_standard, parse_custom_chart, voice_lead_progression_style,
        JazzVoicingStyle, RecordedRoomNote,
    };

    let trimmed = recorded_events_json.trim();
    let recorded: Vec<RecordedRoomNote> = if trimmed.is_empty() || trimmed == "[]" {
        Vec::new()
    } else if trimmed.starts_with('[') {
        serde_json::from_str(trimmed).map_err(|e| format!("invalid recorded_events_json: {e}"))?
    } else {
        let v: Value =
            serde_json::from_str(trimmed).map_err(|e| format!("invalid recorded_events_json: {e}"))?;
        if let Some(arr) = v.get("events").or_else(|| v.get("notes")) {
            serde_json::from_value(arr.clone())
                .map_err(|e| format!("invalid recorded events array: {e}"))?
        } else {
            Vec::new()
        }
    };

    let eff_bpm = if tempo_bpm.is_finite() {
        tempo_bpm.clamp(55.0, 300.0)
    } else {
        136.0
    };

    let mut score_evs: Vec<TimedEvent<ScoreNote>> = Vec::new();
    let mut title = "Barry Collaborative Jam Room".to_string();

    // Optional chart guide part (RH Barry Drop-2 comping) so the group score always carries harmonic context
    let chart_trimmed = chart_text.trim();
    if !chart_trimmed.is_empty() {
        let norm = chart_trimmed.to_ascii_lowercase().replace([' ', '_'], "-");
        let prog_opt = if let Some(std_chart) = lookup_standard(&norm) {
            title = format!("{} (Jam Room)", std_chart.title);
            Some(std_chart.progression)
        } else if let Ok(parsed) = parse_custom_chart(chart_trimmed) {
            if !parsed.title.is_empty() && parsed.title != "Custom Chart" {
                title = format!("{} (Jam Room)", parsed.title);
            }
            Some(parsed.progression)
        } else {
            None
        };
        if let Some(prog) = prog_opt {
            let voiced =
                voice_lead_progression_style(&prog, JazzVoicingStyle::BarrySixthDimDrop2, 48, 72);
            for sl in voiced {
                for &p in &sl.pitches {
                    score_evs.push(TimedEvent::new(
                        sl.onset,
                        sl.duration,
                        ScoreNote::new(p, 72)
                            .with_part("P0-Backing-Comp")
                            .with_voice("1"),
                    ));
                }
            }
        }
    }

    // Assign each recorded peer a distinct MusicXML part ID
    let mut peer_parts: BTreeMap<String, String> = BTreeMap::new();
    for ev in recorded {
        if !ev.onset_beats.is_finite() || !ev.duration_beats.is_finite() {
            continue;
        }
        let next_idx = peer_parts.len() + 1;
        let part_id = peer_parts
            .entry(ev.peer_id.clone())
            .or_insert_with(|| {
                let clean_name: String = ev
                    .peer_name
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .take(18)
                    .collect();
                let label = if clean_name.is_empty() {
                    format!("Peer{next_idx}")
                } else {
                    clean_name
                };
                format!("P{next_idx}-{label}")
            })
            .clone();
        let onset = beats_to_rational(ev.onset_beats.max(0.0));
        let dur = beats_to_rational(ev.duration_beats.clamp(0.125, 16.0));
        let midi = ev.midi.clamp(21, 108);
        let pitch = Pitch::from_midi(midi, SpellingPreference::Flat)
            .map_err(|e| format!("invalid MIDI pitch {midi}: {e}"))?;
        let vel = ev.velocity.clamp(1, 127);
        score_evs.push(TimedEvent::new(
            onset,
            dur,
            ScoreNote::new(pitch, vel)
                .with_part(&part_id)
                .with_voice("1"),
        ));
    }

    if score_evs.is_empty() {
        let c4: Pitch = "C4".parse().expect("valid C4");
        score_evs.push(TimedEvent::new(
            Rational::ZERO,
            Rational::from_int(4),
            ScoreNote::new(c4, 80).with_part("P1-JamRoom").with_voice("1"),
        ));
    }

    let tl = Timeline::from_events(score_evs);
    let score = Score::from_timeline(&title, &tl, Meter::COMMON, 0, eff_bpm);
    Ok(encode_musicxml_score(&score))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barry_mcp_jsonrpc_handshake_tools_resources_and_prompts() {
        let init_raw = handle_barry_mcp_jsonrpc(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        )
        .unwrap();
        let init: Value = serde_json::from_str(&init_raw).unwrap();
        assert_eq!(init["result"]["protocolVersion"], MCP_PROTOCOL_VERSION);
        assert_eq!(init["result"]["serverInfo"]["name"], "barry-mcp");

        // Notifications must return None
        assert!(handle_barry_mcp_jsonrpc(
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
        )
        .is_none());

        // tools/list returns all 11 deterministic tools
        let tools_raw =
            handle_barry_mcp_jsonrpc(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        let tools: Value = serde_json::from_str(&tools_raw).unwrap();
        assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 11);

        // resources/list & resources/read
        let res_raw = handle_barry_mcp_jsonrpc(
            r#"{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"barry://benchmark/dual-lens"}}"#,
        )
        .unwrap();
        let res: Value = serde_json::from_str(&res_raw).unwrap();
        assert!(res["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Empirical Dual-Lens Corpus Benchmark"));

        // prompts/list & prompts/get
        let pr_raw = handle_barry_mcp_jsonrpc(
            r#"{"jsonrpc":"2.0","id":4,"method":"prompts/get","params":{"name":"barry_coach_voicing","arguments":{"midi_notes":"53,57,60,64","context_chord":"Dm7"}}}"#,
        )
        .unwrap();
        let pr: Value = serde_json::from_str(&pr_raw).unwrap();
        assert!(pr["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap()
            .contains("barry_xray_voicing"));
    }

    #[test]
    fn barry_mcp_executes_all_nine_symbolic_tools_cleanly() {
        let calls = [
            (
                "barry_xray_voicing",
                json!({"midi_notes": [53, 57, 60, 64], "context_chord": "Dm7", "next_chord": "G7"}),
            ),
            (
                "barry_solve_guitar_fretboard",
                json!({"chord": "Cmaj6", "drop_type": "drop2", "string_set": "4321"}),
            ),
            (
                "barry_audit_bebop_parity",
                json!({"chords": ["Dm7", "G7", "Cmaj6", "A7"], "seed": 3}),
            ),
            (
                "barry_compose_concert_arrangement",
                json!({"slug": "autumn-leaves", "seed": 2}),
            ),
            (
                "barry_dual_lens_compare",
                json!({"chart_text": "Dm7 | G7 | Cmaj6 | A7"}),
            ),
            (
                "barry_dual_geometry_inspect",
                json!({"input": "giant-steps"}),
            ),
            (
                "barry_weimar_solo_forensics",
                json!({"slug": "autumn-leaves", "seed": 1}),
            ),
            (
                "barry_import_convert_chart",
                json!({"content": "Dm7 | G7 | Cmaj6 | A7", "export_format": "ireal"}),
            ),
            (
                "barry_generate_drill",
                json!({"category": "borrow_chord", "difficulty": 1, "seed": 7}),
            ),
        ];

        for (idx, (name, args)) in calls.iter().enumerate() {
            let req = json!({
                "jsonrpc": "2.0",
                "id": idx + 10,
                "method": "tools/call",
                "params": { "name": name, "arguments": args }
            })
            .to_string();
            let raw = handle_barry_mcp_jsonrpc(&req).unwrap();
            let v: Value = serde_json::from_str(&raw).unwrap();
            assert_eq!(
                v["result"]["isError"],
                Value::Bool(false),
                "tool `{name}` returned error: {v}"
            );
        }
    }

    fn call_tool(name: &str, args: Value) -> Value {
        let req = json!({
            "jsonrpc": "2.0", "id": 77, "method": "tools/call",
            "params": { "name": name, "arguments": args }
        })
        .to_string();
        serde_json::from_str(&handle_barry_mcp_jsonrpc(&req).unwrap()).unwrap()
    }

    #[test]
    fn nocturnal_reharm_tool_is_listed_and_returns_clash_free_plan() {
        let tools_raw =
            handle_barry_mcp_jsonrpc(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        assert!(tools_raw.contains("barry_nocturnal_reharm"));

        let v = call_tool(
            "barry_nocturnal_reharm",
            json!({
                "melody": [
                    {"onset_beats": 0.0, "duration_beats": 4.0, "midi_pitch": 69},
                    {"onset_beats": 4.0, "duration_beats": 4.0, "midi_pitch": 72}
                ],
                "tonic": "A",
                "mood": "nocturnal_minor",
                "bass": [
                    {"onset_beats": 0.0, "midi_pitch": 33},
                    {"onset_beats": 4.0, "midi_pitch": 35}
                ],
                "pattern": "ee_and_ah"
            }),
        );
        assert_eq!(v["result"]["isError"], Value::Bool(false), "{v}");
        let text = v["result"]["content"][0]["text"].as_str().unwrap();
        let report: Value = serde_json::from_str(text).unwrap();
        assert_eq!(report["hard_clash_count"], 0);
        assert_eq!(report["bass_constraints_satisfied"], Value::Bool(true));
        assert!(!report["pluck_events"].as_array().unwrap().is_empty());
    }

    #[test]
    fn nocturnal_reharm_tool_reports_invalid_input_as_tool_error() {
        let v = call_tool("barry_nocturnal_reharm", json!({"tonic": "A"}));
        assert_eq!(v["result"]["isError"], Value::Bool(true), "{v}");
    }

    #[test]
    fn barry_mcp_end_to_end_demo_wav_synth_and_transcribe_xray_roundtrip() {
        let wav = synthesize_demo_chord_progression_wav("Dm7 | G7 | Cmaj6 | A7", 120.0).unwrap();
        assert!(wav.len() > 1000 && &wav[..4] == b"RIFF");
        let b64 = encode_base64(&wav);
        let req = json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "tools/call",
            "params": {
                "name": "barry_transcribe_wav_xray",
                "arguments": { "wav_base64": b64 }
            }
        })
        .to_string();
        let raw = handle_barry_mcp_jsonrpc(&req).unwrap();
        let v: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(v["result"]["isError"], Value::Bool(false), "wav xray failed: {v}");
        let sc = &v["result"]["structuredContent"];
        assert!(sc["detected_notes_count"].as_u64().unwrap() >= 4);
        assert!(sc["musicxml"].as_str().unwrap().contains("<score-partwise"));
        assert!(!sc["voicing_xrays"].as_array().unwrap().is_empty());
    }

    #[test]
    fn jam_room_multi_peer_musicxml_export_succeeds() {
        let events = json!([
            {"peer_id": "local", "peer_name": "Ryan Rhodes", "bus": 0, "midi": 64, "onset_beats": 0.0, "duration_beats": 1.0, "velocity": 96},
            {"peer_id": "peer-sax", "peer_name": "Sonny Sax", "bus": 5, "midi": 72, "onset_beats": 2.0, "duration_beats": 1.5, "velocity": 104}
        ])
        .to_string();
        let xml = export_jam_room_musicxml(&events, "| Cm7 | F7 | Bbmaj7 | Ebmaj7 |", 140.0).unwrap();
        assert!(xml.contains("<score-partwise"));
        assert!(xml.contains("P0-Backing-Comp"));
        assert!(xml.contains("RyanRhodes"));
        assert!(xml.contains("SonnySax"));
    }
}
