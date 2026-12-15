# Future Vision: `amadeus` + `barry` Dual-Engine Architecture

> **Interactive Companion:** Open [`packages/barry-ts/demo/vision.html`](../packages/barry-ts/demo/vision.html) in your browser for the filterable Competitive & Adjacent Landscape Matrix, interactive SVG Architecture Diagram, and Multi-Horizon Roadmap.  
> **Locked Direction (14/14 ADRs):** All 14 strategic decisions are now locked in [`docs/decisions.md`](./decisions.md) (see also [`docs/direction-and-open-questions.md`](./direction-and-open-questions.md) & [`packages/barry-ts/demo/questions.html`](../packages/barry-ts/demo/questions.html)). Key Wave-1 shift: **ADR-001 (Q1-C)** establishes a dual-layer score IR *now* — keeping flat `Timeline<T>` in `amadeus-core` while launching a dedicated hierarchical `amadeus-score` crate immediately alongside explicit `Dialect::Classical`/`Jazz` (ADR-004), 10-channel Web MIDI + opt-in local `.sf2` (ADR-009), `@strudel/core` bridge (ADR-003), CC0 contrafact provenance (ADR-014), and lockstep tri-target CI (ADR-013).

---

## 1. Executive Thesis: Why a Decoupled Dual-Engine Rust/WASM/Python/TS Stack Wins

The music-software ecosystem has been split for decades into disconnected islands:

1. **Academic & MIR Python toolkits** (`music21`, `partitura`) have deep musicological reach but suffer 200–500× runtime bottlenecks, zero browser/WASM execution, and no real-time musical audition.
2. **Web/JS theory libraries** (`tonal`, `teoria`) are easy to npm-install but rely on flat 12-TET heuristics, lack enharmonic algebra, have no dynamic-programming solvers (counterpoint, voice-leading, figured bass), and ship zero audio or score I/O.
3. **Jazz practice & accompaniment apps** (`iReal Pro`, `Band-in-a-Box`, `Impro-Visor`) either lock users into closed non-interactive backing tracks or live in aging Java desktop monoliths disconnected from modern browsers, DAWs, and Python research pipelines.
4. **Live-coding & DSP stacks** (`Strudel`, `Glicol`, `nih-plug`, `fundsp`) push real-time audio and pattern expressiveness forward, yet treat harmony as raw pitch-class lists or scale indices rather than a first-class algebraic domain.

**`amadeus` + `barry` bridges all four worlds from a single `#![forbid(unsafe_code)]` Rust single source of truth (SSOT):**

- **One Algebraic Foundation (`amadeus`)**: Built over the exact $SL_2(\mathbb{Z})$ `(fifths, octaves)` spelled pitch lattice and exact `Rational` metric time. Enharmonic distinctions (`F#` vs. `Gb`, `C#` vs. `Db` in 31-EDO or Augmented 6th resolutions) are mathematical invariants verified by `proptest` group axioms — never fragile string regexes.
- **One Formalized Jazz & Barry Harris Superset (`barry`)**: Built cleanly *atop* `amadeus-core` without polluting general music theory. It is the first complete, formally tested, executable realization of Barry Harris's Chromatic Genesis, 3 Diminished Parents ($D_0, D_1, D_2$), 4 Augmented Parents, 16-vertex $Q_4$ hypercube, Bipolar $\{-1, 0, +1\}^4$ lattice, 4 Scales of Chords, 1/2/3-note borrowing, and rhythmic-parity bebop rules — extended into a full continuous jazz studio, Weimar corpus analyzer, Impro-Visor PCFG engine, and live Web MIDI Trading-4s practice partner.
- **Dual-Lens Synthesis**: Because both engines share the exact same pitch/time substrate yet run orthogonal harmonic theories, they power **Dual-Lens Analysis** (`amadeus` functional/Neo-Riemannian Tonnetz vs. `barry` 6th-diminished/3-parent genesis) head-to-head on identical MIDI, MusicXML, `**kern`, `.rntxt`, `irealb://`, or `.ls` music.
- **Write Once, Audition Everywhere**: Zero OS/FFI dependencies in the core crates mean the exact same verified Rust algorithms compile natively to **Rust CLI**, **Python (`PyO3` / `abi3-py311`)**, **WebAssembly + TypeScript (`wasm-bindgen`)**, and (in Horizon 2) native **CLAP / VST3 DAW plugins** (`nih-plug`) and **Ableton Live 12 MIDI Tools**.

