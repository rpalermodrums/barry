# `barry`

> **A mathematically complete, pure-Rust Barry Harris 6th-Diminished & Modern Jazz engine (`v0.7.0` lockstep — Horizons 1–4 + Horizon 5 Waves 5A & 5B Complete)** — built cleanly atop [`amadeus`](../amadeus), with **20 Official MCP AI Agent Tools (`amadeus-mcp` + `barry-mcp`)**, **Out-of-Core Polyphonic `.wav` Audio-to-Score Transcription (`amadeus-ml`) & Hard-Masked Bebop Co-Pilot (`barry-ml` + `barry-ml-sidecar`)**, **WebAssembly + TypeScript**, **Python (`PyO3`)**, **CLI**, **49.8 KB 6-Bus 32-Voice real-time Rust→WASM `AudioWorklet`**, **Polyphonic CQT Voicing X-Ray**, **GTTM/Schenkerian vs. Barry 3-Parent Reduction**, **ABC & MEI 5.0 + MusicXML 4.0 Engraving**, **MIDI 2.0 UMP (`.midi2`)**, **Official `@barry-jazz/strudel`**, **Offline-Capable 11-Page PWA Studios**, and **60 FPS visual `nih-plug` CLAP + VST3 DAW MIDI-FX plugins with live `MTS-ESP` Master IPC**.

Named after **Barry Harris** (1929–2021). Dual-licensed under **`MIT OR Apache-2.0`**.

---

## Plain-Language Overview

Most music software treats jazz harmony as static chord symbols or pre-recorded backing tracks. **`barry`** turns Barry Harris's living harmonic and melodic system into a fast, formally verified software engine:

- **Learn & Explore**: Hear and visualize how the entire harmonic universe unfolds from 1 Chromatic scale → 2 Whole-Tone scales → 3 Diminished Parents ($D_0, D_1, D_2$) & 4 Augmented Parents → 4 Scales of Chords (`Maj6 Dim`, `Min6 Dim`, `Dom7 Dim`, `Dom7b5 Dim`), 1/2/3-note borrowings, Monk's retained borrows, and verified rhythmic-parity half-step rules.
- **Practice & Jam ("iReal Pro with a Brain")**: Paste any Real Book chart, **`irealb://`** URL, or **Impro-Visor `.ls`** leadsheet, plug in a MIDI keyboard, trade 4s live with Barry over a zero-latency Rust/WASM Rhodes or Piano, and inspect real-time **Barry 6th-Dim X-Ray** and **Weimar / Jazzomat Midlevel Unit (MLU)** solo fingerprints.
- **Arrange & Perform**: Generate voice-led Bill Evans Rootless A/B voicings, 5-Horn Supersax Block Soli, 10-Channel Pro Web MIDI Out, Strudel mini-notation patterns, MusicXML 4.0 scores, or load `barry-plug` directly inside your DAW as a native **CLAP / VST3** MIDI-FX harmonizer.

---

## Why `barry` + `amadeus`?

| Dimension | Typical Music Libraries / Apps | `amadeus` + `barry` |
|---|---|---|
| **Pitch & Time Math** | Flat 12-TET integer MIDI & float beats | Exact $SL_2(\mathbb{Z})$ `(fifths, octaves)` spelled pitch lattice + exact `Rational` time (`amadeus-core`) |
| **Theory Depth** | Either classical OR basic jazz lookups | **Dual-Lens**: general functional / Neo-Riemannian / 224 Forte / Fux 1st–4th / Figured Bass (`amadeus`) head-to-head with complete Barry Harris 6th-Dim, Weimar MLU & Impro-Visor PCFG (`barry`) |
| **Score IR** | Flat MIDI only OR slow Python DOM | **Dual-Layer (ADR-001)**: zero-overhead `Timeline<T>` in core + hierarchical `amadeus-score` (`Score → Part → Measure → Voice`) for MusicXML 4.0 |
| **Runtime & Audio** | Desktop-only or zero-audio npm packages | One `#![forbid(unsafe_code)]` Rust SSOT compiling to **CLI**, **Python (`PyO3`)**, **WASM/TS**, a **49.8 KB 6-Bus 32-Voice WASM `AudioWorklet`**, and **CLAP/VST3 DAW plugins** |
| **Licensing & Provenance** | Bundled copyrighted charts or opaque weights | **100% clean-room `MIT OR Apache-2.0`**, audited CC0 pedagogical contrafacts, BYO user importers, zero reverse deps ([`docs/copyright-and-boundaries.md`](./docs/copyright-and-boundaries.md)) |

