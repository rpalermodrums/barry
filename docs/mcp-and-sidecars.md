# Agentic MCP Servers & Constrained Neural Sidecars (`v1.0.0`)

> **Plain-Language Summary:** Large language models routinely hallucinate enharmonic pitch spellings, parallel fifths, unplayable guitar stretches, and Barry Harris diminished parents. Shipped in Horizon 5 Waves 5A & 5B and locked into **`v1.0.0` GA**, `amadeus` and `barry` expose **20 deterministic Model Context Protocol (MCP) tools** across **`amadeus-mcp`** and **`barry-mcp`**, plus two optional out-of-core ML crates — **`amadeus-ml`** (polyphonic `.wav`/PCM audio-to-score transcription) and **`barry-ml`** (hard-masked bebop groove/motif co-pilot + local HTTP sidecar) — while keeping `amadeus-core` and `barry-core` **100% deterministic, `#![forbid(unsafe_code)]`, and weight-free ([ADR-010](./decisions.md))**.

---

## 1. Architecture & ADR-010 Symbolic-Guard Guarantees

```mermaid
flowchart LR
  subgraph Agents["AI Agents & Local Clients"]
    AG["Antigravity / Claude Desktop / Cursor\n(JSON-RPC 2.0 over stdio)"]
    WEB["Web Studios (WASM)\nindex.html · dual-lens.html · lab.html"]
    HTTP["Local HTTP Client\n127.0.0.1:9124 (CORS *)"]
  end

  subgraph MCP["Wave 5A · Official MCP Servers (#![forbid(unsafe_code)])"]
    AMCP["amadeus-mcp\n10 General-Theory Tools"]
    BMCP["barry-mcp\n10 Barry & Jazz Tools\n+ Resources + Prompts"]
  end

  subgraph ML["Wave 5B · Out-of-Core ML Sidecars (ADR-010)"]
    AML["amadeus-ml\nCQT + Klapuri Peeling\n→ PS13s1 → VoSA → Score v2\n(+ TranscriptionBackend trait)"]
    BML["barry-ml + barry-ml-sidecar\n<32 KB Factored Markov-Attention\nHard-Masked by 6th-Dim Lattice"]
  end

  subgraph Core["100% Pure, Deterministic, Weight-Free Core"]
    ACORE["amadeus-core + score + io\nSL2(Z) · Fux · PS13s1 · VoSA · GTTM"]
    BCORE["barry-core\n3 Parents · 6 Scales · validate_sidecar_output"]
  end

  AG --> AMCP & BMCP
  WEB --> AMCP & BMCP & AML & BML
  HTTP --> BML
  AMCP --> ACORE
  BMCP --> BCORE & AMCP & AML
  AML --> ACORE
  BML -->|"Hard Mask + Guard Verified"| BCORE
```

### Non-Negotiable ADR-010 Invariants
1. **Zero Weights in Core:** `amadeus-core` and `barry-core` never load neural weights, RNG-unseeded inference, or network sockets. All audio-to-score and probabilistic sidecar code lives in separate workspace crates (`amadeus-ml`, `barry-ml`).
2. **Hard Symbolic Guard at Every Token Step:** In `barry-ml`, every proposed phrase candidate is checked against `barry-core`'s 6th-Diminished scale lattice, chord-tone target parity, and `barry_core::expressive::validate_sidecar_output`. Off-harmony proposals are deterministically pruned or snapped, tracked transparently via `raw_candidates_evaluated`, `hard_mask_rejections`, per-note `mask_reason`, and `guard_verified: true`.
3. **Zero `unsafe` & Zero Uncached Dependencies:** All four Wave 5A/5B crates enforce `#![forbid(unsafe_code)]`, build 100% `--offline`, and carry `MIT OR Apache-2.0` licensing with strict ADR-014 decoupling ([`copyright-and-boundaries.md`](./copyright-and-boundaries.md)).

---

## 2. Ready-to-Paste `mcp_config.json` Setup

Both `amadeus-mcp` and `barry-mcp` implement the **Model Context Protocol (`protocolVersion: "2024-11-05"`)** using newline-delimited **JSON-RPC 2.0 over `stdio`**, supporting:
- `initialize`, `notifications/initialized`, `ping`
- `tools/list`, `tools/call`
- `resources/list`, `resources/read`
- `prompts/list`, `prompts/get`

