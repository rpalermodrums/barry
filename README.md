# `barry`

> **A mathematically complete, pure-Rust Barry Harris 6th-Diminished & Modern Jazz engine (`v1.0.0` GA Lockstep — ALL Horizons 1–5 Complete!)** — built cleanly atop [`amadeus`](../amadeus), with **WebRTC Collaborative Symbolic Jam Room (`jam.html`, 12th Studio)**, **32-Work Four-Century *Theory of Theories* Monograph**, **17 Adversarial `proptest` Fuzz Campaigns**, **`<15 MB` Tauri v2 Desktop/iPad Companion Scaffold**, **20 Official MCP AI Agent Tools (`amadeus-mcp` + `barry-mcp`)**, **Out-of-Core Polyphonic `.wav` Transcription (`amadeus-ml`) & Hard-Masked Bebop Co-Pilot (`barry-ml`)**, **WebAssembly + TypeScript**, **Python (`PyO3`)**, **CLI**, **49.8 KB 6-Bus 32-Voice real-time Rust→WASM `AudioWorklet`**, **Polyphonic CQT Voicing X-Ray**, **GTTM/Schenkerian Reduction**, **ABC & MEI 5.0 + MusicXML 4.0**, **MIDI 2.0 UMP**, **Official `@barry-jazz/strudel`**, **Offline-Capable 12-Page PWA Studios**, and **60 FPS visual `nih-plug` CLAP + VST3 DAW plugins with `dlopen` `MTS-ESP` IPC**.

Named after **Barry Harris** (1929–2021). Dual-licensed under **`MIT OR Apache-2.0`**.

---

## Plain-Language Overview

Most music software treats jazz harmony as static chord symbols or pre-recorded backing tracks. **`barry`** turns Barry Harris's living harmonic and melodic system into a fast, formally verified software engine:

- **Learn & Explore**: Hear and visualize how the entire harmonic universe unfolds from 1 Chromatic scale → 2 Whole-Tone scales → 3 Diminished Parents ($D_0, D_1, D_2$) & 4 Augmented Parents → all 6 Scales of Chords (`Maj6 Dim`, `Min6 Dim`, `MelodicMin6 Dim`, `HarmonicMin6 Dim`, `Dom7 Dim`, `Dom7b5 Dim`), 1/2/3-note borrowings, Monk's retained borrows, and verified rhythmic-parity half-step rules.
- **Practice & Jam ("iReal Pro with a Brain")**: Paste any Real Book chart, **`irealb://`** URL, or **Impro-Visor `.ls`** leadsheet, plug in a MIDI keyboard, trade 4s live with Barry over a zero-latency Rust/WASM Rhodes or Piano, and inspect real-time **Barry 6th-Dim X-Ray** and **Weimar / Jazzomat Midlevel Unit (MLU)** solo fingerprints.
- **Arrange & Perform**: Generate voice-led Bill Evans Rootless A/B voicings, 5-Horn Supersax Block Soli, 10-Channel Pro Web MIDI Out, Strudel mini-notation patterns, MusicXML 4.0 scores, or load `barry-plug` directly inside your DAW as a native **CLAP / VST3** MIDI-FX harmonizer.

---

## Why `barry` + `amadeus`?

| Dimension | Typical Music Libraries / Apps | `amadeus` + `barry` |
|---|---|---|
| **Pitch & Time Math** | Flat 12-TET integer MIDI & float beats | Exact $SL_2(\mathbb{Z})$ `(fifths, octaves)` spelled pitch lattice + exact `Rational` time (`amadeus-core`) |
| **Theory Depth** | Either classical OR basic jazz lookups | **Dual-Lens**: general functional / Neo-Riemannian / 224 Forte / Fux 1st–5th Florid / Figured Bass (`amadeus`) head-to-head with complete Barry Harris 6th-Dim, Weimar MLU & Impro-Visor PCFG (`barry`) |
| **Score IR** | Flat MIDI only OR slow Python DOM | **Dual-Layer (ADR-001)**: zero-overhead `Timeline<T>` in core + hierarchical `amadeus-score` (`Score → Part → Measure → Voice`) for MusicXML 4.0 |
| **Runtime & Audio** | Desktop-only or zero-audio npm packages | One `#![forbid(unsafe_code)]` Rust SSOT compiling to **CLI**, **Python (`PyO3`)**, **WASM/TS**, a **49.8 KB 6-Bus 32-Voice WASM `AudioWorklet`**, and **CLAP/VST3 DAW plugins** |
| **Licensing & Provenance** | Bundled copyrighted charts or opaque weights | **100% clean-room `MIT OR Apache-2.0`**, audited CC0 pedagogical contrafacts, BYO user importers, zero reverse deps ([`docs/copyright-and-boundaries.md`](./docs/copyright-and-boundaries.md)) |

