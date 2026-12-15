# Technical Architecture (`amadeus` + `barry`)

This guide explains how **`amadeus`** (general algebraic music theory) and **`barry`** (Barry Harris 6th-diminished & modern jazz superset) fit together across Rust crates, WebAssembly, Python (`PyO3`), browser `AudioWorklet` DSP, Hybrid MusicXML engraving, and native `nih-plug` CLAP/VST3 DAW plugins.

All architectural choices below follow our **14 locked Architecture Decision Records** ([`docs/decisions.md`](./decisions.md)).

---

## 1. Layered Workspace Topology (`amadeus` ↔ `barry`)

Both repositories share one strict rule: **`amadeus` never depends on `barry`**, and **neither repository has any reverse dependency on external DAW/recording-evidence tools such as `pocket`** (ADR-014). Core theory crates forbid `unsafe` (`#![forbid(unsafe_code)]`) and carry zero OS/FFI dependencies so they compile identically to native targets and `wasm32-unknown-unknown`.

```mermaid
flowchart TD
  subgraph Targets["Delivery Targets & Interactive Studios"]
    WEB["10 Web Studios\n(barry-ts 8 pages + amadeus-ts 2 pages)"]
    CLI["CLIs\n(amadeus-cli & barry-cli)"]
    PY["Python MIR\n(amadeus-py & barry-py · PyO3 abi3-py311)"]
    PLUG["Native DAW Plugins\n(amadeus-plug & barry-plug · nih-plug CLAP+VST3)"]
  end

  subgraph Barry["barry Workspace (MIT OR Apache-2.0)"]
    BC["barry-core\nGenesis · Q4 · 6th-Dim · Bipolar · Monk X-Ray\nWeimar MLU · PCFG · Voicings · 5-Horn · DSL"]
    BW["barry-wasm\nwasm-bindgen + opt-in sf2"]
  end

  subgraph Amadeus["amadeus Workspace (MIT OR Apache-2.0)"]
    AC["amadeus-core\nSL2(Z) Pitch · Rational Time · PS13s1\n224 Forte/ToneRow · Dialect · DP Counterpoint · Tuning"]
    AS["amadeus-score (ADR-001)\nHierarchical Score→Part→Measure→Voice DOM"]
    AIO["amadeus-io\nMIDI/MPE · MusicXML 4.0 · .rntxt · **kern · Ly · WAV"]
    AA["amadeus-audio\nZero-Asset Rhodes/Piano + opt-in rustysynth SF2"]
    AWK["amadeus-worklet (ADR-002)\n30 KB Zero-Alloc C-ABI WASM Synth"]
    AW["amadeus-wasm\nwasm-bindgen"]
  end

  WEB --> BW
  WEB --> AW
  WEB --> AWK
  CLI --> BC
  CLI --> AIO
  CLI --> AA
  PY --> BC
  PY --> AC
  PLUG --> BC
  PLUG --> AC

  BW --> BC
  BW --> AS
  BW --> AIO
  BW --> AA
  AW --> AC
  AW --> AS
  AW --> AIO
  AW --> AA

  BC --> AC
  AS --> AC
  AIO --> AC
  AIO --> AS
  AA --> AC
```

### Key Boundary Invariants
- **`amadeus-core` is pitch- and time-exact**: Every `Pitch` lives on the $SL_2(\mathbb{Z})$ `(fifths, octaves)` line-of-fifths lattice (`F#4 != Gb4`), and every metric offset/duration uses exact `Rational` arithmetic (`1/3` triplet never rounds to float drift).
- **`barry-core` is a strict superset**: `barry-core` re-exports `amadeus_core as amadeus` and layers Barry Harris harmonic/melodic algebra, Weimar empirical solo analysis, Impro-Visor PCFG generation, iReal/Impro-Visor chart interop, and ensemble arranging cleanly on top.
- **Standalone native/binary crates stay excluded from default workspace members** where appropriate (`barry-py`, `barry-plug`, `amadeus-py`, `amadeus-plug`, `amadeus-worklet`) so standard `cargo test --workspace` stays fast while CI and verification target each crate explicitly.

