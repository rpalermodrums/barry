# `barry-plug` — Native CLAP & VST3 Barry Harris MIDI-FX Plugin (`v1.0.0`, ADR-007)

Real-time native DAW MIDI-FX plugin powered directly by `barry-core` via [`nih-plug`](https://github.com/robbert-vdh/nih-plug) with a **lock-free 60 FPS native `Editor` GUI** (zero external GUI dependencies, zero audio-thread heap allocations, cross-platform macOS Universal / Linux / Windows).

## Features
- **Tonic**: `C` through `B`
- **All 6 Barry 6th-Diminished Scale Families**:
  1. `Major 6th-Dim` (`1 2 3 4 5 b6 6 7`)
  2. `Minor 6th-Dim` (`1 2 b3 4 5 b6 6 7`)
  3. `Melodic Minor 6th-Dim` (`1 2 b3 4 5 #5 6 7`)
  4. `Harmonic Minor 6th-Dim` (`1 2 b3 4 5 b6 b7 7`)
  5. `Dom 7th-Dim` (`1 2 3 4 5 b6 b7 7`)
  6. `Dom 7b5-Dim` (`1 2 3 4 b5 b6 b7 7`)
- **Barry Modes**:
  1. `Drop-2 6th-Dim Harmonizer` — instant alternating Tonic-6th ↔ Passing-Dim7 harmonization (chromatic passing Dim7 on non-scale notes)
  2. `1-Note Borrow` — real-time 1-note Barry Harris borrowing
  3. `2-Note Borrow` — real-time 2-note Barry Harris borrowing
  4. `5-Horn Supersax Block` — Lead + 3 clean Barry 6th-Dim inner horns + Baritone Sax `-8va` double
  5. `Half-Step Scale Snap` — snaps live input cleanly onto Barry's 8-note 6th-Diminished scale
- **Spread**: `Close`, `Drop-2`, `Drop-3`, `Drop-2&4`
- **Lock-Free 60 FPS Native `Editor` GUI (`src/gui.rs`)**:
  - Atomic `BarryGuiState` bitmasks updated with zero audio-thread allocations (`incoming_midi` → `output_midi`, active root/scale/mode, active $D_0/D_1/D_2$ Diminished Parent).
  - Dual pure-Rust renderers shared with `barry-core::plug_gui`: software RGBA framebuffer (`render_barry_plug_gui_rgba`) for DAW window blitting and scalable vector SVG (`render_barry_plug_gui_svg`) for browser previews (`demo/dual-lens.html`).
  - Visualizes the 4D→2D **$Q_4$ Diminished Hypercube** (16 vertices, 32 edges), 8-degree 6th-Dim pills, and live 2-octave incoming → harmonized keyboard strip.
- **Zero Stuck Notes**: Deterministic per-channel `(ch, input_midi) -> [emitted_notes]` NoteOff tracking with shared-tone refcounting even when switching modes mid-chord or receiving CC123 All Notes Off.

## Build, Test & Bundle

### Type-Check & Unit Tests
```bash
RUSTFLAGS="-D warnings" cargo clippy --manifest-path crates/barry-plug/Cargo.toml --all-targets
RUSTFLAGS="-D warnings" cargo test --manifest-path crates/barry-plug/Cargo.toml
```

### Package `.clap` & `.vst3` Bundles Locally (macOS / Linux)
```bash
./scripts/bundle-plugins.sh
```
Bundles are output to `dist/plugins/Barry Harris MIDI-FX.clap` and `dist/plugins/Barry Harris MIDI-FX.vst3`. Cross-platform CI release matrices (`macos-latest` Universal, `ubuntu-latest`, `windows-latest`) are automated in [`.github/workflows/plugins.yml`](../../.github/workflows/plugins.yml).
