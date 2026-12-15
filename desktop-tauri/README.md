# Barry + Amadeus Studio — Tauri v2 Native Desktop & iPad Companion (`v1.0.0`, Wave 5E.2)

Lightweight (`<15 MB`) native desktop (macOS Universal `.dmg`/`.app`, Windows `.msi`, Linux `.AppImage`/`.deb`) and iPadOS (`cargo tauri ios build`) companion shell wrapping all **12 interactive Barry + Amadeus WebAssembly studios** (`../packages/barry-ts/demo`).

## Architecture Highlights
- **Zero-Bloat Native Shell**: Reuses the exact `barry_wasm_bg.wasm` + `49.8 KB` 6-bus `amadeus_worklet.wasm` engine already verified in Chrome, avoiding Electron's `~180 MB` Chromium runtime.
- **Offline Workspace Isolation**: `desktop-tauri` is intentionally listed in `exclude` inside root `Cargo.toml` so offline Rust builds of `barry-core`, `barry-cli`, `barry-wasm`, `barry-mcp`, `barry-ml`, `barry-plug`, and `barry-py` never require downloading Tauri crates.
- **Native Hardware & Localhost Bridges**:
  - **CoreMIDI / ALSA / WinMM**: Web MIDI API works natively in WebView, and optional Rust Tauri commands can bind `barry-core` + `barry-mcp` directly to OS MIDI ports.
  - **Ableton Link + OSC Bridge**: CSP explicitly permits opt-in loopback connections to `ws://127.0.0.1:9123` (`tools/link-osc-bridge.mjs`), `ws://127.0.0.1:9125` (`tools/jam-signaling-relay.mjs`), and `http://127.0.0.1:9124` (`barry-ml-sidecar`).

## Packaging Commands (Online Environment)

```bash
# 1. Ensure fresh v1.0.0 WASM binaries exist
wasm-pack build crates/barry-wasm --target web --out-dir ../../packages/barry-ts/pkg

# 2. Install Tauri v2 CLI once
cargo install tauri-cli --version "^2"

# 3. Build macOS / Windows / Linux native installer (<15 MB)
cd desktop-tauri
cargo tauri build

# 4. Build iPadOS companion (macOS with Xcode)
cargo tauri ios init
cargo tauri ios build
```
