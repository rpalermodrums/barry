# Lockstep `v1.0.0` GA Release Checklist (`amadeus` + `barry`)

> **Governance:** Implements **ADR-013** (Unified Tri-Target Flagship — `crates.io` + PyPI + npm in Lockstep across all **20 Rust crates**, including `amadeus-corpus`, `amadeus-mcp`, `amadeus-ml`, `barry-mcp`, `barry-ml`, `@barry-jazz/strudel` & `amadeus-xenharmonic`), **ADR-010** (weight-free core + out-of-core ML sidecars), **ADR-007** (Native `nih-plug` CLAP + VST3 DAW MIDI-FX bundles), **Tauri v2 Desktop/iPad Companion**, and **ADR-014** (Clean-Room `MIT OR Apache-2.0` provenance audit).

Because `barry` depends on `amadeus` (`amadeus-core`, `amadeus-score`, `amadeus-io`, `amadeus-audio`), releases **must** publish `amadeus` first and `barry` second in strict topological order.

---

## 1. Pre-Flight Quality & Clean-Room Gate (Both Repos)

Run these checks locally and confirm GitHub Actions `.github/workflows/ci.yml` is green on `main` before tagging:

### `amadeus` Pre-Flight
```bash
cd /path/to/amadeus
RUSTFLAGS="-D warnings" cargo clippy --workspace --all-targets
RUSTFLAGS="-D warnings" cargo test --workspace
RUSTFLAGS="-D warnings" cargo clippy --manifest-path crates/amadeus-worklet/Cargo.toml --all-targets
RUSTFLAGS="-D warnings" cargo test --manifest-path crates/amadeus-worklet/Cargo.toml
RUSTFLAGS="-D warnings" cargo clippy --manifest-path crates/amadeus-plug/Cargo.toml --all-targets
RUSTFLAGS="-D warnings" cargo test --manifest-path crates/amadeus-plug/Cargo.toml
PYO3_PYTHON=$(which python3) RUSTFLAGS="-D warnings" cargo clippy --manifest-path crates/amadeus-py/Cargo.toml --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

### `barry` Pre-Flight
```bash
cd /path/to/barry
RUSTFLAGS="-D warnings" cargo clippy --workspace --all-targets
RUSTFLAGS="-D warnings" cargo test --workspace
RUSTFLAGS="-D warnings" cargo clippy --manifest-path crates/barry-plug/Cargo.toml --all-targets
RUSTFLAGS="-D warnings" cargo test --manifest-path crates/barry-plug/Cargo.toml
PYO3_PYTHON=$(which python3) RUSTFLAGS="-D warnings" cargo clippy --manifest-path crates/barry-py/Cargo.toml --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo run -p barry-cli -- benchmark-corpus
node packages/barry-strudel/test/smoke.mjs
```

### Clean-Room & Provenance Gate (ADR-014)
- [ ] Verify `license = "MIT OR Apache-2.0"` across every `Cargo.toml`, `pyproject.toml`, and `package.json`.
- [ ] Confirm zero bundled copyrighted melodies, Real Book PDFs, iReal forum packs, WJazzD SQLite files, or third-party `.sf2` binaries in `git ls-files`.
- [ ] Confirm zero reverse dependencies on external `AGPL-3.0` repos (such as `pocket`).
- [ ] Verify all **12 interactive HTML studios** (including `jam.html`, `geometry.html` & offline PWA `sw.js`/`manifest.webmanifest`) load with `0` console errors and `0` failed network requests (`python3 -m http.server 8089 --bind 127.0.0.1`).

---

## 2. Version Lockstep Audit (`1.0.0`)

Verify that every manifest carries `version = "1.0.0"` and complete `crates.io` metadata (`description`, `license`, `repository`, `keywords`, `categories`):

| Repository | Manifests to Verify |
|---|---|
| **`amadeus`** (13 crates) | `Cargo.toml` (`[workspace.package]`), `pyproject.toml` (`amadeus-music`), `packages/amadeus-ts/package.json` (`@rpalermodrums/amadeus`), `scripts/bundle-plugins.sh`, `crates/amadeus-{xenharmonic,corpus,mcp,ml,worklet,plug,py}/Cargo.toml` |
| **`barry`** (7 crates + Tauri) | `Cargo.toml` (`[workspace.package]`, plus versioned `amadeus-* = { version = "1.0.0", path = "..." }`), `pyproject.toml` (`barry-harmony`), `packages/barry-ts/package.json` (`@rpalermodrums/barry`), `packages/barry-strudel/package.json` (`@barry-jazz/strudel`), `desktop-tauri/{Cargo.toml,tauri.conf.json}`, `scripts/bundle-plugins.sh`, `crates/barry-{mcp,ml,plug,py}/Cargo.toml` |

---

## 3. Target 1 — `crates.io` Publishing (Topological Order)

Dry-run every crate before publishing (`cargo publish --dry-run`):

### Step 3A: `amadeus` Crates
```bash
cd /path/to/amadeus
cargo publish -p amadeus-core
# Wait ~30s for crates.io index propagation
cargo publish -p amadeus-xenharmonic
cargo publish -p amadeus-score
cargo publish -p amadeus-io
cargo publish -p amadeus-audio
cargo publish -p amadeus-corpus
cargo publish -p amadeus-ml
cargo publish -p amadeus-mcp
cargo publish -p amadeus-cli
cargo publish -p amadeus-wasm
```

### Step 3B: `barry` Crates
```bash
cd /path/to/barry
cargo publish -p barry-core
# Wait ~30s for crates.io index propagation
cargo publish -p barry-ml
cargo publish -p barry-mcp
cargo publish -p barry-cli
cargo publish -p barry-wasm
```

> **Note:** `amadeus-py`, `barry-py`, `amadeus-plug`, `barry-plug`, and `amadeus-worklet` are cdylib/extension targets distributed via PyPI, GitHub Releases (`.clap`/`.vst3`), and npm (`amadeus_worklet.wasm`), not `crates.io`.

---

## 4. Target 2 — PyPI Wheels (`maturin` `abi3-py311`)

Build & verify cross-platform `abi3` wheels (macOS arm64/x86_64, Linux `manylinux`, Windows x64) via `maturin` (or GitHub Actions `PyO3/maturin-action`):

```bash
# 1. amadeus-music
cd /path/to/amadeus
maturin build --release --strip
# Smoke test wheel in a clean venv, verify `import amadeus` & `.pyi` typing stubs
maturin upload target/wheels/amadeus_music-1.0.0-*.whl