### Verified `v1.0.0` GA Quality, Fuzzing & Empirical Results (ALL Horizons 1–5 Complete!)

- **175 / 175 Rust Tests Passing (`v1.0.0` GA Lockstep)** (`105` `amadeus` across **13** crates + `70` `barry` across **7** crates = **20 Rust crates**, incl. **17 adversarial `proptest` parser/theory/MCP fuzz campaigns** with `0` panics & `0` hangs; `RUSTFLAGS="-D warnings"` clippy & `RUSTDOCFLAGS="-D warnings"` rustdoc clean everywhere, plus `6/6` `@barry-jazz/strudel` smoke tests).
- **Wave 5C + 5D + 5E Grand Finale (`v1.0.0` GA)**: **12th Studio `jam.html`** (`<2 KB/s` symbolic MIDI 2.0 Pitch 7.25 WebRTC `RTCDataChannel` + `BroadcastChannel` + opt-in `ws://127.0.0.1:9125` `tools/jam-signaling-relay.mjs`, 4-seat Trading-4s `jamRoomBarFrame`, virtual bandmates & **↓ Group MusicXML 4.0**), **32-Work Four-Century *Theory of Theories* Monograph** (`amadeus-corpus` + `barry-core::monograph`, [`docs/theory-of-theories-monograph.md`](./docs/theory-of-theories-monograph.md)), **17 `proptest` adversarial fuzz suites**, and **`<15 MB` Tauri v2 Desktop/iPad Companion scaffold (`desktop-tauri/`)**.
- **Wave 5A + 5B Official MCP Servers & Constrained ML Sidecars ([`docs/mcp-and-sidecars.md`](./docs/mcp-and-sidecars.md))**: **20 deterministic MCP tools** (`10` `amadeus-mcp` + `10` `barry-mcp`, `protocolVersion: "2024-11-05"` over `stdio`, CLI, PyO3, and WASM), out-of-core **Polyphonic `.wav` Audio-to-Score Transcription** (`amadeus-ml` CQT + Klapuri peeling → `PS13s1` → `VoSA` → MusicXML 4.0 / `.abc`, `>= 85%` recall), and **`barry-ml`** (`<32 KB` `ConstrainedMarkovSidecar` hard-masked by 6th-Dim lattice + `validate_sidecar_output` + zero-dep `barry-ml-sidecar` HTTP server on `127.0.0.1:9124`) — keeping `amadeus-core` & `barry-core` 100% weight-free (ADR-010)!
- **Wave 4C + 4D Structural Musicology & Visual DAW Plugins**: Deterministic **GTTM / Schenkerian Structural Reduction** (`reduction.rs` + `prolongation.rs`, zoomable `100% → 15%` Prolongation Tree SVG & live audio audition in `dual-lens.html` & `lab.html`), **`amadeus-score` v2** (`Score::unroll_repeats`, tuplets, slurs, hairpins) + zero-dep **`.abc` & `.mei` 5.0** codecs, **60 FPS lock-free native `nih-plug` `Editor` GUIs** (RGBA framebuffer + vector SVG in both `amadeus-plug` & `barry-plug`), runtime `dlopen` **`MTS-ESP` Master IPC**, and cross-OS `.github/workflows/plugins.yml` CI matrix!
- **Wave 4A + 4B Real-Time Ensemble & Polyphonic X-Ray**: **49.8 KB (`50,970 B`) 6-Bus 32-Voice `amadeus_worklet.wasm` v2** (`0` imports, 512-slot sample-accurate scheduler) powering **sub-10ms beat-lookahead streaming** (`generateJamBarSlice` `<0.5 ms`/bar) + **6-Stem Live Console Mixer** in `radio.html`, **Polyphonic CQT Acoustic Chord Detector** (`poly-chord-mic.js`, **100% exact MIDI match** across 8 jazz chords) + **Voicing X-Ray Coach** in `practice.html`, **4 Two-Hand Piano Masters & 4 Bass Feels**, and **Multi-Chorus `MotifMemory`**.
- **Four-Century *Theory of Theories* Monograph ([`docs/theory-of-theories-monograph.md`](./docs/theory-of-theories-monograph.md)) & 5-Idiom Study ([`docs/dual-lens-benchmark.md`](./docs/dual-lens-benchmark.md))**: Across **32 works (`1550–1975`) × 5 lenses**, Chew 3D Spiral Array tensile strain rises monotonically **`0.808 → 1.534`**, Barry's 3-Parent genesis hits **`2.06×` peak parsimony & `3.08 st` Drop-2 L1** in Swing/Bebop (and `1.81×` / `-41.6%` L1 in the 60-bar study), Neo-Riemannian `PLR` bottoms at **`2.20`** in Classical/Romantic, and GTTM 50%-Middleground stays invariant at **`1.84×..1.95×`**.
- **Measured Engine Speedups (`--release`, 50 runs, bit-identical output)**: `improvise_barry_solo_with_taste` **`8.97 ms` → `0.78 ms` (`11.5× faster`)**; `generate_jam_chorus` (`giant-steps`) **`19.59 ms` → `2.70 ms` (`7.3× faster`)**; `amadeus` 32-beat Quartet DSP **`385.1 ms` → `175.8 ms` (`2.19× faster`)**; `PS13s1` 10k-note spelling **`9.34 ms` → `5.83 ms` (`1.60× faster`)**.
- **Lean WASM Artifacts (`v1.0.0` GA)**: `amadeus_worklet.wasm` v2 **`49.8 KB`** (`0` imports, 6 buses), `amadeus_wasm_bg.wasm` **`1,473 KB`**, `barry_wasm_bg.wasm` **`2,239 KB`**.

