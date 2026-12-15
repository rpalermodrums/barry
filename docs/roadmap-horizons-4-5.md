# Next-Generation Roadmap: Horizon 4 & Horizon 5 (`v0.4.0` → `v1.0.0` GA)

> **Current Milestone (`v1.0.0` GA Lockstep — ALL Horizons 1–5 COMPLETE!):** Every wave from Horizon 1 through Horizon 5 (Waves 5A–5E) is shipped and verified: **175 / 175 Rust tests** (`105` `amadeus` across **13** crates + `70` `barry` across **7** crates = **20 Rust crates**, incl. **17 adversarial `proptest` parser/theory/MCP fuzz campaigns**) + **6 / 6 `@barry-jazz/strudel`**, **`0` clippy/rustdoc warnings**, all **14 / 14 locked ADRs** ([`decisions.md`](./decisions.md)), **12 Live Interactive Web Studios + `v1.0.0` Offline PWA** (incl. NEW 12th studio `jam.html` WebRTC Collaborative Symbolic Jam Room + `tools/jam-signaling-relay.mjs`), **32-Work Four-Century *Theory of Theories* Monograph** ([`theory-of-theories-monograph.md`](./theory-of-theories-monograph.md)), **20 Official MCP AI Agent Tools** ([`mcp-and-sidecars.md`](./mcp-and-sidecars.md)), out-of-core **`amadeus-ml`** (`.wav`→Score) & **`barry-ml`** (`<32 KB` Hard-Masked Co-Pilot + HTTP `:9124`), **`<15 MB` Tauri v2 Desktop/iPad Companion scaffold (`desktop-tauri/`)**, **60 FPS native `nih-plug` `Editor` GUIs + `dlopen` `MTS-ESP` IPC**, **`49.8 KB` 6-Bus `amadeus_worklet.wasm` v2**, and **6 Open Educator Curriculum Kits**!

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

### [x] Wave 4C — Hierarchical Tonal Reduction (GTTM / Schenker) & Full-Score Notation Codecs (`amadeus` + `barry`) *(SHIPPED in `v0.5.0`)*
**Shipped:** Deterministic GTTM/Schenkerian reducer (`amadeus-core/src/reduction.rs`) paired with Barry 3-Parent Dual-Lens prolongation (`barry-core/src/prolongation.rs`), `amadeus-score` v2 (`Score::unroll_repeats`, `TupletSpec`, `SlurMark`, `Hairpin`, `NavigationMark`, `ChordSymbolItem`), and zero-dep `.abc` + `.mei` 5.0 codecs (`amadeus-io/src/{abc,mei}.rs`) wired into `dual-lens.html` and `lab.html` (LAB 7).

- [x] **Hierarchical Structural Reduction (`amadeus-core::reduction` + `barry-core::prolongation`)**:
  - Deterministic `analyze_gttm_reduction`, `analyze_gttm_chord_reduction`, and `reduce_at_threshold` computing metric/duration/harmonic/contour salience, `ReductionLevel`, `ProlongationBranch`, Schenkerian *Urlinie* (`^5..^1` / `^3..^1`) and *Bassbrechung* (`I–V–I`).
  - Integrated into `dual-lens.html` as a **Zoomable Structural Reduction Slider** (`100%` Surface → `55%` Middleground → `15%` *Ursatz*) with live **Prolongation Tree SVG** + **▶ Audition Current Reduction Depth** via `amadeus_worklet.wasm`.
- [x] **`amadeus-score` v2 + ABC Notation & MEI 5.0 Codecs (`amadeus-io`)**:
  - `Score::unroll_repeats()` (RepeatStart/RepeatEnd, voltas, `DaCapo`, `DalSegno`, `Segno`, `ToCoda`, `Coda`, `Fine`), tuplets, slurs, hairpins, lyrics, and chord symbols preserved across MusicXML 4.0 round-trips.
  - Zero-dependency WASM-safe `decode_abc`/`encode_abc` (ABC 2.1 with repeats/voltas) and `decode_mei`/`encode_mei_score` (MEI 5.0 XML) wired into `dual-lens.html`, `lab.html`, CLIs, and PyO3.