---

## 2. Dual-Layer Score IR: Flat `Timeline<T>` vs. `amadeus-score` (ADR-001)

Rather than forcing MIR/audio algorithms through a heavy notation tree—or losing notation structure during MusicXML/engraving round-trips—`amadeus` implements a **dual-layer IR**:

```mermaid
flowchart LR
  MIDI["MIDI / MPE (.mid)\n+ PS13s1 Speller"] --> TL["amadeus-core::Timeline<NoteEvent>\nFlat exact-Rational event vector\n(Fast MIR · DSP · Voice-Leading · WASM)"]
  KERN["Humdrum **kern\n& RomanText (.rntxt)"] --> TL
  TL -->|"Score::from_timeline()"| DOM["amadeus-score::Score\nPart → Measure → Voice → ScoreItem\n(Ties · Clefs · Dynamics · Barlines)"]
  MXML_IN["MusicXML 4.0 Import"] --> DOM
  DOM -->|"score.to_timeline()"| TL
  DOM -->|"encode_musicxml_score()"| MXML_OUT["MusicXML 4.0 Export\n& Browser Hybrid Engraving"]
```

- **Flat `Timeline<T>` (`amadeus-core`)**: Contiguous sorted `TimedEvent<T>` records with exact `Rational` onset and duration. Ideal for zero-overhead synthesis (`amadeus-audio`), harmonic segmentation (`score_analysis`), Weimar MLU analysis (`barry-core::weimar`), and real-time jam rendering (`barry-core::jam`).
- **Hierarchical `Score` DOM (`amadeus-score`)**: Models `Score → Part → Measure → Voice → ScoreItem { Note, Chord, Rest }` with `TieKind` (`Start`/`Continue`/`Stop`), `Dynamic`, `Articulation`, `Clef`, `MeasureAttributes` (key fifths, meter, tempo BPM, divisions), and `Barline`. Powers multi-part MusicXML 4.0 export (`P1-Frontline`, `P2-Comp`, `P3-Bass` in `barry`, and tied 4th-species counterpoint in `amadeus`).

---

## 3. Zero-Allocation C-ABI Rust→WASM `AudioWorklet` Pipeline (ADR-002)

Browser audio runs on a real-time thread where JavaScript garbage collection causes clicks and `SharedArrayBuffer` requires `COOP`/`COEP` headers that break static hosts like GitHub Pages. `crates/amadeus-worklet` solves both constraints cleanly:

- **Artifact**: `amadeus/packages/amadeus-ts/pkg/amadeus_worklet.wasm` (**30 KB** release build, **`0` WASM imports**, zero heap allocations and zero `exp()`/`sqrt()` calls inside `process()`).
- **DSP Engine**: 16-voice polyphonic fixed-array synthesizer with **Patch `0`** (Suitcase Rhodes FM Tine EP with velocity bark & recursive-phasor stereo tremolo) and **Patch `1`** (Warm Acoustic Grand Piano), precomputing all envelope, decay, pan, and phase-step constants once in `note_on_hz`, supporting 12-TET `note_on`, exact microtonal `note_on_hz`, CC64 sustain (`set_sustain`), and soft stereo limiting.
- **Exact C-ABI Exports**: `memory`, `init(sample_rate)`, `note_on(midi, vel)`, `note_on_hz(tag, hz, vel)`, `note_off(tag)`, `set_sustain(down)`, `set_patch(patch)`, `panic()`, `out_left_ptr()`, `out_right_ptr()`, `process(frames)`.