---

## Quickstart

### 1. Interactive Web Studios (Zero Install, 12 Live Pages + Offline PWA `v1.0.0`)

Serve the parent workspace folder containing both `barry/` and `amadeus/` so cross-repo links and the shared 49.8 KB 6-bus `amadeus_worklet.wasm` resolve cleanly (installable offline on iPad/desktop via `manifest.webmanifest` + `sw.js`):

```bash
cd /path/to/parent-of-barry-and-amadeus
python3 -m http.server 8089 --bind 127.0.0.1
```

Then open any studio in Chrome, Safari, or Firefox:
- **Endless Radio & Live 6-Stem Mixer**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/radio.html`
- **WebRTC Collaborative Symbolic Jam Room (12th Studio)**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/jam.html`
- **Live Web MIDI / Acoustic Mic Practice, Voicing X-Ray, Trainer & Guitar**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/practice.html`
- **Dual-Geometry Interactive Canvas (Tonnetz · Spiral Array · 4D Q₄)**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/geometry.html`
- **Dual-Lens Comparator, `.wav` Transcriber, GTTM & Plugin GUI**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/dual-lens.html`
- **Pro Studio, Live MCP Explorer & Hard-Masked Sidecar Lab**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/index.html`
- **Future Vision & 14 Locked ADRs**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/vision.html` · `questions.html`

### 2. Rust Core & CLI

```bash
# Run full workspace test suite (0 warnings)
cargo test --workspace