### Build the Release Binaries Once
```bash
# In /path/to/amadeus
cargo build --release --bin amadeus-mcp

# In /path/to/barry
cargo build --release --bin barry-mcp --bin barry-ml-sidecar
```

### Antigravity (`~/.gemini/antigravity/mcp_config.json`)
```json
{
  "mcpServers": {
    "amadeus": {
      "command": "/path/to/amadeus/target/release/amadeus-mcp",
      "args": []
    },
    "barry": {
      "command": "/path/to/barry/target/release/barry-mcp",
      "args": []
    }
  }
}
```

### Claude Desktop (`~/Library/Application Support/Claude/claude_desktop_config.json`)
```json
{
  "mcpServers": {
    "amadeus": {
      "command": "/path/to/amadeus/target/release/amadeus-mcp",
      "args": []
    },
    "barry": {
      "command": "/path/to/barry/target/release/barry-mcp",
      "args": []
    }
  }
}
```

### Cursor (`.cursor/mcp.json` or Global Cursor MCP Settings)
```json
{
  "mcpServers": {
    "amadeus": {
      "command": "cargo",
      "args": ["run", "--quiet", "--release", "--manifest-path", "/path/to/amadeus/Cargo.toml", "--bin", "amadeus-mcp"]
    },
    "barry": {
      "command": "cargo",
      "args": ["run", "--quiet", "--release", "--manifest-path", "/path/to/barry/Cargo.toml", "--bin", "barry-mcp"]
    }
  }
}
```

### Instant `stdio` JSON-RPC 2.0 Smoke Test
```bash
# Test amadeus-mcp over stdio
printf '%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"cli-test","version":"1.0"}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
  | cargo run --quiet --offline --bin amadeus-mcp

# Test barry-mcp over stdio
printf '%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"cli-test","version":"1.0"}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
  | cargo run --quiet --offline --bin barry-mcp
```

Both servers are also callable directly from the CLI (`cargo run -p amadeus-cli -- mcp-call --tool ...`, `cargo run -p barry-cli -- mcp-call ...`) and in-browser with zero backend via WASM (`callAmadeusMcpJson` / `callBarryMcpJson`).

---

## 3. Complete 20-Tool MCP Catalog

### A. `amadeus-mcp` — 10 Deterministic General-Theory Tools

| # | Tool Name | Underlying Engine | What It Verifies or Generates |
|---:|---|---|---|
| 1 | `amadeus_verify_counterpoint` | `amadeus-core::counterpoint` | Audits or composes **Fux 1st–5th (Florid) Species** counterpoint with exact rule checks (parallel 5ths/8ves, dissonances, resolutions). |
| 2 | `amadeus_realize_figured_bass` | `amadeus-core::figured_bass` | Viterbi SATB figured-bass realizer guaranteeing **0 parallel 5ths/8ves** and optimal voice-leading. |
| 3 | `amadeus_spell_and_separate_midi` | `spelling::ps13s1` + `voice_sep` + `keys` | Spells raw MIDI pitches via **Meredith `PS13s1`**, separates polyphonic voices via **Chew & Wu `VoSA`**, and tracks modulating keys via 3-profile Viterbi. |
| 4 | `amadeus_analyze_spiral_and_tonnetz` | `spiral_array` + `neo_riemannian` | Computes **Chew 3D Spiral Array** coordinates (Center of Effect, Cloud Diameter, Tensile Strain) and **Neo-Riemannian PLR** paths. |
| 5 | `amadeus_reduce_gttm_hierarchy` | `amadeus-core::reduction` | Deterministic **GTTM Time-Span/Prolongational** tree and **Schenkerian *Urlinie* / *Bassbrechung*** reduction at any threshold. |
| 6 | `amadeus_xenharmonic_explore` | `amadeus-xenharmonic` | Explores **5..=128-EDO** (`EdoSet`), **Erv Wilson MOS** scales, **Wilson CPS** Hexany/Eikosany polytopes, and Regular Temperaments. |
| 7 | `amadeus_analyze_pcset_and_row` | `amadeus-core::pcset` | Looks up exact **224 Forte classes**, Z-pairs, interval-class vectors, and **12×12 serial tone-row** matrices + hexachordal combinatoriality. |
| 8 | `amadeus_convert_notation` | `amadeus-score` v2 + `amadeus-io` | Bidirectional conversion across **`.abc` 2.1**, **`.mei` 5.0**, **MusicXML 4.0**, **`**kern`**, and **`.rntxt`**, with optional `unroll_repeats`. |
| 9 | `amadeus_export_midi2_and_mts` | `amadeus-io::{midi2,mts}` | Generates base64 **MIDI 2.0 UMP `.midi2` (`SMF2CLIP`, Pitch 7.25 `<0.0001¢`)** and **408-byte MTS `.syx`** bulk tuning dumps. |
| 10 | `amadeus_parse_roman_dialect` | `amadeus-core::harmony` | Parses and realizes Roman numerals under explicit **`Dialect::Classical`** vs. **`Dialect::Jazz`** rules (incl. `It+6`/`Fr+6`/`Ger+6`/`N6`). |