```mermaid
sequenceDiagram
  participant UI as Browser Main Thread (lab.html / practice.html)
  participant AW as AudioWorkletProcessor (rhodes-worklet.js / amadeus-worklet-processor.js)
  participant WASM as amadeus_worklet.wasm (30 KB · 0 Imports)

  UI->>UI: fetch("amadeus_worklet.wasm") -> ArrayBuffer
  UI->>AW: port.postMessage({ type: "wasm", bytes }, [bytes])
  AW->>WASM: WebAssembly.instantiate(bytes, {})
  AW->>WASM: init(sampleRate)
  AW-->>UI: port.postMessage({ type: "wasmReady" })
  Note over UI,AW: Zero COOP/COEP headers required! Works on GitHub Pages.
  UI->>AW: Live Web MIDI / Microtonal note_on / set_patch / set_sustain
  AW->>WASM: note_on(midi, vel) / note_on_hz(tag, hz, vel)
  loop Every 128-frame Audio Quantum
    AW->>WASM: process(128)
    AW->>WASM: Cached Float32Array views at out_left_ptr() & out_right_ptr()
    AW-->>AW: Copy stereo PCM to Web Audio outputs[0]
  end
```

Both `amadeus/packages/amadeus-ts/demo/lab.html` and `barry/packages/barry-ts/demo/practice.html` share this exact `30 KB` WASM binary (`rhodes-worklet.js` caches its `Float32Array` output views to avoid per-quantum JS allocations and gracefully falls back to JS Rhodes synthesis if loaded standalone).

---

## 4. 10-Channel Web MIDI Pro Mode, Opt-In `.sf2` & Web Worker Jam Loop (ADR-009)

For continuous ensemble jazz (`radio.html`), chorus generation and audio rendering stay off the UI thread:

