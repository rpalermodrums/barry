# Future Vision: `amadeus` + `barry` Dual-Engine Architecture

> **Status: ALL Horizons 1–5 (`v1.0.0` GA Lockstep — Waves 4A–4D & 5A–5E) COMPLETE & VERIFIED!** — **175 / 175 Rust tests** (`105` `amadeus` across **13** crates + `70` `barry` across **7** crates = **20 Rust crates**, incl. **17 adversarial `proptest` fuzz campaigns**; `-D warnings` clippy & rustdoc clean) + **6 / 6 `@barry-jazz/strudel`**, **all 14 / 14 locked ADRs implemented** ([`docs/decisions.md`](./decisions.md)), **WebRTC Collaborative Symbolic Jam Room (`jam.html`, 12th Studio)**, **32-Work Four-Century *Theory of Theories* Monograph** ([`docs/theory-of-theories-monograph.md`](./theory-of-theories-monograph.md)), **`<15 MB` Tauri v2 Desktop/iPad Companion scaffold (`desktop-tauri/`)**, **20 Official MCP AI Agent Tools** ([`docs/mcp-and-sidecars.md`](./mcp-and-sidecars.md)), out-of-core **`amadeus-ml`** (`.wav`→Score) & **`barry-ml`** (`<32 KB` Hard-Masked Co-Pilot + HTTP `:9124`), **GTTM/Schenker + `.abc`/`.mei` 5.0**, **60 FPS native `nih-plug` `Editor` GUIs + `dlopen` `MTS-ESP` IPC**, **49.8 KB 6-Bus `amadeus_worklet.wasm` v2**, **12 live web studios + `v1.0.0` Offline PWA**, and **6 Open Educator Curriculum Kits** ([`docs/curriculum/README.md`](./curriculum/README.md)).  
> **Docs Hub, Monograph, MCP & ADRs:** [`docs/README.md`](./README.md) · [`docs/theory-of-theories-monograph.md`](./theory-of-theories-monograph.md) · [`docs/mcp-and-sidecars.md`](./mcp-and-sidecars.md) · [`docs/roadmap-horizons-4-5.md`](./roadmap-horizons-4-5.md) · [`docs/curriculum/README.md`](./curriculum/README.md) · [`docs/architecture.md`](./architecture.md) · [`docs/dual-lens-benchmark.md`](./dual-lens-benchmark.md) · [`docs/release-checklist.md`](./release-checklist.md) · [`docs/decisions.md`](./decisions.md) · [`packages/barry-ts/demo/vision.html`](../packages/barry-ts/demo/vision.html)

---

## 1. Executive Thesis: Why a Decoupled Dual-Engine Rust/WASM/Python/Native Stack Wins

The music-software ecosystem has been split for decades into disconnected islands:

1. **Academic & MIR Python toolkits** (`music21`, `partitura`) have deep musicological reach but suffer 200–500× runtime bottlenecks, zero browser/WASM execution, and no real-time musical audition.
2. **Web/JS theory libraries** (`tonal`, `teoria`) are easy to npm-install but rely on flat 12-TET heuristics, lack enharmonic algebra, have no dynamic-programming solvers (counterpoint, voice-leading, figured bass), and ship zero audio or score I/O.
3. **Jazz practice & accompaniment apps** (`iReal Pro`, `Band-in-a-Box`, `Impro-Visor`) either lock users into closed non-interactive backing tracks or live in aging Java desktop monoliths disconnected from modern browsers, DAWs, and Python research pipelines.
4. **Live-coding & DSP stacks** (`Strudel`, `Glicol`, `nih-plug`, `fundsp`) push real-time audio and pattern expressiveness forward, yet treat harmony as raw pitch-class lists or scale indices rather than a first-class algebraic domain.

**`amadeus` + `barry` bridges all four worlds from a single `#![forbid(unsafe_code)]` Rust single source of truth (SSOT):**