# Instant terminal audition, arranging & analysis
cargo run -p barry-cli -- cycle C --kind major6 --spread drop2 --play
cargo run -p barry-cli -- compare --benchmark giant-steps
cargo run -p barry-cli -- voice-prog --style rootless-ab Dm7 G7 Cmaj7 A7alt
cargo run -p barry-cli -- pattern C --kind major6 "+1 +1 c(+1,-1) [-1 -1] b1"
cargo run -p barry-cli -- jam autumn-leaves --frontline 5horn --musicxml out.musicxml
cargo run -p barry-cli -- concert autumn-leaves
cargo run -p barry-cli -- guitar Cmaj6 --drop drop2
cargo run -p barry-cli -- drill --category sixth_dim_inversion
cargo run -p barry-cli -- benchmark-corpus
cargo run -p barry-cli -- geometry giant-steps
cargo run -p barry-cli -- reactive
cargo run -p barry-cli -- export-midi2 autumn-leaves --out autumn-leaves.midi2
cargo run -p barry-cli -- xray-voicing 53,57,60,64 --context Dm7 --next G7
cargo run -p barry-cli -- bar-slice autumn-leaves
cargo run -p barry-cli -- reduce autumn-leaves --threshold 0.55
cargo run -p barry-cli -- import-abc ./path/to/tune.abc --threshold 0.55
cargo run -p barry-cli -- mcp-call barry_xray_voicing --args '{"midi_notes":[53,57,60,64],"context_chord":"Dm7"}'
cargo run -p barry-cli -- transcribe-wav ./recording.wav
cargo run -p barry-cli -- monograph --format markdown

# Run stdio MCP server, local ML sidecar HTTP server (:9124), or optional WebRTC Jam Room signaling relay (:9125)
cargo run --release --bin barry-mcp
cargo run --release --bin barry-ml-sidecar
node tools/jam-signaling-relay.mjs

# Run official @barry-jazz/strudel combinators smoke test
node packages/barry-strudel/test/smoke.mjs

# Optional local Ableton Link + OSC 1.0 WebSocket sync bridge for browser studios
node tools/link-osc-bridge.mjs
```

### 3. TypeScript & WebAssembly (`@rpalermodrums/barry`)

```bash
# Rebuild WASM + type-check TypeScript SDK
wasm-pack build crates/barry-wasm --target web --out-dir ../../packages/barry-ts/pkg
cd packages/barry-ts && npm run build:ts
```

```ts
import { initBarry, parseIrealUrl, voiceLeadProgression, movementDslToStrudel } from "@rpalermodrums/barry";

await initBarry();
const voicings = voiceLeadProgression(["Dm7", "G7", "Cmaj7"], "rootless_auto_ab");
const strudel = movementDslToStrudel("C", "major6", "+1 +1 c(+1,-1) [-1 -1] b1");
```

### 4. Python (`barry-harmony` via PyO3 / `maturin`)

```bash
maturin develop --release
```

```python
import barry

