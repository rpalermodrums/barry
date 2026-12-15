# Technical Architecture (`amadeus` + `barry`)

This guide explains how **`amadeus`** (general algebraic music theory) and **`barry`** (Barry Harris 6th-diminished & modern jazz superset) fit together across Rust crates, WebAssembly, Python (`PyO3`), browser `AudioWorklet` DSP, Hybrid MusicXML engraving, and native `nih-plug` CLAP/VST3 DAW plugins.

All architectural choices below follow our **14 locked Architecture Decision Records** ([`docs/decisions.md`](./decisions.md)).

---

## 1. Layered Workspace Topology (`amadeus` ↔ `barry`)

Both repositories share one strict rule: **`amadeus` never depends on `barry`**, and **neither repository has any reverse dependency on external DAW/recording-evidence tools such as `pocket`** (ADR-014). Core theory crates forbid `unsafe` (`#![forbid(unsafe_code)]`) and carry zero OS/FFI dependencies so they compile identically to native targets and `wasm32-unknown-unknown`.

```mermaid
flowchart TD
  subgraph Targets["Delivery Targets & Interactive Studios (v1.0.0 GA)"]
    WEB["12 Web Studios + Offline PWA + Tauri v2\n(barry-ts 10 pages incl. jam.html + amadeus-ts 2 pages)"]
    MCP["Official MCP AI Agent Servers (Wave 5A)\n(amadeus-mcp & barry-mcp · 20 Tools · stdio/WASM)"]
    STRUDEL["@barry-jazz/strudel (ADR-003)\nOfficial Strudel Combinators"]
    CLI["CLIs\n(amadeus-cli & barry-cli)"]
    PY["Python MIR\n(amadeus-py & barry-py · PyO3 abi3-py311)"]
    PLUG["Native DAW Plugins\n(amadeus-plug & barry-plug · nih-plug CLAP+VST3)"]
  end

  subgraph Barry["barry Workspace v1.0.0 GA (7 Crates · 70 Tests · 9 Fuzz Suites)"]
    BC["barry-core (37 modules · Weight-Free)\nGenesis · Q4 · 6 Scales · Monk X-Ray · Weimar MLU · PCFG\nConcert Arc · Ballad · Guitar · SM-2 · Dual-Geometry · Voicing X-Ray\nPiano Masters · MotifMemory · Prolongation · Plug GUI · Jam Room · Monograph"]
    BMCP["barry-mcp (10 Tools + Group MusicXML)\n+ barry-ml (<32 KB Hard-Masked Sidecar & HTTP :9124)"]
    BW["barry-wasm (2,239 KB)\nwasm-bindgen + Jam Room + Monograph + MCP + Sidecar + WAV + GTTM + SF2"]
  end

  subgraph Amadeus["amadeus Workspace v1.0.0 GA (13 Crates · 105 Tests · 8 Fuzz Suites)"]
    AC["amadeus-core (Weight-Free)\nSL2(Z) Pitch · Rational Time · GTTM/Schenker Reduction · PS13s1 · 224 Forte\nFux 1st-5th Florid · Chew Spiral Array · VoSA · Dialect · Tuning"]
    AMCP["amadeus-mcp (10 Tools + Resources + Prompts)\n+ amadeus-ml (CQT/Klapuri .wav → Score) + amadeus-corpus (32 Works · 4 Eras)"]
    AX["amadeus-xenharmonic (ADR-005)\n128-bit EdoSet · Erv Wilson MOS · CPS · Regular Temperaments"]
    AS["amadeus-score v2 (ADR-001 · Wave 4C)\nScore→Part→Measure DOM + unroll_repeats · Tuplets · Slurs · Hairpins"]
    AIO["amadeus-io\n<64B jam_packet · MIDI/MPE · MIDI 2.0 .midi2 · MTS .syx · OSC · MXML 4 · .abc · .mei 5 · .rntxt · **kern"]
    AA["amadeus-audio\nZero-Asset Rhodes/Piano + opt-in rustysynth SF2"]
    AWK["amadeus-worklet v2 (ADR-002 · Wave 4A)\n49.8 KB 6-Bus 32-Voice 512-Slot C-ABI WASM Synth"]
    AW["amadeus-wasm (1,473 KB)\nwasm-bindgen + Corpus + Jam Packet + MCP + WAV/PCM Transcriber"]
  end

  WEB --> BW
  WEB --> AW
  WEB --> AWK
  MCP --> BMCP
  MCP --> AMCP
  STRUDEL --> BW
  CLI --> BC
  CLI --> BMCP
  CLI --> AIO
  CLI --> AA
  PY --> BC
  PY --> AC
  PY --> AX
  PLUG --> BC
  PLUG --> AC

  BW --> BC
  BW --> BMCP
  BW --> AS
  BW --> AIO
  BW --> AA
  AW --> AC
  AW --> AMCP
  AW --> AX
  AW --> AS
  AW --> AIO
  AW --> AA

  BMCP --> BC
  BMCP --> AMCP
  AMCP --> AC
  AMCP --> AS
  AMCP --> AIO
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

## 3. Zero-Allocation 6-Bus `amadeus-worklet` v2 & Beat-Lookahead Scheduler (ADR-002 · Wave 4A)

Browser audio runs on a real-time thread where JavaScript garbage collection causes clicks and `SharedArrayBuffer` requires `COOP`/`COEP` headers that break static hosts like GitHub Pages. `crates/amadeus-worklet` v2 (`v1.0.0`) delivers a full **6-bus multi-timbral jazz ensemble** in one lean, zero-allocation WASM module:

- **Artifact**: `amadeus/packages/amadeus-ts/pkg/amadeus_worklet.wasm` (**49.8 KB / `50,970` bytes `< 64 KB`**, **`0` WASM imports**, zero heap allocations and zero `exp()`/`sqrt()` calls inside `process()`).
- **32-Voice 6-Bus DSP Engine**:
  - **Bus `0`**: Suitcase Rhodes FM Tine Electric Piano (velocity bark & recursive-phasor stereo tremolo)
  - **Bus `1`**: Warm Acoustic Grand Piano
  - **Bus `2`**: Plucked Acoustic Upright Bass (waveguide/modal body resonator)
  - **Bus `3`**: Brush & Ride Jazz Drum Kit (`36` Kick, `38`/`40` Snare & Brush sweep, `42`/`44` Hi-Hat, `51`/`59` Ride cymbal/bell via Xorshift32 noise + modal resonators)
  - **Bus `4`**: Warm Hollowbody Archtop Guitar
  - **Bus `5`**: Brass/Reed Dual-Formant Section (5-Horn Supersax / Mute Trumpet / Tenor / Bari)
- **512-Slot Sample-Accurate Scheduler & Live Mixer**: Precomputes all envelope/decay/pan constants at trigger time; drains a 512-slot zero-alloc ring-buffered event queue inside `process()` (`schedule_bus_note_hz`, `clear_schedule`), supports per-bus gain/pan/mute (`set_bus_mix`), and emits throttled ~19 Hz `busPeaks` VU meters (`bus_peak(0..=5)`).
- **Full v1 + v2 C-ABI Exports (`20` total)**: `memory`, `init`, `note_on`, `note_on_hz`, `note_off`, `set_sustain`, `set_patch`, `panic`, `out_left_ptr`, `out_right_ptr`, `process`, plus v2 `bus_note_on`, `bus_note_on_hz`, `bus_note_off`, `set_bus_mix`, `schedule_bus_note_hz`, `clear_schedule`, `bus_peak`.

```mermaid
sequenceDiagram
  participant UI as Studio Main Thread (radio.html / practice.html / lab.html)
  participant BW as barry_wasm_bg.wasm (generateJamBarSlice <0.5ms)
  participant AW as AudioWorkletProcessor (rhodes-worklet.js / amadeus-worklet-processor.js)
  participant WASM as amadeus_worklet.wasm v2 (49.8 KB · 6 Buses · 0 Imports)

  UI->>AW: port.postMessage({ type: "wasm", bytes }, [bytes])
  AW->>WASM: WebAssembly.instantiate(bytes, {}) + init(sampleRate)
  AW-->>UI: { type: "wasmReady", ok: true, v2: true }
  Note over UI,WASM: Zero COOP/COEP headers required! Works on GitHub Pages & Offline PWA.
  loop 150 ms Beat-Lookahead Stream (radio.html)
    UI->>BW: generateJamBarSlice(specJson, barIdx, motifStateJson)
    BW-->>UI: { events: [{ bus, hz, velocity, onset_beats, duration_beats }], active_motif_badge }
    UI->>AW: { type: "scheduleEvents", events } / { type: "setBusMix", bus, gain, pan, muted }
    AW->>WASM: schedule_bus_note_hz(...) / set_bus_mix(...)
  end
  loop Every 128-frame Audio Quantum
    AW->>WASM: process(128) (drains 512-slot queue + mixes 6 buses)
    AW->>WASM: Cached Float32Array views at out_left_ptr() & out_right_ptr()
    AW-->>UI: Throttled ~19 Hz { type: "busPeaks", peaks: [p0..p5] } -> 6-Stem Console VU
  end
