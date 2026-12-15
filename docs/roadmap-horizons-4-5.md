# Next-Generation Roadmap: Horizon 4 & Horizon 5 (`v0.4.0` → `v1.0.0`)

> **Current Milestone (`v0.4.0` Lockstep — Wave 4A + Wave 4B Complete):** Horizons 1–3 + Horizon 4 Waves 4A & 4B delivered all **14 / 14 locked ADRs** ([`decisions.md`](./decisions.md)), **133 / 133 Rust tests** (`83` `amadeus` + `50` `barry`) + **6 / 6 `@barry-jazz/strudel`**, **`0` clippy/rustdoc warnings**, **11 live web studios + `v0.4.0` Offline PWA**, **`49.8 KB` 6-Bus 32-Voice `amadeus_worklet.wasm` v2** (`512`-slot scheduler, `0` imports), **6-Stem Live Console Mixer + Sub-10ms Streaming Jam** (`radio.html`), **Polyphonic CQT Voicing X-Ray Coach** (`poly-chord-mic.js` + `voicing_xray.rs`, `100%` 8-chord accuracy), **2-Hand Piano Masters & Conversational Bass** (`piano_masters.rs`), **Multi-Chorus `MotifMemory`** (`motif_memory.rs`), **`amadeus-xenharmonic`**, **MIDI 2.0 UMP `.midi2`**, **2 headless `nih-plug` CLAP/VST3 MIDI-FX plugins**, and **6 Open Educator Curriculum Kits**.

Stepping back from `v0.3.0`, a clear structural boundary emerges between what we have already solved (**local/chorus-level algebraic theory, deterministic synthesis, and browser/plugin foundations**) and the two leaps required to turn `amadeus` + `barry` into a **generational standard for musicians, DAW producers, musicologists, and AI systems**:

1. **Horizon 4 (`v0.4.0`–`v0.5.0`) — *The Living Instrument, Visual DAW Plugins & Deep Structural Musicology***  
   Eliminate the last offline-chunking and headless barriers so the engines respond **mid-beat as a multi-timbral real-time ensemble**, hear **polyphonic chords** from acoustic/MIDI players, render **60 FPS native DAW plugin GUIs + live `MTS-ESP` IPC**, and understand **whole-piece hierarchical tonal form** (GTTM / Schenkerian reduction, thematic motif memory across choruses, full repeats/tuplets/ABC/MEI).
2. **Horizon 5 (`v0.6.0`–`v1.0.0`) — *Agentic Grounding (MCP), Constrained Neural Sidecars, Collaborative Jam Rooms & Lockstep `1.0`***  
   Open the verified symbolic substrate outward: expose `amadeus` + `barry` as **Model Context Protocol (MCP) servers** for zero-hallucination music AI, ship optional **out-of-core local neural sidecars** (`Candle`/ONNX/WebGPU) gated by our hard Rust verifier, enable **peer-to-peer WebRTC symbolic jam rooms**, run **1,000+ work open corpus benchmarks**, and ship **`v1.0.0`** across crates.io, PyPI, npm, and a `<15 MB` native desktop/iPad app.

```mermaid
flowchart LR
  H13["Horizons 1–3 (v0.3.0 · DONE)\nAlgebraic Core · 14 ADRs · 11 PWA Studios\nXenharmonic · MIDI 2.0 · Headless Plugins"] --> H4["Horizon 4 (v0.4–v0.5)\n6-Bus Real-Time Ensemble Worklet\n60 FPS DAW GUIs + Live MTS-ESP\nGTTM/Schenker Reduction · Polyphonic Chord Coach\n2-Hand Solo Piano & Multi-Chorus Motif Memory"]
  H4 --> H5["Horizon 5 (v0.6–v1.0)\namadeus-mcp / barry-mcp for AI Agents\nCandle/ONNX/WebGPU Sidecars + Hard Rust Guard\nWebRTC Symbolic Jam Rooms · 1,000-Work Corpus\nFuzzing + SemVer + v1.0.0 + Tauri Companion"]
```

---

## Horizon 4 (`v0.4.0`–`v0.5.0`): The Living Instrument, Visual DAW Plugins & Structural Musicology

### [x] Wave 4A — Real-Time Multi-Timbral Ensemble `AudioWorklet` & Sub-10ms Interactive Jam *(SHIPPED in `v0.4.0`)*
**Shipped:** `amadeus_worklet.wasm` v2 (`49.8 KB`, `50,970` bytes, `0` imports, `0` heap allocs, `0` `exp()`/`sqrt()` in `process()`) drives **32 polyphonic voices across 6 dedicated buses** with a **512-slot sample-accurate scheduler**, powering sub-10ms beat-lookahead streaming (`generateJamBarSlice` `<0.5 ms`/bar) and an interactive **6-Stem Live Console Mixer** in `radio.html` + **6-Bus Ensemble Audition Strip** in `lab.html`.

