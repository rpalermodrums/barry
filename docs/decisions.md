# Architecture Decision Records (`amadeus` + `barry`)

> **Status:** **14 / 14 Strategic Decisions Locked** by the maintainer.  
> **Companion Docs:** [`docs/README.md`](./README.md) · [`docs/architecture.md`](./architecture.md) · [`docs/future-vision.md`](./future-vision.md) · [`docs/direction-and-open-questions.md`](./direction-and-open-questions.md) · Interactive Workbench: [`packages/barry-ts/demo/questions.html`](../packages/barry-ts/demo/questions.html)

## Summary Table

| ADR | Question | Topic | Locked Choice | Scope |
|---|---|---|---|---|
| **ADR-001** | Q1 | Architecture | **Option C** — Dual-Layer Now (Flat `Timeline` in `amadeus-core` + Separate `amadeus-score` Crate) ★ | `amadeus` |
| **ADR-002** | Q2 | Architecture | **Option A** — Minimal C-ABI Rust→WASM `AudioWorklet` (`MessagePort` + `Transferable` PCM) | `amadeus` + `barry` |
| **ADR-003** | Q3 | Architecture | **Option A** — Embedded Compact Mini-DSL in Rust + Official `@strudel/core` Bridge | `amadeus` + `barry` |
| **ADR-004** | Q4 | Theory | **Option A** — Explicit `Dialect::Classical` vs. `Dialect::Jazz` Parameter on Parsers & Formatters | `amadeus` + `barry` |
| **ADR-005** | Q5 | Theory | **Option A** — Keep `PCSet` 12-TET Fast (`u16`) + Optional `amadeus-xenharmonic` Crate Later | `amadeus` |
| **ADR-006** | Q6 | Theory | **Option A** — "Barry as Rosetta Lens" — Broad Modern Jazz Superset Inside `barry` | `barry` |
| **ADR-007** | Q7 | Audio/DAW | **Option A** — `nih-plug` Native CLAP + VST3 MIDI-FX Plugin (`amadeus-plug` / `barry-plug`) | `amadeus` + `barry` |
| **ADR-008** | Q8 | Audio/DAW | **Option A** — Tiered Standard: MPE Now + `MTS-ESP` Master Plugin (H2) + MIDI 2.0 UMP (H3) | `amadeus` |
| **ADR-009** | Q9 | Audio/DAW | **Option A** — Zero-Asset Rust/WASM DSP Default + Opt-In Local `.sf2` & 10-Ch Web MIDI Pro Mode | `amadeus` + `barry` |
| **ADR-010** | Q10 | AI/ML | **Option A** — Deterministic Symbolic Core + Tiny Corpus Tables (<50 KB) + Optional Out-of-Core Neural Sidecar | `amadeus` + `barry` |
| **ADR-011** | Q11 | Product/UX | **Option A** — Practice & Jam Companion ("iReal Pro with a Brain") | `barry` |
| **ADR-012** | Q12 | Product/UX | **Option A** — Hybrid: `VexFlow` for Inline Widgets + Lazy `Verovio WASM` for Full Scores | `amadeus` + `barry` |
| **ADR-013** | Q13 | Packaging/OSS | **Option A** — Unified Tri-Target Flagship (`crates.io` + PyPI + npm in Lockstep) | `amadeus` + `barry` |
| **ADR-014** | Q14 | Packaging/OSS | **Option A** — Clean-Room MIT/Apache Core + User BYO Importers + CC0 Contrafacts + Strict Decoupling from `pocket` | `amadeus` + `barry` |

---

## Detailed ADRs

### ADR-001 (Q1): Dual-Layer Multi-Voice Score IR — Flat `Timeline` + Separate `amadeus-score` Crate Now
- **Status:** Locked — **Option C** *(Maintainer intentional divergence from initial Option A draft to establish lossless hierarchical score modeling upfront)*
- **Decision:** Keep flat `Timeline<T>` as the blazing-fast zero-overhead representation inside `amadeus-core` (for MIDI, audio, MIR, and WASM analysis), AND introduce a dedicated **`amadeus-score` crate now** modeling hierarchical `Score → Part → Measure → Voice` DOM trees (ties, repeats, beaming, slurs, multi-staff notation) with clean projection down to `Timeline<NoteEvent>`.
- **Consequences:** `amadeus-core` stays tiny and zero-overhead while MusicXML / `**kern` / MEI round-trips and browser Verovio engraving gain a first-class lossless score model from Wave 1 onward.