- **One Algebraic Foundation (`amadeus`)**: Built over the exact $SL_2(\mathbb{Z})$ `(fifths, octaves)` spelled pitch lattice and exact `Rational` metric time — paired with the new dedicated hierarchical **`amadeus-score`** DOM crate (ADR-001) and explicit `Dialect::Classical` / `Dialect::Jazz` Roman numeral parsing (ADR-004).
- **One Formalized Jazz & Barry Harris Superset (`barry`)**: Built cleanly *atop* `amadeus-core` and `amadeus-score` as the first complete, formally tested, executable realization of Barry Harris's 3 Diminished Parents ($D_0, D_1, D_2$), 4 Augmented Parents, 16-vertex $Q_4$ hypercube, Bipolar $\{-1, 0, +1\}^4$ lattice, all 6 Scales of Chords, 1/2/3-note borrowing, and rhythmic-parity bebop rules — embracing the wider jazz vocabulary as **"Barry as Rosetta Lens"** (ADR-006).
- **Dual-Lens Synthesis**: Because both engines share one pitch/time/score substrate yet run orthogonal harmonic theories, they power **Dual-Lens Analysis** (`amadeus` functional/Neo-Riemannian Tonnetz vs. `barry` 6th-diminished/3-parent genesis) head-to-head on identical MIDI, MusicXML, `.abc`, `.mei`, `**kern`, `.rntxt`, `irealb://`, or `.ls` music.
- **Write Once, Perform Everywhere**: The exact same verified Rust crates now compile natively to **Rust CLI**, **Python (`PyO3` / `abi3-py311`)**, **WebAssembly + TypeScript (`wasm-bindgen`)**, a **49.8 KB 6-Bus 32-Voice zero-alloc C-ABI `AudioWorklet` v2**, **20 MCP JSON-RPC 2.0 tools**, and **native `nih-plug` CLAP + VST3 DAW plugins with 60 FPS `Editor` GUIs & `MTS-ESP` IPC**.

---

## 2. Completed Foundation: Horizon 1 + Hardening Pass

Horizon 1 executed across **Ecosystem Clear Wins**, **Wave 1 (ADR Foundations)**, **Wave 2 (AudioWorklet, Native Plugins & Hybrid Engraving)**, and the **Hardening & Performance Pass** — expanding the test suite to **102 Rust tests** (`64` in `amadeus`: `38` core + `13` io + `4` score + `3` audio + `2` worklet + `4` plug; `38` in `barry`: `33` workspace proofs + `5` plug), eliminating all clippy and rustdoc warnings (`-D warnings`), fixing every P0 edge case & broken cross-repo link across all **10 interactive web pages**, and delivering major verified speedups:

| Benchmark | Before | After | Speedup / Savings |
|---|---|---|---|
| `barry` `improvise_barry_solo_with_taste` (6-candidate Taste Critic) | `8.969 ms` | **`0.779 ms`** | **11.5× faster** (`opt-level=3`, bit-identical 44,966 notes) |
| `barry` `generate_jam_chorus` (`giant-steps`, Virtuoso, Counterpoint) | `19.588 ms` | **`2.698 ms`** | **7.3× faster** |
| `barry` `generate_jam_chorus` (`autumn-leaves`, Storyteller, 5-Horn) | `7.590 ms` | **`1.417 ms`** | **5.4× faster** |
| `amadeus` 32-beat Quartet Audio Render (`44.1 kHz`, 670k frames) | `385.05 ms` | **`175.77 ms`** | **2.19× faster (`-54.4%`)** |
| `amadeus` `PS13s1` Pitch Spelling (10,000 MIDI notes) | `9.34 ms` | **`5.83 ms`** | **1.60× faster (`-37.6%`)** |
| `amadeus_wasm_bg.wasm` bundle size (`wasm-opt -Os`, no `rayon`) | `946 KB` | **`789 KB`** | **`-157 KB` (`-16.6%`)** |
| `barry_wasm_bg.wasm` bundle size (`wasm-opt -Os` + LTO) | `1,624 KB` | **`1,479 KB`** | **`-145 KB` (`-9.0%`)** |

### A. Ecosystem Clear Wins Shipped (`amadeus` + `barry`)