### Verified `v0.7.0` Quality, Performance & Empirical Results (Horizons 1–4 + 5A–5B Complete)

- **152 / 152 Rust Tests Passing (`v0.7.0` Lockstep)** (`94` `amadeus` across **12** crates + `58` `barry` across **7** crates; `RUSTFLAGS="-D warnings"` clippy & `RUSTDOCFLAGS="-D warnings"` rustdoc clean everywhere, plus `6/6` `@barry-jazz/strudel` smoke tests).
- **Wave 5A + 5B Official MCP Servers & Constrained ML Sidecars (`v0.7.0`, [`docs/mcp-and-sidecars.md`](./docs/mcp-and-sidecars.md))**: **20 deterministic MCP tools** (`10` `amadeus-mcp` + `10` `barry-mcp`, `protocolVersion: "2024-11-05"` over `stdio`, CLI, PyO3, and WASM), out-of-core **Polyphonic `.wav` Audio-to-Score Transcription** (`amadeus-ml` CQT + Klapuri peeling → `PS13s1` → `VoSA` → MusicXML 4.0 / `.abc`, `>= 85%` recall) wired into `dual-lens.html` & `lab.html` (LAB 9), and **`barry-ml`** (`<32 KB` `ConstrainedMarkovSidecar` hard-masked by 6th-Dim lattice + `validate_sidecar_output` + zero-dep `barry-ml-sidecar` HTTP server on `127.0.0.1:9124`) wired into `index.html` Tab 4 — keeping `amadeus-core` & `barry-core` 100% weight-free (ADR-010)!
- **Wave 4C + 4D Structural Musicology & Visual DAW Plugins**: Deterministic **GTTM / Schenkerian Structural Reduction** (`reduction.rs` + `prolongation.rs`, zoomable `100% → 15%` Prolongation Tree SVG & live audio audition in `dual-lens.html` & `lab.html`), **`amadeus-score` v2** (`Score::unroll_repeats`, tuplets, slurs, hairpins) + zero-dep **`.abc` & `.mei` 5.0** codecs, **60 FPS lock-free native `nih-plug` `Editor` GUIs** (RGBA framebuffer + vector SVG in both `amadeus-plug` & `barry-plug`), runtime `dlopen` **`MTS-ESP` Master IPC**, and cross-OS `.github/workflows/plugins.yml` CI matrix!
- **Wave 4A + 4B Real-Time Ensemble & Polyphonic X-Ray**: **49.8 KB (`50,970 B`) 6-Bus 32-Voice `amadeus_worklet.wasm` v2** (`0` imports, 512-slot sample-accurate scheduler) powering **sub-10ms beat-lookahead streaming** (`generateJamBarSlice` `<0.5 ms`/bar) + **6-Stem Live Console Mixer** in `radio.html`, **Polyphonic CQT Acoustic Chord Detector** (`poly-chord-mic.js`, **100% exact MIDI match** across 8 jazz chords) + **Voicing X-Ray Coach** in `practice.html`, **4 Two-Hand Piano Masters & 4 Bass Feels**, and **Multi-Chorus `MotifMemory`**.
- **Empirical Dual-Lens Corpus Benchmark ([`docs/dual-lens-benchmark.md`](./docs/dual-lens-benchmark.md))**: Across 5 clean-room idioms (`barry-dual-lens-v0.2`), Barry's 3-Parent / 6th-Dim lens achieves **`1.81×` mean parsimony compression** (up to **`2.50×`** Romantic chromaticism & **`2.27×`** Coltrane/Giant Steps) and **`2.91` vs. `4.98` st/change** tighter voice-leading L1 (`-41.6%`), while `amadeus`'s Chew Spiral Array 3D tensile strain tracks tonal tension from **`0.672`** (Baroque) to **`1.288`** (Post-Bop).
- **Measured Engine Speedups (`--release`, 50 runs, bit-identical output)**: `improvise_barry_solo_with_taste` **`8.97 ms` → `0.78 ms` (`11.5× faster`)**; `generate_jam_chorus` (`giant-steps`) **`19.59 ms` → `2.70 ms` (`7.3× faster`)**; `amadeus` 32-beat Quartet DSP **`385.1 ms` → `175.8 ms` (`2.19× faster`)**; `PS13s1` 10k-note spelling **`9.34 ms` → `5.83 ms` (`1.60× faster`)**.
- **Lean WASM Artifacts (`v0.7.0`)**: `amadeus_worklet.wasm` v2 **`49.8 KB`** (`0` imports, 6 buses), `amadeus_wasm_bg.wasm` **`1,413 KB`**, `barry_wasm_bg.wasm` **`2,140 KB`** (**120** WASM exports).

