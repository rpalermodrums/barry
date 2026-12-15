# `barry`

> **A mathematically complete, pure-Rust Barry Harris 6th-Diminished & Modern Jazz engine (`v0.3.0` lockstep)** — built cleanly atop [`amadeus`](../amadeus), with **WebAssembly + TypeScript**, **Python (`PyO3`)**, **CLI**, **30 KB zero-allocation real-time Rust→WASM `AudioWorklet`**, **Hybrid MusicXML 4.0 Engraving**, **MIDI 2.0 UMP (`.midi2`)**, **Official `@barry-jazz/strudel`**, **Offline-Capable 11-Page PWA Studios**, and **native `nih-plug` CLAP + VST3 DAW MIDI-FX plugins**.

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
| **Runtime & Audio** | Desktop-only or zero-audio npm packages | One `#![forbid(unsafe_code)]` Rust SSOT compiling to **CLI**, **Python (`PyO3`)**, **WASM/TS**, a **30 KB zero-alloc WASM `AudioWorklet`**, and **CLAP/VST3 DAW plugins** |
| **Licensing & Provenance** | Bundled copyrighted charts or opaque weights | **100% clean-room `MIT OR Apache-2.0`**, audited CC0 pedagogical contrafacts, BYO user importers, zero reverse deps ([`docs/copyright-and-boundaries.md`](./docs/copyright-and-boundaries.md)) |

### Verified `v0.3.0` Quality, Performance & Empirical Results (All 3 Horizons Complete)

- **127 / 127 Rust Tests Passing (`v0.3.0` Lockstep)** (`81` `amadeus` across 10 crates + `46` `barry` across 30 `barry-core` modules & `barry-plug`; `RUSTFLAGS="-D warnings"` clippy & `RUSTDOCFLAGS="-D warnings"` rustdoc clean everywhere, plus `6/6` `@barry-jazz/strudel` smoke tests).
- **All 14 / 14 Locked ADRs Shipped**: Dual-Layer `amadeus-score` (ADR-001), 30 KB C-ABI WASM `AudioWorklet` (ADR-002), `@barry-jazz/strudel` (ADR-003), `Dialect::Classical`/`Jazz` (ADR-004), `amadeus-xenharmonic` N-EDO/MOS/CPS (ADR-005), Barry Rosetta Lens (ADR-006), `nih-plug` CLAP/VST3 (ADR-007), Tiered MPE → MTS `.syx` → **MIDI 2.0 UMP `.midi2`** (ADR-008), 10-Ch MIDI + opt-in `.sf2` (ADR-009), `<50 KB` Empirical Swing + Out-of-Core Sidecar Protocol (ADR-010), 11-Page Offline PWA Practice/Geometry Suite (ADR-011), Hybrid Engraving (ADR-012), Tri-Target CI & Release Runbook (ADR-013), and Clean-Room MIT/Apache-2.0 Decoupling (ADR-014).
- **Empirical Dual-Lens Corpus Benchmark ([`docs/dual-lens-benchmark.md`](./docs/dual-lens-benchmark.md))**: Across 5 clean-room idioms (`barry-dual-lens-v0.2`), Barry's 3-Parent / 6th-Dim lens achieves **`1.81×` mean parsimony compression** (up to **`2.50×`** Romantic chromaticism & **`2.27×`** Coltrane/Giant Steps) and **`2.91` vs. `4.98` st/change** tighter voice-leading L1 (`-41.6%`), while `amadeus`'s Chew Spiral Array 3D tensile strain tracks tonal tension from **`0.672`** (Baroque) to **`1.288`** (Post-Bop).
- **Measured Engine Speedups (`--release`, 50 runs, bit-identical output)**: `improvise_barry_solo_with_taste` (6-candidate Taste Critic) **`8.97 ms` → `0.78 ms` (`11.5× faster`)**; `generate_jam_chorus` (`giant-steps` Counterpoint) **`19.59 ms` → `2.70 ms` (`7.3× faster`)**; `generate_jam_chorus` (`autumn-leaves` 5-Horn) **`7.59 ms` → `1.42 ms` (`5.4× faster`)**; `amadeus` 32-beat Quartet DSP render **`385.1 ms` → `175.8 ms` (`2.19× faster`)**; `PS13s1` 10k-note spelling **`9.34 ms` → `5.83 ms` (`1.60× faster`)**.
- **Lean WASM Artifacts**: `amadeus_worklet.wasm` **`30 KB`** (zero alloc, zero `exp`/`sqrt`), `amadeus_wasm_bg.wasm` **`937 KB`**, `barry_wasm_bg.wasm` **`1,677 KB`** (**109** WASM exports including Dual-Geometry, Band Reactivity, MIDI 2.0 `.midi2`, `rustysynth` SF2, guitar solver, SM-2 trainer & benchmark).