---

## 2. What Was Just Leveled Up (Clear Wins Shipped)

Following a three-track ecosystem audit across general music theory, jazz/generative systems, and adjacent live-coding/DSP/DAW ecosystems, **11 high-leverage Clear Wins** were shipped cleanly across both repositories with zero external crate bloat, `#![forbid(unsafe_code)]`, **68 passing Rust workspace tests (0 warnings)**, full PyO3 checks, and freshly compiled WASM bundles.

### `amadeus` — 6 Clear Wins Shipped (`39 passed, 0 failed, 0 warnings`)

| # | Clear Win | Exact Modules & Key Symbols Shipped | Impact |
|---|---|---|---|
| **A1** | **Meredith `PS13s1` Pitch Speller + Multi-Profile Modulating Key Tracker** | `amadeus-core/src/spelling.rs` (`Ps13Config`, `spell_midi_notes`, `spell_timeline`); `amadeus-core/src/keys.rs` (`KeyProfile::{KrumhanslKessler, TemperleyKostkaPayne, BellmanBudge}`, `find_key_with_profile`, `LocalKeyRegion`, 24-state Viterbi `track_local_keys`); `amadeus-io/src/midi.rs` (`decode_midi_spelled`) | Turns raw enharmonic-blind MIDI into line-of-fifths contextually spelled scores with Viterbi modulation boundaries at native Rust speed. |
| **A2** | **Complete 224-Class Allen Forte / Morris Set Theory + 12-Tone Serial Matrix** | `amadeus-core/src/pcset.rs` (complete 224-entry `FORTE_TABLE` exhaustively verified over all `0..4096` bitmasks and all 23 symmetric Z-pairs; `PCSet::from_forte`, `z_mate`, `multiply` `M5`/`M7`, `is_abstract_subset_of`, `is_in_k_complex`, `is_in_kh_complex`, `icv_cosine_similarity`, `describe` → `SetClassInfo`; `ToneRow` 12×12 `matrix`, `is_all_interval`, `hexachordal_combinatoriality`) | Rivals `music21` + IRCAM `OpenMusic` post-tonal & serial analysis at nanosecond bitmask speed (verified on Schoenberg Op. 33a & Webern Op. 24). |
| **A3** | **RomanText (`.rntxt`) & Humdrum `**kern` Corpus Codecs + Classical Figures** | `amadeus-core/src/harmony.rs` (`RomanNumeral::inversion`, `AugmentedSixthKind::{Italian, French, German}`, `N6`, `RomanNumeral::parse_classical`); `amadeus-io/src/romantext.rs` (`decode_romantext`, `encode_romantext`); `amadeus-io/src/kern.rs` (`decode_kern`, `encode_kern`) | Unlocks 100k+ KernScores works and DCML/Tymoczko `.rntxt` harmonic corpora natively in Rust, Python, and WASM while preserving jazz `FromStr` compatibility. |
| **A4** | **Viterbi DP Figured Bass Realizer + Fux 4th Species Counterpoint** | `amadeus-core/src/figured_bass.rs` (`parse_figured_bass_line`, `parse_figures_shorthand`, `realize_figured_bass`); `amadeus-core/src/counterpoint.rs` (`SpeciesKind::Fourth` syncopated `7-6`, `4-3`, `9-8`, `2-3` suspensions) | Eliminates `music21.figuredBass`'s combinatorial explosion via polynomial Viterbi DP with Baroque doubling and 0 parallel 5ths/8ves; completes classic syncopated species pedagogy. |
| **A5** | **Microtonal MPE MIDI Export + Baroque Well-Temperaments + Scala `.kbm`** | `amadeus-io/src/midi.rs` (`MpeOptions`, `encode_mpe_midi_bytes` with MCM RPN `00 06`, PB sensitivity RPN `00 00`, collision-free channel allocation, `±0.35c` verified on 5-limit JI & 31-EDO); `amadeus-core/src/tuning.rs` (`WellTemperament::{WerckmeisterIII, Vallotti, KirnbergerIII}`, `ScalaKeymap`, `ScalaMappedTuning`) | Bridges `amadeus` microtuning out to every MPE synth & DAW and enables authentic *Well-Tempered Clavier* historical temperament comparisons. |
| **A6** | **Full WASM / TS / CLI / Python Binding Parity** | `amadeus-wasm/src/lib.rs`, `packages/amadeus-ts/src/index.ts`, `amadeus-cli/src/main.rs` (`figured-bass`, `pc-set`, `tone-row`, `spell`, `.krn`/`.rntxt` in `analyze-file`), `amadeus-py/src/lib.rs` & `python/amadeus/__init__.py` | Ensures every new core capability works identically in browser labs, terminal pipelines, and Python MIR notebooks. |