### [x] Wave 4D — 60 FPS Native DAW Plugin GUIs, Live `MTS-ESP` Master & Cross-Platform Plugin Matrix *(SHIPPED in `v0.5.0`)*
**Shipped:** Lock-free atomic `nih_plug::editor::Editor` implementations with software RGBA framebuffers and crisp SVG previews in both `amadeus-plug` and `barry-plug` (zero external GUI crates, zero audio-thread allocations), runtime `dlopen` `MtsEspMaster` (`libMTS.dylib`/`libMTS.so` with safe `Standby` fallback), and cross-OS `.github/workflows/plugins.yml` in both repos.

- [x] **Embedded 60 FPS Vector/RGBA Plugin GUIs (`amadeus-plug::gui` & `barry-core::plug_gui` / `barry-plug::gui`)**:
  - **`barry-plug` UI**: Live 4D $Q_4$ Diminished Hypercube, 8-degree 6th-Dim scale pills, 2-octave incoming → harmonized keyboard strip, and live `renderBarryPlugGuiSvg` preview inside `dual-lens.html`.
  - **`amadeus-plug` UI**: Live Neo-Riemannian Tonnetz + Chew 3D Spiral Array tensile strain + active tuning & `MTS-ESP` status, plus live `renderAmadeusPlugGuiSvg` preview in `lab.html` (LAB 8).
- [x] **Live ODDSound `MTS-ESP` Master Broadcaster (`amadeus-plug/src/mts_master.rs`)**:
  - Runtime `libc::dlopen`/`dlsym` loader for `libMTS` master IPC with graceful `Standby` mode when `libMTS` is absent.
- [x] **Automated Cross-Platform Plugin Release Matrix (`.github/workflows/plugins.yml`)**:
  - GitHub Actions workflows in both repos building & archiving macOS Universal (`aarch64` + `x86_64`), Linux `x86_64`, and Windows `x86_64` `.clap` + `.vst3` bundles via `scripts/bundle-plugins.sh`.

---

## Horizon 5 (`v0.6.0`–`v1.0.0`): Agentic Grounding, Constrained Neural Sidecars, Collaborative Jam & `1.0`

### [x] Wave 5A — `amadeus-mcp` & `barry-mcp`: Hallucination-Free Music Intelligence for AI Agents *(SHIPPED in `v0.7.0`)*
**Shipped:** Both `#![forbid(unsafe_code)]` JSON-RPC 2.0 MCP servers (`protocolVersion: "2024-11-05"`) live over newline-delimited `stdio`, CLI (`mcp-call`), Python (`PyO3`), and browser WASM (`callAmadeusMcpJson` / `callBarryMcpJson`) — exposing **20 deterministic tools** (`10` `amadeus-mcp` + `10` `barry-mcp`) plus built-in MCP resources & prompts. See **[`docs/mcp-and-sidecars.md`](./mcp-and-sidecars.md)** for ready-to-paste `mcp_config.json` configs!

- [x] **`crates/amadeus-mcp` (10 tools + 3 theory resources + 3 musicology prompts)**:
  - `amadeus_verify_counterpoint`, `amadeus_realize_figured_bass`, `amadeus_spell_and_separate_midi`, `amadeus_analyze_spiral_and_tonnetz`, `amadeus_reduce_gttm_hierarchy`, `amadeus_xenharmonic_explore`, `amadeus_analyze_pcset_and_row`, `amadeus_convert_notation`, `amadeus_export_midi2_and_mts`, `amadeus_parse_roman_dialect` — testable live in **LAB 9** of `amadeus/lab.html`.
- [x] **`crates/barry-mcp` (10 tools + 3 resources + 2 prompts)**:
  - `barry_xray_voicing`, `barry_solve_guitar_fretboard`, `barry_audit_bebop_parity`, `barry_compose_concert_arrangement`, `barry_dual_lens_compare`, `barry_dual_geometry_inspect`, `barry_weimar_solo_forensics`, `barry_import_convert_chart`, `barry_generate_drill`, `barry_transcribe_wav_xray` — testable live in **Tab 4** of `barry/index.html` with 1-click Copy `mcp_config.json`.

### [x] Wave 5B — Optional Out-of-Core Neural Sidecars Under Hard Symbolic Verification (Full ADR-010) *(SHIPPED in `v0.7.0`)*
**Shipped:** `amadeus-core` and `barry-core` remain 100% pure, deterministic, and weight-free while two new `#![forbid(unsafe_code)]` out-of-core workspace crates execute polyphonic audio transcription and hard-masked bebop co-pilot generation (`152 / 152` Rust tests passing):