```

All six live-audio pages (`lab.html`, `radio.html`, `jam.html`, `practice.html`, `geometry.html`, and `dual-lens.html`) share this exact `49.8 KB` binary; mid-bar chord/tempo/style changes send `{ type: "clearSchedule" }` for sub-10ms responsiveness while keeping offline HQ WAV/SF2/MIDI/MIDI2/MusicXML export intact.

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
   - `amadeus/packages/amadeus-ts/demo/lab.html` renders an inline 2-voice Grand Staff SVG for Fux 1st–5th (Florid) Species Counterpoint (including cross-barline suspension ties).
2. **Lossless MusicXML 4.0 Export**:
   - Powered by `amadeus-score` + `amadeus-io::encode_musicxml_score` via `exportJamMusicXml`, `exportChartMusicXml`, and `counterpointToMusicXml` (plus `barry jam --musicxml` / `barry chart --musicxml` in CLI).
3. **Opt-In Lazy Verovio WASM**:
   - Clicking **⚡ Render via Verovio WASM (CDN)** inside the Full-Score modal dynamically loads Verovio WASM *only on explicit user click* and pipes our MusicXML 4.0 directly into publication-grade engraving — guaranteeing zero unwanted network requests on page load.

---

## 6. Native `nih-plug` CLAP + VST3 DAW MIDI-FX Pipeline (ADR-007)

Both `crates/amadeus-plug` and `crates/barry-plug` wrap the pure-Rust core crates directly inside [`nih-plug`](https://github.com/robbert-vdh/nih-plug) exporting both **CLAP** (`nih_export_clap!`) and **VST3** (`nih_export_vst3!`) with lock-free 60 FPS pure-Rust `Editor` GUIs (zero external GUI crates) and deterministic audio-thread behavior:

```mermaid
flowchart LR
  DAW["DAW MIDI Track\n(Live · Reaper · Bitwig · Logic)"] -->|"NoteOn / NoteOff"| PLUG["amadeus-plug / barry-plug\n(nih-plug CLAP + VST3)"]
  PLUG -->|"Pure Rust Core Call"| CORE["amadeus-core / barry-core\n6th-Dim · 5-Horn · Borrow · MPE · PLR"]
  PLUG -->|"Fixed-Capacity [16][128] Active Voice\n& Output Refcount Tables (Zero Stuck Notes)"| TRACK["Per-(Channel, InputMIDI)\nNoteOff + CC120/CC123 Map"]
  CORE -->|"Harmonized / MPE Events"| DAW_INST["Target Virtual Instrument\n(Rhodes · Horns · MPE Synth)"]
  TRACK -->|"Guaranteed Matching NoteOffs"| DAW_INST