# Superset re-exports amadeus primitives + full Barry Harris engine
print(barry.four_brothers("G7"))
print(barry.harmonized_cycle("C", "major6", "drop2"))
print(barry.voice_lead_progression_json(["Dm7", "G7", "Cmaj7"], "rootless_auto_ab"))
print(barry.weimar_standard_json("autumn-leaves"))
```

### 5. Native DAW MIDI-FX Plugins (`CLAP` + `VST3` via `nih-plug`)

```bash
cargo test --manifest-path crates/barry-plug/Cargo.toml
./scripts/bundle-plugins.sh
```

See [`crates/barry-plug/README.md`](./crates/barry-plug/README.md), [`../amadeus/crates/amadeus-plug/README.md`](../amadeus/crates/amadeus-plug/README.md), [`desktop-tauri/README.md`](./desktop-tauri/README.md), [`docs/mcp-and-sidecars.md`](./docs/mcp-and-sidecars.md), and [`docs/release-checklist.md`](./docs/release-checklist.md) for `.clap`/`.vst3` bundling, Tauri desktop/iPad packaging, MCP setup, and lockstep `v1.0.0` GA publishing.

---

## Crate & Package Map

### `barry` Workspace (7 Rust Crates · 70 Tests · 9 `proptest` Fuzz Campaigns)

| Crate / Package | Role | Key Highlights |
|---|---|---|
| **`crates/barry-core`** | Pure-Rust `#![forbid(unsafe_code)]` engine | **37 modules** (100% weight-free, ADR-010): Chromatic Genesis, 16-vertex $Q_4$ hypercube, Bipolar lattice, Monk X-Ray, all 6 Scales of Chords, 1/2/3-note borrowing, Rosetta Stone, rhythmic-parity bebop lines, Weimar MLU, Impro-Visor PCFG + 12-Cell Vault + Grammar Learner, `irealb://`/`.ls` interop, Jazz Voicing Dictionary, 5-Horn Supersax Block, Concert Arcs, Ballad & Rubato Piano, Guitar Solver, SM-2 Trainer, Empirical Benchmark, Dual-Geometry (`geometry.rs`), Adaptive Swing + ReaLJam Sidecar (`expressive.rs`), Polyphonic Voicing X-Ray (`voicing_xray.rs`), 2-Hand Piano Masters & Bass (`piano_masters.rs`), Multi-Chorus `MotifMemory` (`motif_memory.rs`), Dual-Lens GTTM/Schenkerian Prolongation (`prolongation.rs`), Pure-Rust DAW Plugin RGBA/SVG Renderer (`plug_gui.rs`), **Collaborative Jam Room Director (`jam_room.rs`)**, and **32-Work Four-Century Monograph Engine (`monograph.rs`)** (+ 7 adversarial `proptest` suites in `tests/fuzz_barry.rs`). |
| **`crates/barry-mcp`** | Official MCP AI Agent Server (`v1.0.0`) | `#![forbid(unsafe_code)]` JSON-RPC 2.0 `stdio` binary + library (`protocolVersion: "2024-11-05"`) exposing **11 deterministic Barry/Jazz tools** (incl. `barry_nocturnal_reharm` and `barry_transcribe_wav_xray`), 3 MCP resources, 2 prompts, multi-part `export_jam_room_musicxml` & 2 JSON-RPC `proptest` fuzz campaigns. |
| **`crates/barry-ml`** | Out-of-Core Hard-Masked Co-Pilot (`v1.0.0`) | `#![forbid(unsafe_code)]` `<32 KB` `ConstrainedMarkovSidecar` implementing `ExpressiveEngine` — hard-masked at every step by `barry-core`'s 6th-Dim lattice + `validate_sidecar_output` (`guard_verified: true`) — plus zero-dep `barry-ml-sidecar` HTTP server (`127.0.0.1:9124`, CORS `*`). |
| **`crates/barry-cli`** | Native terminal studio & exporter | 39 subcommands for instant audio auditioning, WAV/MIDI/MIDI 2.0 `.midi2`/MusicXML/LilyPond export, **`monograph`** (32-work 4-century + BYO study), **`transcribe-wav`**, **`mcp-call`**, GTTM `reduce`, `import-abc`, `xray-voicing`, `bar-slice`, Dual-Geometry, Concert Arcs, Guitar necks, SM-2 drills & Dual-Lens benchmarks. |
| **`crates/barry-wasm`** | WebAssembly bridge (`wasm-bindgen`) | `2,239 KB` WASM bundle exposing **`jamRoomBarFrame`**, **`exportJamRoomMusicXml`**, **`corpusMonographJson`**, **`corpusMonographMarkdown`**, `callBarryMcpJson`, `proposeConstrainedSidecarPhrase`, `transcribeWavBytesToDualLens`, `synthesizeDemoChordProgressionWav`, `reduceDualLensHierarchy`, `parseAbcOrMeiToDualLens`, `renderBarryPlugGuiSvg`, `<0.5 ms` `generateJamBarSlice`, `xrayPolyphonicVoicing`, MIDI 2.0 `.midi2`, opt-in `rustysynth` SF2 & MusicXML 4.0. |
| **`packages/barry-ts`** | TypeScript SDK + 10 Web Studios + PWA | Typed ESM wrapper, **`v1.0.0` Offline PWA** (`manifest.webmanifest`, `sw.js`, `pwa-register.js`), **WebRTC Jam Room (`jam.html` + `webrtc-jam.js`)**, 6-Bus Worklet Bridge (`rhodes-worklet.js`), Polyphonic CQT Mic Chord Detector (`poly-chord-mic.js`), Tab 4 MCP & Sidecar Lab (`index.html`), `.wav` Transcriber + GTTM/ABC/MEI + Plugin GUI Workbench (`dual-lens.html`), Dual-Geometry Canvas (`geometry.html`), Grand Staff SVG engraver (`notation-engine.js`), YIN Mic (`mic-pitch.js`), Guitar Fretboard (`guitar-fretboard.js`) & Link+OSC / Signaling relays. |
| **`packages/barry-strudel`** | Official `@barry-jazz/strudel` (`v1.0.0`) | Publishable ESM + TS combinators (`barry6dim`, `borrow`, `supersax`, `tonnetzWalk`, `movementPattern`, `registerBarryCombinators`) compatible with `@strudel/core` (`6/6` smoke tests passing). |
| **`crates/barry-py`** | Python superset (`PyO3` `abi3-py311`) | Single `import barry` package with full `.pyi` typing stubs re-exporting `amadeus` core types alongside all Barry Harris harmonic, melodic, Weimar, PCFG, MCP, constrained sidecar, `.wav` transcription, Jam Room, 4-century monograph, voicing X-Ray, GTTM reduction, ABC/MEI, plugin GUI, piano masters, guitar, trainer & geometry functions. |
| **`crates/barry-plug`** | Native DAW MIDI-FX + 60 FPS GUI (`nih-plug`) | Standalone CLAP + VST3 plugin with lock-free atomic `nih_plug::editor::Editor` (RGBA + SVG 4D $Q_4$ Hypercube & keyboard view), all 6 Scales of Chords, 1/2-note borrows, 5-Horn Supersax, `[16][128]` refcounted NoteOff + CC120/123 & cross-OS `.github/workflows/plugins.yml`. |
| **`desktop-tauri/`** | Native Desktop & iPad Companion (`v1.0.0`) | `<15 MB` Tauri v2 companion scaffold (`tauri.conf.json`, `Cargo.toml`, `capabilities/default.json`) wrapping all 12 offline studios with CSP wired for local Link/OSC (`:9123`), ML sidecar (`:9124`), and Jam signaling relay (`:9125`). |