- [x] **`crates/amadeus-ml` — Local Polyphonic `.wav` / PCM Audio-to-Score Transcription**:
  - Multi-frame Hann-windowed log-frequency CQT + Klapuri `2nd..6th` iterative overtone peeling + hysteresis note tracker → `PS13s1` enharmonic spelling → `VoSA` voice separation → `amadeus-score` v2 + MusicXML 4.0 + `.abc` 2.1 (`>= 85%` pitch-class recall verified end-to-end), plus pluggable `TranscriptionBackend` (`CqtKlapuriBackend`) & `ExternalSidecarFrameSpec` for optional ONNX/Candle/WebGPU frame posteriors.
  - Wired into `dual-lens.html` (`.wav` drag-drop + 1-click **🎙️ Synthesize & Transcribe Demo Jazz `.wav`**), `lab.html` (LAB 9), `barry_transcribe_wav_xray`, CLIs (`transcribe-wav`), and `PyO3`.
- [x] **`crates/barry-ml` & `barry-ml-sidecar` — Hard-Masked `<32 KB` Groove/Motif Co-Pilot**:
  - Compact factored Markov-attention co-pilot (`ConstrainedMarkovSidecar` implementing `barry_core::ExpressiveEngine`) hard-masked at every step by `barry-core`'s 6th-dim lattice + `validate_sidecar_output` (`guard_verified: true`, `hard_mask_rejections`), paired with zero-dep HTTP server `barry-ml-sidecar` (`127.0.0.1:9124`, CORS `*`, `GET /health`, `POST /v1/expressive`, `POST /v1/propose`, `POST /v1/mcp`) and live Tab 4 Co-Pilot in `barry/index.html`.

### [x] Wave 5C — Low-Latency WebRTC Symbolic Jam Rooms (`jam.html` — 12th Studio) *(SHIPPED in `v1.0.0` GA)*
**Shipped:** Sub-2 KB/s symbolic collaborative jamming combining `amadeus-io::jam_packet` (`<64 B` binary/JSON `JamWirePacket` with MIDI 2.0 Pitch 7.25 & NTP RTT/clock-offset math), `barry-core::jam_room` (`jamRoomBarFrame` shared-seed Trading-4s director + `exportJamRoomMusicXml`), dual-transport `demo/webrtc-jam.js` (zero-server `BroadcastChannel` + copy/paste serverless `RTCPeerConnection` `RTCDataChannel` + opt-in `ws://127.0.0.1:9125` `tools/jam-signaling-relay.mjs` + simulated Sax/Guitar/Piano peers), and the **12th Studio `demo/jam.html`** cross-linked across all 12 navbars and `sw.js` (`barry-studio-v1.0.0`).

- [x] **Compact `<64 B` Symbolic Wire Codec (`amadeus-io/src/jam_packet.rs`) & Room Director (`barry-core/src/jam_room.rs`)**:
  - `JamWirePacket::{ClockPing, ClockPong, NoteUmp, ChordSync, TurnSpotlight, PeerHello}` (`20 B` binary `NoteUmp` roundtrip) + `estimate_clock_offset_ms` + `jamRoomBarFrame` + multi-part `exportJamRoomMusicXml`.
- [x] **12th Studio (`demo/jam.html` + `demo/webrtc-jam.js` + `tools/jam-signaling-relay.mjs`)**:
  - 4-Seat Live Bandstand Roster, Web MIDI + Acoustic Mic + QWERTY rendered locally on the `49.8 KB` 6-Bus `amadeus_worklet.wasm` v2, built-in Virtual Bandmate Peers, mini Tonnetz/$Q_4$/Spiral Strain HUD, **↓ Export Group Session MusicXML 4.0**, and clean `pagehide` teardown.

### [x] Wave 5D — Four-Century Multi-Era Reproducible Corpus Science & Monograph *(SHIPPED in `v1.0.0` GA)*
**Shipped:** New `crates/amadeus-corpus` (`#![forbid(unsafe_code)]`, 32-work 4-century corpus + `.krn`/`.rntxt`/`.abc`/`.mei`/`.musicxml` batch directory ingestion) paired with `barry-core/src/monograph.rs` (37th public module, BYO JSON/CSV support, `barry monograph`, WASM `corpusMonographJson`/`corpusMonographMarkdown`) and the published empirical monograph **[`docs/theory-of-theories-monograph.md`](./theory-of-theories-monograph.md)**.