# 2. barry-harmony
cd /path/to/barry
maturin build --release --strip
# Smoke test wheel in a clean venv, verify `import barry` & `.pyi` typing stubs
maturin upload target/wheels/barry_harmony-1.0.0-*.whl
```

---

## 5. Target 3 — npm + WebAssembly Packages

Rebuild fresh release WASM bundles (including the 49.8 KB 6-bus zero-alloc `amadeus_worklet.wasm` v2), compile TypeScript definitions, and publish all three npm packages:

```bash
# 1. @rpalermodrums/amadeus
cd /path/to/amadeus
cargo build --manifest-path crates/amadeus-worklet/Cargo.toml --target wasm32-unknown-unknown --release
cp crates/amadeus-worklet/target/wasm32-unknown-unknown/release/amadeus_worklet.wasm packages/amadeus-ts/pkg/amadeus_worklet.wasm
wasm-pack build crates/amadeus-wasm --target web --out-dir ../../packages/amadeus-ts/pkg
cd packages/amadeus-ts
npm run build:ts
npm pack --dry-run
npm publish --access public

# 2. @rpalermodrums/barry
cd /path/to/barry
wasm-pack build crates/barry-wasm --target web --out-dir ../../packages/barry-ts/pkg
cd packages/barry-ts
npm run build:ts
npm pack --dry-run
npm publish --access public

# 3. @barry-jazz/strudel
cd /path/to/barry/packages/barry-strudel
node test/smoke.mjs
npm pack --dry-run
npm publish --access public
```

Confirm both npm tarballs include `dist/`, `pkg/*.wasm`, `pkg/*.js`, `pkg/*.d.ts`, `README.md`, and `LICENSE-*` — and exclude `.DS_Store` or local scratch files.

---

## 6. Target 4 — Native DAW Plugins (`.clap` & `.vst3` Bundles)

Package standalone `nih-plug` MIDI-FX bundles for macOS / Linux / Windows using each repo's bundling script:

```bash
# 1. amadeus-plug (.clap + .vst3)
cd /path/to/amadeus
./scripts/bundle-plugins.sh

# 2. barry-plug (.clap + .vst3)
cd /path/to/barry
./scripts/bundle-plugins.sh
```

### macOS Signing, Notarization & DAW Smoke Test
- [ ] Codesign `.clap` and `.vst3` bundles with Developer ID Application certificate (`codesign --force --deep --options runtime --timestamp --sign "$DEV_ID" ...`).
- [ ] Notarize zipped archives via `xcrun notarytool submit ... --wait` and staple (`xcrun stapler staple`).
- [ ] Validate plugin scanning & live MIDI pass-through (zero stuck notes, CC123 All Notes Off, mode switch mid-chord) in at least two DAWs (Reaper, Bitwig Studio, Ableton Live, or Logic Pro via AU wrapper).
- [ ] Verify `.github/workflows/plugins.yml` passes across `macos-latest` (Universal `aarch64`+`x86_64`), `ubuntu-latest`, and `windows-latest`, attaching checksummed `.zip` archives (`SHA256SUMS.txt`) and optional `desktop-tauri` installers (see [`desktop-tauri/README.md`](../desktop-tauri/README.md)) to GitHub Releases `v1.0.0` on both repositories.

---

## 7. Post-Release Tagging & Verification

```bash
# Tag & push both repositories after all registries report green
git -C /path/to/amadeus tag -a v1.0.0 -m "amadeus v1.0.0 GA" && git -C /path/to/amadeus push origin v1.0.0
git -C /path/to/barry   tag -a v1.0.0 -m "barry v1.0.0 GA"   && git -C /path/to/barry   push origin v1.0.0
```

- [ ] Smoke-install fresh packages in a scratch environment (`cargo add amadeus-core amadeus-xenharmonic amadeus-corpus amadeus-mcp amadeus-ml barry-core barry-mcp barry-ml`, `pip install amadeus-music barry-harmony`, `npm i @rpalermodrums/amadeus @rpalermodrums/barry @barry-jazz/strudel`).
- [ ] Verify GitHub Releases contain changelog highlights, Four-Century *Theory of Theories* Monograph ([`docs/theory-of-theories-monograph.md`](./theory-of-theories-monograph.md)), MCP & Sidecar guide ([`docs/mcp-and-sidecars.md`](./mcp-and-sidecars.md)), empirical Dual-Lens benchmark summary ([`docs/dual-lens-benchmark.md`](./dual-lens-benchmark.md)), Open Educator Curriculum Kits ([`docs/curriculum/README.md`](./curriculum/README.md)), and plugin bundle checksums.
