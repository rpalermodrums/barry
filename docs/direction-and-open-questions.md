# Direction & Open Questions (`amadeus` + `barry`)

> **Status: ✓ 14 / 14 DECISIONS LOCKED** — All strategic forks below have been decided and codified as **ADR-001 through ADR-014** in [`docs/decisions.md`](./decisions.md).  
> **Interactive Decision Workbench:** Open [`packages/barry-ts/demo/questions.html`](../packages/barry-ts/demo/questions.html) to review the 14 locked selections (pre-selected with **Q1 = Option C**, **Q2–Q14 = Option A**), revise any choice in the future, and click **"Copy Decision Summary (Markdown)"**.

Every Clear Win, Wave 1–2 ADR milestone, and Horizons 2–5 (`v1.0.0` GA) upgrade has been implemented (**175 Rust tests** across 20 crates: `amadeus` `105` across 13 crates + `barry` `70` across 7 crates, incl. 17 `proptest` fuzz campaigns; `-D warnings` clippy & rustdoc clean). The **14 Strategic Questions** below — all **DECIDED** and shipped — record the option-by-option trade-offs behind each ADR. See [`docs/architecture.md`](./architecture.md) and [`docs/future-vision.md`](./future-vision.md) for the `v1.0.0` GA system architecture.

---

## Topic Index & Locked Decisions

