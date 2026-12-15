# `barry` Documentation Hub

Welcome to the documentation for **`barry`** — the mathematically complete, pure-Rust **Barry Harris 6th-Diminished & Modern Jazz Superset** built cleanly atop [`amadeus`](../../amadeus).

---

## Core Guides & Technical References

| Document | Audience | What You Will Find |
|---|---|---|
| **[Project README](../README.md)** | Everyone | Plain-language overview, why `barry` + `amadeus` exist, quickstarts (Web Studio, Rust, Python, TypeScript/WASM, CLI, DAW CLAP+VST3 plugins), crate map, and all 10 interactive demos. |
| **[Horizons 4 & 5 Next-Gen Roadmap](./roadmap-horizons-4-5.md)** | Maintainers & Contributors | **All of Horizon 4 (Waves 4A–4D, `v0.5.0`) shipped**, plus Horizon 5 (`v0.6.0`–`v1.0.0`: MCP servers, neural sidecars, WebRTC jam rooms, 1,000-work corpus & Lockstep `1.0`). |
| **[Open Educator Curriculum Kits](./curriculum/README.md)** | Educators, Conservatory & Students | **6 complete course kits** (`01` Barry 6th-Dim, `02` Bebop Parity, `03` Alan Kingstone Guitar, `04` Fux 5-Species Counterpoint, `05` Dual Geometry Tonnetz/Spiral/Q₄, `06` Xenharmonic MOS/CPS & MIDI 2.0) with studio walkthroughs, CLI worksheets & grading rubrics. |
| **[Technical Architecture](./architecture.md)** | Contributors & Systems Engineers | Deep-dive with Mermaid diagrams: `amadeus` ↔ `barry` layered boundary, **GTTM/Schenkerian Reduction**, **`amadeus-score` v2 + `.abc`/`.mei` 5.0**, **60 FPS `nih-plug` `Editor` GUIs + `MTS-ESP` IPC**, 6-Bus `amadeus-worklet` v2, Polyphonic CQT Voicing X-Ray, 2-Hand Piano Masters & `MotifMemory`, `amadeus-xenharmonic` & MIDI 2.0 UMP. |
| **[Empirical Dual-Lens Corpus Benchmark](./dual-lens-benchmark.md)** | Theorists, Researchers & Musicians | Measured 5-idiom benchmark (`barry benchmark-corpus`): `1.81×` mean parsimony compression (`2.50×` Romantic, `2.27×` Coltrane), `-41.6%` tighter Drop-2 L1 distance, Chew Spiral Array 3D tension, and Weimar MLU entropy/syncopation. |
| **[Lockstep `v0.5.0` Release Checklist](./release-checklist.md)** | Maintainers & Release Engineers | Topological publishing runbook for `crates.io` (incl. `amadeus-xenharmonic`), PyPI (`maturin` `abi3`), npm (`@rpalermodrums/*` + `@barry-jazz/strudel`), and `.github/workflows/plugins.yml` `.clap`/`.vst3` bundles. |
| **[Architecture Decision Records (`decisions.md`)](./decisions.md)** | Maintainers & Architects | All **14 / 14 locked strategic decisions** (`ADR-001` through `ADR-014`) — 100% implemented end-to-end. |
| **[Future Vision & Roadmap](./future-vision.md)** | Maintainers & Community | Complete Horizons 1–4 (`v0.5.0`) shipped ledger + Horizon 5 (`v0.6.0`–`v1.0.0`) next-gen vision. |
| **[Horizons 4 & 5 Next-Gen Roadmap](./roadmap-horizons-4-5.md)** | Maintainers, Contributors & Researchers | Wave-by-wave `v0.4.0` → `v1.0.0` blueprint: 6-bus real-time ensemble `AudioWorklet`, polyphonic chord listening, 2-hand piano & `MotifMemory`, GTTM/Schenker reduction, 60 FPS DAW plugin GUIs + live `MTS-ESP`, `amadeus-mcp`/`barry-mcp`, `Candle`/WebGPU sidecars, WebRTC Jam Rooms & `1.0` launch. |
| **[Direction & Open Questions](./direction-and-open-questions.md)** | Maintainers | Full option-by-option framing, trade-offs, pros/cons, and `DECIDED` statuses behind every ADR (`Q1`–`Q14`). |
| **[Copyright, Corpus Provenance & Boundaries](./copyright-and-boundaries.md)** | OSS Users, Educators & Legal Review | Clean-room `MIT OR Apache-2.0` guarantees, audited CC0 pedagogical contrafacts, BYO user runtime importers (`irealb://`, `.ls`, `.mid`, `.musicxml`, local `.sf2`, local `wjazzd.db`), and strict zero-reverse-dependency decoupling from external tools like `pocket`. |

---

## Crate-Specific READMEs

| Crate / Package | Path | Focus |
|---|---|---|
| **`@barry-jazz/strudel`** | [`packages/barry-strudel/README.md`](../packages/barry-strudel/README.md) | Official Strudel live-coding combinators (`barry6dim`, `borrow`, `supersax`, `tonnetzWalk`, `movementPattern`). |
| **`barry-plug`** | [`crates/barry-plug/README.md`](../crates/barry-plug/README.md) | Native `nih-plug` CLAP + VST3 Barry Harris MIDI-FX plugin (all 6 Scales of Chords, 1/2-Note Borrow, 5-Horn Supersax Block, Half-Step Snap, zero stuck notes). |
| **`amadeus-plug`** *(companion repo)* | [`../../amadeus/crates/amadeus-plug/README.md`](../../amadeus/crates/amadeus-plug/README.md) | Native `nih-plug` CLAP + VST3 General Theory & Microtonal MPE MIDI-FX plugin. |