### Companion Foundation (`../amadeus`)

`barry` builds cleanly on [`amadeus`](../amadeus) (`v1.0.0` GA, **13 crates**, **105/105 tests**, incl. **8 `proptest` adversarial fuzz suites**): `amadeus-core` ($SL_2(\mathbb{Z})$ pitch algebra, GTTM/Schenkerian `reduction.rs`, `PS13s1` spelling, 3-profile Viterbi keys, 224 Forte sets + `ToneRow`, `Dialect::Classical`/`Jazz`, Fux 1st–5th Florid Species, Chew Spiral Array 3D Tension, Chew & Wu `VoSA`, Viterbi Figured Bass, JI/EDO/Well-Temperaments/Scala `.kbm`), `amadeus-xenharmonic` (`u128` `EdoSet`, Erv Wilson MOS, Wilson CPS Hexany/Eikosany, Regular Temperaments), `amadeus-score` v2 (hierarchical `Score` DOM + `unroll_repeats`, tuplets, slurs, hairpins), `amadeus-io` (**`<64 B` WebRTC `jam_packet.rs`**, MIDI/MPE, MIDI 2.0 UMP `.midi2` Pitch 7.25, 408-byte MTS `.syx`, OSC 1.0, MusicXML 4.0, `.abc` 2.1 & `.mei` 5.0, `.rntxt`, `**kern`, LilyPond, WAV), **`amadeus-corpus`** (32-work 4-century harness + multi-format directory ingestion), `amadeus-audio`, `amadeus-mcp` (10 deterministic general-theory MCP tools + 3 resources + 3 prompts), `amadeus-ml` (polyphonic `.wav`/PCM CQT + Klapuri peeling → `PS13s1` → `VoSA` → MusicXML/ABC + pluggable `TranscriptionBackend`), `amadeus-worklet` v2 (`49.8 KB` 6-bus 32-voice), `amadeus-py` (`rayon` batch corpus + `.pyi` stubs), and `amadeus-plug` (CLAP/VST3 + native `Editor` GUI + runtime `dlopen` `MTS-ESP` Master IPC + `plugins.yml`).

---

## Interactive Web Demo Suite (12 Pages · Offline PWA `v1.0.0`)