### `barry` — 5 Clear Wins Shipped (`29 passed, 0 failed, 0 warnings`)

| # | Clear Win | Exact Modules & Key Symbols Shipped | Impact |
|---|---|---|---|
| **B1** | **Native `irealb://` (`obfusc50`) & Impro-Visor `.ls` Chart Interop** | `barry-core/src/chart_interop.rs` (`obfusc50`, `parse_ireal_url`, `export_ireal_url`, `parse_improvisor_ls`, `parse_improvisor_ls_with_melody`, `export_improvisor_ls`) auto-dispatched in `barry-core/src/chart.rs` (`parse_custom_chart`) | Instantly unlocks the entire iReal Pro playlist and 2,600+ Impro-Visor `.ls` open leadsheet ecosystem inside `radio.html`, `dual-lens.html`, CLI, and Python. |
| **B2** | **Weimar / Jazzomat Empirical Solo Fingerprint & Midlevel Analyzer** | `barry-core/src/weimar.rs` (`analyze_solo_weimar`, `analyze_chorus_weimar`, `WeimarSoloProfile`, 8-slot Beat-Class Histogram, Syncopation Index, Interval Shannon Entropy, Parsons/Huron contours, Pfleiderer & Frieler `MidlevelCategory` MLUs, historical era archetype matching); integrated into `practice.rs` & `practice.html` | Brings empirical computational jazzology into real-time Web MIDI practice takes and generated chorus diagnostics. |
| **B3** | **Impro-Visor PCFG Grammar, 12-Cell Bebop Vault & Grammar Learner** | `barry-core/src/grammar.rs` (`AbstractRole`, `JazzGrammar`, 4 built-in grammars `BarryBebop`/`BirdParker`/`MilesSpace`/`ColtraneDigital`, `generate_pcfg_solo`, 12 `builtin_bebop_cells` + `realize_cell_over_chord`, `learn_grammar_from_notes`) | Adds declarative probabilistic jazz improvisation and the signature "learn a style grammar from any solo and replay it over any new tune" workflow. |
| **B4** | **Jazz Voicing Dictionary + 5-Horn Supersax Block Soli** | `barry-core/src/voicings.rs` (`JazzVoicingStyle` covering Bill Evans Rootless A/B & Auto-AB, Bud Powell Shells, So-What Quartals, Kenny Barron Min11, Upper-Structure Triads, Barry Drop-2/3; Viterbi `voice_lead_progression_style`); `barry-core/src/ensemble.rs` (`FrontlineMode::FiveHornSupersax`, `harmonize_five_horn_supersax` wired into `radio.html` & 5-horn MIDI ch `2..=6`) | Beats `@tonaljs/voicing` with exact enharmonics & auto A/B voice-leading (`L1 <= 4`) while completing classic 5-sax Supersax / Shearing block soli with Lead doubled `-12` st on Baritone. |
| **B5** | **Strudel / Alda-Inspired Barry Movement Mini-DSL** | `barry-core/src/movement.rs` (`eval_movement_pattern` supporting `±n`, `c(u,l)`, `v(...)`, `b1`–`b3`, `.`, `r`, `~`, and nested `[...]` rational subdivisions) + 13 new WASM/TS & PyO3 exports + 7 new CLI commands | Turns Barry Harris voice-movement exercises into concise, live-codable one-line rational patterns across CLI, Python, and WebAssembly. |

---

## 3. Competitive & Adjacent Landscape Matrix

### General Theory & Symbolic Analysis