| Repo | Milestone | Exact Shipped Modules & Verified Capabilities |
|---|---|---|
| **`amadeus`** | **PS13s1 Pitch Speller & 3-Profile Modulating Keys** | `amadeus-core/src/spelling.rs` (`Ps13Config`, `spell_midi_notes`, `spell_timeline`), `keys.rs` (`KrumhanslKessler`, `TemperleyKostkaPayne`, `BellmanBudge`, 24-state Viterbi `track_local_keys`), `amadeus-io/src/midi.rs` (`decode_midi_spelled`). |
| **`amadeus`** | **All 224 Forte Set Classes & 12-Tone Serial Matrix** | `amadeus-core/src/pcset.rs` (`FORTE_TABLE` exhaustively verified over all `0..4096` bitmasks & 23 Z-pairs, `M5`/`M7`, `K`/`Kh`, `ToneRow` 12×12 matrix & hexachordal combinatoriality verified on Schoenberg Op. 33a & Webern Op. 24). |
| **`amadeus`** | **RomanText (`.rntxt`), Humdrum `**kern` & Classical Figures** | `amadeus-core/src/harmony.rs` (`It+6`/`Fr+6`/`Ger+6`, `N6`, classical inversions), `amadeus-io/src/romantext.rs`, `amadeus-io/src/kern.rs` (multi-spine decode/encode). |
| **`amadeus`** | **Viterbi DP Figured Bass & Fux 4th Species** | `amadeus-core/src/figured_bass.rs` (polynomial SATB realizer, 0 parallel 5ths/8ves) + `counterpoint.rs` (`SpeciesKind::Fourth` syncopated `7-6`, `4-3`, `9-8`, `2-3` suspensions). |
| **`amadeus`** | **Microtonal MPE MIDI, Well-Temperaments & `.kbm`** | `amadeus-io/src/midi.rs` (`encode_mpe_midi_bytes`, `±0.35c` verified on 5-limit JI & 31-EDO) + `tuning.rs` (`WerckmeisterIII`, `Vallotti`, `KirnbergerIII`, `ScalaKeymap`). |
| **`barry`** | **Native `irealb://` (`obfusc50`) & Impro-Visor `.ls` Interop** | `barry-core/src/chart_interop.rs` auto-dispatched inside `chart.rs` (`parse_custom_chart`) — instant iReal Pro playlist & Impro-Visor leadsheet import/export. |
| **`barry`** | **Weimar / Jazzomat Empirical Solo Fingerprint (MLU)** | `barry-core/src/weimar.rs` (8-slot Beat-Class Histogram, Syncopation Index, Shannon interval entropy, Parsons/Huron contours, Pfleiderer & Frieler Midlevel Units, era archetypes) live in `practice.html`. |
| **`barry`** | **Impro-Visor PCFG, 12-Cell Bebop Vault & Grammar Learner** | `barry-core/src/grammar.rs` (4 built-in PCFGs, 12 canonical cells, and `learn_grammar_from_notes` to learn and replay any player's style over any tune). |
| **`barry`** | **Jazz Voicing Dictionary & 5-Horn Supersax Block Soli** | `barry-core/src/voicings.rs` (Bill Evans Rootless Auto-AB `L1 <= 4`, Bud Powell, So-What, Kenny Barron, Upper-Structure Triads, Barry Drop-2/3) + `ensemble.rs` (`FrontlineMode::FiveHornSupersax` live in `radio.html`). |
| **`barry`** | **Barry Movement Mini-DSL & Full Binding Parity** | `barry-core/src/movement.rs` (`eval_movement_pattern` rational `[...]` subdivisions) + full WASM/TS, CLI, and PyO3 parity across both repos. |

### B. Horizon-1 Wave 1 & Wave 2 Milestones Shipped (Executing ADRs 001–014)

| ADR | Shipped Deliverable | Exact Crates, Files & Artifacts |
|---|---|---|
| **ADR-001** | **Dual-Layer Score IR (`amadeus-score`)** | New `amadeus/crates/amadeus-score` hierarchical `Score → Part → Measure → Voice → ScoreItem` DOM (ties, dynamics, articulations, clefs, barlines) + `encode_musicxml_score` & `musicXmlToScoreJson` alongside zero-overhead `Timeline<T>`. |
| **ADR-002** | **30 KB Zero-Alloc Rust→WASM `AudioWorklet`** | New `amadeus/crates/amadeus-worklet` → `amadeus_worklet.wasm` (30 KB, `0` WASM imports, zero `exp()`/`sqrt()` in `process()`, 16-voice polyphonic Rhodes EP + Warm Piano + microtonal `note_on_hz` + CC64 sustain, zero-COOP/COEP `MessagePort` boot), running live in `amadeus/lab.html` (`amadeus-worklet-processor.js`) AND `barry/practice.html` (`rhodes-worklet.js` with cached `Float32Array` views). |
| **ADR-003** | **Official `@strudel/core` Mini-Notation Bridge** | `barry/packages/barry-ts/src/strudel-bridge.ts` (`movementDslToStrudel`, `voicingSequenceToStrudel`, `sixthDimScaleToStrudel`, `progressionToStrudel`) + 1-click **Copy Strudel Pattern** in `radio.html`. |
| **ADR-004** | **Explicit `Dialect::Classical` / `Dialect::Jazz`** | `Dialect` enum & `parse_roman_with_dialect` across `amadeus-core::harmony`, `amadeus-wasm`, `amadeus-py`, and `amadeus-cli` eliminating classical vs. jazz `I6` ambiguity. |
| **ADR-007** | **2 Native `nih-plug` CLAP + VST3 MIDI-FX Plugins** | `amadeus/crates/amadeus-plug` (`AmadeusPlug`: Diatonic Triad, Rootless 7th, Neo-Riemannian P/L/R, Microtonal MPE) and `barry/crates/barry-plug` (`BarryPlug`: Drop-2 6th-Dim, 1/2-Note Borrow, 5-Horn Supersax Block, Half-Step Scale Snap — zero-alloc NoteOff tracking, zero stuck notes). |
| **ADR-009 & ADR-011** | **10-Ch Web MIDI Pro Mode, Opt-In `.sf2` & Practice Companion** | `rustysynth` (`sf2` feature) compiled into `barry_wasm_bg.wasm` (`setJamSoundFont`/`clearJamSoundFont`), 10-channel Pro MIDI Out in `radio.html`, and paste-any-chart (`irealb://` / `.ls`) Trading-4s + Barry X-Ray + Weimar Coach in `practice.html`. |
| **ADR-012** | **Hybrid Engraving + MusicXML 4.0 + Opt-In Verovio WASM** | `barry/packages/barry-ts/demo/notation-engine.js` (zero-network Grand Staff SVG engraver + `↓ Download MusicXML 4.0` + lazy opt-in Verovio WASM button) wired into `radio.html` & `dual-lens.html` (`exportJamMusicXml`, `exportChartMusicXml`), plus engraved 4th-Species Grand Staff & `counterpointToMusicXml` in `amadeus/lab.html`. |
| **ADR-013 & ADR-014** | **Lockstep Tri-Target CI & Clean-Room CC0 Provenance** | `.github/workflows/ci.yml` in both repos validating Rust (`-D warnings`), WASM/TS, and Python (`PyO3`); explicit `provenance` on every `JazzStandard` in `standards.rs` (original CC0 guide-tone contrafacts) + `docs/copyright-and-boundaries.md`. |

---

## 3. Architecture Blueprint (Post–Horizon 1)

```text
┌────────────────────────────────────────────────────────────────────────────┐
│            10 INTERACTIVE WEB STUDIOS, NATIVE PLUGINS & TARGETS            │
│  barry (8 pages): radio · practice · dual-lens · rosetta · story · index   │
│                   vision · questions  (+ notation-engine.js · strudel)     │
│  amadeus (2 pages): lab.html · index.html                                  │
│  DAW Plugins: amadeus-plug & barry-plug (nih-plug CLAP + VST3 MIDI-FX)     │
│  CLI: amadeus-cli / barry-cli  │  Python MIR: PyO3 (abi3-py311)            │
└──────────────────────────┬───────────────────────────┬─────────────────────┘
                           │ wasm-bindgen / PyO3 / CLI │
┌──────────────────────────▼───────────┐   ┌───────────▼─────────────────────┐
│          barry-core (Superset)       │   │  amadeus-score / io / worklet   │
│  • Chromatic Genesis / Q4 / Bipolar  │   │  • amadeus-score: Hierarchical  │
│  • 4 Scales of Chords / Borrowing    │   │    Score→Part→Measure→Voice DOM │
│  • Monk X-Ray / Rosetta Dual-Lens    │   │  • amadeus-worklet: 30 KB C-ABI │
│  • Weimar MLU Fingerprint & Era ID   │   │    zero-alloc WASM AudioWorklet │
│  • Impro-Visor PCFG + 12-Cell Vault  │   │  • amadeus-io: MIDI+MPE, MXML 4 │
│  • irealb:// & .ls Chart Interop     │   │    RomanText, **kern, Ly, WAV   │
│  • Rootless A/B & 5-Horn Supersax    │   │  • amadeus-audio: Zero-asset +  │
│  • Movement Mini-DSL & 10-Ch Jam     │   │    opt-in rustysynth SF2        │
└──────────────────────────┬───────────┘   └───────────┬─────────────────────┘
                           │ depends cleanly on        │
┌──────────────────────────▼───────────────────────────▼─────────────────────┐
│               amadeus-core (Zero-OS Algebraic Foundation)                  │
│  SL2(Z) Spelled Pitch Lattice · Exact Rational Time · PS13s1 Speller       │
│  Multi-Profile Viterbi Key Tracker · 224 Forte Sets + 12-Tone Serial Matrix│
│  Dialect::Classical/Jazz Roman Numerals · Neo-Riemannian PLR & Tymoczko L1 │
│  Fux 1st/2nd/4th Species DP · Viterbi Figured Bass · JI/EDO/Well/Scala.kbm │
└────────────────────────────────────────────────────────────────────────────┘
   ║  Strict Decoupling Boundary (MIT OR Apache-2.0 — ADR-014)             ║
   ▼  Standard interchange (MIDI/MPE, MusicXML 4.0, .rntxt, **kern, PyO3)
      External DAW/Evidence/Recording tools (e.g., pocket) consume cleanly
```

---

## 4. Horizon 2 (`v0.2.0`) — SHIPPED & VERIFIED: Real-World Studio, DAW & Ecosystem Craft

Every major Horizon 2 craft, pedagogy, studio, tuning, and empirical-science pillar is now implemented and passing **117 / 117 Rust tests** (`74` `amadeus` + `43` `barry`, `0` clippy/rustdoc warnings under `-D warnings`):

1. **Lockstep `v0.2.0` Release Readiness & Native Plugin Bundlers (ADR-013 & ADR-007)**
   - Bumped `amadeus` and `barry` crates and TS packages to `0.2.0` with complete `crates.io` metadata, added `rayon` GIL-releasing parallel `analyze_corpus_batch` in `amadeus-py`, synced full `.pyi` typing stubs across both Python packages, shipped `scripts/bundle-plugins.sh` for `.clap`/`.vst3` packaging in both repos, and published the topological release runbook ([`docs/release-checklist.md`](./release-checklist.md)).
2. **MTS Tuning SysEx / MTS-ESP Tables & Local Ableton Link + OSC 1.0 Sync (ADR-008)**
   - Shipped 408-byte spec-compliant MIDI Tuning Standard (MTS) Bulk Tuning Dumps (`F0 7E ... F7`, `~0.0061¢` precision), Single-Note Retune, 128-note MTS-ESP Hz tables in `amadeus-io::mts` & `amadeus-plug` (plus **↓ .syx** download buttons in `lab.html`), zero-dep OSC 1.0 binary codecs (`amadeus-io::osc`), and a zero-dependency Node.js RFC 6455 WebSocket ↔ OSC 1.0 UDP sync bridge (`tools/link-osc-bridge.mjs` + `demo/sync-bridge.js`) wired safely into `practice.html` & `radio.html`.
3. **Acoustic Mic Pitch-to-MIDI, Multi-Chorus Concert Arcs & SM-2 Daily Barry Trainer (ADR-011)**
   - **Acoustic Mic YIN Pitch-to-MIDI (`demo/mic-pitch.js`)**: Pure Web Audio YIN detector with horn transposition (`C`/`Bb`/`Eb`), live cents meter, and synthetic bebop phrase simulator inside `practice.html`.
   - **Multi-Chorus Narrative Concert Arcs (`jam.rs` `generate_concert_arrangement`)**: 6-section concert flow (**Intro → Head → Solo Build → Trading 4s → 5-Horn Supersax Shout → Tag Ending**) live in `radio.html` & `barry-cli concert`.
   - **SM-2 Spaced-Repetition Daily Trainer (`trainer.rs`)**: 5 drill categories (`sixth_dim_inversion`, `borrow_chord`, `half_step_parity`, `dim_parent_ear`, `upper_structure`) with live MIDI/Mic pitch-class grading and `localStorage` mastery persistence in `practice.html`.
4. **Deeper Musical Craft (`barry` & `amadeus`)**
   - **Ballad & Rubato Solo Piano (`CompingStyle::BalladRubato`)**: Open-10th LH stride rolls, Bill Evans inner voices, Barry locked-hands, and gentle rubato micro-timing live in `radio.html`.
   - **Full Melodic & Harmonic Minor 6th-Dim Symmetry**: Added `SixthDimKind::MelodicMinor6Dim` & `HarmonicMinor6Dim` across all 6 Scales of Chords in `barry-core`, `barry-wasm`, `barry-plug`, and `radio.html`.
   - **Alan Kingstone Barry Guitar Fretboard (`guitar.rs` + `demo/guitar-fretboard.js`)**: Drop-2 / Drop-3 / Drop-2+4 solver walking all 8 inversions across all 7 string sets up a live clickable 6-string SVG neck in `practice.html`.
   - **Fux 3rd & 5th (Florid) Species + Chew Spiral Array + Chew-Wu `VoSA` (`amadeus`)**: Complete 5-species Fux counterpoint, exact 3D Spiral Array tonal tension (`cloud_diameter`, `cloud_momentum`, `tensile_strain`) + live SVG chart in `lab.html`, and `VoSA` polyphonic voice separation into Soprano/Alto/Tenor/Bass streams.
5. **Empirical Dual-Lens Corpus Benchmark (`benchmark.rs` & [`docs/dual-lens-benchmark.md`](./dual-lens-benchmark.md))**
   - Measured across 5 clean-room idioms (`barry-dual-lens-v0.2`): **`1.81×` mean parsimony compression** (**`2.50×`** Romantic chromaticism, **`2.27×`** Coltrane/Giant Steps), **`2.91` vs. `4.98` st/change** tighter Drop-2 voice-leading L1 (**`-41.6%`**), and monotonic Chew Spiral Array tensile strain (**`0.672`** Baroque → **`1.288`** Post-Bop).

---

## 5. Horizon 3 (`v0.3.0`) — SHIPPED & VERIFIED: The Complete Open Symbolic Substrate

All 5 Horizon 3 pillars are now built and passing **127 / 127 Rust tests** (`81` `amadeus` + `46` `barry`, `0` clippy/rustdoc warnings under `-D warnings`) plus `6/6` `@barry-jazz/strudel` smoke tests:

1. **Optional `crates/amadeus-xenharmonic` (ADR-005)**
   - Ships `u128` `EdoSet` (`5..=128`-EDO), Erv Wilson **Moment of Symmetry (`MOS`)** generator + 7 presets (`12`/`19`/`22`/`31`/`53`-EDO), **Wilson CPS** (`Hexany` 6 pitches / 12 edges, `Eikosany` 20 pitches / 90 edges), and rank-2 **Regular Temperaments** (`Meantone`, `Porcupine`, `Miracle`, `Blackwood`) with live interactive explorer in `amadeus/lab.html` — leaving `amadeus-core`'s 12-bit `u16` `PCSet` untouched.
2. **Native MIDI 2.0 UMP & `SMF2CLIP` (`.midi2`) Engine (ADR-008)**
   - Ships `crates/amadeus-io/src/midi2.rs` encoding/decoding 64-bit UMP Channel Voice Messages (`MT=0x4`) with 16-bit velocity, Pitch 7.9, and Per-Note Pitch Management **Pitch 7.25** (`<0.0001¢` accuracy, simultaneous 31-EDO diesis roundtrip), exposed via **↓ `.midi2`** downloads in both `amadeus/lab.html` and `barry/radio.html` (`exportJamMidi2Clip`) plus `export-midi2` in both CLIs.
3. **Adaptive Empirical Swing (`<50 KB`), ReaLJam Band Reactivity & Out-of-Core Sidecar Protocol (ADR-010)**
   - Ships `crates/barry-core/src/expressive.rs` (`60..=320 BPM` empirical swing ratio curve, instrument laybacks, `compute_reactive_comping` live in `practice.html`'s Band Reactivity HUD, and `ExpressiveSidecarRequest`/`Response` + `validate_sidecar_output` symbolic verifier).
4. **Dual-Geometry Interactive Canvas (`geometry.html`) & Offline-Capable PWA (ADR-011)**
   - Ships the **11th interactive studio** (`barry/packages/barry-ts/demo/geometry.html`) synchronizing clickable Neo-Riemannian Tonnetz + rotatable 3D Chew Spiral Array Helix (`amadeus`) with the rotatable 4D $Q_4$ Diminished Hypercube + Bipolar borrow vectors (`barry`) over live Rhodes audio, plus `manifest.webmanifest`, `sw.js`, and `pwa-register.js` for offline iPad/desktop rehearsal.
5. **Official `@barry-jazz/strudel` & 6 Open Educator Curriculum Kits (ADR-003 & ADR-014)**
   - Ships `packages/barry-strudel/` (`v0.3.0`, `6/6` smoke tests passing) and **6 complete Open Educator Curriculum Kits** under [`docs/curriculum/`](./curriculum/README.md) covering Barry 6th-Dim, Bebop Parity, Alan Kingstone Guitar, Fux 5-Species Counterpoint, Dual Geometry, and Xenharmonic MOS/MIDI 2.0 — keeping `amadeus` & `barry` (`MIT OR Apache-2.0`) strictly decoupled from `pocket`.

### Horizon 4 (`v0.4.0`–`v0.5.0`, Waves 4A–4D) — ALL COMPLETE & VERIFIED
Building directly on Horizons 1–3, **all four Horizon 4 waves (`v0.5.0`, 143/143 Rust tests)** are now shipped and verified:
- **Wave 4A — 6-Bus 32-Voice `amadeus-worklet` v2 (`49.8 KB`, `0` imports, `512`-slot scheduler)** + **6-Stem Live Console Mixer & Sub-10ms Beat-Lookahead Stream** (`generateJamBarSlice` `<0.5 ms`/bar) in `radio.html` + **6-Bus Ensemble Audition Strip** in `lab.html`.
- **Wave 4B — Polyphonic CQT Acoustic Voicing X-Ray Coach** (`poly-chord-mic.js`, `100%` 8-chord accuracy + `voicing_xray.rs` clickable L1 resolutions) in `practice.html`, **Idiomatic 2-Hand Piano Masters & Conversational Upright Bass** (`piano_masters.rs`), and **Multi-Chorus `MotifMemory`** (`motif_memory.rs`).
- **Wave 4C — Hierarchical GTTM / Schenkerian Structural Reduction (`reduction.rs` + `prolongation.rs`)**, **`amadeus-score` v2 (`unroll_repeats`, tuplets, slurs, hairpins)**, and **zero-dep `.abc` 2.1 & `.mei` 5.0 codecs** — live with a continuous **Zoomable Reduction Slider + Prolongation Tree SVG + Audio Audition** in `dual-lens.html` and LAB 7 in `lab.html`.
- **Wave 4D — 60 FPS Lock-Free Native `nih-plug` `Editor` GUIs (RGBA + SVG)** in both `amadeus-plug` and `barry-plug` (live SVG previews in `lab.html` LAB 8 & `dual-lens.html`), runtime `dlopen` **`MTS-ESP` Master IPC** (`mts_master.rs`), and cross-OS **`.github/workflows/plugins.yml`** CI matrix.

### Horizon 5 (`v0.7.0` → `v1.0.0` GA, Waves 5A–5E) — ALL COMPLETE & VERIFIED
Building on Horizon 4, **ALL five Horizon 5 waves (`v1.0.0` GA, 175/175 Rust tests across 20 crates)** are now shipped and verified:
- **Wave 5A — Official MCP Servers (`amadeus-mcp` & `barry-mcp`, [`docs/mcp-and-sidecars.md`](./mcp-and-sidecars.md))**: **20 deterministic JSON-RPC 2.0 MCP tools** (`10` general theory + `10` Barry Harris/jazz, `protocolVersion: "2024-11-05"`) over `stdio`, CLI (`mcp-call`), PyO3, and WASM (`callAmadeusMcpJson` / `callBarryMcpJson`), with live interactive MCP explorers in `barry/index.html` (Tab 4) and `amadeus/lab.html` (LAB 9).
- **Wave 5B — Out-of-Core Polyphonic `.wav` Transcription (`amadeus-ml`) & Hard-Masked Bebop Co-Pilot (`barry-ml`)**: Hann-windowed CQT + Klapuri `2nd..6th` overtone peeling → `PS13s1` → `VoSA` → MusicXML 4.0 / `.abc` (`>= 85%` recall) wired into `dual-lens.html` (1-click Demo Jazz `.wav` Synth→Transcribe) & `lab.html` LAB 9, paired with `<32 KB` `ConstrainedMarkovSidecar` (`guard_verified: true`, `hard_mask_rejections`) and zero-dep `barry-ml-sidecar` HTTP server (`127.0.0.1:9124`) — keeping core 100% weight-free (ADR-010).
- **Wave 5C — WebRTC Collaborative Symbolic Jam Room (`jam.html`, 12th Studio)**: `<64 B` binary `amadeus-io::jam_packet` (MIDI 2.0 Pitch 7.25 + NTP RTT/offset) + `barry-core::jam_room` (`jamRoomBarFrame` Trading-4s director + multi-part `exportJamRoomMusicXml`) + dual-transport `webrtc-jam.js` (`BroadcastChannel`, serverless `RTCDataChannel`, opt-in `ws://127.0.0.1:9125` `tools/jam-signaling-relay.mjs`, virtual bandmates) + symmetrical 12-studio navbars & `barry-studio-v1.0.0` Offline PWA.
- **Wave 5D — 32-Work Four-Century *Theory of Theories* Monograph ([`docs/theory-of-theories-monograph.md`](./theory-of-theories-monograph.md))**: `amadeus-corpus` + `barry-core::monograph` evaluating 32 canonical works (`1550–1975`) + BYO directories across 5 simultaneous lenses — proving monotonic Chew Spiral Array strain (`0.808 → 1.534`), `2.06×` peak Swing/Bebop Barry parsimony, `2.20` minimum Classical/Romantic `PLR`, and `1.84×..1.95×` GTTM invariance.
- **Wave 5E — Adversarial `proptest` Fuzzing, `<15 MB` Tauri v2 Companion & Lockstep `v1.0.0` GA**: **17 randomized `proptest!` fuzz campaigns** across all binary/text/JSON-RPC decoders (`0` panics, `0` hangs), `desktop-tauri/` native desktop/iPad companion scaffold, and synchronized **`v1.0.0` GA** lockstep across all **20 Rust crates**, Python, npm, Tauri, and plugin bundlers ([`docs/release-checklist.md`](./release-checklist.md)).

---

## 6. Competitive & Adjacent Landscape Summary

See the interactive filterable 32-system matrix in [`packages/barry-ts/demo/vision.html`](../packages/barry-ts/demo/vision.html) covering all 6 categories (`General Theory`, `Jazz/Barry`, `Live-Coding/DSL`, `DSP/Plugins`, `Notation/Pedagogy`, `DAW/Performance`), tracking what we have **Shipped / Adopted** across **Horizons 1–5 (`v1.0.0` GA)** (including `music21` `.rntxt`/Forte/figured bass, `partitura` `PS13s1`/`**kern`, `iReal Pro` `irealb://`, `Impro-Visor` `.ls`/PCFG/learner, `Weimar` MLU, `@tonaljs/voicing`, `Strudel` mini-DSL & `@barry-jazz/strudel`, `Glicol` 6-bus WASM AudioWorklet pattern, `nih-plug` CLAP/VST3 + 60 FPS `Editor` GUIs, `MTS-ESP` + MIDI 2.0 UMP + MPE, `Verovio` hybrid MusicXML/ABC/MEI engraving, GTTM/Schenkerian reduction, WebRTC Jam Room, and MCP + constrained ML sidecars) and what we **Beat**.