1. **Off-Thread Worker (`packages/barry-ts/demo/jam-worker.js`)**: Loads `barry_wasm_bg.wasm` (compiled with `amadeus-audio`'s pure-Rust `sf2` feature enabled via `rustysynth`) and renders upcoming choruses into stereo PCM `Float32Array` buffers transferred zero-copy back to the main thread.
2. **Zero-Asset Default + Opt-In Local `.sf2`**: With no SoundFont loaded, `amadeus-audio`'s zero-asset Rhodes/bass/drum/horn DSP renders immediately (`0 MB` downloads). When a user selects a local `.sf2` file in `radio.html`, `setJamSoundFont(bytes, program)` validates the `RIFF/sfbk` header and routes chorus auditioning through `rustysynth` directly inside WASM memory.
3. **10-Channel Pro Web MIDI Out (`barry-core::jam::midi_channel_for_voice`)**: Routes every bandstand voice onto a dedicated hardware/DAW MIDI channel so `radio.html` can drive studio VSTs (Logic, Ableton Live, Reaper, hardware synths):

| MIDI Channel (1-indexed) | Internal Index | Ensemble Role |
|---|---|---|
| **Ch 1** | `0` | Acoustic Walking Bass |
| **Ch 2** | `1` | Rhodes / Piano 6th-Dim Comping |
| **Ch 3** | `2` | Lead Frontline / Horn 1 (Lead Alto) |
| **Ch 4** | `3` | Counter-Soloist / Horn 2 |
| **Ch 5** | `4` | Horn 3 (Inner Barry 6th-Dim Voice) |
| **Ch 6** | `5` | Horn 4 (Inner Barry 6th-Dim Voice) |
| **Ch 7** | `6` | Baritone Sax / Horn 5 (`-12` st Double Lead in 5-Horn Supersax) |
| **Ch 8** | `7` | Guide-Tone Shell Pad |
| **Ch 9** | `8` | Crate-Digging Sampler Chops |
| **Ch 10** | `9` | GM Drums (Swing Ride, Hi-Hat Chick, Brushed Snare, Kick) |

---

## 5. Hybrid Notation & Full-Score Engraving Pipeline (ADR-012)

Notation stays fast and **100% zero-network on initial load** while still delivering publication-grade engraving on demand:

1. **Instant Zero-Network Grand Staff SVG**:
   - `barry/packages/barry-ts/demo/notation-engine.js` renders exact spelled diatonic positions, accidentals, ledger lines, barlines, chord symbols, and color-coded Barry voices straight into an inline SVG Grand Staff modal inside `radio.html` and `dual-lens.html`.
   - `amadeus/packages/amadeus-ts/demo/lab.html` renders an inline 2-voice Grand Staff SVG for 1st/2nd/4th-Species Counterpoint (including cross-barline suspension ties).
2. **Lossless MusicXML 4.0 Export**:
   - Powered by `amadeus-score` + `amadeus-io::encode_musicxml_score` via `exportJamMusicXml`, `exportChartMusicXml`, and `counterpointToMusicXml` (plus `barry jam --musicxml` / `barry chart --musicxml` in CLI).
3. **Opt-In Lazy Verovio WASM**:
   - Clicking **⚡ Render via Verovio WASM (CDN)** inside the Full-Score modal dynamically loads Verovio WASM *only on explicit user click* and pipes our MusicXML 4.0 directly into publication-grade engraving — guaranteeing zero unwanted network requests on page load.

---

## 6. Native `nih-plug` CLAP + VST3 DAW MIDI-FX Pipeline (ADR-007)

Both `crates/amadeus-plug` and `crates/barry-plug` wrap the pure-Rust core crates directly inside [`nih-plug`](https://github.com/robbert-vdh/nih-plug) exporting both **CLAP** (`nih_export_clap!`) and **VST3** (`nih_export_vst3!`) with zero GUI dependencies and deterministic audio-thread behavior:

```mermaid
flowchart LR
  DAW["DAW MIDI Track\n(Live · Reaper · Bitwig · Logic)"] -->|"NoteOn / NoteOff"| PLUG["amadeus-plug / barry-plug\n(nih-plug CLAP + VST3)"]
  PLUG -->|"Pure Rust Core Call"| CORE["amadeus-core / barry-core\n6th-Dim · 5-Horn · Borrow · MPE · PLR"]
  PLUG -->|"Fixed-Capacity [16][128] Active Voice\n& Output Refcount Tables (Zero Stuck Notes)"| TRACK["Per-(Channel, InputMIDI)\nNoteOff + CC120/CC123 Map"]
  CORE -->|"Harmonized / MPE Events"| DAW_INST["Target Virtual Instrument\n(Rhodes · Horns · MPE Synth)"]
  TRACK -->|"Guaranteed Matching NoteOffs"| DAW_INST
```

- **`amadeus-plug`**: Real-time `Bypass`, `Diatonic Triad`, `Rootless Jazz 7th`, `Neo-Riemannian P/L/R`, and `Microtonal MPE` (`12-TET`, `5-Limit JI`, `QC Meantone`, `19-EDO`, `31-EDO`, configurable `12..=48` st bend range).
- **`barry-plug`**: Real-time `Drop-2 6th-Dim Harmonizer`, `1-Note Borrow`, `2-Note Borrow`, `5-Horn Supersax Block`, and `Half-Step Scale Snap` across all 12 tonics, 4 Scales of Chords, and 4 spreads (`Close`, `Drop2`, `Drop3`, `Drop24`).

---

## 7. Live-Coding & External Interop Contracts (ADR-003 & ADR-014)

- **`@strudel/core` Bridge (`packages/barry-ts/src/strudel-bridge.ts`)**: Pure zero-dep TypeScript converters translating Barry movement patterns (`eval_movement_pattern`), voice-led progressions, 6th-dim scales, and voicings into valid Strudel mini-notation (`movementDslToStrudel`, `voicingSequenceToStrudel`, `sixthDimScaleToStrudel`, `progressionToStrudel`), surfaced via a 1-click **📋 Copy Strudel Pattern** button in `radio.html`.
- **Clean-Room & Decoupling Boundary**: See [`docs/copyright-and-boundaries.md`](./copyright-and-boundaries.md) for full provenance guarantees (`MIT OR Apache-2.0`, CC0 contrafacts, BYO user runtime importers, and zero reverse dependencies to `pocket`).