| System | Runtime | Core Superpower | Key Limitation | How `amadeus` + `barry` Adopts, Beats, or Builds Next |
|---|---|---|---|---|
| **`music21`** | Python | Gold-standard musicology toolkit (`Stream`, `.rntxt`, `figuredBass`, Forte sets, massive corpus) | 200–500× slower than native; no browser WASM; combinatorial explosion in `figuredBass` | **Adopted & Beat:** `.rntxt`, Bellman-Budge/Temperley profiles, all 224 Forte sets, and polynomial Viterbi DP figured bass at Rust/WASM speed. |
| **`tonal` (`@tonaljs/*`)** | TypeScript | Clean functional npm API (`Chord`, `Scale`, `Voicing`) with broad web adoption | Zero audio, zero score I/O, no DP solvers, no post-tonal/corpus analysis, naive enharmonics | **Beat:** Typed TS/WASM SDKs (`amadeus-ts` + `barry-ts`) over exact $SL_2(\mathbb{Z})$ pitch algebra, DP voice-leading, score codecs, and instant Web Audio. |
| **`partitura`** | Python (MIR) | Modern JKU/OFAI symbolic MIR (`MusicXML`/MIDI/MEI/`**kern`, `ps13s1`, Chew-Wu `VoSA`, alignment) | Pure-Python analysis bottlenecks; no real-time audio/WASM or generative counterpoint/voicing | **Adopted & Next Horizon:** Shipped `PS13s1` & `**kern` in native Rust; `VoSA` voice separation & score-performance alignment inspire Horizon 2. |
| **`symusic` / `miditoolkit`** | C++20+Py / Py | Native-core 200–500× MIDI parsing speedup, multi-unit timelines, zero-copy NumPy export | Pure MIDI container — zero music theory, pitch spelling, or harmonic intelligence | **Beat & Inspired:** Matches compiled native speed via Rust+PyO3 while adding algebraic theory; inspires Horizon 2 `rayon` batch corpus + Arrow/NumPy export. |
| **`Humdrum` (`**kern`) / `humdrumR`** | CLI / R | Columnar multi-spine format powering 100k+ open KernScores; composable analysis pipelines | Legacy CLI/R ergonomics; not embeddable in browser or DAW apps | **Adopted:** Native `decode_kern` / `encode_kern` in `amadeus-io` feeds KernScores straight into Rust, Python, and browser WASM. |
| **`DCML RomanText` (`.rntxt`)** | Corpus Standard | Rigorous harmonic annotation syntax (pivots, applied dominants, cadences `{ }\|PAC`) | External MuseScore/`ms3`/`music21` tooling required | **Adopted & Next Horizon:** Core `.rntxt` read/write shipped; Horizon 2 adds extended DCML phrase/cadence & suspension tokens. |
| **`OpenMusic` (IRCAM)** | Common Lisp | Visual dataflow patching for Forte/Morris/Lewin K-nets, serialism, spectral & microtonal math | Desktop Lisp environment; steep curve, non-web, isolated from tonal/jazz workflows | **Adopted & Next Horizon:** Shipped full 224-class Forte/Morris + 12-tone combinatoriality; K-nets inspire Horizon 3 transformational graphs. |
| **`Abjad` + `LilyPond`** | Python + Scheme | Programmatic control over publication-grade LilyPond engraving | Heavy external binary dependency; notation-first rather than interactive audio/theory-first | **Complemented:** `amadeus-io` emits LilyPond today; Horizon 2 pairs MusicXML export with browser engraving (`Verovio`/`VexFlow`). |
| **`rust-music-theory` / `music-note` / `tunes`** | Rust | Idiomatic Rust structs, `no_std` embedded note types, algorithmic synth experiments | Chromatic-first or narrow theory scope; none unify $SL_2(\mathbb{Z})$, DP solvers, corpus I/O, PyO3 & WASM | **Beat:** `amadeus` establishes the flagship algebraic Rust music-theory workspace with `proptest`-verified group invariants. |
| **Academic Models** (`PS13`, `Spiral Array`, `OPTIC`, `Forte/Morris`) | Papers / Prototypes | Foundational algorithms for pitch spelling, 3D tonal centroids, geometric orbifolds, set-classes | Fragmented across MATLAB/Lisp/Java prototypes | **Unified:** Brought together under one canonical $SL_2(\mathbb{Z})$ pitch lattice (`PS13` + Forte/Morris + Tymoczko L1 shipped; Spiral Array & OPTIC orbifolds in Horizon 2). |

