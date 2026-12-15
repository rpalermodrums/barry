#!/usr/bin/env bash
set -euo pipefail

# Build and bundle `barry-plug` into native `.clap` and `.vst3` DAW plugin bundles.
# Outputs: dist/plugins/BarryHarrisMidiFX.clap and dist/plugins/BarryHarrisMidiFX.vst3

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PLUG_DIR="${ROOT_DIR}/crates/barry-plug"
OUT_DIR="${ROOT_DIR}/dist/plugins"
PLUGIN_NAME="BarryHarrisMidiFX"

echo "==> Building barry-plug (release)..."
cargo build --release --manifest-path "${PLUG_DIR}/Cargo.toml"

mkdir -p "${OUT_DIR}"

OS="$(uname -s)"
if [[ "${OS}" == "Darwin" ]]; then
  LIB_PATH="${PLUG_DIR}/target/release/libbarry_plug.dylib"
  if [[ ! -f "${LIB_PATH}" ]]; then
    echo "error: expected built library at ${LIB_PATH}" >&2
    exit 1
  fi

  # 1. macOS CLAP bundle
  CLAP_BUNDLE="${OUT_DIR}/${PLUGIN_NAME}.clap"
  rm -rf "${CLAP_BUNDLE}"
  mkdir -p "${CLAP_BUNDLE}/Contents/MacOS"
  cp "${LIB_PATH}" "${CLAP_BUNDLE}/Contents/MacOS/${PLUGIN_NAME}"
  cat > "${CLAP_BUNDLE}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>${PLUGIN_NAME}</string>
  <key>CFBundleIdentifier</key><string>dev.ryanpalermo.barry-plug.clap</string>
  <key>CFBundleName</key><string>Barry Harris MIDI-FX</string>
  <key>CFBundlePackageType</key><string>BNDL</string>
  <key>CFBundleShortVersionString</key><string>1.0.0</string>
  <key>CFBundleVersion</key><string>1.0.0</string>
</dict></plist>
EOF

  # 2. macOS VST3 bundle
  VST3_BUNDLE="${OUT_DIR}/${PLUGIN_NAME}.vst3"
  rm -rf "${VST3_BUNDLE}"
  mkdir -p "${VST3_BUNDLE}/Contents/MacOS"
  cp "${LIB_PATH}" "${VST3_BUNDLE}/Contents/MacOS/${PLUGIN_NAME}"
  cat > "${VST3_BUNDLE}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>${PLUGIN_NAME}</string>
  <key>CFBundleIdentifier</key><string>dev.ryanpalermo.barry-plug.vst3</string>
  <key>CFBundleName</key><string>Barry Harris MIDI-FX</string>
  <key>CFBundlePackageType</key><string>BNDL</string>
  <key>CFBundleShortVersionString</key><string>1.0.0</string>
  <key>CFBundleVersion</key><string>1.0.0</string>
</dict></plist>
EOF
  echo "==> Bundled macOS plugins:"
  echo "    ${CLAP_BUNDLE}"
  echo "    ${VST3_BUNDLE}"
elif [[ "${OS}" == "Linux" ]]; then
  LIB_PATH="${PLUG_DIR}/target/release/libbarry_plug.so"
  cp "${LIB_PATH}" "${OUT_DIR}/${PLUGIN_NAME}.clap"
  ARCH="$(uname -m)"
  VST3_BIN="${OUT_DIR}/${PLUGIN_NAME}.vst3/Contents/${ARCH}-linux"
  mkdir -p "${VST3_BIN}"
  cp "${LIB_PATH}" "${VST3_BIN}/${PLUGIN_NAME}.so"
  echo "==> Bundled Linux plugins in ${OUT_DIR}"
else
  echo "Unsupported OS for bash bundler: ${OS} (use cargo xtask or copy barry_plug.dll manually on Windows)" >&2
  exit 1
fi