---

## Quickstart

### 1. Interactive Web Studios (Zero Install, 11 Live Pages + Offline PWA)

Serve the parent workspace folder containing both `barry/` and `amadeus/` so cross-repo links and the shared 30 KB `amadeus_worklet.wasm` resolve cleanly (installable offline on iPad/desktop via `manifest.webmanifest` + `sw.js`):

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

See [`crates/barry-plug/README.md`](./crates/barry-plug/README.md), [`../amadeus/crates/amadeus-plug/README.md`](../amadeus/crates/amadeus-plug/README.md), and [`docs/release-checklist.md`](./docs/release-checklist.md) for `.clap` and `.vst3` bundling, signing, and lockstep `v0.2.0` publishing.

---

## Crate & Package Map

### `barry` Workspace

| Crate / Package | Role | Key Highlights |
|---|---|---|
| **`crates/barry-core`** | Pure-Rust `#![forbid(unsafe_code)]` engine | **30 modules**: Chromatic Genesis, 16-vertex $Q_4$ hypercube, Bipolar lattice, Monk X-Ray, all 6 Scales of Chords (incl. Melodic & Harmonic Minor 6th-Dim), 1/2/3-note borrowing, Rosetta Stone, rhythmic-parity bebop lines, Weimar MLU analyzer, Impro-Visor PCFG + 12-Cell Vault + Grammar Learner, `irealb://`/`.ls` interop, Jazz Voicing Dictionary, 5-Horn Supersax Block, Multi-Chorus Concert Arcs, Ballad & Rubato Solo Piano, Alan Kingstone Guitar Fretboard Solver, SM-2 Daily Barry Trainer, Empirical Dual-Lens Benchmark, **Dual-Geometry Snapshot Engine (`geometry.rs`)**, **Adaptive Empirical Swing + ReaLJam Reactive Comping + Sidecar Protocol (`expressive.rs`)**, Movement Mini-DSL, Taste Critic & Jam Engine. |
| **`crates/barry-cli`** | Native terminal studio & exporter | 28+ subcommands for instant audio auditioning, WAV/MIDI/MIDI 2.0 `.midi2`/MusicXML/LilyPond export, Dual-Geometry snapshots, ReaLJam reactive diagnostics, Concert Arcs, Guitar necks, SM-2 drills, Empirical Dual-Lens benchmarks, iReal/Impro-Visor interop & Weimar analysis. |
| **`crates/barry-wasm`** | WebAssembly bridge (`wasm-bindgen`) | Exports **109 symbols** (`1,677 KB`) to browsers with Dual-Geometry (`dualGeometryFrame`/`Progression`), ReaLJam `computeReactiveBandAdvice`, `adaptiveSwingProfile`, `exportJamMidi2Clip`, opt-in `rustysynth` SF2, Concert Arcs, Guitar solver, SM-2 Trainer, Benchmark & MusicXML 4.0. |
| **`packages/barry-ts`** | TypeScript SDK + 9 Web Studios + PWA | Typed ESM wrapper, offline-capable PWA (`manifest.webmanifest`, `sw.js`, `pwa-register.js`), Dual-Geometry Canvas (`demo/geometry.html`), zero-network Grand Staff SVG engraver (`demo/notation-engine.js`), Web Audio YIN Mic Pitch-to-MIDI (`demo/mic-pitch.js`), Guitar Fretboard (`demo/guitar-fretboard.js`), Link+OSC bridge (`demo/sync-bridge.js` + `tools/link-osc-bridge.mjs`), and Rust→WASM `AudioWorklet` bridge. |
| **`packages/barry-strudel`** | Official `@barry-jazz/strudel` (`v0.3.0`) | Publishable ESM + TS combinators (`barry6dim`, `borrow`, `supersax`, `tonnetzWalk`, `movementPattern`, `registerBarryCombinators`) compatible with `@strudel/core` (`6/6` smoke tests passing). |
| **`crates/barry-py`** | Python superset (`PyO3` `abi3-py311`) | Single `import barry` package with full `.pyi` typing stubs re-exporting `amadeus` core types alongside all Barry Harris harmonic, melodic, Weimar, PCFG, voicing, guitar, trainer, geometry, reactive, and chart interop functions. |
| **`crates/barry-plug`** | Native DAW MIDI-FX (`nih-plug`) | Standalone CLAP + VST3 plugin supporting all 6 Scales of Chords (incl. Melodic & Harmonic Minor 6th-Dim), Drop-2 6th-Dim harmonization, 1/2-note borrows, 5-Horn Supersax blocks, and Half-Step snap with `[16][128]` refcounted NoteOff tracking + CC120/CC123 (`scripts/bundle-plugins.sh`). |