#### `amadeus-mcp` Built-In Resources & Prompts
- **3 Music Theory Resources (`resources/list`, `resources/read`)** and **3 Musicology Prompts (`prompts/list`, `prompts/get`)** built into `amadeus-mcp`, accessible over `stdio`, `amadeus-cli mcp-call`, `amadeus-py` (`call_amadeus_mcp_json`), and browser WASM (`callAmadeusMcpJson` / `listAmadeusMcpToolsJson` in **LAB 9** of [`lab.html`](../../amadeus/packages/amadeus-ts/demo/lab.html)).

### B. `barry-mcp` — 11 Deterministic Barry Harris & Jazz Tools

| # | Tool Name | Underlying Engine | What It Verifies or Generates |
|---:|---|---|---|
| 1 | `barry_xray_voicing` | `barry-core::voicing_xray` | X-rays any MIDI chord grip: Barry **6th-Dim scale**, **Diminished Parent ($D_0/D_1/D_2$)**, borrow provenance, Bipolar `{-1,0,+1}^4` vector, and minimal-L1 voice-leading resolutions. |
| 2 | `barry_solve_guitar_fretboard` | `barry-core::guitar` | Solves playable **Alan Kingstone Drop-2 / Drop-3 / Drop-2+4** guitar voicings across string sets with ergonomic fret-span verification. |
| 3 | `barry_audit_bebop_parity` | `barry-core::bebop` | Audits a bebop line for Barry Harris **downbeat chord-tone parity** and recommends exact half-step insertion points (`1/2/3` half-step rules). |
| 4 | `barry_compose_concert_arrangement` | `barry-core::{jam,ensemble,piano_masters}` | Composes a verified chorus or **Concert Arc** with selectable Piano Master Style, Bass Feel, 5-Horn Supersax shout chorus, and multi-chorus `MotifMemory`. |
| 5 | `barry_dual_lens_compare` | `barry-core::{dual_lens,prolongation}` | Runs head-to-head **`amadeus` (Functional + GTTM/Schenker + Spiral Array)** vs. **`barry` (3-Parent + Drop-2 L1 + Weimar MLU)** analysis on any chart. |
| 6 | `barry_dual_geometry_inspect` | `barry-core::geometry` | Computes synchronized **Neo-Riemannian Tonnetz**, **3D Spiral Array Helix**, and **4D $Q_4$ Diminished Hypercube** trajectories for a chord progression. |
| 7 | `barry_weimar_solo_forensics` | `barry-core::weimar` | Extracts **Weimar / MeloSpy** solo fingerprints: 8-slot Beat-Class Histogram, Syncopation Index, Interval Shannon Entropy, Parsons/Huron contours, MLUs, and era archetype match. |
| 8 | `barry_import_convert_chart` | `barry-core::chart_interop` + `amadeus-io` | Imports and converts **`irealb://`**, **Impro-Visor `.ls`**, **`.abc` 2.1**, or custom chord charts into normalized Barry progressions + MusicXML. |
| 9 | `barry_generate_drill` | `barry-core::trainer` | Generates targeted **SM-2 spaced-repetition** practice drills across diminished parents, 6th-dim borrowing, bebop rules, and Drop-2 cycles. |
| 10 | `barry_transcribe_wav_xray` | `amadeus-ml` + `barry-core::voicing_xray` | Decodes base64 **`.wav`** PCM audio via `amadeus-ml` into `PS13s1`-spelled `VoSA` voices, then runs **Barry Voicing X-Ray**, **Dual-Lens comparison**, and **MusicXML 4.0** export! |
| 11 | `barry_nocturnal_reharm` | `barry-core::nocturnal` | Melody-led **nocturnal / triadic-over-bass reharmonization**: clash-audited sixth-diminished, Phrygian `bII/V` and extended-dominant voicings that never put a semitone or `b9` under a held melody note, honor an optional fixed bassline, score **vocal-pocket clarity**, and realize `ee-and-ah` / `two-step` pluck patterns. See [nocturnal-reharm.md](./nocturnal-reharm.md). |