| Studio | Path | Focus |
|---|---|---|
| **📻 Endless Radio & Live 6-Stem Mixer** | [`packages/barry-ts/demo/radio.html`](./packages/barry-ts/demo/radio.html) | ⚡ Live 6-Bus Worklet Stream (Sub-10ms), 6-Stem Live Console Mixer (VU meters), 4 Piano Masters & 4 Bass Feels, Live `MotifMemory` HUD, Concert Arcs, Adaptive Swing, ↓ `.midi2`, Ballad/Rubato, 10-Ch MIDI, opt-in `.sf2`, Strudel & Full-Score Engraving |
| **🎷 WebRTC Collaborative Jam Room (12th Studio)** | [`packages/barry-ts/demo/jam.html`](./packages/barry-ts/demo/jam.html) | `<2 KB/s` symbolic MIDI 2.0 Pitch 7.25 Jam Mesh (`BroadcastChannel` + serverless `RTCDataChannel` + opt-in `ws://127.0.0.1:9125` relay), 4-Seat Bandstand Roster, Virtual Sax/Guitar/Piano Peers, 6-Bus `amadeus_worklet.wasm` v2, `jamRoomBarFrame` Trading-4s & **↓ Group MusicXML 4.0** |
| **🎹 Practice, Voicing X-Ray, Trainer & Guitar** | [`packages/barry-ts/demo/practice.html`](./packages/barry-ts/demo/practice.html) | 4-tab Offline PWA Studio: Live Web MIDI + Acoustic Mic YIN, ReaLJam Reactive Band HUD, Polyphonic CQT Voicing X-Ray Coach (`poly-chord-mic.js` + L1 resolutions), SM-2 Daily Trainer, Alan Kingstone Guitar Neck, `irealb://`/`.ls` + Weimar Coach |
| **🔷 Dual-Geometry Interactive Canvas** | [`packages/barry-ts/demo/geometry.html`](./packages/barry-ts/demo/geometry.html) | Side-by-side live animated Offline PWA Canvas: clickable Neo-Riemannian Tonnetz + rotatable 3D Chew Spiral Array Helix (`amadeus`) synced with rotatable 4D $Q_4$ Diminished Hypercube + Bipolar Borrow Vectors (`barry`) |
| **⚖️ Dual Lens, `.wav` Transcriber, GTTM & Plugin GUI** | [`packages/barry-ts/demo/dual-lens.html`](./packages/barry-ts/demo/dual-lens.html) | **Polyphonic `.wav` Audio-to-Score Transcription + 1-Click Demo Jazz `.wav` Synth→X-Ray**, **Zoomable GTTM/Schenker vs. Barry 3-Parent Reduction Slider + Audio Audition**, **`.abc`/`.mei` 5.0**, **Live `BarryPlug` GUI SVG Preview**, plus 6 benchmarks, MIDI/MusicXML & Engraving |
| **🌌 Theory of Theories (Rosetta)** | [`packages/barry-ts/demo/rosetta.html`](./packages/barry-ts/demo/rosetta.html) | Dual Genesis (3 Diminished + 4 Augmented Parents), 14-Mode & Classical Rosetta catalogs, Double-Diminished scale |
| **✨ Guided Tour** | [`packages/barry-ts/demo/story.html`](./packages/barry-ts/demo/story.html) | Narrative interactive walkthrough of Chromatic Genesis, 6th-Dim breathing, Monk zoom, and swing parity |
| **🎛️ Pro Studio, MCP Explorer & Sidecar Lab** | [`packages/barry-ts/demo/index.html`](./packages/barry-ts/demo/index.html) | 4-tab Pro Workbench: cycles, borrowings, guitar fretboards, bebop auditing, plus **Tab 4: Live `barry-mcp` JSON-RPC 2.0 Explorer (10 tools + Copy `mcp_config.json`) & Hard-Masked `barry-ml` Phrase Co-Pilot** |
| **🔭 Future Vision** | [`packages/barry-ts/demo/vision.html`](./packages/barry-ts/demo/vision.html) | Interactive 7-layer SVG architecture diagram, ALL Horizons 1–5 (`v1.0.0` GA) shipped ledger (`42` cards), Four-Century Monograph, and 32-system Landscape Matrix |
| **🧭 Locked ADRs (14/14)** | [`packages/barry-ts/demo/questions.html`](./packages/barry-ts/demo/questions.html) | Interactive Maintainer Decision Workbench pre-loaded with all 14 locked ADRs + Markdown export |
| **🔬 `amadeus` Theory Lab** | [`../amadeus/packages/amadeus-ts/demo/lab.html`](../amadeus/packages/amadeus-ts/demo/lab.html) | 6-Bus Ensemble Audition Strip, **LAB 7 GTTM + `.abc`/`.mei`**, **LAB 8 `AmadeusPlug` GUI Preview**, **LAB 9 MCP JSON-RPC 2.0 Explorer + Polyphonic `.wav` Transcriber**, Tonnetz, Fux 1st–5th Florid, Spiral Array + OSC, VoSA, MTS `.syx`, Xenharmonic MOS/CPS + ↓ `.midi2` |
| **📐 `amadeus` Core Studio** | [`../amadeus/packages/amadeus-ts/demo/index.html`](../amadeus/packages/amadeus-ts/demo/index.html) | Algebraic chord/scale/key explorer, voice-leading lab, and temperament comparator |