### Companion Foundation (`../amadeus`)

`barry` builds cleanly on [`amadeus`](../amadeus) (`v0.3.0`, **10 crates**, **81/81 tests**): `amadeus-core` ($SL_2(\mathbb{Z})$ pitch algebra, `PS13s1` spelling, 3-profile Viterbi keys, 224 Forte sets + `ToneRow`, `Dialect::Classical`/`Jazz`, Fux 1st–5th Florid Species, Chew Spiral Array 3D Tension, Chew & Wu `VoSA`, Viterbi Figured Bass, JI/EDO/Well-Temperaments/Scala `.kbm`), **`amadeus-xenharmonic`** (`u128` `EdoSet` `5..=128`-EDO, Erv Wilson MOS, Wilson CPS Hexany/Eikosany, Regular Temperaments), `amadeus-score` (hierarchical `Score` DOM), `amadeus-io` (MIDI/MPE, **MIDI 2.0 UMP `.midi2` Pitch 7.25**, 408-byte MTS `.syx`, OSC 1.0, MusicXML 4.0, `.rntxt`, `**kern`, LilyPond, WAV), `amadeus-audio` (zero-asset DSP + `rustysynth` SF2), `amadeus-worklet` (30 KB zero-alloc C-ABI WASM `AudioWorklet`), `amadeus-py` (`rayon` batch corpus + `.pyi` stubs), and `amadeus-plug` (native CLAP/VST3 MIDI-FX + MTS-ESP tables).

---

## Interactive Web Demo Suite (11 Pages · Offline PWA Ready)

| Studio | Path | Focus |
|---|---|---|
| **📻 Endless Radio & Sampler** | [`packages/barry-ts/demo/radio.html`](./packages/barry-ts/demo/radio.html) | Concert Arc Mode, **Adaptive Swing Micro-Timing HUD**, **↓ `.midi2` (MIDI 2.0 UMP)** export, Ballad & Rubato Piano, 6 Barry Minor/Major Scales, 10-Ch Pro Web MIDI, opt-in `.sf2`, Copy Strudel Pattern, Link/OSC Sync, Full-Score Engraving |
| **🎹 Trade 4s Practice, Trainer & Guitar** | [`packages/barry-ts/demo/practice.html`](./packages/barry-ts/demo/practice.html) | 3-tab Offline PWA Studio: Live Web MIDI + **Acoustic Mic YIN** (`C`/`Bb`/`Eb`), **ReaLJam Reactive Band HUD**, 30 KB Rust→WASM Rhodes/Piano, paste `irealb://`/`.ls` + Weimar Coach, **SM-2 Daily Trainer**, **Alan Kingstone Guitar Neck**, Link/OSC Sync |
| **🔷 Dual-Geometry Interactive Canvas** | [`packages/barry-ts/demo/geometry.html`](./packages/barry-ts/demo/geometry.html) | Side-by-side live animated Offline PWA Canvas: clickable Neo-Riemannian Tonnetz + rotatable 3D **Chew Spiral Array Helix** (`amadeus`) synced with rotatable 4D **$Q_4$ Diminished Hypercube** + Bipolar Borrow Vectors (`barry`) |
| **⚖️ Dual Lens (`amadeus` vs `barry`)** | [`packages/barry-ts/demo/dual-lens.html`](./packages/barry-ts/demo/dual-lens.html) | Head-to-head functional/Tonnetz vs. Barry 6th-Dim/Parents on 6 benchmarks, custom charts, or dropped `.mid`/`.musicxml` + Full-Score Engraving |
| **🌌 Theory of Theories (Rosetta)** | [`packages/barry-ts/demo/rosetta.html`](./packages/barry-ts/demo/rosetta.html) | Dual Genesis (3 Diminished + 4 Augmented Parents), 14-Mode & Classical Rosetta catalogs, Double-Diminished scale |
| **✨ Guided Tour** | [`packages/barry-ts/demo/story.html`](./packages/barry-ts/demo/story.html) | Narrative interactive walkthrough of Chromatic Genesis, 6th-Dim breathing, Monk zoom, and swing parity |
| **🎛️ Pro Studio** | [`packages/barry-ts/demo/index.html`](./packages/barry-ts/demo/index.html) | Direct workbench for cycles, borrowings, guitar Drop-2/3 fretboards, contrary motion, and bebop auditing |
| **🔭 Future Vision** | [`packages/barry-ts/demo/vision.html`](./packages/barry-ts/demo/vision.html) | Interactive SVG architecture diagram, Horizon 1–3 (`v0.3.0`) shipped ledger, Empirical Benchmark, and 32-system Landscape Matrix |
| **🧭 Locked ADRs (14/14)** | [`packages/barry-ts/demo/questions.html`](./packages/barry-ts/demo/questions.html) | Interactive Maintainer Decision Workbench pre-loaded with all 14 locked ADRs + Markdown export |
| **🔬 `amadeus` Theory Lab** | [`../amadeus/packages/amadeus-ts/demo/lab.html`](../amadeus/packages/amadeus-ts/demo/lab.html) | Tonnetz, Fux 1st–5th Florid Counterpoint, Chew Spiral Array SVG + OSC, VoSA Streams, MTS `.syx`, **Xenharmonic MOS & Wilson CPS Explorer + ↓ `.midi2` UMP Clip**, microtonal worklet |
| **📐 `amadeus` Core Studio** | [`../amadeus/packages/amadeus-ts/demo/index.html`](../amadeus/packages/amadeus-ts/demo/index.html) | Algebraic chord/scale/key explorer, voice-leading lab, and temperament comparator |