---

## Quickstart

### 1. Interactive Web Studios (Zero Install, 11 Live Pages + Offline PWA)

Serve the parent workspace folder containing both `barry/` and `amadeus/` so cross-repo links and the shared 49.8 KB 6-bus `amadeus_worklet.wasm` resolve cleanly (installable offline on iPad/desktop via `manifest.webmanifest` + `sw.js`):

```bash
cd /path/to/parent-of-barry-and-amadeus
python3 -m http.server 8089 --bind 127.0.0.1
```

Then open any studio in Chrome, Safari, or Firefox:
- **Endless Radio & 5-Horn Sampler**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/radio.html`
- **Live Web MIDI / Acoustic Mic Practice, Trainer & Guitar**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/practice.html`
- **Dual-Geometry Interactive Canvas (Tonnetz · Spiral Array · 4D Q₄)**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/geometry.html`
- **Dual-Lens Comparator (`amadeus` vs. `barry`)**: `http://127.0.0.1:8089/barry/packages/barry-ts/demo/dual-lens.html`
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
cargo run -p barry-cli -- import-abc --inline "X:1\nT:Test\nM:4/4\nK:C\n|: CDEF |1 G2G2 :|2 C4 |]"
cargo run -p barry-cli -- mcp-call --tool barry_xray_voicing --args '{"midi_notes":[53,57,60,64],"context_chord":"Dm7"}'
cargo run -p barry-cli -- transcribe-wav ./recording.wav

# Run stdio MCP server (Antigravity / Claude Desktop / Cursor) or local ML sidecar HTTP server (127.0.0.1:9124)
cargo run --release --bin barry-mcp
cargo run --release --bin barry-ml-sidecar

# Run official @barry-jazz/strudel combinators smoke test
node packages/barry-strudel/test/smoke.mjs

# Optional local Ableton Link + OSC 1.0 WebSocket sync bridge for browser studios
node tools/link-osc-bridge.mjs
```

### 3. TypeScript & WebAssembly (`@rpalermodrums/barry`)

```bash
# Rebuild WASM + type-check TypeScript SDK
wasm-pack build crates/barry-wasm --target web --out-dir packages/barry-ts/pkg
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

See [`crates/barry-plug/README.md`](./crates/barry-plug/README.md), [`../amadeus/crates/amadeus-plug/README.md`](../amadeus/crates/amadeus-plug/README.md), [`docs/mcp-and-sidecars.md`](./docs/mcp-and-sidecars.md), and [`docs/release-checklist.md`](./docs/release-checklist.md) for `.clap`/`.vst3` bundling, MCP setup, and lockstep `v0.7.0` publishing.

---

## Crate & Package Map

### `barry` Workspace (7 Rust Crates · 58 Tests)