```

- **`amadeus-plug`**: Real-time `Bypass`, `Diatonic Triad`, `Rootless Jazz 7th`, `Neo-Riemannian P/L/R`, and `Microtonal MPE` (`12-TET`, `5-Limit JI`, `QC Meantone`, `WerckmeisterIII`, `Vallotti`, `19-EDO`, `31-EDO`, configurable `12..=48` st bend range) plus live `export_mts_esp_hz_table` & 408-byte MTS `.syx` bulk tuning dump (`amadeus/scripts/bundle-plugins.sh`).
- **`barry-plug`**: Real-time `Drop-2 6th-Dim Harmonizer`, `1-Note Borrow`, `2-Note Borrow`, `5-Horn Supersax Block`, and `Half-Step Scale Snap` across all 12 tonics, all **6 Scales of Chords** (Major 6th-Dim, Minor 6th-Dim, Melodic Minor 6th-Dim, Harmonic Minor 6th-Dim, Dom7-Dim, Dom7b5-Dim), and 4 spreads (`Close`, `Drop2`, `Drop3`, `Drop24`) (`barry/scripts/bundle-plugins.sh`).

---

## 7. Horizon 2 Live Performance, Acoustic Mic & Sync Bridges

Horizon 2 (`v0.2.0`) extends browser and DAW performance with zero external npm/CDN dependencies:

1. **Acoustic Mic Pitch-to-MIDI (`packages/barry-ts/demo/mic-pitch.js`)**: Pure Web Audio YIN pitch detector with parabolic sub-sample interpolation, RMS noise gate, onset/offset/retrigger hysteresis, live cents needle, and horn transposition (`C` Concert, `Bb` Tenor/Trumpet `+2`, `Eb` Alto/Bari `+9`/`-3`) so acoustic horn, guitar, and vocal players can trade 4s and answer SM-2 trainer drills in `practice.html` without a MIDI keyboard.
2. **Alan Kingstone Guitar Fretboard & SM-2 Daily Trainer (`guitar.rs` + `guitar-fretboard.js`, `trainer.rs`)**: Interactive 6-string SVG fretboard walking all 8 inversions of any 6th-Dim scale across Drop-2 (`6543`/`5432`/`4321`), Drop-3 (`6432`/`5321`), and Drop-2+4 (`6532`/`5421`), paired with a 5-category SM-2 spaced-repetition trainer persisted in `localStorage`.
3. **Local Ableton Link + OSC 1.0 WebSocket Bridge (`tools/link-osc-bridge.mjs` + `demo/sync-bridge.js`)**: Zero-dependency Node.js RFC 6455 WebSocket (`ws://127.0.0.1:9123`) ↔ OSC 1.0 UDP (`9000`/`9001`) bridge syncing `/barry/beat`, `/barry/chord`, `/barry/tempo`, and `/amadeus/tension` with `radio.html` and `practice.html`. The browser client stays strictly passive/standby on load (`0` console errors or failed requests when offline) and connects only when the user clicks **Connect Link/OSC Bridge**.
4. **MIDI Tuning Standard (`.syx`) & OSC 1.0 (`amadeus-io::mts`, `amadeus-io::osc`)**: Spec-compliant 408-byte MTS Bulk Tuning Dumps (`F0 7E ... F7`, `~0.0061¢` precision), Single-Note Retune (`F0 7F ... F7`), 128-note MTS-ESP Hz tables, and 4-byte-aligned OSC 1.0 binary packets.

