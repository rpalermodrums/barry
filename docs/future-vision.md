# Future Vision: `amadeus` + `barry` Dual-Engine Architecture

> **Status: Horizon 1 (Waves 1 & 2) + Hardening Pass COMPLETE** — **102 Rust tests** (`64` `amadeus` + `38` `barry`; `-D warnings` clippy & rustdoc clean), **14 / 14 locked ADRs** ([`docs/decisions.md`](./decisions.md)), **10 interactive web studio pages** (`8` `barry` + `2` `amadeus`), **2 native `nih-plug` CLAP/VST3 MIDI-FX plugins**, a **30 KB zero-allocation Rust→WASM `AudioWorklet`**, and **up to 11.5× verified engine speedups**.  
> **Interactive Companion:** Open [`packages/barry-ts/demo/vision.html`](../packages/barry-ts/demo/vision.html) for the updated clickable Architecture Diagram, Horizon 1 + Hardening ledger, filterable Landscape Matrix, and Horizon 2–3 Roadmap.  
> **Docs Hub & ADRs:** [`docs/README.md`](./README.md) · [`docs/architecture.md`](./architecture.md) · [`docs/decisions.md`](./decisions.md) · [`docs/direction-and-open-questions.md`](./direction-and-open-questions.md) · [`docs/copyright-and-boundaries.md`](./copyright-and-boundaries.md) · [`packages/barry-ts/demo/questions.html`](../packages/barry-ts/demo/questions.html)

---

## 1. Executive Thesis: Why a Decoupled Dual-Engine Rust/WASM/Python/Native Stack Wins

The music-software ecosystem has been split for decades into disconnected islands:

1. **Academic & MIR Python toolkits** (`music21`, `partitura`) have deep musicological reach but suffer 200–500× runtime bottlenecks, zero browser/WASM execution, and no real-time musical audition.
2. **Web/JS theory libraries** (`tonal`, `teoria`) are easy to npm-install but rely on flat 12-TET heuristics, lack enharmonic algebra, have no dynamic-programming solvers (counterpoint, voice-leading, figured bass), and ship zero audio or score I/O.
3. **Jazz practice & accompaniment apps** (`iReal Pro`, `Band-in-a-Box`, `Impro-Visor`) either lock users into closed non-interactive backing tracks or live in aging Java desktop monoliths disconnected from modern browsers, DAWs, and Python research pipelines.
4. **Live-coding & DSP stacks** (`Strudel`, `Glicol`, `nih-plug`, `fundsp`) push real-time audio and pattern expressiveness forward, yet treat harmony as raw pitch-class lists or scale indices rather than a first-class algebraic domain.

**`amadeus` + `barry` bridges all four worlds from a single `#![forbid(unsafe_code)]` Rust single source of truth (SSOT):**

- **One Algebraic Foundation (`amadeus`)**: Built over the exact $SL_2(\mathbb{Z})$ `(fifths, octaves)` spelled pitch lattice and exact `Rational` metric time — paired with the new dedicated hierarchical **`amadeus-score`** DOM crate (ADR-001) and explicit `Dialect::Classical` / `Dialect::Jazz` Roman numeral parsing (ADR-004).
- **One Formalized Jazz & Barry Harris Superset (`barry`)**: Built cleanly *atop* `amadeus-core` and `amadeus-score` as the first complete, formally tested, executable realization of Barry Harris's 3 Diminished Parents ($D_0, D_1, D_2$), 4 Augmented Parents, 16-vertex $Q_4$ hypercube, Bipolar $\{-1, 0, +1\}^4$ lattice, 4 Scales of Chords, 1/2/3-note borrowing, and rhythmic-parity bebop rules — embracing the wider jazz vocabulary as **"Barry as Rosetta Lens"** (ADR-006).
- **Dual-Lens Synthesis**: Because both engines share one pitch/time/score substrate yet run orthogonal harmonic theories, they power **Dual-Lens Analysis** (`amadeus` functional/Neo-Riemannian Tonnetz vs. `barry` 6th-diminished/3-parent genesis) head-to-head on identical MIDI, MusicXML, `**kern`, `.rntxt`, `irealb://`, or `.ls` music.
- **Write Once, Perform Everywhere**: The exact same verified Rust crates now compile natively to **Rust CLI**, **Python (`PyO3` / `abi3-py311`)**, **WebAssembly + TypeScript (`wasm-bindgen`)**, a **30 KB zero-alloc C-ABI `AudioWorklet`**, and **native `nih-plug` CLAP + VST3 DAW plugins**.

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