---

## Interactive Web Studios (11 Pages Across `barry` + `amadeus` · Offline PWA Ready)

Serve the parent workspace directory (`python3 -m http.server 8089 --bind 127.0.0.1`) and open any studio directly in Chrome/Safari/Firefox — zero build step required, zero external CDN dependencies (installable offline via `manifest.webmanifest` + `sw.js`):

| Page | File | Highlights |
|---|---|---|
| **Endless Radio & Live 6-Stem Mixer** | [`packages/barry-ts/demo/radio.html`](../packages/barry-ts/demo/radio.html) | **⚡ Live 6-Bus Worklet Stream (Sub-10ms)**, **6-Stem Live Console Mixer (VU meters)**, **4 Piano Masters & 4 Bass Feels**, **Live `MotifMemory` HUD**, Concert Arcs, Adaptive Swing, ↓ `.midi2`, Ballad/Rubato, 10-Ch Pro Web MIDI, opt-in `.sf2`, Strudel, Link/OSC & MusicXML 4.0. |
| **Practice, Voicing X-Ray, Trainer & Guitar** | [`packages/barry-ts/demo/practice.html`](../packages/barry-ts/demo/practice.html) | 4-tab Offline PWA Studio: Live Web MIDI + **Acoustic Mic YIN**, **ReaLJam Reactive Band HUD**, **Polyphonic CQT Voicing X-Ray Coach** (`poly-chord-mic.js` + L1 resolutions), 49.8 KB 6-Bus `AudioWorklet`, `irealb://`/`.ls` + Weimar Coach, **SM-2 Daily Trainer** & **Alan Kingstone Guitar Neck**. |
| **Dual-Geometry Interactive Canvas** | [`packages/barry-ts/demo/geometry.html`](../packages/barry-ts/demo/geometry.html) | Side-by-side animated Offline PWA Canvas: clickable Neo-Riemannian Tonnetz + rotatable 3D **Chew Spiral Array Helix** (`amadeus`) synced with rotatable 4D **$Q_4$ Diminished Hypercube** + Bipolar Borrow Vectors (`barry`) + Rhodes audio. |
| **Dual Lens, GTTM Reduction & Plugin GUI** | [`packages/barry-ts/demo/dual-lens.html`](../packages/barry-ts/demo/dual-lens.html) | **Zoomable GTTM/Schenkerian vs. Barry 3-Parent Reduction Slider + Prolongation Tree SVG + Audio Audition**, **`.abc` & `.mei` 5.0** drag-and-drop with repeat unrolling, **Live `BarryPlug` GUI SVG Preview**, plus 6 benchmarks, `.mid`/`.musicxml` & Full-Score Engraving. |
| **Theory of Theories (Rosetta Stone)** | [`packages/barry-ts/demo/rosetta.html`](../packages/barry-ts/demo/rosetta.html) | Dual Genesis (3 Diminished + 4 Augmented Parents), 14-Mode & Classical Rosetta catalogs, Double-Diminished scale, and interactive key audition. |
| **Guided Story Tour** | [`packages/barry-ts/demo/story.html`](../packages/barry-ts/demo/story.html) | Interactive narrative walkthrough of Chromatic Genesis, 6th-Dim breathing, Monk retained-borrow zoom, and swing rhythmic parity. |
| **Pro Studio Workbench** | [`packages/barry-ts/demo/index.html`](../packages/barry-ts/demo/index.html) | Direct interactive sandbox for 6th-dim cycles, 1/2/3-note borrowings, guitar Drop-2/3 fretboards, contrary motion, and bebop line auditing. |
| **Future Vision (Interactive)** | [`packages/barry-ts/demo/vision.html`](../packages/barry-ts/demo/vision.html) | Clickable SVG architecture diagram, filterable Horizon 1 Shipped ledger, Horizon 2–3 roadmap, and 32-system Competitive Landscape Matrix. |
| **Locked ADRs Workbench** | [`packages/barry-ts/demo/questions.html`](../packages/barry-ts/demo/questions.html) | All 14 locked ADRs pre-selected with topic filters, per-question notes, and 1-click Markdown Decision Summary export. |
| **`amadeus` Theory Lab** | [`../../amadeus/packages/amadeus-ts/demo/lab.html`](../../amadeus/packages/amadeus-ts/demo/lab.html) | 6-Bus Ensemble Audition Strip, **LAB 7 GTTM Reduction + `.abc`/`.mei` Converter**, **LAB 8 Live `AmadeusPlug` GUI SVG Preview**, Tonnetz, Fux 1st–5th Florid Counterpoint, Spiral Array SVG + OSC, VoSA Streams, MTS `.syx`, Xenharmonic MOS/CPS + ↓ `.midi2` UMP Clip. |
| **`amadeus` Studio** | [`../../amadeus/packages/amadeus-ts/demo/index.html`](../../amadeus/packages/amadeus-ts/demo/index.html) | Core algebraic theory explorer for chords, scales, keys, voice-leading, and tuning comparisons. |