### Jazz, Barry Harris & Generative Improvisation

| System | Runtime | Core Superpower | Key Limitation | How `amadeus` + `barry` Adopts, Beats, or Builds Next |
|---|---|---|---|---|
| **`iReal Pro`** | iOS/macOS/Android | Ubiquitous `irealb://` format, massive user playlists, frictionless mobile play-along | Static style loops; zero harmonic X-ray, no Barry voice-leading, no solo generation or coaching | **Adopted & Beat:** Native `irealb://` import/export shipped; beats it with live 6th-Dim X-Ray, Dual-Lens theory, interactive soloing & Trading-4s. |
| **`Impro-Visor`** | Java Desktop | Probabilistic Context-Free Grammars (PCFGs), `.ls` leadsheets, lick vault, grammar learning | Aging Java desktop UI, clunky MIDI playback, chord-scale-only (no Barry 6th-dim or WASM) | **Adopted & Beat:** Shipped `.ls` codec, Barry-upgraded abstract-role PCFG, 12-Cell Vault & Grammar Learner in zero-latency Rust/WASM/Python. |
| **`Band-in-a-Box`** | Desktop | Studio-recorded acoustic **RealTracks** audio stems — unmatched static realism | Closed proprietary monolith, non-interactive pre-recorded stems, opaque harmony | **Differentiated:** Wins on *reactive symbolic intelligence* (live Trading-4s, 6–10 ch Web MIDI Out to real DAW VSTs, verifiable theory proofs). |
| **`Weimar Jazz Database` / `MeloSpy`** | SQLite / Python | 450+ gold-standard transcriptions, beat-class histograms, interval/contour stats, Midlevel Analysis | Offline musicology tooling; zero real-time practice-partner or generative loop | **Adopted & Next Horizon:** Shipped `weimar.rs` MLU & era fingerprint live in `practice.html`; Horizon 3 runs Dual-Lens benchmarks over user-local WJazzD. |
| **`@tonaljs/voicing`** | TypeScript | Convenient npm jazz voicing dictionary (`rootless`, `shell`, `so-what`) | JS-only, enharmonic-fragile, no audio, no rhythm/solo engine, no Barry 6th-dim | **Adopted & Beat:** Shipped `voicings.rs` with Bill Evans Auto-AB, Bud Powell, So-What, Kenny Barron, Upper Structures & Barry Drop-2/3 over exact $SL_2(\mathbb{Z})$. |
| **`Hooktheory` / `Hookpad`** | Web SaaS | Exceptional visual degree/chord-block pedagogy and instant browser progression audition | Pop-centric, closed SaaS, lacks bebop parity, diminished parents, or jazz arranging | **Inspired:** Shapes the tactile, zero-install clarity of `radio.html`, `rosetta.html`, and `dual-lens.html` with 10× deeper harmonic algebra. |
| **Barry Harris Pedagogy** (Kingstone, *TILF*, Raz) | Video / PDF | Deep oral & workshop tradition: 6th-dim scales, guitar Drop-2/3, 10-chord routines, long/short rules | Fragmented across videos/PDFs — **no canonical open-source computational engine existed before `barry`** | **Pioneered:** First complete, mathematically verified, open-source Rust/WASM/Python engine for the entire Barry Harris system. |
| **`Magenta` / `Jazz Transformer` / `ReaLJam`** | Python / GPU | Latent motif morphing (`MusicVAE`), neural phrasing, concurrent RL-tuned jamming (`ReaLJam`) | Heavy GPU stacks, unexplainable off-key glitches, browser latency, dataset copyright risk | **Beat Today & Inspired Next:** Zero-latency explainable browser jamming today; `ReaLJam`'s concurrent anticipation UI & optional neural micro-timing inspire Horizon 2–3. |

### Adjacent Ecosystems: Live-Coding, DSP/Plugins, Notation & DAW/Performance

