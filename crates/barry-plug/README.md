# `barry-plug` — Native CLAP & VST3 Barry Harris MIDI-FX Plugin (ADR-007)

Real-time native DAW MIDI-FX plugin powered directly by `barry-core` via [`nih-plug`](https://github.com/robbert-vdh/nih-plug) (zero GUI dependencies, cross-platform macOS / Linux / Windows).

## Features
- **Tonic**: `C` through `B`
- **Scale Kind**: `Major 6th-Dim`, `Minor 6th-Dim`, `Dom 7th-Dim`, `Dom 7b5-Dim`
- **Barry Modes**:
  1. `Drop-2 6th-Dim Harmonizer` — instant alternating Tonic-6th ↔ Passing-Dim7 harmonization (chromatic passing Dim7 on non-scale notes)
  2. `1-Note Borrow` — real-time 1-note Barry Harris borrowing
  3. `2-Note Borrow` — real-time 2-note Barry Harris borrowing
  4. `5-Horn Supersax Block` — Lead + 3 clean Barry 6th-Dim inner horns + Baritone Sax `-8va` double
  5. `Half-Step Scale Snap` — snaps live input cleanly onto Barry's 8-note 6th-Diminished scale
- **Spread**: `Close`, `Drop-2`, `Drop-3`, `Drop-2&4`
- **Zero Stuck Notes**: Deterministic per-channel `(ch, input_midi) -> [emitted_notes]` NoteOff tracking even when switching modes mid-chord.

## Build & Bundle

### Type-Check & Unit Tests
```bash
cargo check --manifest-path crates/barry-plug/Cargo.toml
cargo test --manifest-path crates/barry-plug/Cargo.toml
```

### Build Release Library (`.dylib` / `.so` / `.dll`)
```bash
cargo build --release --manifest-path crates/barry-plug/Cargo.toml
```

### Package `.clap` & `.vst3` Bundles (Ableton Live / Logic / Reaper / Bitwig)
Use `nih-plug`'s standard bundler (`cargo-nih-plug` or `nih_plug_xtask`):
- **CLAP**: Copy/rename the compiled `libbarry_plug.dylib` (macOS) into `Barry Harris MIDI-FX.clap/Contents/MacOS/Barry Harris MIDI-FX` (or install via `nih_plug_xtask::bundle`) and place in `~/Library/Audio/Plug-Ins/CLAP/`.
- **VST3**: Bundle as `Barry Harris MIDI-FX.vst3` and place in `~/Library/Audio/Plug-Ins/VST3/`.
- Load as a MIDI Effect / Instrument track feeding any Rhodes, Piano, or Brass/Sax virtual instrument in Ableton Live, Bitwig Studio, or Reaper.