- [x] **`amadeus-worklet` v2 (`49.8 KB < 64 KB`, `0` imports, `0` audio-thread allocations)**:
  - Upgraded to a **6-bus multi-timbral real-time ensemble synthesizer**:
    1. Suitcase Rhodes FM Tine EP (`bus 0`)
    2. Warm Acoustic Grand Piano (`bus 1`)
    3. Plucked Upright Acoustic Bass (`bus 2`)
    4. Brush & Ride Jazz Drum Kit (`bus 3`: Kick, Snare/Brush, Hi-Hat, Ride/Bell)
    5. Warm Jazz Hollowbody Archtop Guitar (`bus 4`)
    6. Brass/Reed Ensemble Dual-Formant Voice (`bus 5`: 5-Horn Supersax)
  - Per-bus gain/pan/mute mixing (`set_bus_mix`), live VU metering (`bus_peak`, ~19 Hz `busPeaks`), and 512-slot sample-accurate scheduled events (`schedule_bus_note_hz`, `clear_schedule`).
- [x] **Beat-Lookahead Streaming Scheduler (`radio.html` & `practice.html`)**:
  - 150 ms beat-lookahead loop calling `generateJamBarSlice` per bar (`clearSchedule` on instant mid-bar chord/tempo/style edits) alongside offline HQ WAV/SF2/MIDI/MIDI2/MusicXML export.

### [x] Wave 4B — Polyphonic Chord Listening, Two-Handed Masters & Long-Range Thematic Memory (`barry`) *(SHIPPED in `v0.4.0`)*
**Shipped:** Pure-JS CQT harmonic-peeling acoustic chord detector (`poly-chord-mic.js`, 100% accuracy across 8 jazz grips at `0.29–0.53 ms`/frame) wired to `xrayPolyphonicVoicing` (`voicing_xray.rs`) in `practice.html`'s 4th Studio Tab, paired with 4 idiomatic 2-Hand Piano Masters + 4 Bass Feels (`piano_masters.rs`) and cross-chorus `MotifMemory` (`motif_memory.rs`) live in `radio.html`.

- [x] **Polyphonic Voicing X-Ray Coach (MIDI + Browser CQT Chromagram)**:
  - Real-time MIDI + Constant-Q Transform (`poly-chord-mic.js`) acoustic polyphonic chord/voicing detector + 6 1-click presets in `practice.html` calling `xrayPolyphonicVoicing` for instant Barry 6th-Dim scale, Diminished Parent ($D_0/D_1/D_2$), borrow order, Bipolar `{-1, 0, +1}^4` vector, and clickable L1 voice-leading resolution cards auditioned on Rhodes/Piano/Hollowbody Guitar.
- [x] **Idiomatic Two-Handed Piano & Conversational Rhythm-Section Engines (`piano_masters.rs`, `jam.rs`)**:
  - **`PianoMasterStyle`**: `BudPowellShellLine`, `BillEvansConversational`, `RedGarlandBlockLock`, and `BarryScaleOfChords`.
  - **`BassFeelMode`**: `FourWalk`, `TwoFeelToWalk`, `DominantPedalBuild`, and `BrokenTimeConversational` wired into both full-chorus `generate_jam_chorus` and per-bar `generate_jam_bar_slice`.
- [x] **Long-Range Thematic Motif Development (`motif_memory.rs`)**:
  - Extracts a 4–6 note `MotifSeed` in Chorus 1 / Bar 0 and develops it across bars & choruses via `ExactCallback`, `SixthDimTranspose`, `RhythmicDisplacement`, `MelodicInversion`, and `ShoutDiminutionClimax` with a live **MotifMemory HUD** in `radio.html`.

### [ ] Wave 4C — Hierarchical Tonal Reduction (GTTM / Schenker) & Full-Score Notation Codecs (`amadeus`) *(NEXT)*
**The Gap Today:** `amadeus` excels at local chord/key/Spiral-Array windows and species counterpoint, while `amadeus-score` covers single-pass measures without repeat topologies, tuplets, ABC, or MEI.