| Category | Project | Core Breakthrough Pattern | How `amadeus` + `barry` Adopts or Cross-Pollinates |
|---|---|---|---|
| **Live-Coding / DSL** | **`Strudel`** / **`TidalCycles`** | Pure `TimeSpan -> [Hap]` rational cycle algebra + terse mini-notation (`[a b] <c d> *2`) | **Adopted & Next Horizon:** Shipped Barry Movement Mini-DSL (`eval_movement_pattern`); Horizon 2/3 adds `@strudel/core` bridge & full cycle combinators. |
| **Live-Coding / DSL** | **`Glicol`** / **`Sonic Pi`** / **`Alda`** / **`Orca`** / **`SuperCollider`** | Rust WASM `AudioWorklet` + LCS click-free hot-swap (`Glicol`); bar-synced `live_loop` (`Sonic Pi`); AOT timestamp bundles (`SC`); 2D spatial grid (`Orca`) | **Inspired:** Bar-boundary hot-swap & AOT Web MIDI timestamps in `barry`; Rust WASM `AudioWorklet` without GC pauses; future 2D Tonnetz/$Q_4$ spatial sequencer. |
| **DSP / Plugins** | **`nih-plug`** + **`CLAP`** | Single Rust `Plugin` trait targeting **VST3 + CLAP** with polyphonic per-note expression | **Horizon 2 Flagship:** Wrap `amadeus-core` + `barry-core` directly as native VST3/CLAP MIDI harmonizers, bebop generators, and microtonal mappers. |
| **DSP / Plugins** | **`fundsp`** / **`Cmajor`** / **`RNBO`** / **`WebAudioFont`** | `no_std` Rust functional DSP (`fundsp`); C-ABI linear-memory WASM `AudioWorklet` (eliminating JS synth duplication); lockless `SharedArrayBuffer` ring buffers | **Horizon 1–2:** Replace duplicated JS `rhodes-worklet.js` with a minimal C-ABI Rust→WASM `AudioWorklet` (no COOP/COEP required for GitHub Pages) + optional `fundsp` richness. |
| **Notation / Pedagogy** | **`Verovio (WASM)`** / **`VexFlow`** / **`OSMD`** / **`ABCjs`** | Publication-grade MusicXML/MEI WASM engraving with SVG note IDs + MIDI timemap (`Verovio`); fast inline chord/tab flashcards (`VexFlow`) | **Horizon 1–2:** Hybrid stack — `VexFlow` for crisp inline voicings/fretboards + lazy-loaded `Verovio WASM` wired to `amadeus-io::encode_musicxml` with live playback cursor. |
| **Notation / Pedagogy** | **`Ableton Learning Music`** / **`HexaChord`** / **`EarMaster`** | Tactile zero-DAW micro-chapters; live geometric Tonnetz triangles; MIDI-graded ear/improv drills | **Horizon 2–3:** Dual-Geometry Visualizer (Tonnetz × 4D $Q_4$ hypercube) + spaced-repetition Web MIDI Barry/ear trainer in `practice.html`. |
| **DAW / Performance** | **`Ableton Link`** (`ableton-link-rs`) & **`OSC`** (`rosc`) | Zero-config LAN beat/phase sync across DAWs & iOS; lightweight live harmonic telemetry over UDP | **Horizon 2:** CLI/plugin Link + local WebSocket bridge so browser `radio.html`/`practice.html` lock to DAWs and live rigs, streaming `/barry/chord` & `/amadeus/tonnetz` OSC. |
| **DAW / Performance** | **`MPE`** / **`MTS-ESP`** / **`MIDI 2.0 (UMP)`** | Universal per-note microtonal pitch bend (`MPE`); vibrato-clean DAW-wide tuning broadcast (`MTS-ESP`); 32-bit per-note pitch (`MIDI 2.0`) | **Shipped + Tiered Horizon:** `encode_mpe_midi_bytes` shipped now; `mts-esp-master` plugin in Horizon 2; UMP encoder in Horizon 3. |
| **DAW / Performance** | **`Ableton Live 12 MIDI Tools`** (Node for Max `.amxd`) | Native Clip View **Generate** & **Transform** tabs running NPM/WASM directly inside Live 12 | **Horizon 2 Breakthrough:** Thin `.amxd` tools importing `@amadeus/ts` + `@barry/ts` WASM for in-clip 6th-dim harmonization & counterpoint — strictly decoupled from `pocket` via standard file/MIDI/Python contracts. |