| Crate / Package | Role | Key Highlights |
|---|---|---|
| **`crates/barry-core`** | Pure-Rust `#![forbid(unsafe_code)]` engine | **35 modules** (100% weight-free, ADR-010): Chromatic Genesis, 16-vertex $Q_4$ hypercube, Bipolar lattice, Monk X-Ray, all 6 Scales of Chords, 1/2/3-note borrowing, Rosetta Stone, rhythmic-parity bebop lines, Weimar MLU, Impro-Visor PCFG + 12-Cell Vault + Grammar Learner, `irealb://`/`.ls` interop, Jazz Voicing Dictionary, 5-Horn Supersax Block, Concert Arcs, Ballad & Rubato Piano, Guitar Solver, SM-2 Trainer, Empirical Benchmark, Dual-Geometry (`geometry.rs`), Adaptive Swing + ReaLJam Sidecar (`expressive.rs`), Polyphonic Voicing X-Ray (`voicing_xray.rs`), 2-Hand Piano Masters & Bass (`piano_masters.rs`), Multi-Chorus `MotifMemory` (`motif_memory.rs`), Dual-Lens GTTM/Schenkerian Prolongation (`prolongation.rs`), and Pure-Rust DAW Plugin RGBA/SVG Renderer (`plug_gui.rs`). |
| **`crates/barry-mcp`** | Official MCP AI Agent Server (`v0.7.0`) | `#![forbid(unsafe_code)]` JSON-RPC 2.0 `stdio` binary + library (`protocolVersion: "2024-11-05"`) exposing **10 deterministic Barry/Jazz tools** (incl. `barry_transcribe_wav_xray`), 3 MCP resources (`barry://adrs/summary`, `barry://benchmark/dual-lens`, `barry://curriculum/overview`) & 2 prompts. |
| **`crates/barry-ml`** | Out-of-Core Hard-Masked Co-Pilot (`v0.7.0`) | `#![forbid(unsafe_code)]` `<32 KB` `ConstrainedMarkovSidecar` implementing `ExpressiveEngine` — hard-masked at every step by `barry-core`'s 6th-Dim lattice + `validate_sidecar_output` (`guard_verified: true`) — plus zero-dep `barry-ml-sidecar` HTTP server (`127.0.0.1:9124`, CORS `*`). |
| **`crates/barry-cli`** | Native terminal studio & exporter | 34+ subcommands for instant audio auditioning, WAV/MIDI/MIDI 2.0 `.midi2`/MusicXML/LilyPond export, **`transcribe-wav`**, **`mcp-call`**, GTTM `reduce`, `import-abc`, `xray-voicing`, `bar-slice`, Dual-Geometry, ReaLJam diagnostics, Concert Arcs, Guitar necks, SM-2 drills & Dual-Lens benchmarks. |
| **`crates/barry-wasm`** | WebAssembly bridge (`wasm-bindgen`) | Exports **120 symbols** (`2,140 KB`) to browsers with **`callBarryMcpJson`**, **`proposeConstrainedSidecarPhrase`**, **`transcribeWavBytesToDualLens`**, **`synthesizeDemoChordProgressionWav`**, `reduceDualLensHierarchy`, `parseAbcOrMeiToDualLens`, `renderBarryPlugGuiSvg`, `<0.5 ms` `generateJamBarSlice`, `xrayPolyphonicVoicing`, Dual-Geometry, MIDI 2.0 `.midi2`, opt-in `rustysynth` SF2 & MusicXML 4.0. |
| **`packages/barry-ts`** | TypeScript SDK + 9 Web Studios + PWA | Typed ESM wrapper, `v0.7.0` Offline PWA (`manifest.webmanifest`, `sw.js`, `pwa-register.js`), 6-Bus Worklet Bridge (`rhodes-worklet.js`), Polyphonic CQT Mic Chord Detector (`poly-chord-mic.js`), Tab 4 MCP & Sidecar Lab (`index.html`), `.wav` Transcriber + GTTM/ABC/MEI + Plugin GUI Workbench (`dual-lens.html`), Dual-Geometry Canvas (`geometry.html`), Grand Staff SVG engraver (`notation-engine.js`), YIN Mic (`mic-pitch.js`), Guitar Fretboard (`guitar-fretboard.js`) & Link+OSC bridge. |
| **`packages/barry-strudel`** | Official `@barry-jazz/strudel` (`v0.7.0`) | Publishable ESM + TS combinators (`barry6dim`, `borrow`, `supersax`, `tonnetzWalk`, `movementPattern`, `registerBarryCombinators`) compatible with `@strudel/core` (`6/6` smoke tests passing). |
| **`crates/barry-py`** | Python superset (`PyO3` `abi3-py311`) | Single `import barry` package with full `.pyi` typing stubs re-exporting `amadeus` core types alongside all Barry Harris harmonic, melodic, Weimar, PCFG, MCP, constrained sidecar, `.wav` transcription, voicing X-Ray, GTTM reduction, ABC/MEI, plugin GUI, piano masters, guitar, trainer, geometry & reactive functions. |
| **`crates/barry-plug`** | Native DAW MIDI-FX + 60 FPS GUI (`nih-plug`) | Standalone CLAP + VST3 plugin with lock-free atomic `nih_plug::editor::Editor` (RGBA + SVG 4D $Q_4$ Hypercube & keyboard view), all 6 Scales of Chords, 1/2-note borrows, 5-Horn Supersax, `[16][128]` refcounted NoteOff + CC120/123 & cross-OS `.github/workflows/plugins.yml`. |