### ADR-002 (Q2): Minimal C-ABI Rust→WASM `AudioWorklet` (`MessagePort` + `Transferable` PCM)
- **Status:** Locked — **Option A**
- **Decision:** Compile `amadeus-audio` DSP into a lean C-ABI Rust→WASM `AudioWorklet` communicating over `MessagePort` + `Transferable` buffers, avoiding mandatory `COOP`/`COEP` headers required by `SharedArrayBuffer`.
- **Consequences:** Eliminates JS/Rust synth duplication (`rhodes-worklet.js`), removes audio-thread GC pauses, and remains 100% deployable on standard GitHub Pages and static hosts.

### ADR-003 (Q3): Embedded Compact Mini-DSL in Rust + Official `@strudel/core` Bridge
- **Status:** Locked — **Option A**
- **Decision:** Keep the compact zero-dep movement/pattern mini-DSL (`eval_movement_pattern`) inside Rust for CLI/Python/WASM AND ship an official TypeScript `@strudel/core` mini-notation bridge (`strudel-bridge.ts`) so musicians can drive Barry 6th-dim voicings, scales, and progressions directly inside Strudel.
- **Consequences:** High community leverage without building a redundant standalone live-coding IDE.

### ADR-004 (Q4): Explicit `Dialect::Classical` vs. `Dialect::Jazz` Parameter
- **Status:** Locked — **Option A**
- **Decision:** Introduce an explicit `Dialect::{Classical, Jazz}` parameter on Roman numeral & chord parsers/formatters (`parse_roman_with_dialect`, etc.), resolving token collisions like `I6` (classical 1st-inversion triad vs. jazz major 6th) with zero hidden defaults.
- **Consequences:** Self-documenting API across `amadeus-core::harmony`, `amadeus-io::romantext`, and `barry::dual_lens`.

### ADR-005 (Q5): Keep `PCSet` 12-TET Fast (`u16`) + Optional `amadeus-xenharmonic` Crate Later
- **Status:** Locked — **Option A** *(Shipped in `v1.0.0` via `crates/amadeus-xenharmonic`)*
- **Decision:** Keep `amadeus-core::pcset::PCSet` backed by a 12-bit `u16` bitmask (all 224 Forte classes, 23 Z-pairs, `ToneRow` serialism) and keep microtonal pitch frequencies in `tuning.rs`; deliver N-EDO set-class theory (`u128` `EdoSet` for `5..=128`-EDO), Erv Wilson MOS scales, Wilson CPS lattices, and Regular Temperaments in the optional `amadeus-xenharmonic` crate.
- **Consequences:** Zero WASM/PyO3 FFI bloat while preserving a clean expansion path for xenharmonic research.

### ADR-006 (Q6): "Barry as Rosetta Lens" — Broad Modern Jazz Superset Inside `barry`
- **Status:** Locked — **Option A**
- **Decision:** Keep `barry` as the unified modern jazz superset (Evans Rootless A/B, Monk, Coltrane, Woody Shaw `GO HARD`, 5-Horn Supersax, Weimar MLU, Impro-Visor PCFG) while always annotating how each device maps back to Barry Harris's 6th-diminished & 3-diminished-parent framework.
- **Consequences:** Cohesive jazz library and studio experience without fragmenting `amadeus`'s general-theory scope.

### ADR-007 (Q7): `nih-plug` Native CLAP + VST3 MIDI-FX Plugin (`amadeus-plug` / `barry-plug`)
- **Status:** Locked — **Option A**
- **Decision:** Target native cross-DAW **CLAP + VST3** MIDI-FX plugins built in Rust with `nih-plug` as the primary Horizon 2 DAW integration vehicle.
- **Consequences:** One Rust SSOT runs natively inside Reaper, Bitwig, Ableton Live, FL Studio, and Logic (via AU wrapper) with full CLAP per-note expression.

### ADR-008 (Q8): Tiered Microtonal Output Standard (MPE → `MTS-ESP` → MIDI 2.0 UMP)
- **Status:** Locked — **Option A** *(All 3 tiers shipped in `v1.0.0`: MPE `.mid`, 408-byte MTS `.syx` + `dlopen` `MTS-ESP` Master IPC in `amadeus-plug`, and Native MIDI 2.0 UMP `.midi2`)*
- **Decision:** Deliver microtonality in three clean stages: **MPE MIDI export** (`encode_mpe_midi_bytes`), **ODDSound `MTS-ESP` Master** plugin (`amadeus-plug/src/mts_master.rs`) for vibrato-safe DAW-wide microtuning, and **MIDI 2.0 UMP** 32-bit Pitch 7.25 (`amadeus-io/src/midi2.rs`).
- **Consequences:** Universal DAW compatibility immediately with a clean path beyond MIDI 1.0 channel limits.