---

## 4. Architecture Blueprint

```text
┌────────────────────────────────────────────────────────────────────────────┐
│                   APPLICATIONS, STUDIOS & DAW TARGETS                      │
│  Web Studios (radio / practice / dual-lens / rosetta / lab / vision)       │
│  CLI (amadeus-cli / barry-cli)  │  Python MIR (PyO3 + NumPy/Arrow H2)      │
│  Horizon 2: nih-plug CLAP/VST3  │  Live 12 .amxd  │  Link + OSC Bridge     │
└──────────────────────────┬───────────────────────────┬─────────────────────┘
                           │ wasm-bindgen / PyO3 / CLI │
┌──────────────────────────▼───────────┐   ┌───────────▼─────────────────────┐
│          barry-core (Superset)       │   │     amadeus-io & amadeus-audio  │
│  • Chromatic Genesis / Q4 / Bipolar  │   │  • MIDI + MPE Microtonal (.mid) │
│  • 4 Scales of Chords / Borrowing    │   │  • MusicXML / LilyPond / WAV    │
│  • Monk X-Ray / Rosetta Dual-Genesis │   │  • RomanText (.rntxt) & **kern  │
│  • Weimar MLU Fingerprint & Era ID   │   │  • Zero-asset Rhodes/Piano DSP  │
│  • Impro-Visor PCFG + 12-Cell Vault  │   │  • rustysynth SF2 + H1 WASM     │
│  • irealb:// & .ls Chart Interop     │   │    C-ABI AudioWorklet           │
│  • Rootless A/B & 5-Horn Supersax    │   └───────────┬─────────────────────┘
│  • Movement Mini-DSL & Jam / Trade4s │               │
└──────────────────────────┬───────────┘               │
                           │ depends cleanly on        │
┌──────────────────────────▼───────────────────────────▼─────────────────────┐
│               amadeus-core (Zero-OS Algebraic Foundation)                  │
│  SL2(Z) Spelled Pitch Lattice · Exact Rational Time · PS13s1 Speller       │
│  Multi-Profile Viterbi Key Tracker · 224 Forte Sets + 12-Tone Serial Matrix│
│  Classical & Jazz Roman Numerals · Neo-Riemannian PLR & Tymoczko L1        │
│  Fux 1st/2nd/4th Species DP · Viterbi Figured Bass · JI/EDO/Well/Scala     │
└────────────────────────────────────────────────────────────────────────────┘
   ║  Strict Decoupling Boundary (MIT OR Apache-2.0 — zero reverse deps)   ║
   ▼  Standard interchange (MIDI/MPE, MusicXML, .rntxt, **kern, JSON, PyO3)
      External DAW/Evidence/Recording tools (e.g., pocket) consume cleanly
```

---

## 5. Multi-Horizon Future Vision (Horizons 1–3)

### Horizon 1 — Engine Polish, Unified WASM Audio & Live Notation *(Near-Term)*
- **Unified C-ABI Rust→WASM `AudioWorklet`**: Compile `amadeus-audio`'s zero-asset Rhodes, acoustic upright bass, brushed drums, and horn synths directly to a small linear-memory WASM `AudioWorklet` (using `MessagePort` + `Transferable` buffers — zero `COOP/COEP` breakage on GitHub Pages) to eliminate duplicated JS synthesis in `rhodes-worklet.js`.
- **Hybrid Browser Engraving (`VexFlow` + lazy `Verovio WASM`)**: Render crisp inline voicings, guitar Drop-2/Drop-3 fretboards, and figured-bass exercises with `VexFlow`, and pipe `amadeus-io::encode_musicxml` directly into lazy-loaded `Verovio WASM` for publication-grade interactive lead sheets and counterpoint scores with live SVG note-ID playback cursors.
- **UI Studio Exposure of Shipped Clear Wins**: Add interactive UI panels in `amadeus` `lab.html` for `PS13s1` spelling, 224-class Forte/12-Tone Matrix explorer, Figured Bass realizer, and MPE `.mid` download; add interactive PCFG Grammar Learner, Bebop Cell Vault, and Rootless A/B voicing explorer to `barry`'s studio pages.
- **Registry Publishing Foundations**: Finalize public API stability and automated CI builds for `crates.io`, PyPI (`maturin` wheels), and npm (`wasm-pack` ESM packages).