### Companion Foundation (`../amadeus`)

`barry` builds cleanly on [`amadeus`](../amadeus) (`v0.7.0`, **12 crates**, **94/94 tests**): `amadeus-core` ($SL_2(\mathbb{Z})$ pitch algebra, GTTM/Schenkerian `reduction.rs`, `PS13s1` spelling, 3-profile Viterbi keys, 224 Forte sets + `ToneRow`, `Dialect::Classical`/`Jazz`, Fux 1st–5th Florid Species, Chew Spiral Array 3D Tension, Chew & Wu `VoSA`, Viterbi Figured Bass, JI/EDO/Well-Temperaments/Scala `.kbm`), `amadeus-xenharmonic` (`u128` `EdoSet`, Erv Wilson MOS, Wilson CPS Hexany/Eikosany, Regular Temperaments), `amadeus-score` v2 (hierarchical `Score` DOM + `unroll_repeats`, tuplets, slurs, hairpins), `amadeus-io` (MIDI/MPE, MIDI 2.0 UMP `.midi2` Pitch 7.25, 408-byte MTS `.syx`, OSC 1.0, MusicXML 4.0, `.abc` 2.1 & `.mei` 5.0, `.rntxt`, `**kern`, LilyPond, WAV), `amadeus-audio`, **`amadeus-mcp`** (10 deterministic general-theory MCP tools + 3 resources + 3 prompts), **`amadeus-ml`** (polyphonic `.wav`/PCM CQT + Klapuri peeling → `PS13s1` → `VoSA` → MusicXML/ABC + pluggable `TranscriptionBackend`), `amadeus-worklet` v2 (`49.8 KB` 6-bus 32-voice), `amadeus-py` (`rayon` batch corpus + `.pyi` stubs), and `amadeus-plug` (CLAP/VST3 + native `Editor` GUI + runtime `dlopen` `MTS-ESP` Master IPC + `plugins.yml`).

---

## Interactive Web Demo Suite (11 Pages · Offline PWA Ready)