#### `barry-mcp` Built-In Resources & Prompts
- **MCP Resources (`resources/list`, `resources/read`):**
  - `barry://adrs/summary` — Concise digest of all 14 locked Architecture Decision Records (`ADR-001`..`ADR-014`).
  - `barry://benchmark/dual-lens` — Empirical 5-idiom Dual-Lens corpus metrics (`1.81×` parsimony, `-41.6%` Drop-2 L1).
  - `barry://curriculum/overview` — Index of the 6 Open Educator Curriculum Kits ([`curriculum/README.md`](./curriculum/README.md)).
- **MCP Prompts (`prompts/list`, `prompts/get`):**
  - `barry_harmonize_standard` — Structured prompt workflow for harmonizing a jazz standard through Barry's 6th-Dim lens with verified Drop-2 / 5-Horn voicings.
  - `barry_coach_voicing` — Structured diagnostic prompt for coaching a student's live MIDI or acoustic voicing grip with L1 resolution drills.

---

## 4. `amadeus-ml` — Polyphonic Audio-to-Score Transcription (Wave 5B)

`amadeus-ml` converts raw polyphonic PCM or `.wav` bytes directly into enharmonically spelled, voice-separated symbolic notation — with **zero external model downloads required out of the box** and a pluggable trait for external neural backends:

1. **Multi-Frame Log-Frequency CQT Front-End:** Hann-windowed Constant-Q spectral bins aligned to semitone centers across musical range.
2. **Klapuri Iterative Overtone Peeling:** Suppresses `2nd..6th` harmonic partials iteratively so upper chord tones (7ths, 9ths, guide tones) are not masked by bass fundamentals or double-counted as octave ghosts.
3. **Onset / Sustain / Offset Hysteresis Note Tracker:** Groups active frame peaks into clean polyphonic note events with quantized beat onsets and durations.
4. **Verified Symbolic Back-End:** Feeds detected notes directly through **`amadeus-core` `PS13s1` pitch spelling → `VoSA` S/A/T/B polyphonic voice separation → `amadeus-score` v2 `Score`**, emitting valid **MusicXML 4.0** and **`.abc` 2.1**.
5. **Pluggable `TranscriptionBackend` Trait (`CqtKlapuriBackend`) & `ExternalSidecarFrameSpec`:** Advanced users can plug local **ONNX**, **Candle**, or **WebGPU** piano-roll frame posteriors (`transcribe_external_posteriors`) into the exact same hysteresis note tracker + `PS13s1` + `VoSA` + `amadeus-score` pipeline without modifying a single line of `amadeus-core` (verified `>= 85%` pitch-class recall on end-to-end polyphonic `.wav` synthesis → transcription roundtrips).

### Trying Audio-to-Score Transcription
- **In the Browser (`dual-lens.html`):** Drag and drop any **`.wav`** file (alongside `.mid`, `.musicxml`, `.abc`, `.mei`), or click **"🎙️ Synthesize & Transcribe Demo Jazz `.wav`"** to synthesize a real 4-bar `.wav` PCM buffer via `synthesizeDemoChordProgressionWav`, transcribe it live in WASM via `transcribeWavBytesToDualLens`, and inspect `PS13s1`-spelled `VoSA` voices, Barry Voicing X-Ray badges, Dual-Lens metrics, engraved Grand Staff, and audio playback.
- **In `amadeus` Theory Lab (`lab.html` — LAB 9):** Run the built-in **MCP JSON-RPC 2.0 Explorer + Polyphonic `.wav` Transcriber** directly in WASM (`callAmadeusMcpJson`, `transcribeWavToScoreJson`, `transcribePcmToScoreJson`, `synthesizeProgressionWav`).
- **From the CLI:**
  ```bash
  cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- transcribe-wav ./recording.wav
  cargo run -p barry-cli -- transcribe-wav ./recording.wav
  ```