### Horizon 2 — Live Performance, DAW Native Plugins & Interactive Pedagogy *(Mid-Term)*
- **`nih-plug` CLAP + VST3 Native Plugins (`amadeus-plug` / `barry-plug`)**: Real-time MIDI-effect harmonizer (Barry 6th-diminished block soli, 5-Horn Supersax, Bill Evans Auto-AB), live bebop soloist, and real-time voice-leading/Tonnetz monitor running inside Ableton Live, Logic (via AU wrapper), Bitwig, and Reaper.
- **Ableton Live 12 Clip MIDI Tools (`.amxd`)**: Thin Node-for-Max tools importing `@amadeus/ts` + `@barry/ts` WASM directly inside Live 12's Clip View **Generate** & **Transform** tabs (e.g., *Harmonize Selection via Barry 6th-Dim*, *Solve Fux Species Counterpoint*, *Generate Bebop Line Over Clip Chords*).
- **Ableton Link (`ableton-link-rs`), OSC (`rosc`) & MTS-ESP Master**: Lock browser and CLI jam sessions to LAN DAWs/hardware via Link + local WebSocket bridge; emit live harmonic telemetry (`/barry/chord`, `/barry/borrow`, `/amadeus/tonnetz`) over OSC; broadcast microtonal Scala/JI tables cleanly across DAW synths via `mts-esp-master` without colliding with vibrato pitch bends.
- **ReaLJam-Style Concurrent Anticipation & Kingstone/TILF Interactive Trainer**: Evolve `practice.html` beyond strict 4-bar turn-taking into concurrent adaptive accompaniment (reacting to player MIDI velocity, density, and phrase endings with a 1-bar visual harmonic lookahead), paired with an interactive SVG guitar fretboard & piano drill coach for Barry's Drop-2/Drop-3 cycles, 10-chord routines, and half-step parity drills with spaced-repetition mastery.
- **Corpus-Scale MIR Upgrade in `amadeus`**: Polyphonic voice separation (Chew & Wu **VoSA**), Viterbi/HMM harmonic-rhythm chord segmentation, **Chew Spiral Array** 3D tonal centroid & tension curves, **Tymoczko OPTIC** orbifold visualizer, `rayon` multi-threaded batch corpus runner, and zero-copy NumPy/Arrow note-array exports in `amadeus-py`.

### Horizon 3 — Corpus Science, Live-Coding Ecosystem & Constrained Symbolic-Neural Synthesis *(Long-Term)*
- **The Dual-Lens Century-of-Jazz & Classical Corpus Benchmark**: Run `amadeus` + `barry` Dual-Lens + Weimar MLU analysis across open classical corpora (KernScores, DCML Annotated Beethoven/Mozart) and user-local jazz corpora (Weimar Jazz Database `wjazzd.db`, Impro-Visor `.ls`) to empirically test Barry Harris's "Theory of Theories" parsimony claims across 300 years of Western and Jazz harmony.
- **Dual-Geometry Interactive Pedagogy & Harmonic Live-Coding**: Fuse HexaChord/TonnetzViz with Barry's 4D $Q_4$ Diminished Hypercube into one synchronized interactive canvas; publish an official `@strudel/core` bridge and Glicol-inspired click-free live-coding mode where patterns obey exact enharmonic voice-leading and Barry parity invariants.
- **Constrained Symbolic-Neural Co-Improviser & MIR Verifier**: Keep `amadeus-core` and `barry-core` 100% deterministic, tiny, and explainable, while enabling optional out-of-core `ONNX`/`Candle` neural sidecars for expressive swing micro-timing, ReaLJam anticipation, or audio-to-MIDI chord/voice inference — where our deterministic Rust engines act as the **hard symbolic verifier, constrained decoder, and musical explanation layer**.
- **Next-Gen Music Standards**: Native **MIDI 2.0 UMP** (32-bit per-note pitch & attributes), full **MEI** score round-trip, Lewin **Klumpenhouwer Networks (K-nets)**, and an optional `amadeus-xenharmonic` crate for N-EDO Moment-of-Symmetry (MOS) & Wilson lattices.