---

## 8. Horizon 3 (`v0.3.0`) Subsystems: MIDI 2.0 UMP, Xenharmonics, Sidecar Protocol & Offline PWA

Horizon 3 completes all 14 ADRs while preserving a zero-weight deterministic Rust core:

1. **Optional `crates/amadeus-xenharmonic` (ADR-005)**: Keeps `amadeus-core`'s 12-bit `u16` `PCSet` untouched while providing `u128` `EdoSet` (`5..=128`-EDO), Erv Wilson **Moment of Symmetry (`MOS`)** generators & 7 presets (`12`/`19`/`22`/`31`/`53`-EDO), **Wilson CPS** (`Hexany` 6 pitches / 12 edges, `Eikosany` 20 pitches / 90 edges), and rank-2 **Regular Temperament** comma-vanishing proofs (`Meantone`, `Porcupine`, `Miracle`, `Blackwood`).
2. **Native MIDI 2.0 UMP & `SMF2CLIP` (`.midi2`) Engine (`amadeus-io/src/midi2.rs`, ADR-008)**: Encodes & decodes 64-bit UMP Channel Voice Messages (`MT=0x4`) with 16-bit velocity, Attribute `0x03` Pitch 7.9, and Per-Note Pitch Management (`0x6`) **Pitch 7.25** (`<0.0001¢` verified accuracy, supporting simultaneous 31-EDO enharmonic diesis pitches) — wired to **↓ `.midi2`** downloads in both `amadeus/lab.html` and `barry/radio.html` (`exportJamMidi2Clip`).
3. **Adaptive Empirical Swing, ReaLJam Band Reactivity & Out-of-Core Sidecar Protocol (`barry-core/src/expressive.rs`, ADR-010)**: Ships a `<50 KB` tempo-vs-swing curve (`60..=320 BPM`), role micro-groove laybacks, `compute_reactive_comping` driving the live Band Reactivity HUD in `practice.html`, and an `ExpressiveSidecarRequest`/`Response` + `validate_sidecar_output` symbolic guardrail so optional out-of-core neural models can never violate harmonic/register invariants.
4. **Dual-Geometry Interactive Canvas (`geometry.rs` + `demo/geometry.html`) & Offline PWA (`manifest.webmanifest`, `sw.js`, `pwa-register.js`)**: Synchronizes `amadeus` Neo-Riemannian Tonnetz + rotatable 3D Chew Spiral Array Helix alongside `barry`'s rotatable 4D $Q_4$ Diminished Hypercube + Bipolar borrow vectors on a single animated canvas, backed by a network-first Service Worker caching all 12 studios, JS modules, and WASM files for offline iPad/desktop rehearsal.
5. **Official `@barry-jazz/strudel` (`packages/barry-strudel/`, ADR-003)**: Publishable ESM + TS package exposing `barry6dim`, `borrow`, `supersax`, `tonnetzWalk`, `movementPattern`, and `registerBarryCombinators` for `@strudel/core`.