- [x] **32-Work × 4-Era × 5-Lens *Theory of Theories* Study (`1550–1975`)**:
  - Empirically proved monotonic Chew 3D Spiral Array tensile strain rise (`0.808 → 0.839 → 1.129 → 1.534`), `2.06×` peak Barry 3-Parent parsimony & `3.08 st` Drop-2 L1 in Swing/Bebop, `2.20` minimum Neo-Riemannian PLR in Classical/Romantic, and `1.84×..1.95×` universal GTTM 50%-Middleground invariance across 425 years.

### [x] Wave 5E — Continuous Parser Fuzzing, Native Desktop/iPad Companion & Lockstep `v1.0.0` GA *(SHIPPED in `v1.0.0` GA)*
**Shipped:** **17 adversarial `proptest` fuzz campaigns** across both repositories (`0` panics, `0` hangs), `<15 MB` **Tauri v2 Desktop & iPad Companion scaffold (`desktop-tauri/`)**, and synchronized **`v1.0.0` GA** manifests across all **20 Rust crates** (`13` `amadeus` + `7` `barry`), Python (`PyO3`), npm (`@rpalermodrums/*`, `@barry-jazz/strudel`), Tauri, plugin bundlers, and **12 live PWA web studios**.

- [x] **Adversarial `proptest` Fuzzing Gate**:
  - `amadeus-io/tests/fuzz_parsers.rs` (5 campaigns) + `amadeus-core/tests/fuzz_theory.rs` (3 campaigns) + `barry-core/tests/fuzz_barry.rs` (7 campaigns) + `barry-mcp/tests/fuzz_mcp.rs` (2 campaigns) hammering every binary/text/JSON-RPC decoder with arbitrary random inputs.
- [x] **Tauri v2 Standalone Desktop & iPad Companion Scaffold (`desktop-tauri/`)**:
  - `desktop-tauri/{tauri.conf.json,Cargo.toml,capabilities/default.json,README.md}` wrapping all 12 offline studios with CSP wired for `127.0.0.1:{9123,9124,9125}` (Link/OSC, `barry-ml-sidecar`, Jam Signaling Relay) and excluded from workspace so `--offline` builds remain self-contained.
- [x] **Lockstep `v1.0.0` GA Manifests & Release Runbook**:
  - All 20 crates, Python packages, npm packages, Tauri config, and plugin bundlers locked at `1.0.0` under `MIT OR Apache-2.0` with strict ADR-014 decoupling ([`docs/release-checklist.md`](./release-checklist.md)).

---

## Recommended Execution Sequence

| Order | Milestone | Target Version | High-Impact Reason to Build Next |
|---:|---|---|---|
| **1** | **✓ [DONE] Wave 4A + 4B** — 6-Bus Real-Time Ensemble `AudioWorklet` (`49.8 KB`), Beat-Lookahead Streaming Jam, 6-Stem Mixer, Polyphonic CQT Chord Coach, 2-Hand Piano Masters & Multi-Chorus `MotifMemory` | **`v0.4.0`** | **Shipped & Verified (`133/133` tests)** — `radio.html` & `practice.html` stream live on every beat with polyphonic CQT X-Ray. |
| **2** | **✓ [DONE] Wave 4C + 4D** — GTTM/Schenker Structural Reduction, ABC/MEI + Repeats/Tuplets (`amadeus-score` v2), 60 FPS Native Plugin GUIs, Live `MTS-ESP` IPC & Cross-OS `plugins.yml` | **`v0.5.0`** | **Shipped & Verified (`143/143` tests)** — completed ALL of Horizon 4! |
| **3** | **✓ [DONE] Wave 5A + 5B** — `amadeus-mcp` & `barry-mcp` (20 AI Agent Tools) + `amadeus-ml` Polyphonic `.wav` Transcriber + `barry-ml` Hard-Masked Co-Pilot & `barry-ml-sidecar` HTTP Server | **`v0.7.0`** | **Shipped & Verified (`152/152` tests)** — deterministic symbolic music verification for AI agents + local `.wav` transcription X-Ray. |
| **4** | **✓ [DONE] Wave 5C + 5D + 5E** — WebRTC Collaborative Jam Room (`jam.html`, 12th Studio), 32-Work Four-Century Monograph, 17 `proptest` Fuzz Campaigns, Tauri v2 Companion & Lockstep `v1.0.0` GA | **`v1.0.0` GA** | **Shipped & Verified (`175/175` tests across `20` crates)** — ALL Horizons 1–5 COMPLETE! |
