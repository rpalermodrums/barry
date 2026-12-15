# `@rpalermodrums/barry` (`v1.0.0`)

TypeScript + WebAssembly SDK and **10 offline-capable PWA browser studios** (linked with [`@rpalermodrums/amadeus`](../../../amadeus/packages/amadeus-ts) into a 12-studio suite) for the [`barry`](../../README.md) Barry Harris 6th-Diminished & Modern Jazz engine.

## Highlights

- **Single-Import Superset SDK (`src/index.ts`)**: Typed ESM bindings over `crates/barry-wasm` covering Chromatic & Dual Genesis ($Q_4$ hypercube), all 6 Scales of Chords, 1/2/3-note & Monk retained-borrow X-Ray, rhythmic-parity bebop lines, Weimar MLU & Impro-Visor PCFG, `irealb://` & `.ls` chart parsing, 2-hand Piano Masters & 5-Horn Supersax, Dual-Lens GTTM/Schenkerian vs Barry 3-Parent reduction, polyphonic `.wav` transcription, 32-work Four-Century Monograph, `barry-mcp` JSON-RPC 2.0, hard-masked `barry-ml` phrase generation, and `<0.5 ms`/bar 6-bus streaming (`generateJamBarSlice` / `jamRoomBarFrame`).
- **10 Interactive Offline-Capable Browser Studios (`demo/`)**: `radio.html`, `jam.html` (WebRTC symbolic MIDI 2.0 UMP Jam Room), `practice.html` (Web MIDI + YIN Mic + Polyphonic CQT Voicing X-Ray + SM-2 Trainer + Guitar), `geometry.html` (Tonnetz + 3D Spiral Array + 4D $Q_4$), `dual-lens.html` (`.wav` Transcriber + GTTM + ABC/MEI + `BarryPlug` GUI), `rosetta.html`, `story.html`, `index.html` (Pro Studio + Live MCP & Sidecar Lab), `vision.html`, and `questions.html`.

## Build

```bash
# From the barry repository root:
wasm-pack build crates/barry-wasm --target web --out-dir ../../packages/barry-ts/pkg
cd packages/barry-ts && npm run build:ts
```

## License

Dual-licensed under **MIT OR Apache-2.0**.