## 9. Horizon 4 Wave 4B (`v0.4.0`) Subsystems: Polyphonic CQT X-Ray, Piano Masters & `MotifMemory`

1. **Polyphonic CQT Acoustic Chord Detector & Voicing X-Ray Coach (`demo/poly-chord-mic.js` + `barry-core/src/voicing_xray.rs`)**:
   - Pure-JS zero-dep log-frequency Constant-Q kernel bank (`C2..C6`, 4096-sample adaptive Hann window, theoretical Hann main-lobe skirt + Klapuri 2nd–6th overtone harmonic peeling, stability hysteresis) achieving **100% exact MIDI match across 8 jazz grips** in `0.29–0.53 ms`/frame.
   - Feeds `xrayPolyphonicVoicing(midiNotesJson, contextChord, nextChord)` in `practice.html`'s 4th Studio Tab to identify Barry 6th-Dim scale, Diminished Parent ($D_0/D_1/D_2$), borrow order, Bipolar `{-1, 0, +1}^4` vector, voicing geometry (`Drop-2`, `Drop-3`, `Bill Evans Rootless A/B`, `Red Garland Locked-Hands`, `Upper-Structure Triad`, `Monk Cluster`, `Quartal`), and clickable minimal-`L1` resolution cards auditioned on Rhodes, Piano, or Hollowbody Guitar Bus `4`.
2. **Idiomatic Two-Handed Piano Masters & Conversational Upright Bass (`barry-core/src/piano_masters.rs`)**:
   - Four `PianoMasterStyle` realizations (`BudPowellShellLine`, `BillEvansConversational`, `RedGarlandBlockLock`, `BarryScaleOfChords`) and four `BassFeelMode` idioms (`FourWalk`, `TwoFeelToWalk`, `DominantPedalBuild`, `BrokenTimeConversational`) shared across full-chorus `generate_jam_chorus` and sub-10ms `generate_jam_bar_slice`.
3. **Long-Range Multi-Chorus `MotifMemory` (`barry-core/src/motif_memory.rs`)**:
   - Extracts a 4–6 note `MotifSeed` in Chorus 1 / Bar 0 and evolves it across bars and choruses via `ExactCallback`, `SixthDimTranspose`, `RhythmicDisplacement`, `MelodicInversion`, and `ShoutDiminutionClimax`, surfacing live `active_motif_badge` callouts in `radio.html`.

## 10. Horizon 4 Waves 4C & 4D (`v0.5.0`) Subsystems: GTTM/Schenker, Score v2, ABC/MEI & Visual DAW Plugins

1. **GTTM / Schenkerian vs. Barry 3-Parent Structural Reduction (`amadeus-core/src/reduction.rs` + `barry-core/src/prolongation.rs`)**:
   - Deterministic `analyze_gttm_reduction` / `analyze_gttm_chord_reduction` scores every event by metric strength, duration, harmonic stability, and contour salience (`0.0..=1.0`), classifying `ReductionLevel` (`Foreground` → `Middleground` → `Background`), `ProlongationBranch`, Schenkerian *Urlinie* (`^5..^1`/`^3..^1`), and *Bassbrechung* (`I–V–I`).
   - `barry-core::prolongation` overlays Barry Harris Diminished Parent ($D_0/D_1/D_2$) continuity onto each GTTM tree node via `reduceDualLensHierarchy(inputText, threshold)`, enabling `dual-lens.html` to zoom continuously (`100%` → `15%`) and audition the stripped-down prolongation live on `amadeus_worklet.wasm`.