## 4. Next Wave — Horizon 2: Real-World Studio, DAW & Ecosystem Release

With the core symbolic, engraving, AudioWorklet, and plugin foundations verified, Horizon 2 focuses on **putting `amadeus` and `barry` into daily musician, producer, and researcher workflows**:

1. **Lockstep Public Alpha Publishing & Native Plugin Releases (ADR-013 & ADR-007)**
   - Publish synchronized v0.2 alpha packages across **`crates.io`** (`amadeus-core`, `amadeus-score`, `amadeus-io`, `barry-core`), **PyPI** (`maturin` cross-platform `abi3` wheels for `amadeus-theory` / `barry-jazz`), and **npm** (`@amadeus-music/core`, `@barry-jazz/core`).
   - Ship signed, notarized **`.clap` and `.vst3` binary bundles** for `amadeus-plug` and `barry-plug`, adding compact native plugin GUIs (`nih_plug_egui` or `vizia`) with live 6th-dim / Tonnetz visualizers right inside Ableton Live, Logic (via AU wrapper), Reaper, and Bitwig.
2. **MTS-ESP Master Plugin & Ableton Link Beat Sync (ADR-008)**
   - Build an **ODDSound `MTS-ESP` Master** plugin/bridge broadcasting `amadeus`'s 5-Limit JI, Quarter-Comma Meantone, Werckmeister/Vallotti/Kirnberger Well-Temperaments, 19/31-EDO, and Scala `.scl`/`.kbm` tables live to any client synth across a DAW session — eliminating MPE pitch-bend/vibrato collisions.
   - Integrate **`ableton-link-rs`** into `barry-cli`/`amadeus-cli` + a tiny local WebSocket bridge so browser `radio.html` and `practice.html` sessions lock tightly to DAWs, iOS rigs, and bandmates on LAN Wi-Fi, alongside `rosc` OSC harmonic telemetry.
3. **Acoustic Mic Pitch-to-MIDI, Multi-Chorus Narrative Arcs & Daily Spaced-Repetition Trainer (ADR-011)**
   - **Acoustic Mic Input in `practice.html`**: Add low-latency Web Audio YIN/autocorrelation pitch-to-MIDI detection so **saxophonists, trumpeters, guitarists, and vocalists** can trade 4s with Barry using only a laptop mic — zero MIDI keyboard required.
   - **Multi-Chorus Narrative Arcs**: Upgrade the Jam Engine (`jam.rs` & `soloist.rs`) from independent single choruses to cohesive multi-chorus concert arrangements (**Intro → Head → Solo Build → Trading 4s → 5-Horn Supersax Shout Chorus → Tag Ending**).
   - **Spaced-Repetition Daily Barry Ear & Keyboard Trainer**: Guided interactive drills (6th-dim inversions, 1/2-note borrows, half-step parity sight-play, and ear-recognition of diminished parents & upper structures) with local mastery tracking.
4. **Deeper Musical Craft (`barry` & `amadeus`)**
   - **Ballad & Rubato Solo Piano Engine**: Expressive tempo elasticity, Lush Barry locked-hands / Bill Evans inner-voice rubato, and left-hand stride/arpeggio spreads.
   - **Full Melodic & Harmonic Minor 6th-Dim Symmetry**: Extend Melodic Minor 6th-Dim and Harmonic Minor / Major 6th-Dim families across comping, borrowing, and soloing.
   - **Interactive Guitar Fretboard Drop-2 / Drop-3 / Drop-2+4 Maps**: Live SVG neck explorer honoring Alan Kingstone's Barry Harris guitar methodology across all 4 string sets.
   - **3rd & 5th Species Florid Counterpoint + Polyphonic Voice Separation in `amadeus`**: Complete all five Fux species (`SpeciesKind::Third` 4:1 & `SpeciesKind::Fifth` florid), add Chew & Wu **`VoSA`** real polyphonic MIDI voice separation, Chew Spiral Array 3D tension curves, and `rayon` + zero-copy NumPy/Arrow batch corpus runners in `amadeus-py`.
