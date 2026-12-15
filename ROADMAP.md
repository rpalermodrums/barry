# Multi-Phase Build Tracker: `amadeus` & `barry` (`v1.0.0` GA)

> All foundational Phases 1–5 plus Horizons 2–5 (**`v1.0.0` GA Lockstep** across all 13 `amadeus` crates and 7 `barry` crates — 20 Rust crates, 175 passing Rust tests, 17 `proptest` adversarial fuzz suites, 20 MCP tools, 12 offline-capable PWA studios, 6-Bus `AudioWorklet` v2, native CLAP/VST3 MIDI-FX plugins with 60 FPS `Editor` GUIs & `MTS-ESP`, and `<15 MB` Tauri v2 companion scaffold) are complete. See [`docs/roadmap-horizons-4-5.md`](./docs/roadmap-horizons-4-5.md) for the detailed wave-by-wave delivery tracker.

## Phase 1 — `amadeus` Core + Immediate Auditioning (`amadeus-core`, `amadeus-io`, `amadeus-audio`, `amadeus-cli`)
- [x] Scaffold `amadeus` (`../amadeus`) and `barry` Cargo workspaces
- [x] `amadeus-core`: `error.rs`, `pitch.rs` ($SL_2(\mathbb{Z})$ fifths-octave lattice + `Interval` algebra), `pcset.rs` (12-bit mask, all 224 Forte classes, `ToneRow`), `scales.rs`, `chords.rs`, `rhythm.rs` (`Rational`, `Meter`, `Timeline`), `tuning.rs` (12-TET, EDO, Pythagorean, 5-limit JI, Baroque well-temperaments, Scala `.scl`/`.kbm`)
- [x] `amadeus-core` tests: `proptest` algebraic group proofs, $SL_2(\mathbb{Z})$ bijection proofs, chord round-trip tests
- [x] `amadeus-io`: Pure-Rust MIDI & MPE MIDI (`midly`), MusicXML 4.0, Humdrum `**kern`, RomanText (`.rntxt`), LilyPond, and WAV (`hound`) codecs
- [x] `amadeus-audio`: Built-in zero-asset 7-patch studio synth, 4 drum grooves, room reverb, swing/strum/melody-boost/voice-mask renderer, native speaker playback (`rodio`/`cpal`), optional SoundFont2 (`rustysynth`)
- [x] `amadeus-cli` & workspace verification (`cargo test --workspace`, `wasm32-unknown-unknown` builds, CLI WAV/MIDI audition output)

## Phase 2 — `amadeus` Full Harmony, Voicing, Score DOM, AudioWorklet, DAW Plugin & Bindings
- [x] `amadeus-core`: `keys.rs`, `harmony.rs` (Classical & Jazz dialects), `voicing.rs` (`close`, `drop2`, `drop3`, `drop24`, `spread`, Neo-Riemannian `P/L/R`), `counterpoint.rs` (Viterbi voice leading + Fux 1st–5th Florid species), `figured_bass.rs`, `spelling.rs` (`PS13s1`), `instrument.rs`
- [x] `amadeus-score` (`Score -> Part -> Measure -> Voice -> ScoreItem`), `amadeus-worklet`, `amadeus-plug` (CLAP/VST3), `amadeus-py` (`PyO3` `abi3-py311` + `.pyi`), `amadeus-wasm` & `packages/amadeus-ts`

## Phase 3 — `barry` Tandem Core v1 (Harmonic + Melodic) + CLI Auditioning
- [x] `barry-core` Harmonic: `genesis.rs` (2 whole-tone, 3 dim & 4 aug parents, 16-vertex $Q_4$ hypercube, Four Brothers), `sixth_dim.rs` (all 6 Scales of Chords + chord-to-scale mapping + Important/Tritone's Minor), `borrowing.rs` (1/2/3-note borrows + Monk retained-borrow X-Ray)
- [x] `barry-core` Melodic: `melody.rs` (verified rhythmic-parity half-step engine, octave-drop pivots, chords-up/scale-down, chromatic enclosures)
- [x] `barry-cli`: Instant 6th-diminished cycles, borrows, and swinging bebop half-step lines
- [x] Exhaustive proofs: 48-vertex $Q_4$ classification, all 12-key diatonic borrowings, all 12-key/degree descending parity proofs

## Phase 4 — `barry` Tandem Core v2 (Movement, DP Harmonizer, Full Bebop Solver, Analysis, Reharm)
- [x] `barry-core` Harmonic: `movement.rs` (parallel, contrary, partial-voice, 2/3-voice reductions, Viterbi DP melody harmonizer)
- [x] `barry-core` Melodic: `pattern_5432` degree triggers + multi-bar `generate_bebop_line` solver + `TasteCritic` + Weimar MLU + Impro-Visor PCFG
- [x] `barry-core` Analysis & Reharm: `analysis.rs`, `reharm.rs`, Dual-Lens benchmark & CC0 pedagogical contrafacts

## Phase 5 — `barry` Python + WASM/TypeScript Superset Bindings & Web Studios
- [x] `barry-py`: Single-import `PyO3` superset re-exporting `amadeus` primitives + `.pyi` type stubs
- [x] `barry-wasm`, `packages/barry-ts`, & `packages/barry-strudel` (`@barry-jazz/strudel`)
- [x] Cross-repo lockstep CI (`.github/workflows/ci.yml` & `.github/workflows/plugins.yml`)

## Horizons 2–5 (`v0.2.0` → `v1.0.0` GA) — Complete
- [x] **Horizons 2 & 3 (`v0.2`–`v0.3`)**: Chew 3D Spiral Array, `VoSA` voice separation, `amadeus-xenharmonic` (`5..=128`-EDO, Erv Wilson MOS & CPS, Regular Temperaments), Native MIDI 2.0 UMP (`.midi2`), MTS `.syx` & OSC 1.0, Dual-Geometry studio (`geometry.html`), SM-2 Trainer, Concert Arcs & Guitar Solver
- [x] **Horizon 4 (`v0.4`–`v0.5`)**: 49.8 KB 6-Bus 32-Voice `amadeus-worklet` v2, Polyphonic CQT Mic & Voicing X-Ray Coach, 2-Hand Piano Masters & Multi-Chorus `MotifMemory`, GTTM/Schenkerian Structural Reduction (`reduction.rs` + `prolongation.rs`), `amadeus-score` v2 (`unroll_repeats`) + `.abc`/`.mei` 5.0, lock-free 60 FPS `nih-plug` `Editor` GUIs (`amadeus-plug` & `barry-plug`), and live `dlopen` `MTS-ESP` Master IPC
- [x] **Horizon 5 (`v0.6` → `v1.0.0` GA)**: `amadeus-mcp` & `barry-mcp` (20 deterministic JSON-RPC 2.0 tools), out-of-core `amadeus-ml` `.wav` transcriber & hard-masked `<32 KB` `barry-ml` sidecar (ADR-010), 12th Studio WebRTC Collaborative Jam Room (`jam.html` + `<64 B` `jam_packet`), 32-Work Four-Century *Theory of Theories* Monograph (`amadeus-corpus` + `monograph.rs`), 17 `proptest` adversarial fuzz suites, and `<15 MB` Tauri v2 companion scaffold (`desktop-tauri/`)