2. **`amadeus-score` v2 + Zero-Dep `.abc` & `.mei` 5.0 Codecs (`crates/amadeus-score/src/lib.rs`, `amadeus-io/src/{abc,mei}.rs`)**:
   - `Score::unroll_repeats()` expands `RepeatStart`/`RepeatEnd`, 1st/2nd voltas, `DaCapo`, `DalSegno`, `Segno`, `ToCoda`, `Coda`, and `Fine` into linear performance timelines while preserving `TupletSpec`, `SlurMark`, `Hairpin`, `lyric`, and `ChordSymbolItem` across MusicXML 4.0 round-trips.
   - Zero-dep WASM-safe ABC 2.1 (`decode_abc`/`encode_abc`) and MEI 5.0 XML (`decode_mei`/`encode_mei_score`) plug directly into `dual-lens.html` (`parseAbcOrMeiToDualLens`), `lab.html` (LAB 7), CLIs (`amadeus convert`, `barry import-abc`), and PyO3.
3. **Lock-Free 60 FPS `nih-plug` `Editor` GUIs, Runtime `MTS-ESP` IPC & Cross-OS CI (`amadeus-plug/src/{gui,mts_master}.rs`, `barry-core/src/plug_gui.rs`, `barry-plug/src/gui.rs`, `.github/workflows/plugins.yml`)**:
   - Both plugins implement `nih_plug::editor::Editor` over lock-free atomic state snapshots (`GuiState` / `BarryGuiState`) with zero audio-thread allocations and zero external GUI dependencies, sharing pure-Rust software RGBA rasterizers (`render_*_plug_gui_rgba`) and vector SVG renderers (`render_*_plug_gui_svg`, previewed live in `lab.html` LAB 8 and `dual-lens.html`).
   - `amadeus-plug::mts_master` dynamically loads ODDSound `libMTS.dylib`/`libMTS.so` via `libc::dlopen`/`dlsym` to broadcast live microtonal tables DAW-wide with graceful `Standby` mode when `libMTS` is absent.
   - `.github/workflows/plugins.yml` in both repos automates macOS Universal (`aarch64`+`x86_64`), Linux `x86_64`, and Windows `x86_64` `.clap` + `.vst3` releases.

## 11. Horizon 5 Waves 5A & 5B (`v0.7.0`) Subsystems: Official MCP Servers & Constrained ML Sidecars

See **[`docs/mcp-and-sidecars.md`](./mcp-and-sidecars.md)** for full tool catalogs, `mcp_config.json` setups, and HTTP API examples.

1. **Official MCP AI Agent Servers (`crates/amadeus-mcp` & `crates/barry-mcp`, `#![forbid(unsafe_code)]`)**:
   - Both crates implement spec-compliant **Model Context Protocol (`protocolVersion: "2024-11-05"`)** JSON-RPC 2.0 dispatch (`handle_mcp_jsonrpc` / `handle_barry_mcp_jsonrpc`) over newline-delimited `stdio` binaries, CLIs (`mcp-call`), `PyO3`, and browser WASM (`callAmadeusMcpJson` / `callBarryMcpJson`), exposing **20 deterministic tools** (`10` general theory + `10` Barry Harris/jazz) plus built-in MCP resources and prompts.
   - Live interactive MCP JSON-RPC 2.0 explorers run in-browser in **Tab 4 of `barry/packages/barry-ts/demo/index.html`** and **LAB 9 of `amadeus/packages/amadeus-ts/demo/lab.html`**.
2. **Out-of-Core Polyphonic `.wav` Audio-to-Score Transcription (`crates/amadeus-ml`, ADR-010)**:
   - Layers above `amadeus-core`/`score`/`io` without adding weights or non-determinism to core: multi-frame Hann-windowed log-frequency CQT + Klapuri `2nd..6th` iterative overtone peeling + onset/sustain/offset hysteresis tracker → `PS13s1` enharmonic pitch spelling → `VoSA` polyphonic S/A/T/B voice separation → `amadeus-score` v2 `Score` + MusicXML 4.0 + `.abc` 2.1 (`>= 85%` end-to-end pitch-class recall), plus pluggable `TranscriptionBackend` (`CqtKlapuriBackend`) & `ExternalSidecarFrameSpec` for external ONNX/Candle/WebGPU posteriors.
   - Wired directly into `dual-lens.html` (`.wav` drag-drop + 1-click `synthesizeDemoChordProgressionWav` → `transcribeWavBytesToDualLens`), `lab.html` (LAB 9), `barry_transcribe_wav_xray`, and CLIs (`transcribe-wav`).