5. **Empirical Dual-Lens Corpus Benchmark**
   - Execute `amadeus` vs. `barry` Dual-Lens + Weimar MLU analysis across **Bach Chorales (`**kern`)**, **Chopin Preludes**, and user-local **Weimar-style jazz transcriptions** to publish a reproducible, quantitative *"Theory of Theories"* parsimony benchmark.

---

## 5. What Comes Afterwards — Horizon 3 & Beyond (The Long Arc)

Looking past Horizon 2's studio release, the long arc scales `amadeus` + `barry` into a durable, open symbolic music substrate without ever compromising determinism or licensing cleanliness:

1. **MIDI 2.0 UMP & Optional Out-of-Core Neural Sidecars (ADR-008 & ADR-010)**
   - Add native **MIDI 2.0 Universal MIDI Packet (UMP)** 32-bit per-note pitch, timbre, and articulation output alongside MIDI 1.0, MPE, and MTS-ESP.
   - Support strictly **out-of-core optional neural sidecars** (`amadeus-ml` / `barry-ml` via compact local `Candle` or `ONNX` runtimes) for subtle swing micro-timing, ReaLJam-style concurrent turn-taking anticipation, or noisy audio-to-MIDI inference — while our deterministic pure-Rust core remains the zero-weight **hard symbolic verifier, constrained decoder, and musical explanation layer**.
2. **`amadeus-xenharmonic` Optional Crate (ADR-005)**
   - Incubate a dedicated optional crate for general **N-EDO pitch-class set theory**, **Moment of Symmetry (MOS)** scales, **Wilson lattices**, and **Regular Temperament** generators/commas — keeping `amadeus-core`'s 12-bit `u16` `PCSet` lean and nanosecond-fast while empowering xenharmonic research.
3. **Shared Open Symbolic Music Substrate (ADR-003 & ADR-014)**
   - Ship an official **`@strudel/core` npm integration package** bringing `barry` 6th-dim voice-leading and `amadeus` counterpoint straight into live-coding sets worldwide.
   - Package a **standalone iPad / desktop Companion app**, **Dual-Geometry Interactive Canvas** (Tonnetz × 4D $Q_4$ Diminished Hypercube), and **open educator curriculum kits** for university theory & jazz improv classrooms.
   - Maintain **clean optional bridges to external DAW and recording-evidence workflows** via standard MIDI/MPE, MusicXML 4.0, JSON, and PyO3 contracts — keeping `amadeus` and `barry` (`MIT OR Apache-2.0`) **strictly decoupled from `pocket`** with zero reverse dependencies.

---

## 6. Competitive & Adjacent Landscape Summary

See the interactive filterable 32-system matrix in [`packages/barry-ts/demo/vision.html`](../packages/barry-ts/demo/vision.html) covering all 6 categories (`General Theory`, `Jazz/Barry`, `Live-Coding/DSL`, `DSP/Plugins`, `Notation/Pedagogy`, `DAW/Performance`), tracking what we have **Shipped / Adopted** (including `music21` `.rntxt`/Forte/figured bass, `partitura` `PS13s1`/`**kern`, `iReal Pro` `irealb://`, `Impro-Visor` `.ls`/PCFG/learner, `Weimar` MLU, `@tonaljs/voicing`, `Strudel` mini-DSL & bridge, `Glicol` WASM AudioWorklet pattern, `nih-plug` CLAP/VST3, `Verovio` hybrid MusicXML engraving, and `MPE`), what we **Beat**, and what inspires **Horizons 2 & 3**.