| Topic | Question | Status | Locked Decision | ADR |
|---|---|---|---|---|
| **Architecture** | [Q1](#q1-multi-voice-score-ir--flat-timeline-vs-hierarchical-scoretree-dom) | **DECIDED** | **Option C** — Dual-Layer Now (`Timeline` in `amadeus-core` + Separate `amadeus-score` Crate) | [ADR-001](./decisions.md#adr-001-q1-dual-layer-multi-voice-score-ir--flat-timeline--separate-amadeus-score-crate-now) |
| **Architecture** | [Q2](#q2-browser-audio--threading-architecture-beyond-js-audioworklet) | **DECIDED** | **Option A** — Minimal C-ABI Rust→WASM `AudioWorklet` (`MessagePort` + `Transferable` PCM) | [ADR-002](./decisions.md#adr-002-q2-minimal-c-abi-rustwasm-audioworklet-messageport--transferable-pcm) |
| **Architecture** | [Q3](#q3-live-coding-pattern-language-strategy) | **DECIDED** | **Option A** — Embedded Compact Mini-DSL in Rust + Official `@strudel/core` Bridge | [ADR-003](./decisions.md#adr-003-q3-embedded-compact-mini-dsl-in-rust--official-strudelcore-bridge) |
| **Theory** | [Q4](#q4-classical-vs-jazz-roman-numeral--chord-symbol-dialect-unification) | **DECIDED** | **Option A** — Explicit `Dialect::Classical` vs. `Dialect::Jazz` Parameter | [ADR-004](./decisions.md#adr-004-q4-explicit-dialectclassical-vs-dialectjazz-parameter) |
| **Theory** | [Q5](#q5-post-tonal--microtonal-generalization-depth) | **DECIDED** | **Option A** — Keep `PCSet` 12-TET Fast (`u16`) + Optional `amadeus-xenharmonic` Crate Later | [ADR-005](./decisions.md#adr-005-q5-keep-pcset-12-tet-fast-u16--optional-amadeus-xenharmonic-crate-later) |
| **Theory** | [Q6](#q6-pure-barry-harris-orthodoxy-vs-broad-modern-jazz-superset) | **DECIDED** | **Option A** — "Barry as Rosetta Lens" — Broad Modern Jazz Superset Inside `barry` | [ADR-006](./decisions.md#adr-006-q6-barry-as-rosetta-lens--broad-modern-jazz-superset-inside-barry) |
| **Audio/DAW** | [Q7](#q7-primary-daw-integration-target) | **DECIDED** | **Option A** — `nih-plug` Native CLAP + VST3 MIDI-FX Plugin (`amadeus-plug` / `barry-plug`) | [ADR-007](./decisions.md#adr-007-q7-nih-plug-native-clap--vst3-midi-fx-plugin-amadeus-plug--barry-plug) |
| **Audio/DAW** | [Q8](#q8-microtonal-output-standard-for-external-synths--daws) | **DECIDED** | **Option A** — Tiered Standard: MPE Now + `MTS-ESP` Master (H2) + MIDI 2.0 UMP (H3) | [ADR-008](./decisions.md#adr-008-q8-tiered-microtonal-output-standard-mpe--mts-esp--midi-20-ump) |
| **Audio/DAW** | [Q9](#q9-browser-instrument-realism--zero-asset-dsp-vs-sf2--10-ch-web-midi) | **DECIDED** | **Option A** — Zero-Asset Rust/WASM DSP Default + Opt-In Local `.sf2` & 10-Ch Web MIDI Pro Mode | [ADR-009](./decisions.md#adr-009-q9-zero-asset-rustwasm-dsp-default--opt-in-local-sf2--10-ch-web-midi-pro-mode) |
| **AI/ML** | [Q10](#q10-pure-symbolic-determinism-vs-learned-statistical-tables-vs-optional-neural-sidecars) | **DECIDED** | **Option A** — Deterministic Symbolic Core + Tiny Corpus Tables (<50 KB) + Optional Neural Sidecar | [ADR-010](./decisions.md#adr-010-q10-deterministic-symbolic-core--tiny-corpus-tables-50-kb--optional-out-of-core-neural-sidecar) |
| **Product/UX** | [Q11](#q11-primary-product-identity-of-barry) | **DECIDED** | **Option A** — Practice & Jam Companion ("iReal Pro with a Brain") | [ADR-011](./decisions.md#adr-011-q11-practice--jam-companion-ireal-pro-with-a-brain) |
| **Product/UX** | [Q12](#q12-browser-music-notation--engraving-stack) | **DECIDED** | **Option A** — Hybrid: `VexFlow` for Inline Widgets + Lazy `Verovio WASM` for Full Scores | [ADR-012](./decisions.md#adr-012-q12-hybrid-browser-notation-stack-vexflow-inline--lazy-verovio-wasm-full-scores) |
| **Packaging/OSS** | [Q13](#q13-public-ecosystem-positioning--lead-developer-persona) | **DECIDED** | **Option A** — Unified Tri-Target Flagship (`crates.io` + PyPI + npm in Lockstep) | [ADR-013](./decisions.md#adr-013-q13-unified-tri-target-flagship-cratesio--pypi--npm-in-lockstep) |
| **Packaging/OSS** | [Q14](#q14-jazz-dataset-copyright-boundaries--clean-decoupling-from-pocket) | **DECIDED** | **Option A** — Clean-Room MIT/Apache Core + BYO Importers + CC0 Contrafacts + Decoupling from `pocket` | [ADR-014](./decisions.md#adr-014-q14-clean-room-mitapache-core--user-byo-importers--cc0-contrafacts--strict-decoupling-from-pocket) |

---

## Architecture

### Q1. Multi-Voice Score IR — Flat `Timeline` vs. Hierarchical `ScoreTree` DOM
> **Status:** `DECIDED` — **Option C** (codified in [`ADR-001`](./decisions.md))
**Context:** `amadeus-core` currently uses a flat `Timeline<T>` (blazing fast, `symusic`-style, ideal for MIDI/audio/WASM), whereas `music21`, `Abjad`, and `MEI` use hierarchical `Score → Part → Measure → Voice` trees required for exact ties, repeats, beaming, slurs, multi-staff notation, and lossless MusicXML/`**kern` round-trips.

- **Option A (Recommended):** **Flat `Timeline` + Side-Table Metadata** (`MeasureMap`, `TempoMap`, `KeyMap`, `VoiceId`) — `partitura`/`symusic` architecture.
  - *Pros:* Preserves zero-overhead MIR/WASM speed, simple serialization, non-breaking on all 39 existing tests.
  - *Cons:* Lossy for visual engraving details (beam breaks, stem directions, exact repeat brackets).
- **Option B:** **Full Hierarchical `Score` DOM in `amadeus-io`** projecting down to `Timeline` for analysis/audio.
  - *Pros:* Lossless MusicXML / `**kern` / MEI round-trips and publication-grade score editing.
  - *Cons:* Heavy complexity, dual maintenance burden, slower corpus loading.
- **Option C:** **Dual-Layer (`Timeline` in `amadeus-core` + optional `amadeus-score` crate later)**.
  - *Pros:* Keeps core tiny today while reserving a clean upgrade path if notation editing becomes a priority.
  - *Cons:* Defers lossless round-trips until Horizon 2/3.
- **Recommendation:** **Option A** now, evolving cleanly to **Option C** only if lossless notation editing becomes a first-class goal.
- **Impact:** `amadeus` (`amadeus-core`, `amadeus-io`, `amadeus-py`) primary; `barry` inherits cleanly with zero changes.

---

### Q2. Browser Audio & Threading Architecture Beyond JS `AudioWorklet`
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-002`](./decisions.md))
**Context:** Today `barry` mixes a Web Worker (`jam-worker.js`) with a standalone JS `rhodes-worklet.js`, duplicating Rust DSP logic from `amadeus-audio`. Compiling Rust audio to WASM raises the `SharedArrayBuffer` (`COOP`/`COEP`) deployment trade-off.

- **Option A (Recommended):** **Minimal C-ABI Rust→WASM `AudioWorklet` (`MessagePort` + `Transferable` PCM)**.
  - *Pros:* Single Rust DSP SSOT (`amadeus-audio`), zero JS GC pauses, deploys cleanly on default GitHub Pages / static hosts **without** `COOP`/`COEP` headers.
  - *Cons:* ~1–3 ms message-passing latency (imperceptible for live MIDI/jamming, slightly above lockless native).
- **Option B:** **Lockless `SharedArrayBuffer` Ring Buffer (`rtrb` / `Atomics`)** (Glicol-style).
  - *Pros:* Sub-millisecond Worker→AudioWorklet streaming.
  - *Cons:* Requires strict `COOP: same-origin` + `COEP: require-corp` HTTP headers, breaking standard GitHub Pages and un-CORP'd SoundFont/CDN assets; `memory.grow()` hazards.
- **Option C:** **Keep JS `AudioWorklet` + Add `WebAudioFont` / SF2 Streaming**.
  - *Pros:* Fast iteration and sampled acoustic timbres.
  - *Cons:* Large asset downloads; drifts further from the Rust `amadeus-audio` SSOT.
- **Recommendation:** **Option A**, with progressive feature detection for `SharedArrayBuffer` only if a self-hosted studio app ever demands sub-ms synthesis streaming.
- **Impact:** Shared `amadeus-audio` crate powers both `amadeus` (`lab.html`) and `barry` (`radio.html`, `practice.html`).

---

### Q3. Live-Coding Pattern Language Strategy
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-003`](./decisions.md))
**Context:** `barry-core` just shipped `eval_movement_pattern` (a zero-dep Strudel/Alda-inspired mini-DSL for Barry voice movements). How far should we push pattern live-coding?

- **Option A (Recommended):** **Embedded Compact Mini-DSL in Rust + Official `@strudel/core` Bridge**.
  - *Pros:* Keeps Rust core lean (~200–400 LOC) for CLI/Python/WASM while tapping directly into Strudel's thriving browser live-coding community (`barry` 6th-dim & `amadeus` voice-leading right inside Strudel REPL).
  - *Cons:* Two syntax surfaces to document and keep idiomatic.
- **Option B:** **Build a Standalone Glicol/Strudel-Class Live-Coding REPL & `TimeSpan -> [Hap]` Runtime**.
  - *Pros:* Complete vertical control over theory-native live-coding UX.
  - *Cons:* Massive scope creep competing head-on with entrenched Strudel/Tidal ecosystems.
- **Option C:** **No DSL Growth — Pure Rust / Python / TS Builder APIs Only**.
  - *Pros:* Minimal API surface and parser maintenance.
  - *Cons:* Misses viral live-coding adoption and terse CLI/improvisation ergonomics.
- **Recommendation:** **Option A** — maximum community leverage with minimal core complexity.
- **Impact:** `barry` gains viral live-coding/jam exposure; `amadeus` supplies rational `Timeline` & voice-leading combinators.

---

## Theory

### Q4. Classical vs. Jazz Roman Numeral & Chord-Symbol Dialect Unification
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-004`](./decisions.md))
**Context:** Classical RomanText (`I6` = first-inversion triad, `ii65` = first-inversion 7th) collides directly with jazz Roman numerals (`I6` = major 6th chord, `bII7` = tritone sub). `@amadeus-eng` preserved backward compatibility by keeping `FromStr` jazz-friendly and adding `RomanNumeral::parse_classical`.

- **Option A (Recommended):** **Explicit `Dialect::Classical` vs. `Dialect::Jazz` Parameter** across parsers and formatters.
  - *Pros:* Zero ambiguity, self-documenting API, makes Dual-Lens (`amadeus` classical vs. `barry` jazz) comparisons crystal clear.
  - *Cons:* Minor ergonomics step for callers choosing a dialect (mitigated by sensible module defaults).
- **Option B:** **Unified Heuristic Parser** (treat `64/65/43/42` as classical inversions; make `6` configurable via a global/default mode).
  - *Pros:* Shorter call sites for mixed casual inputs.
  - *Cons:* Silent ambiguity on `I6` / `vi6` depending on hidden defaults.
- **Option C:** **Strict Ownership Split (`amadeus` = Classical Only, `barry` = Jazz Only)**.
  - *Pros:* Clean domain separation.
  - *Cons:* Breaks standalone jazz/pop users of `amadeus-core` who don't need Barry Harris.
- **Recommendation:** **Option A** — explicit `Dialect` enum with ergonomic convenience constructors (`parse_classical`, `parse_jazz`).
- **Impact:** `amadeus-core::harmony` & `amadeus-io::romantext` primary; strengthens `barry::dual_lens` reporting.

---

### Q5. Post-Tonal & Microtonal Generalization Depth
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-005`](./decisions.md))
**Context:** `amadeus-core::pcset` now has all 224 12-TET Forte set classes and 12-tone serialism packed into a blazing-fast `u16` bitmask, while `tuning.rs` already supports 19-EDO, 31-EDO, Well-Temperaments, and Scala `.scl`/`.kbm`.

- **Option A (Recommended):** **Keep `PCSet` 12-TET Fast (`u16`) + Spin Out `amadeus-xenharmonic` Crate Later** for MOS (Moment of Symmetry) scales, Wilson lattices, and N-EDO set-class theory.
  - *Pros:* Keeps `amadeus-core` lean, tiny in WASM, and nanosecond-fast for 99% of tonal/post-tonal workloads while leaving a clean home for deep xenharmonic research.
  - *Cons:* N-EDO set theory isn't built into `amadeus-core` out of the box.
- **Option B:** **Generalize `PCSet<const N: usize>` / `u64` Bitmask Inside `amadeus-core`**.
  - *Pros:* Unified N-EDO pitch-class set algebra across 12/19/24/31-EDO.
  - *Cons:* Complicates WASM/PyO3 FFI signatures (const generics don't cross FFI cleanly) and bloats core tables.
- **Option C:** **Freeze Microtonality at Tuning + MPE Export Only** (no N-EDO set-class theory).
  - *Pros:* Tight focus on 12-tone Western & Jazz repertoire.
  - *Cons:* Leaves xenharmonic/microtonal composers wanting structural scale tools.
- **Recommendation:** **Option A** — keep `amadeus-core` ultra-fast on `u16`, incubate N-EDO/MOS in a separate optional crate in Horizon 3.
- **Impact:** `amadeus-core` & `amadeus-wasm`/`amadeus-py` FFI ergonomics; zero impact on `barry` (12-TET chromatic genesis).

---

### Q6. Pure Barry Harris Orthodoxy vs. Broad Modern Jazz Superset
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-006`](./decisions.md))
**Context:** `barry` now includes Bill Evans Rootless A/B voicings, So-What quartals, Woody Shaw `GO HARD` post-bop, Weimar corpus fingerprinting, and Impro-Visor PCFGs alongside pure Barry Harris 6th-diminished theory.

- **Option A (Recommended):** **"Barry as Rosetta Lens" — Broad Jazz Superset Inside `barry`**.
  - *Pros:* Every modern jazz device (Evans, Monk, Coltrane, Supersax, Weimar, Impro-Visor) lives in one cohesive jazz engine and is *always* cross-annotated back to Barry's 6th-dim / diminished-parent geometry (and contrasted via Dual-Lens with `amadeus`).
  - *Cons:* `barry-core` grows broader than a strict workshop textbook.
- **Option B:** **Strict Barry Harris Orthodoxy Only** (move Rootless/So-What/PCFG/Weimar into `amadeus` or a third crate).
  - *Pros:* Purist mathematical fidelity to Barry Harris's teachings.
  - *Cons:* Fragments the jazz developer/player experience across multiple repos and dilutes `amadeus`'s general-theory focus.
- **Option C:** **Split Workspace Into `barry-theory` (Pure Math) + `barry-studio` (Jam / Ensemble / Practice / Voicings)**.
  - *Pros:* Clean dependency boundary for minimal library consumers vs. full studio apps.
  - *Cons:* Extra crate plumbing now (worth revisiting only if `barry-core` grows past ~25k LOC).
- **Recommendation:** **Option A** now, keeping Option C as a clean internal workspace split if `barry-core` crosses ~25k LOC.
- **Impact:** Governs `barry` crate boundaries and public messaging; keeps `amadeus` strictly general-purpose.

---

## Audio/DAW

### Q7. Primary DAW Integration Target
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-007`](./decisions.md))
**Context:** Musicians and producers want `amadeus` voice-leading/counterpoint and `barry` 6th-dim comping/soloing directly inside their DAWs.

- **Option A (Recommended):** **`nih-plug` CLAP + VST3 Native MIDI-FX Plugin** (`amadeus-plug` / `barry-plug`).
  - *Pros:* Cross-DAW (Reaper, Bitwig, Ableton Live, FL Studio; AU wrapper for Logic), 100% Rust SSOT, native per-note polyphonic expression via CLAP.
  - *Cons:* Requires GUI toolkit choice (`egui`/`vizia`/webview) and macOS code-signing/notarization for public distribution.
- **Option B:** **Ableton Live 12 Max for Live Clip MIDI Tools (`.amxd` via Node for Max + Existing WASM)**.
  - *Pros:* Fastest time-to-magic — reuses `@amadeus/ts` and `@barry/ts` WASM directly inside Live 12's Clip View Generate/Transform tabs with zero new plugin DSP boilerplate.
  - *Cons:* Locked exclusively to Ableton Live 12 Suite.
- **Option C:** **Headless CLI Daemon (Virtual MIDI + OSC + Ableton Link)**.
  - *Pros:* Zero plugin signing or DAW host quirks; works with hardware synths and browser demos simultaneously.
  - *Cons:* Requires users to configure IAC Driver / loopMIDI virtual buses manually.
- **Recommendation:** **Option A** as the flagship cross-DAW Horizon 2 target, with **Option B** as a rapid high-leverage sidecar if Ableton Live 12 is your daily studio environment.
- **Impact:** Unlocks real studio production for both `barry` (live comping/Supersax/soloist) and `amadeus` (voicing/counterpoint/microtuning).

---

### Q8. Microtonal Output Standard for External Synths & DAWs
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-008`](./decisions.md))
**Context:** `amadeus-io` just shipped `encode_mpe_midi_bytes` (`±0.35c` verified on 5-limit JI and 31-EDO). How should we handle live microtonal playback into external DAW synths?

- **Option A (Recommended — Tiered):** **MPE MIDI Now + `MTS-ESP` Master Plugin (Horizon 2) + MIDI 2.0 UMP (Horizon 3)**.
  - *Pros:* Universal compatibility today via MPE, vibrato-safe DAW-wide microtuning in Horizon 2 via ODDSound `MTS-ESP`, future-proof 32-bit pitch in Horizon 3 via UMP.
  - *Cons:* Three output wire formats to maintain regression tests for.
- **Option B:** **MPE + Scala `.scl`/`.kbm` Export Only**.
  - *Pros:* Pure file/MIDI portability with zero native master-plugin overhead.
  - *Cons:* MPE pitch-bend collides with expressive vibrato/glides and caps polyphony at 15 member channels.
- **Option C:** **Internal Audio Rendering Only (`amadeus-audio` WAV / AudioWorklet)**.
  - *Pros:* Exact Hz synthesis with zero MIDI wire compromises.
  - *Cons:* Isolates `amadeus` from users' favorite DAW synths and samplers.
- **Recommendation:** **Option A** — pragmatic staged adoption that meets musicians where their synths already are.
- **Impact:** Primarily `amadeus-io` & `amadeus-core::tuning`; enables microtonal jazz/barbershop extensions in `barry` later.

---

### Q9. Browser Instrument Realism — Zero-Asset DSP vs. SF2 & 10-Ch Web MIDI Pro Mode
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-009`](./decisions.md))
**Context:** `barry`'s web demos sound immediately responsive with zero asset downloads, and now support 5-Horn Supersax block soli alongside bass, piano, and drums.

- **Option A (Recommended):** **Zero-Asset Rust/WASM DSP Default + Opt-In User `.sf2` (`rustysynth` in WASM) & 10-Ch Web MIDI Pro Mode**.
  - *Pros:* Instant 0 MB first-play experience for newcomers, while serious players can drop any local SoundFont2 file or route all 10 channels (5-Horn Supersax + rhythm section) directly into Logic/Ableton VSTs.
  - *Cons:* Slightly larger WASM bundle if `rustysynth` is enabled by default (mitigated via lazy-loaded secondary WASM module).
- **Option B:** **Zero-Asset DSP Only (Invest Heavily in Physical/FM Modeling)**.
  - *Pros:* Ultra-lightweight, zero user setup, cohesive retro-studio sound.
  - *Cons:* Acoustic upright bass, brushed drums, and 5-sax brass/reed blends are hard to match against real sampled VSTs.
- **Option C:** **Bundle Hosted Sample Packs / WebAudioFont by Default**.
  - *Pros:* Immediate sampled realism out of the box.
  - *Cons:* Slow initial loads, CDN/CORS fragility, sample licensing burdens.
- **Recommendation:** **Option A** — zero friction to start, studio-grade realism on demand.
- **Impact:** `amadeus-audio` / `amadeus-wasm` & `barry` (`radio.html`, `practice.html`).

---

## AI/ML

### Q10. Pure Symbolic Determinism vs. Learned Statistical Tables vs. Optional Neural Sidecars
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-010`](./decisions.md))
**Context:** Both `amadeus` (noisy polyphonic chord recognition, voice separation, pitch spelling) and `barry` (expressive swing micro-timing, ReaLJam-style concurrent anticipation, macro-phrasing) sit at the frontier between exact symbolic rules and learned models.

- **Option A (Recommended):** **100% Deterministic Symbolic Core + Tiny Baked Corpus Tables (<50 KB) + Optional Out-of-Core Neural Sidecar (`amadeus-ml` / `barry-ml` via ONNX/Candle)**.
  - *Pros:* Keeps core Rust & WASM tiny, zero-weight, instant, reproducible, and 100% explainable; allows corpus-calibrated HMM/PCFG tables inside core while letting optional neural models handle noisy MIR or ReaLJam phrasing under hard symbolic guardrails.
  - *Cons:* Requires disciplined boundary enforcement so neural dependencies never leak into core crates.
- **Option B:** **Pure Symbolic & Learned PCFG Only (Zero Neural Models Ever)**.
  - *Pros:* Maximum simplicity, transparency, and tiny footprint across all targets.
  - *Cons:* Caps performance on messy performed-MIDI transcription/chord detection and concurrent human-AI groove adaptation.
- **Option C:** **Neural-First Co-Improviser / MIR Core** (compact Jazz Transformer / ONNX default).
  - *Pros:* State-of-the-art phrasing nuance on large corpora.
  - *Cons:* Multi-MB model downloads, black-box harmonic errors, browser latency, and training-data copyright scrutiny.
- **Recommendation:** **Option A** — symbolic determinism as the non-negotiable invariant core, with learned priors and opt-in neural sidecars layered cleanly outside.
- **Impact:** Foundational architectural boundary for both `amadeus` and `barry`.

---

## Product/UX

### Q11. Primary Product Identity of `barry`
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-011`](./decisions.md))
**Context:** `barry` already excels at three different workflows: interactive practice/jamming (`radio.html`, `practice.html`), arranging/MIDI export (5-Horn Supersax, solo piano, 6-ch Web MIDI), and theoretical exploration (`rosetta.html`, `dual-lens.html`). Which persona should lead the homepage, onboarding, and roadmap?

- **Option A (Recommended):** **Practice & Jam Companion ("iReal Pro with a Brain")**.
  - *Pros:* Strongest daily habit loop and broadest musician pull — paste any `irealb://` link, trade 4s over Web MIDI, inspect live Barry X-Ray & Weimar fingerprints, and drill Drop-2/Drop-3 routines.
  - *Cons:* Arranger DAW plugins and academic notebook workflows become secondary onboarding tabs.
- **Option B:** **DAW / Arranger Co-Pilot (VST3/CLAP + Multi-Channel MIDI + MusicXML Export)**.
  - *Pros:* High value for working composers, horn arrangers, and producers.
  - *Cons:* Higher installation friction (DAW plugin signing/setup) vs. instant browser play.
- **Option C:** **Interactive Theory & Corpus Research Platform (`rosetta.html`, `dual-lens.html`, Python/Jupyter)**.
  - *Pros:* Deeply differentiated intellectual moat; appeals strongly to educators and musicologists.
  - *Cons:* Smaller daily active audience than practicing jazz musicians.
- **Recommendation:** **Option A** for user-facing web onboarding, backed by **Option B**'s clean MIDI/MusicXML/DAW exports and **Option C**'s Rust/Python library APIs.
- **Impact:** Drives `barry` demo navigation hierarchy, Horizon 2 prioritization, and documentation tone.

---

### Q12. Browser Music Notation & Engraving Stack
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-012`](./decisions.md))
**Context:** Neither `amadeus` nor `barry` web studios currently render live standard staff notation alongside their Tonnetz, piano-roll, and chord-block views.

- **Option A (Recommended — Hybrid):** **`VexFlow` for Compact Inline Widgets + Lazy-Loaded `Verovio WASM` for Full Scores**.
  - *Pros:* Instant, lightweight `VexFlow` rendering for single voicings, figured-bass cards, and guitar tab; LilyPond-grade `Verovio` engraving fed directly by `amadeus-io::encode_musicxml` with SVG note IDs for exact live playback cursors.
  - *Cons:* Two rendering wrappers to maintain; `Verovio` WASM (~3–5 MB) must be lazy-loaded on demand.
- **Option B:** **`OpenSheetMusicDisplay (OSMD)` Everywhere**.
  - *Pros:* Single MusicXML-to-VexFlow dependency with built-in cursor and transposition.
  - *Cons:* Weaker layout on dense polyphony/counterpoint than `Verovio`; heavier than raw `VexFlow` for tiny chord flashcards.
- **Option C:** **Custom Minimal SVG Staff + `ABCjs`**.
  - *Pros:* Tiny bundle and zero extra WASM.
  - *Cons:* Reinvents complex engraving rules (collision avoidance, multi-voice beaming, double sharps/flats) that break on real scores.
- **Recommendation:** **Option A** — best visual quality per kilobyte across both quick drills and full printable scores.
- **Impact:** Shared web-UI layer for `amadeus` (`lab.html`) and `barry` (`radio.html`, `practice.html`, `dual-lens.html`).

---

## Packaging/OSS

### Q13. Public Ecosystem Positioning & Lead Developer Persona
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-013`](./decisions.md))
**Context:** `symusic` owns fast Python MIDI, `music21` owns academic Python, and `tonal` owns npm TS/JS. `amadeus` + `barry` compile cleanly to Rust, Python, and TS/WASM, but launch docs and registries benefit from a clear flagship story.

- **Option A (Recommended):** **Unified Tri-Target Flagship ("`symusic`-Fast, `music21`-Deep, `tonal`-Easy — Rust Core + PyPI + npm")**.
  - *Pros:* Showcases the genuine architectural superpower (identical verified results across Rust `crates.io`, Python `amadeus-music`/`barry-harmony`, and npm `@rpalermodrums/amadeus`, `@rpalermodrums/barry`, & `@barry-jazz/strudel`) with thin idiomatic wrappers (`amadeus-py` Rayon batch helpers, `amadeus-ts`/`barry-ts` ergonomic helpers).
  - *Cons:* Requires disciplined release automation across three package registries simultaneously.
- **Option B:** **Lead with TypeScript/WASM + Interactive Web Studios** (replacing `tonal` with zero-asset audio + deep theory), keeping Python secondary.
  - *Pros:* Immediate zero-install viral demos on the web.
  - *Cons:* Under-serves the Python MIR and musicology research community.
- **Option C:** **Lead with Python MIR / Corpus Research** (NumPy/Pandas/Polars interop competing directly with `music21`/`partitura`).
  - *Pros:* Direct pipeline into academic benchmarks and AI/MIR labs.
  - *Cons:* Under-leverages our interactive Web Audio / Web MIDI browser studios.
- **Recommendation:** **Option A**, backed by automated GitHub Actions release pipelines (`cargo-dist` / `maturin` / `wasm-pack`) so all three targets ship in lockstep.
- **Impact:** Public naming, README onboarding, and CI/CD release infrastructure for both `amadeus` and `barry`.

---

### Q14. Jazz Dataset Copyright Boundaries & Clean Decoupling from `pocket`
> **Status:** `DECIDED` — **Option A** (codified in [`ADR-014`](./decisions.md))
**Context:** Two related licensing & boundary choices govern long-term open-source cleanliness:
1. **Jazz Charts & Corpora:** Chord progressions alone are generally uncopyrightable in the US, whereas standard melodies, lyrics, and proprietary iReal forum packs carry copyright/ToS restrictions; the Weimar Jazz Database (`WJazzD`) is CC BY-NC-SA (non-commercial research).
2. **Workspace Boundary with `pocket`:** An adjacent project in this workspace (`pocket`) handles Ableton Live set analysis, recording-identity evidence, and audio workflows under its own scope and license.

- **Option A (Recommended):** **Clean-Room MIT/Apache-2.0 Core + User BYO Runtime Importers + Community CC0 Contrafacts + Strict Contract Decoupling from `pocket`**.
  - *Pros:* `amadeus` and `barry` remain 100% legally clean (`MIT OR Apache-2.0`) shipping only generic harmonic forms / public-domain templates + original CC0 Barry Harris contrafacts, while players paste their own `irealb://`/`.ls` charts and researchers point an optional CLI/Python adapter at a user-downloaded local `wjazzd.db`. External workflow tools (including `pocket`) may optionally consume `amadeus`/`barry` via standard MIDI/MPE, MusicXML, JSON, or PyO3 APIs with **zero reverse dependency**.
  - *Cons:* Users must bring their own copyrighted fake-book charts or download `wjazzd.db` locally.
- **Option B:** **Bundle Curated Third-Party Chart/Solo Packs Inside Repo**.
  - *Pros:* Richer out-of-the-box corpus without user downloads.
  - *Cons:* Severe copyright/license contamination risk (breaks MIT/Apache-2.0 cleanliness).
- **Option C:** **Shared Cross-Repo Monorepo / Interchange Spec Coupling `amadeus`, `barry`, and `pocket`**.
  - *Pros:* Tightly integrated end-to-end Ableton + theory pipeline.
  - *Cons:* Cross-license governance friction and scope bleed away from general-purpose symbolic libraries.
- **Recommendation:** **Option A** — preserves crystal-clear `MIT OR Apache-2.0` licensing, clean-room legality, and zero architectural coupling.
- **Impact:** Protects long-term open-source adoption, academic citations, and commercial DAW plugin viability for both `amadeus` and `barry`.