3. **Hard-Masked Bebop Co-Pilot & Local HTTP Sidecar (`crates/barry-ml`, ADR-010)**:
   - Compact `<32 KB` factored Markov-attention co-pilot (`ConstrainedMarkovSidecar` implementing `barry_core::ExpressiveEngine` + `propose_constrained_sidecar_phrase`), **hard-masked at every token step** by `barry-core`'s 6th-Dim scale lattice and `validate_sidecar_output` (`guard_verified: true`, live `hard_mask_rejections` counter).
   - Ships with zero-dep `barry-ml-sidecar` (`std::net::TcpListener` on `127.0.0.1:9124`, CORS `*`, serving `GET /health`, `POST /v1/expressive`, `POST /v1/propose`, and `POST /v1/mcp`).

## 12. Horizon 5 Waves 5C–5E (`v1.0.0` GA) Subsystems: WebRTC Jam Room, Four-Century Corpus, Fuzzing & Tauri Companion

1. **WebRTC Collaborative Symbolic Jam Room (`amadeus-io::jam_packet`, `barry-core::jam_room`, `demo/{jam.html,webrtc-jam.js}`, `tools/jam-signaling-relay.mjs`)**:
   - Sub-2 KB/s symbolic wire packets (`<64 B` binary `JamWirePacket` with `20 B` `NoteUmp` MIDI 2.0 Pitch 7.25 + NTP 4-timestamp `estimate_clock_offset_ms`) transport multi-player performance over zero-server `BroadcastChannel`, serverless copy/paste WebRTC `RTCDataChannel`, or the opt-in zero-dep Node RFC 6455 room relay (`ws://127.0.0.1:9125`, passive/standby on load).
   - Shared-seed `jamRoomBarFrame` orchestrates 4-seat Trading-4s with local 6-Bus `amadeus_worklet.wasm` v2 rendering, virtual bandmate peers, mini Tonnetz/$Q_4$/Spiral HUD, and multi-part `exportJamRoomMusicXml` (MusicXML 4.0).
2. **Four-Century Multi-Era Corpus & *Theory of Theories* Monograph (`crates/amadeus-corpus`, `barry-core/src/monograph.rs`, [`docs/theory-of-theories-monograph.md`](./theory-of-theories-monograph.md))**:
   - Evaluates 32 clean-room works (`1550–1975`, `8` × `4` eras) plus optional local BYO directories (`.krn`, `.rntxt`, `.abc`, `.mei`, `.musicxml`, `.json`, `.csv`) across 5 simultaneous lenses (`amadeus corpus-summary`, `barry monograph`, `corpusMonographJson`/`Markdown`).
3. **Adversarial `proptest` Parser Fuzzing Gate & `<15 MB` Tauri v2 Companion (`desktop-tauri/`)**:
   - **17 randomized `proptest!` fuzz campaigns** (`amadeus-io/tests/fuzz_parsers.rs`, `amadeus-core/tests/fuzz_theory.rs`, `barry-core/tests/fuzz_barry.rs`, `barry-mcp/tests/fuzz_mcp.rs`) hammer every binary, text, and JSON-RPC parser with arbitrary inputs (`0` panics, `0` hangs).
   - `desktop-tauri/` packages all 12 offline studios into a `<15 MB` native desktop/iPad companion (excluded from default workspace for self-contained `--offline` builds) with CSP pre-wired for local bridges (`127.0.0.1:{9123,9124,9125}`).

- **Clean-Room & Decoupling Boundary**: See [`docs/copyright-and-boundaries.md`](./copyright-and-boundaries.md) for full provenance guarantees (`MIT OR Apache-2.0`, CC0 contrafacts, BYO user runtime importers, and zero reverse dependencies to `pocket`), [`docs/roadmap-horizons-4-5.md`](./roadmap-horizons-4-5.md) for the completed Horizon 1–5 ledger, and [`docs/release-checklist.md`](./release-checklist.md) for lockstep `v1.0.0` GA publishing.