| Studio | Path | Focus |
|---|---|---|
| **📻 Endless Radio & Live 6-Stem Mixer** | [`packages/barry-ts/demo/radio.html`](./packages/barry-ts/demo/radio.html) | ⚡ Live 6-Bus Worklet Stream (Sub-10ms), 6-Stem Live Console Mixer (VU meters), 4 Piano Masters & 4 Bass Feels, Live `MotifMemory` HUD, Concert Arcs, Adaptive Swing, ↓ `.midi2`, Ballad/Rubato, 10-Ch MIDI, opt-in `.sf2`, Strudel & Full-Score Engraving |
| **🎹 Practice, Voicing X-Ray, Trainer & Guitar** | [`packages/barry-ts/demo/practice.html`](./packages/barry-ts/demo/practice.html) | 4-tab Offline PWA Studio: Live Web MIDI + Acoustic Mic YIN, ReaLJam Reactive Band HUD, Polyphonic CQT Voicing X-Ray Coach (`poly-chord-mic.js` + L1 resolutions), SM-2 Daily Trainer, Alan Kingstone Guitar Neck, `irealb://`/`.ls` + Weimar Coach |
| **🔷 Dual-Geometry Interactive Canvas** | [`packages/barry-ts/demo/geometry.html`](./packages/barry-ts/demo/geometry.html) | Side-by-side live animated Offline PWA Canvas: clickable Neo-Riemannian Tonnetz + rotatable 3D Chew Spiral Array Helix (`amadeus`) synced with rotatable 4D $Q_4$ Diminished Hypercube + Bipolar Borrow Vectors (`barry`) |
| **⚖️ Dual Lens, `.wav` Transcriber, GTTM & Plugin GUI** | [`packages/barry-ts/demo/dual-lens.html`](./packages/barry-ts/demo/dual-lens.html) | **Polyphonic `.wav` Audio-to-Score Transcription + 1-Click Demo Jazz `.wav` Synth→X-Ray**, **Zoomable GTTM/Schenker vs. Barry 3-Parent Reduction Slider + Audio Audition**, **`.abc`/`.mei` 5.0**, **Live `BarryPlug` GUI SVG Preview**, plus 6 benchmarks, MIDI/MusicXML & Engraving |
| **🌌 Theory of Theories (Rosetta)** | [`packages/barry-ts/demo/rosetta.html`](./packages/barry-ts/demo/rosetta.html) | Dual Genesis (3 Diminished + 4 Augmented Parents), 14-Mode & Classical Rosetta catalogs, Double-Diminished scale |
| **✨ Guided Tour** | [`packages/barry-ts/demo/story.html`](./packages/barry-ts/demo/story.html) | Narrative interactive walkthrough of Chromatic Genesis, 6th-Dim breathing, Monk zoom, and swing parity |
| **🎛️ Pro Studio, MCP Explorer & Sidecar Lab** | [`packages/barry-ts/demo/index.html`](./packages/barry-ts/demo/index.html) | 4-tab Pro Workbench: cycles, borrowings, guitar fretboards, bebop auditing, plus **Tab 4: Live `barry-mcp` JSON-RPC 2.0 Explorer (10 tools + Copy `mcp_config.json`) & Hard-Masked `barry-ml` Phrase Co-Pilot** |
| **🔭 Future Vision** | [`packages/barry-ts/demo/vision.html`](./packages/barry-ts/demo/vision.html) | Interactive 7-layer SVG architecture diagram, Horizons 1–5B (`v0.7.0`) shipped ledger (`38` cards), Empirical Benchmark, Horizon 5C–5E roadmap, and 32-system Landscape Matrix |
| **🧭 Locked ADRs (14/14)** | [`packages/barry-ts/demo/questions.html`](./packages/barry-ts/demo/questions.html) | Interactive Maintainer Decision Workbench pre-loaded with all 14 locked ADRs + Markdown export |
| **🔬 `amadeus` Theory Lab** | [`../amadeus/packages/amadeus-ts/demo/lab.html`](../amadeus/packages/amadeus-ts/demo/lab.html) | 6-Bus Ensemble Audition Strip, **LAB 7 GTTM + `.abc`/`.mei`**, **LAB 8 `AmadeusPlug` GUI Preview**, **LAB 9 MCP JSON-RPC 2.0 Explorer + Polyphonic `.wav` Transcriber**, Tonnetz, Fux 1st–5th Florid, Spiral Array + OSC, VoSA, MTS `.syx`, Xenharmonic MOS/CPS + ↓ `.midi2` |
| **📐 `amadeus` Core Studio** | [`../amadeus/packages/amadeus-ts/demo/index.html`](../amadeus/packages/amadeus-ts/demo/index.html) | Algebraic chord/scale/key explorer, voice-leading lab, and temperament comparator |