---

## Documentation & Open Educator Curriculum Kits

Browse the full documentation index in [`docs/README.md`](./docs/README.md):

- **[Four-Century *Theory of Theories* Monograph (`docs/theory-of-theories-monograph.md`)](./docs/theory-of-theories-monograph.md)** — Flagship `v1.0.0` GA empirical study across **32 works (`1550–1975`) × 4 eras × 5 lenses** (`amadeus-corpus` + `barry monograph`).
- **[MCP Servers & Constrained ML Sidecars (`docs/mcp-and-sidecars.md`)](./docs/mcp-and-sidecars.md)** — Ready-to-paste `mcp_config.json` snippets (Antigravity, Claude Desktop, Cursor), full **20-tool MCP catalog** (`amadeus-mcp` + `barry-mcp`), `amadeus-ml` polyphonic `.wav` transcription, and `barry-ml` + `barry-ml-sidecar` ADR-010 hard symbolic guard.
- **[Horizons 4 & 5 Roadmap — ALL COMPLETE (`docs/roadmap-horizons-4-5.md`)](./docs/roadmap-horizons-4-5.md)** — **ALL of Horizons 1–5 (`v1.0.0` GA)** checked off `[x]` across 20 Rust crates and 175 passing tests.
- **[Open Educator Curriculum Kits (`docs/curriculum/README.md`)](./docs/curriculum/README.md)** — **6 complete university/conservatory course kits** with objectives, studio walkthroughs, CLI/MusicXML worksheets & grading rubrics.
- **[Technical Architecture](./docs/architecture.md)** — Mermaid diagrams for all 20 crates, **WebRTC Jam Room**, **Four-Century Corpus & Fuzzing**, **Tauri v2 Companion**, **MCP & ML Sidecars**, **GTTM/Schenker + `.abc`/`.mei`**, **60 FPS Plugin GUIs**, and **6-Bus Worklet v2**.
- **[5-Idiom Dual-Lens Corpus Benchmark (`docs/dual-lens-benchmark.md`)](./docs/dual-lens-benchmark.md)** — Focused 60-bar study (`1.81×` mean parsimony, `-41.6%` L1 distance).
- **[Lockstep `v1.0.0` GA Release Checklist (`docs/release-checklist.md`)](./docs/release-checklist.md)** — End-to-end publishing runbook for all 20 Rust crates (`crates.io`), PyPI (`maturin`), npm (`@rpalermodrums/*` + `@barry-jazz/strudel`), Tauri v2 companion, and `.github/workflows/plugins.yml` `.clap`/`.vst3` plugin bundles.
- **[Architecture Decision Records (`docs/decisions.md`)](./docs/decisions.md)** — All 14 locked decisions (`ADR-001` through `ADR-014`).
- **[Future Vision & `v1.0.0` GA Ledger (`docs/future-vision.md`)](./docs/future-vision.md)** — Complete Horizons 1–5 (`v1.0.0` GA) ledger and competitive positioning.
- **[Direction & Open Questions (`docs/direction-and-open-questions.md`)](./docs/direction-and-open-questions.md)** — Full option-by-option trade-offs behind each ADR.
- **[Copyright, Provenance & Boundaries (`docs/copyright-and-boundaries.md`)](./docs/copyright-and-boundaries.md)** — Clean-room `MIT OR Apache-2.0` licensing, CC0 contrafacts, BYO importers, and strict decoupling from `pocket`.

---

## License

Dual-licensed under **MIT** or **Apache-2.0**, at your option.