- **Hierarchical Structural Reduction (`amadeus-core::reduction`)**:
  - Implement a deterministic **GTTM Time-Span & Prolongational Tree** reducer + **Schenkerian Structural Skeleton (*Urlinie* / *Bassbrechung*)** solver over `amadeus-score` and `Timeline<NoteEvent>`.
  - Integrate into `dual-lens.html` as a **Zoomable Structural Reduction Slider** (drag from `100%` surface notes → middleground prolongations → `10%` background harmonic pillars, comparing classical prolongation against Barry's 3-parent genesis!).
- **`amadeus-score` v2 + ABC Notation & MEI Codecs (`amadeus-io`)**:
  - Add repeat structure unrolling (`1st/2nd` volta endings, `D.C.` / `D.S. al Coda`), arbitrary nested tuplets (`3:2`, `5:4`, `7:4`), slurs, hairpins, lyrics, and chord-symbol staff items.
  - Add zero-dependency **ABC Notation** (`.abc` — unlocking tens of thousands of public-domain folk & lead-sheet tunes) and **MEI (Music Encoding Initiative)** import/export.

### Wave 4D — 60 FPS Native DAW Plugin GUIs, Live `MTS-ESP` Master & Cross-Platform Plugin Matrix
**The Gap Today:** `amadeus-plug` and `barry-plug` run as parameter-only headless CLAP/VST3 plugins, and MTS tuning exports `.syx` files / tables rather than driving an active session-wide IPC bus.

- **Embedded 60 FPS Vector Plugin GUIs (`nih_plug_vizia` / `nih_plug_egui`)**:
  - **`barry-plug` UI**: Live 4D $Q_4$ Diminished Hypercube widget, interactive 8-degree 6th-Dim keyboard strip highlighting incoming MIDI → harmonized Barry Drop-2 / Borrow / 5-Horn Supersax notes, and scale/borrow pads.
  - **`amadeus-plug` UI**: Live Neo-Riemannian Tonnetz + Chew Spiral Array tension meter + tuning/temperament selector.
- **Live ODDSound `MTS-ESP` Master Broadcaster (`amadeus-plug`)**:
  - Optional runtime dynamic loader for `libMTS` master IPC so dropping `amadeus-plug` onto one DAW track retunes every MTS-ESP-compatible synth across the entire project instantaneously.
- **Automated Cross-Platform Plugin Release Matrix**:
  - GitHub Actions workflow building & archiving macOS Universal (`x86_64` + `aarch64`), Linux, and Windows `.clap` + `.vst3` bundles on every tagged release.

---

## Horizon 5 (`v0.6.0`–`v1.0.0`): Agentic Grounding, Constrained Neural Sidecars, Collaborative Jam & `1.0`

### Wave 5A — `amadeus-mcp` & `barry-mcp`: Hallucination-Free Music Intelligence for AI Agents
**Strategic Thesis:** Foundation models routinely hallucinate enharmonic pitch spellings, parallel fifths, unplayable guitar stretches, and Barry Harris diminished parents. `amadeus` + `barry` can become the **universal symbolic music verification and generation tool layer for AI agents**.

- **New Crates `amadeus-mcp` & `barry-mcp` (JSON-RPC 2.0 over `stdio` & SSE/WASM)**:
  - Expose deterministic tools for any MCP client (Claude, Gemini, Antigravity, Cursor, custom agents):
    - `verify_counterpoint_and_voice_leading`, `realize_figured_bass`, `spell_and_separate_midi`, `reduce_score_hierarchy`
    - `xray_voicing_barry`, `solve_guitar_sixth_dim`, `compose_verified_concert_chorus`, `audit_bebop_line_parity`, `engrave_musicxml_and_midi2`
  - Every tool returns both **machine-actionable symbolic artifacts** (`.musicxml`, `.midi2`, Strudel DSL) and **mathematically verified musicological proofs**.

### Wave 5B — Optional Out-of-Core Neural Sidecars Under Hard Symbolic Verification (Full ADR-010)
**Strategic Thesis:** Execute the optional neural tier of ADR-010 without adding a single byte of model weights or non-determinism to `amadeus-core` or `barry-core`.

- **`amadeus-ml` & `barry-ml` Optional Sidecar Crates (`Candle` / ONNX / Browser WebGPU)**:
  1. **Local Polyphonic Audio-to-Score Transcription Sidecar**: Drop any raw `.wav`/`.mp3` piano, horn, or guitar recording into `dual-lens.html` or `barry-cli`; local ONNX/WebGPU onset-and-pitch inference feeds directly into `PS13s1` pitch spelling + `VoSA` voice separation + Barry Monk X-Ray.
  2. **Constrained Neural Groove & Motif Co-Pilot**: Compact `<5 MB` expressive timing & phrase-proposal model connected via Horizon 3's `ExpressiveSidecar` protocol — **hard-masked at every token step** by `barry-core`'s 6th-dim parity, chord-scale lattice, and `validate_sidecar_output` guard.

### Wave 5C — Low-Latency WebRTC Symbolic Jam Rooms (`jam.html` — 12th Studio)
**Strategic Thesis:** Audio-stream jamming over the internet struggles with bandwidth and codec latency, whereas **symbolic MIDI 2.0 UMP + beat-clock packets** take `<2 KB/s` and render locally in crystal-clear stereo via each player's `amadeus_worklet.wasm`.

- **Peer-to-Peer WebRTC DataChannel Jam Room**:
  - Two to four musicians (on Web MIDI keyboards, acoustic mics via `mic-pitch.js`, or guitars) join a shared room code locked to a common bar/phase clock.
  - Trade 4s or 8s together with Barry's reactive rhythm section, watch everyone's live voicings light up the shared **Dual-Geometry Tonnetz / $Q_4$ Hypercube** in real time, and export the entire group session as a multi-part **MusicXML 4.0 score + `.midi2` clip**.

### Wave 5D — 1,000-Work Reproducible Corpus Science & Interactive Monograph
- **`amadeus-corpus` & `barry-corpus` Reproducible Benchmark Harness**:
  - Scale `barry benchmark-corpus` from 5 synthetic idioms to automated ingestion of **1,000+ public-domain & BYO works**: all 371 Bach Chorales (`**kern`), Corelli Trio Sonatas, Chopin/Beethoven `.rntxt` harmonic corpora, public-domain ABC lead sheets, and local BYO Weimar Jazz Database (`wjazzd.db`) SQLite imports.
  - Publish an interactive browser & Jupyter monograph quantifying **explanatory compression, voice-leading L1 economy, Chew 3D tensile strain, GTTM tree depth, and Weimar MLU entropy** across four centuries of Western and Jazz music.

### Wave 5E — Continuous Parser Fuzzing, Native Desktop/iPad App & Lockstep `v1.0.0` Launch
- ** Adversarial Fuzzing & Formal SemVer Gate**:
  - `cargo-fuzz` / `proptest` campaigns across all 11 binary/text parsers (`.mid`, `.midi2`, `.musicxml`, `**kern`, `.rntxt`, `.abc`, `.mei`, `irealb://`, `.ls`, `.scl`/`.kbm`, Movement Mini-DSL) + `cargo-semver-checks` in CI.
- **`<15 MB` Tauri v2 Standalone Desktop & iPad Companion**:
  - Thin native shell wrapping the offline studio suite with direct OS CoreMIDI / ALSA / WinMM ports, virtual MIDI bus creation, local `.sf2` library browser, and zero-config LAN Ableton Link + OSC.
- **Lockstep `v1.0.0` Registry Publication**:
  - Synchronized `1.0.0` GA release across **crates.io**, **PyPI**, **npm** (`@amadeus-music/*`, `@barry-jazz/*`), and notarized **CLAP/VST3** installers — preserving `MIT OR Apache-2.0` licensing and strict zero-dependency decoupling from `pocket` (ADR-014).

---

## Recommended Execution Sequence

| Order | Milestone | Target Version | High-Impact Reason to Build Next |
|---:|---|---|---|
| **1** | **✓ [DONE] Wave 4A + 4B** — 6-Bus Real-Time Ensemble `AudioWorklet` (`49.8 KB`), Beat-Lookahead Streaming Jam, 6-Stem Mixer, Polyphonic CQT Chord Coach, 2-Hand Piano Masters & Multi-Chorus `MotifMemory` | **`v0.4.0`** | **Shipped & Verified (`133/133` tests)** — `radio.html` & `practice.html` now stream live on every beat with polyphonic CQT X-Ray. |
| **2** | **Wave 4C + 4D** — GTTM/Schenker Structural Reduction, ABC/MEI + Repeats/Tuplets (`amadeus-score` v2), 60 FPS Plugin GUIs & Live `MTS-ESP` Master | **`v0.5.0`** | **Next up** — completes whole-piece musicological depth in `amadeus` and elevates `amadeus-plug` / `barry-plug` into flagship visual DAW plugins. |
| **3** | **Wave 5A + 5B** — `amadeus-mcp` & `barry-mcp` AI Agent Servers + Optional `Candle`/ONNX/WebGPU Audio-to-Score & Groove Sidecars | **`v0.6.0`–`v0.7.0`** | Positions `amadeus` + `barry` as the definitive symbolic music engine for the AI ecosystem + local audio transcription X-Ray. |
| **4** | **Wave 5C + 5D + 5E** — WebRTC Collaborative Jam Room, 1,000-Work Corpus Monograph, Parser Fuzzing, Tauri App & Lockstep `1.0` | **`v0.8.0` → `v1.0.0`** | Multi-player social musicianship, landmark empirical publication, and rock-solid `1.0` public launch. |