---

## Documentation & Open Educator Curriculum Kits

Browse the full documentation index in [`docs/README.md`](./docs/README.md):

- **[MCP Servers & Constrained ML Sidecars (`docs/mcp-and-sidecars.md`)](./docs/mcp-and-sidecars.md)** — Ready-to-paste `mcp_config.json` snippets (Antigravity, Claude Desktop, Cursor), full **20-tool MCP catalog** (`amadeus-mcp` + `barry-mcp`), `amadeus-ml` polyphonic `.wav` transcription, and `barry-ml` + `barry-ml-sidecar` ADR-010 hard symbolic guard.
- **[Horizons 4 & 5 Next-Gen Roadmap (`docs/roadmap-horizons-4-5.md`)](./docs/roadmap-horizons-4-5.md)** — **All of Horizon 4 (Waves 4A–4D) + Horizon 5 Waves 5A & 5B (`v0.7.0`) shipped**, plus Waves 5C–5E (`v0.8.0`–`v1.0.0`: WebRTC jam rooms, 1,000-work corpus, parser fuzzing, Tauri & Lockstep `1.0`).
- **[Open Educator Curriculum Kits (`docs/curriculum/README.md`)](./docs/curriculum/README.md)** — **6 complete university/conservatory course kits** with objectives, studio walkthroughs, CLI/MusicXML worksheets & grading rubrics.
- **[Technical Architecture](./docs/architecture.md)** — Mermaid diagrams for layered crates, **MCP Servers & Out-of-Core ML Sidecars**, **GTTM/Schenkerian Reduction**, **`amadeus-score` v2 + `.abc`/`.mei` 5.0**, **60 FPS `nih-plug` `Editor` GUIs & `MTS-ESP` IPC**, **6-Bus `amadeus-worklet` v2**, **Polyphonic CQT Voicing X-Ray**, **2-Hand Piano Masters & `MotifMemory`**, and MIDI 2.0 UMP.
- **[Empirical Dual-Lens Corpus Benchmark (`docs/dual-lens-benchmark.md`)](./docs/dual-lens-benchmark.md)** — Quantitative 5-idiom study comparing `amadeus` functional/Spiral-Array analysis vs. `barry` 6th-Dim/3-Parent compression (`1.81×` mean parsimony, `-41.6%` L1 distance).
- **[Lockstep `v0.7.0` Release Checklist (`docs/release-checklist.md`)](./docs/release-checklist.md)** — End-to-end publishing runbook for `crates.io` (incl. `amadeus-mcp`, `amadeus-ml`, `barry-mcp`, `barry-ml`), PyPI (`maturin`), npm (`@rpalermodrums/*` + `@barry-jazz/strudel`), and `.github/workflows/plugins.yml` `.clap`/`.vst3` plugin bundles.
- **[Architecture Decision Records (`docs/decisions.md`)](./docs/decisions.md)** — All 14 locked decisions (`ADR-001` through `ADR-014`).
- **[Future Vision & Roadmap (`docs/future-vision.md`)](./docs/future-vision.md)** — Complete Horizons 1–5B (`v0.7.0`) ledger + Horizon 5C–5E (`v0.8.0`–`v1.0.0`) vision.
- **[Direction & Open Questions (`docs/direction-and-open-questions.md`)](./docs/direction-and-open-questions.md)** — Full option-by-option trade-offs behind each ADR.
- **[Copyright, Provenance & Boundaries (`docs/copyright-and-boundaries.md`)](./docs/copyright-and-boundaries.md)** — Clean-room `MIT OR Apache-2.0` licensing, CC0 contrafacts, BYO importers, and strict decoupling from `pocket`.

---

## License

Dual-licensed under **MIT** or **Apache-2.0**, at your option.