---

## Documentation & Open Educator Curriculum Kits

Browse the full documentation index in [`docs/README.md`](./docs/README.md):

- **[Open Educator Curriculum Kits (`docs/curriculum/README.md`)](./docs/curriculum/README.md)** — **6 complete university/conservatory course kits** (Barry 6th-Dim Foundation, Bebop Parity & Solo Architecture, Alan Kingstone Guitar, Fux Five-Species Counterpoint, Dual Geometry Tonnetz/Spiral/Q₄, and Xenharmonic MOS/CPS & MIDI 2.0) with objectives, studio walkthroughs, CLI/MusicXML worksheets & grading rubrics.
- **[Technical Architecture](./docs/architecture.md)** — Mermaid diagrams for layered crates, Dual-Layer Score IR, 30 KB WASM `AudioWorklet` C-ABI, 10-Ch MIDI + `.sf2`, Hybrid Engraving, MIDI 2.0 UMP, Sidecar Protocol, Link/OSC bridge, and `nih-plug` CLAP/VST3.
- **[Empirical Dual-Lens Corpus Benchmark (`docs/dual-lens-benchmark.md`)](./docs/dual-lens-benchmark.md)** — Quantitative 5-idiom study comparing `amadeus` functional/Spiral-Array analysis vs. `barry` 6th-Dim/3-Parent compression (`1.81×` mean parsimony, `-41.6%` L1 distance).
- **[Lockstep `v0.3.0` Release Checklist (`docs/release-checklist.md`)](./docs/release-checklist.md)** — End-to-end publishing runbook for `crates.io`, PyPI (`maturin`), npm (`@rpalermodrums/*` + `@barry-jazz/strudel`), and signed `.clap`/`.vst3` plugin bundles.
- **[Architecture Decision Records (`docs/decisions.md`)](./docs/decisions.md)** — All 14 locked decisions (`ADR-001` through `ADR-014`).
- **[Future Vision & Roadmap (`docs/future-vision.md`)](./docs/future-vision.md)** — Complete Horizon 1, Horizon 2 & Horizon 3 (`v0.3.0`) ledger + post-`v0.3.0` stewardship arc.
- **[Direction & Open Questions (`docs/direction-and-open-questions.md`)](./docs/direction-and-open-questions.md)** — Full option-by-option trade-offs behind each ADR.
- **[Copyright, Provenance & Boundaries (`docs/copyright-and-boundaries.md`)](./docs/copyright-and-boundaries.md)** — Clean-room `MIT OR Apache-2.0` licensing, CC0 contrafacts, BYO importers, and strict decoupling from `pocket`.

---

## License

Dual-licensed under **MIT** or **Apache-2.0**, at your option.
