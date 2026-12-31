# Changelog

All notable changes to **Barry** are documented in this file.

## Unreleased

### Added

- **Melody-led nocturnal reharmonization (`barry-core::nocturnal`, `barry nocturnal`, MCP `barry_nocturnal_reharm`):** per-window sixth-diminished, borrowed-diminished, Phrygian `bII/V` and extended-dominant upper-structure candidates that are voiced and audited against the lead melody; any voicing placing a semitone or `b9` (13 semitones) under a sustained or strong-beat melody note is rejected (explicit `passing` notes excepted). Honors an optional fixed bass pitch per window.
- **Vocal-pocket scorer (`score_vocal_pocket_clarity`):** penalizes dense `C3..C4` clusters and voices crowding the active melody inside the `300–2500 Hz` vocal register, and rewards `sub bass + chest anchor (110–250 Hz) + open upper` voicings with smooth voice leading.
- **Syncopated pluck realizer (`realize_pluck_pattern`):** `EeAndAhOffbeat` (`+0.25/+0.50/+0.75` 16ths, silent downbeat except phrase-start anchors) and `TwoStepPluck` (`+0.0/+1.5/+3.0` per bar, `+0.0/+1.25` per half-bar).
- `barry-mcp` now exposes 11 tools.

## 1.0.0

General Availability release (`v1.0.0`) of **Barry** (`MIT OR Apache-2.0`): a formally verified Rust, WebAssembly, Python, Strudel, Desktop, and DAW MIDI-FX superset built cleanly atop `amadeus-core` formalizing Barry Harris's sixth-diminished harmonic and melodic system.

### Highlights

- **Formalized `Q₄` Diminished Hypercube & Dual Genesis (`barry-core`):** Exhaustively tested 3-Parent (`D₀`, `D₁`, `D₂`) and 4-Augmented genesis yielding the 48-vertex `Q₄` voice-lowering hypercube, Bipolar `{-1, 0, +1}⁴` Thelonious Monk retained-borrow X-Ray, 6 Scales of Chords, Alan Kingstone Drop-2 guitar frames, Movement DSL, rhythmic-parity bebop line construction, PCFG solo grammar, Weimar Jazz Database MLU extraction, and 32-work Dual-Lens comparative analysis against functional Roman/PLR theory.
- **Hard-Masked Symbolic Sidecar & Agent MCP Server (`barry-ml`, `barry-mcp`, `barry-cli`):** `< 32 KB` `ConstrainedMarkovSidecar` hard-masked at every step by `barry-core`'s sixth-diminished lattice (`guard_verified: true`), 10 deterministic JSON-RPC 2.0 MCP tools (`barry-mcp`), and 23 CLI subcommands (`barry`) supporting `irealb://` and Impro-Visor `.ls` lead sheets.
- **Browser PWA Studios, Strudel Bridge, Python Superset, Tauri & Native DAW Plugins (`barry-wasm`, `@barry-jazz/strudel`, `barry-py`, `desktop-tauri`, `barry-plug`):** Offline-capable browser studios including the `< 2 KB/s` WebRTC MIDI 2.0 collaborative Jam Room (`jam.html`), 6-stem Endless Jazz Radio & MPC chopper, live CQT microphone Voicing X-Ray & Trading-4s coach, 3D Spiral ↔ 4D `Q₄` Dual-Geometry explorer, publishable `@barry-jazz/strudel` live-coding combinators, single-import `barry-harmony` PyO3 wheel, `< 15 MB` Tauri v2 companion, and 60 fps `nih-plug` CLAP & VST3 MIDI-FX plugins.
