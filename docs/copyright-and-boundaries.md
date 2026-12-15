# Copyright, Corpus Provenance & Repository Boundaries (ADR-014)

`barry` (alongside its companion general-theory engine `amadeus`) is built to remain a **100% clean-room, permissively licensed (`MIT OR Apache-2.0`)** symbolic music theory, practice, and arranging engine.

---

## 1. Clean-Room Core & Zero Bundled Copyrighted Works

- **Harmonic progressions only**: Under established music copyright norms, standard chord progressions (e.g., 12-bar blues, Rhythm Changes, modal vamps, and `ii–V–I` harmonic forms) are uncopyrightable functional grammar. Built-in templates in `crates/barry-core/src/standards.rs` and `crates/barry-core/src/chart.rs` store **chord changes only**, never copyrighted melodies, lyrics, or proprietary engravings.
- **Original CC0 pedagogical contrafacts**: Whenever a built-in study includes a melody (`melody: Some(...)` in `standards.rs` or `solo_piano.rs`), it is strictly an **original CC0 pedagogical Barry Harris guide-tone contrafact** authored for demonstrating Drop-2/Drop-3 6th-diminished harmonization, contrary motion, and voice-leading. Every `JazzStandard` carries an explicit `provenance` metadata field audited by automated tests.
- **Zero bundled third-party datasets**: `barry` never bundles Real Book PDFs, iReal Pro forum packs, Impro-Visor's imaginary book, or Weimar Jazz Database (`WJazzD`) transcription files inside Git or published packages.

---

## 2. User Bring-Your-Own (BYO) Runtime Importers

Musicians and researchers can load their own legally owned charts, scores, and datasets at runtime without bundling copyrighted material in `barry`:

| Format | Module | Runtime Boundary |
|---|---|---|
| **iReal Pro (`irealb://` / `irealbook://`)** | `barry-core::chart_interop` | Pure client-side parser/exporter (`obfusc50`); users paste their own URLs or export their own progressions. |
| **Impro-Visor (`.ls`)** | `barry-core::chart_interop` | Pure S-expression parser/exporter; users supply their own `.ls` files locally. |
| **Standard MIDI (`.mid`), MIDI 2.0 UMP (`.midi2`), MTS (`.syx`) & MusicXML 4.0** | `amadeus-io` / `barry-core::dual_lens` | Decoded & encoded entirely locally in Rust/WASM/Python; never uploaded or redistributed. |
| **ABC 2.1 (`.abc`), MEI 5.0 (`.mei`), Humdrum `**kern` & RomanText (`.rntxt`)** | `amadeus-io` / `amadeus-corpus` | Zero-dependency local parsers & converters; `amadeus-corpus` pairs a built-in **32-work clean-room / public-domain Four-Century corpus** (`1550–1975`) with BYO directory or `.json`/`.csv` batch scanning (`barry monograph --byo`). |
| **Polyphonic Audio (`.wav` / PCM)** | `amadeus-ml` / `barry-mcp` | Transcribed locally out-of-core via CQT + Klapuri overtone peeling (`PS13s1` → `VoSA` → MusicXML 4.0 / `.abc`) with zero bundled neural model weights (ADR-010). |
| **Local SoundFont2 (`.sf2`)** | `amadeus-audio` (`sf2` feature) / `barry-wasm` | Zero-asset DSP is the default; users may opt-in to load a local `.sf2` file in browser memory via `setJamSoundFont`. |
| **Research Corpora (e.g., WJazzD)** | Optional external CLI/Python adapters | Users download non-commercial research datasets (`CC BY-NC-SA`) themselves and pass paths at runtime; `barry`'s `MIT OR Apache-2.0` core stays clean. |

---

## 3. Architectural & Licensing Decoupling (`amadeus` / `barry` vs. `pocket`)

`amadeus` and `barry` are **strictly decoupled** from audio-evidence / DAW-set tools such as `pocket`:

- **License boundary**: `amadeus` and `barry` are dual-licensed **`MIT OR Apache-2.0`** for maximum ecosystem adoption across Rust (`crates.io`), Python (`PyPI`), and Web/TypeScript (`npm`). Neither crate imports, depends on, or links against `AGPL-3.0` repositories.
- **Standard interchange contracts only**: Any downstream tool (DAWs, AI agents, live-coding environments like `@strudel/core`, research notebooks, or `pocket`) may consume `amadeus` or `barry` strictly through public standard formats and bindings:
  - Standard MIDI / Microtonal MPE MIDI (`.mid`), Native MIDI 2.0 UMP (`.midi2`), 408-byte MTS (`.syx`), `<64 B` WebRTC `jam_packet`, & 10-Channel Web MIDI Out
  - MusicXML 4.0 / ABC 2.1 (`.abc`) / MEI 5.0 (`.mei`) / `**kern` / RomanText (`.rntxt`) / `irealb://` / `.ls`
  - JSON Rational Timelines (`serde`) & Model Context Protocol (`2024-11-05`) JSON-RPC 2.0 (`amadeus-mcp` & `barry-mcp`)
  - Official CLI, PyO3 wheels, and WASM/TS npm packages
- **Zero reverse dependencies**: Neither `amadeus` nor `barry` encodes DAW-specific state, private project paths, audio recordings, or external repo assumptions.