---

## 5. `barry-ml` & `barry-ml-sidecar` — Hard-Masked Bebop Co-Pilot (Wave 5B)

`barry-ml` implements the constrained neural/probabilistic tier of **[ADR-010](./decisions.md)**:

- **Compact `<32 KB` Factored Markov-Attention Co-Pilot (`ConstrainedMarkovSidecar`):** Implements `barry_core::ExpressiveEngine` and `propose_constrained_sidecar_phrase` to propose idiomatic bebop interval sequences, rhythmic subdivisions, and swing micro-timing offsets conditioned on the current chord, next chord resolution target, tempo, temperature (`0.2..1.5`), and deterministic seed.
- **Hard Symbolic Masking + Guard Verification:** At every decoding step, proposals are filtered against `barry-core`'s 6th-dim lattice, rhythmic parity rules, and target chord tones and checked by `validate_sidecar_output`. Every response reports:
  - `raw_candidates_evaluated` & `hard_mask_rejections` (exact count of off-harmony proposals pruned/snapped)
  - `guard_verified: true`
  - Per-note `degree_role`, `micro_offset_ms`, and `mask_reason` explanations.

### Local `barry-ml-sidecar` HTTP Server (`127.0.0.1:9124`)
Built with zero external HTTP crates (`std::net::TcpListener`, `#![forbid(unsafe_code)]`) and browser-ready `Access-Control-Allow-Origin: *` CORS headers, serving `GET /health`, `POST /v1/expressive`, `POST /v1/propose`, and `POST /v1/mcp`:

```bash
# Start the local sidecar server (default 127.0.0.1:9124)
cargo run --release --offline --bin barry-ml-sidecar

# Health check
curl -s http://127.0.0.1:9124/health

# Request a hard-masked bebop phrase proposal (/v1/propose or /v1/expressive)
curl -s -X POST http://127.0.0.1:9124/v1/propose \
  -H 'Content-Type: application/json' \
  -d '{"chord_symbol":"G7","next_chord":"Cmaj7","tempo_bpm":180,"temperature":0.85,"seed":42}'

# Call any barry-mcp tool over local HTTP JSON-RPC 2.0
curl -s -X POST http://127.0.0.1:9124/v1/mcp \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

### In-Browser Pro Studio Workbench (`index.html` — Tab 4)
Open [`packages/barry-ts/demo/index.html`](../packages/barry-ts/demo/index.html) for the zero-setup **"🤖 Agentic MCP & Constrained Sidecar Lab"**:
1. **A1 — Live MCP JSON-RPC 2.0 Explorer (`barry-mcp`):** Pick `tools/list`, `resources/list`, or any of the 10 `barry-mcp` tools, edit JSON arguments, click **▶ Execute MCP `tools/call` (WASM)** via `callBarryMcpJson`, inspect formatted JSON-RPC 2.0 output, or click **📋 Copy `mcp_config.json`**.
2. **A2 — Constrained Sidecar Phrase Co-Pilot (`barry-ml`):** Adjust chord, next-chord, BPM, temperature (`0.2..1.5`), and seed to invoke `proposeConstrainedSidecarPhrase`, inspect `guard_verified`, `hard_mask_rejections / raw_candidates_evaluated`, `barry_scale`, `dim_parent`, `swing_ratio`, and note-by-note `mask_reason` + `micro_offset_ms` pills, and click **▶ Audition Phrase**.

---

## Related Documentation
- **[Architecture Guide](./architecture.md)** — Full dual-engine crate boundaries, DSP pipelines, and WASM contracts.
- **[Horizons 4 & 5 Roadmap](./roadmap-horizons-4-5.md)** — Full Waves 4A–4D & 5A–5E (`v1.0.0` GA) completion ledger.
- **[Architecture Decision Records (`decisions.md`)](./decisions.md)** — Full rationale behind `ADR-010` (deterministic core + symbolic-guard sidecar) and `ADR-014` (clean-room decoupling).
- **[Release Checklist](./release-checklist.md)** — Lockstep publishing steps for `amadeus-mcp`, `barry-mcp`, `amadeus-ml`, and `barry-ml`.