### ADR-009 (Q9): Zero-Asset Rust/WASM DSP Default + Opt-In Local `.sf2` & 10-Ch Web MIDI Pro Mode
- **Status:** Locked — **Option A**
- **Decision:** Keep zero-asset synthesis as the instant 0 MB browser default while enabling `rustysynth` (`sf2` feature) for opt-in user-loaded local `.sf2` SoundFonts and expanding live Web MIDI Out to **10-Channel Pro Mode** (full 5-Horn Supersax + guide-tone pad + sampler + rhythm section).
- **Consequences:** Zero onboarding friction paired with studio-grade external VST and SoundFont realism on demand.

### ADR-010 (Q10): Deterministic Symbolic Core + Tiny Corpus Tables (<50 KB) + Optional Out-of-Core Neural Sidecar
- **Status:** Locked — **Option A**
- **Decision:** Keep `amadeus-core` and `barry-core` 100% deterministic, zero-weight, and explainable (allowing at most tiny <50 KB static corpus-calibrated tables), while isolating any optional `ONNX`/`Candle` neural MIR or ReaLJam phrasing sidecars in separate out-of-core crates gated by our symbolic verifier.
- **Consequences:** Instant, transparent WASM runtime with an architectural guardrail against black-box harmonic errors.

### ADR-011 (Q11): Practice & Jam Companion ("iReal Pro with a Brain")
- **Status:** Locked — **Option A**
- **Decision:** Lead `barry`'s user-facing product identity as an interactive practice & jam companion (`radio.html` + `practice.html` + `irealb://` / `.ls` custom chart paste + Web MIDI Trading-4s + live Barry X-Ray & Weimar feedback), supported underneath by DAW/MIDI exports and Python research APIs.
- **Consequences:** Strongest daily musician habit and lowest onboarding friction.

### ADR-012 (Q12): Hybrid Browser Notation Stack (Zero-Dep Custom Inline SVG + Lazy `Verovio WASM` Full Scores)
- **Status:** Locked — **Option A** *(Implemented in `v1.0.0` using zero-dependency custom inline SVG engravers `notation-engine.js` & `guitar-fretboard.js` rather than external `VexFlow`, keeping initial page loads 100% CDN-free while lazy-loading `Verovio WASM` on explicit user click)*
- **Decision:** Pair instant zero-network inline SVG Grand Staff / counterpoint / guitar fretboard widgets with opt-in lazy-loaded `Verovio WASM` (fed directly by `amadeus-io::encode_musicxml_score` / `amadeus-score` for publication-grade multi-bar scores).
- **Consequences:** Best visual quality per kilobyte across both flashcards and full printable lead sheets/counterpoint scores with zero unwanted network requests.

### ADR-013 (Q13): Unified Tri-Target Flagship (`crates.io` + PyPI + npm in Lockstep)
- **Status:** Locked — **Option A**
- **Decision:** Position `amadeus` + `barry` as a lockstep tri-target Rust / Python (`PyO3` / `maturin`) / TypeScript-WASM (`wasm-pack`) ecosystem backed by GitHub Actions CI workflows validating all three targets on every push.
- **Consequences:** Identical verified music theory across systems, data science, and browser platforms.

### ADR-014 (Q14): Clean-Room MIT/Apache Core + User BYO Importers + CC0 Contrafacts + Strict Decoupling from `pocket`
- **Status:** Locked — **Option A**
- **Decision:** Maintain strict `MIT OR Apache-2.0` legal cleanliness: ship only generic uncopyrightable chord forms and explicitly attributed original CC0 Barry Harris contrafacts, rely on user-supplied runtime importers (`irealb://`, `.ls`, `.mid`, `.musicxml`, local `wjazzd.db`), and keep `amadeus`/`barry` 100% decoupled from `pocket` via standard file/MIDI/JSON/Python contracts (zero reverse dependencies).
- **Consequences:** Legally spotless open-source distribution compatible with both academic research and commercial DAW plugins.
