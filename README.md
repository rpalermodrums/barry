# `barry`

A mathematically rigorous, rule-complete **Barry Harris Harmonic & Melodic Superset** built cleanly atop [`amadeus`](../amadeus), with pure-Rust core plus **Python (`PyO3` / `maturin`)**, **WebAssembly (`wasm-bindgen` / `tsify`)**, and **TypeScript** bindings, and immediate jazz-swing audio auditioning.

Named after **Barry Harris**.

## Architecture

- **`crates/barry-core`**: Pure Rust Barry Harris engine built in tandem across both pillars:
  - **Harmonic Pillar**: Chromatic Genesis (1 chromatic $\to$ 2 whole-tone $\to$ 3 diminished parents $\to$ 6 tritones), the 16-vertex $Q_4$ Diminished Hypercube & Family of Four Dominants ("Four Brothers"), the Four Scales of Chords (`Maj6 Dim`, `Min6 Dim`, `Dom7 Dim`, `Dom7b5 Dim`), chord-to-6th-diminished mapping (*Important Minor*, *Tritone's Minor*, etc.), 1/2/3-note borrowing generator & analytical chord decomposition, and horizontal movement (parallel, contrary, partial-voice, Viterbi DP melody harmonizer).
  - **Melodic Pillar**: Verified rhythmic parity engine (descending half-step rules across Major, Dominant, and Minor), octave-drop pivots, chords-up/scale-down, 5-4-3-2 degree triggers, chromatic enclosures, and deterministic multi-bar bebop line generation.
  - **Analysis & Reharmonization**: Bebop line rule auditor (flags parity breaks and proposes minimal half-step repairs), progression analyzer, and multi-candidate Barry Harris reharmonizer.
- **`crates/barry-cli`**: Instant terminal audition for 6th-diminished cycles, borrowings, harmonizations, and swinging bebop lines.
- **`crates/barry-py`**: Single-import Python superset package re-exporting `amadeus` primitives cleanly.
- **`crates/barry-wasm` & `packages/barry-ts`**: WebAssembly + TypeScript superset SDK with Web Audio swing player.

## License

Dual-licensed under **MIT OR Apache-2.0**.
