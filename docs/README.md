# `barry` Documentation Hub

Welcome to the documentation for **`barry`** — the mathematically complete, pure-Rust **Barry Harris 6th-Diminished & Modern Jazz Superset** built cleanly atop [`amadeus`](../../amadeus).

---

## Core Guides & Technical References

| Document | Audience | What You Will Find |
|---|---|---|
| **[Project README](../README.md)** | Everyone | Plain-language overview, why `barry` + `amadeus` exist, quickstarts (Web Studio, Rust, Python, TypeScript/WASM, CLI, DAW CLAP+VST3 plugins), crate map, and all 10 interactive demos. |
| **[Technical Architecture](./architecture.md)** | Contributors & Systems Engineers | Deep-dive with Mermaid diagrams: `amadeus` ↔ `barry` layered boundary, Dual-Layer `Timeline` vs. `amadeus-score` IR, 30 KB Rust→WASM `AudioWorklet` C-ABI `MessagePort` pipeline, Acoustic Mic YIN + Link/OSC Bridge, 10-Ch Web MIDI + opt-in `.sf2`, Hybrid Notation, and `nih-plug` CLAP+VST3 plugins. |
| **[Empirical Dual-Lens Corpus Benchmark](./dual-lens-benchmark.md)** | Theorists, Researchers & Musicians | Measured `v0.2.0` 5-idiom benchmark (`barry benchmark-corpus`): `1.81×` mean parsimony compression (`2.50×` Romantic, `2.27×` Coltrane), `-41.6%` tighter Drop-2 L1 distance, Chew Spiral Array 3D tension, and Weimar MLU entropy/syncopation. |
| **[Lockstep `v0.2.0` Release Checklist](./release-checklist.md)** | Maintainers & Release Engineers | Topological publishing runbook for `crates.io`, PyPI (`maturin` `abi3`), npm (`wasm-pack`), and signed `.clap`/`.vst3` DAW plugin bundles. |
| **[Architecture Decision Records (`decisions.md`)](./decisions.md)** | Maintainers & Architects | All **14 / 14 locked strategic decisions** (`ADR-001` through `ADR-014`), including Dual-Layer `amadeus-score` (ADR-001), C-ABI AudioWorklet (ADR-002), `@strudel/core` bridge (ADR-003), `Dialect::Classical`/`Jazz` (ADR-004), `nih-plug` CLAP+VST3 (ADR-007), and clean-room decoupling (ADR-014). |
| **[Future Vision & Roadmap](./future-vision.md)** | Maintainers & Community | Completed Horizon 1 & Horizon 2 (`v0.2.0`) ledger + Horizon 3 long arc (MIDI 2.0 UMP, optional out-of-core neural sidecars, `amadeus-xenharmonic`, open symbolic substrate). |
| **[Direction & Open Questions](./direction-and-open-questions.md)** | Maintainers | Full option-by-option framing, trade-offs, pros/cons, and `DECIDED` statuses behind every ADR (`Q1`–`Q14`). |
| **[Copyright, Corpus Provenance & Boundaries](./copyright-and-boundaries.md)** | OSS Users, Educators & Legal Review | Clean-room `MIT OR Apache-2.0` guarantees, audited CC0 pedagogical contrafacts, BYO user runtime importers (`irealb://`, `.ls`, `.mid`, `.musicxml`, local `.sf2`, local `wjazzd.db`), and strict zero-reverse-dependency decoupling from external tools like `pocket`. |

---

## Crate-Specific READMEs

| Crate / Package | Path | Focus |
|---|---|---|
| **`barry-plug`** | [`crates/barry-plug/README.md`](../crates/barry-plug/README.md) | Native `nih-plug` CLAP + VST3 Barry Harris MIDI-FX plugin (Drop-2 6th-Dim, 1/2-Note Borrow, 5-Horn Supersax Block, Half-Step Snap, zero stuck notes). |
| **`amadeus-plug`** *(companion repo)* | [`../../amadeus/crates/amadeus-plug/README.md`](../../amadeus/crates/amadeus-plug/README.md) | Native `nih-plug` CLAP + VST3 General Theory & Microtonal MPE MIDI-FX plugin. |

---

## Interactive Web Studios (10 Pages Across `barry` + `amadeus`)

Serve the parent workspace directory (`python3 -m http.server 8089 --bind 127.0.0.1`) and open any studio directly in Chrome/Safari/Firefox — zero build step required, zero external CDN dependencies:

| Page | File | Highlights |
|---|---|---|
| **Endless Radio & Sampler** | [`packages/barry-ts/demo/radio.html`](../packages/barry-ts/demo/radio.html) | Concert Arc Mode (Intro→Head→Solo→Trades→5-Horn Shout→Tag), Ballad & Rubato Solo Piano, Melodic/Harmonic Minor 6th-Dim, 10-Ch Pro Web MIDI Out, opt-in `.sf2`, Copy Strudel Pattern, opt-in Link/OSC Sync, and Grand Staff Score Engraving / MusicXML 4.0 export. |
| **Trade 4s Practice, Trainer & Guitar** | [`packages/barry-ts/demo/practice.html`](../packages/barry-ts/demo/practice.html) | 3-tab Studio: Live Web MIDI + **Acoustic Mic YIN Pitch-to-MIDI** (`C`/`Bb`/`Eb`), 30 KB Rust→WASM `AudioWorklet` (Rhodes/Piano), paste `irealb://`/`.ls` + Weimar Coach, **SM-2 Daily Barry Trainer**, **Alan Kingstone Guitar Neck** (Drop-2/3/2+4), and opt-in Link/OSC Sync. |
| **Dual Lens (`amadeus` vs `barry`)** | [`packages/barry-ts/demo/dual-lens.html`](../packages/barry-ts/demo/dual-lens.html) | Head-to-head functional/Neo-Riemannian Tonnetz vs. Barry 6th-Dim & 3-Parent Genesis comparator on benchmarks, charts, or dropped `.mid`/`.musicxml` files + Full-Score MusicXML engraving. |
| **Theory of Theories (Rosetta Stone)** | [`packages/barry-ts/demo/rosetta.html`](../packages/barry-ts/demo/rosetta.html) | Dual Genesis (3 Diminished + 4 Augmented Parents), 14-Mode & Classical Rosetta catalogs, Double-Diminished scale, and interactive key audition. |
| **Guided Story Tour** | [`packages/barry-ts/demo/story.html`](../packages/barry-ts/demo/story.html) | Interactive narrative walkthrough of Chromatic Genesis, 6th-Dim breathing, Monk retained-borrow zoom, and swing rhythmic parity. |
| **Pro Studio Workbench** | [`packages/barry-ts/demo/index.html`](../packages/barry-ts/demo/index.html) | Direct interactive sandbox for 6th-dim cycles, 1/2/3-note borrowings, guitar Drop-2/3 fretboards, contrary motion, and bebop line auditing. |
| **Future Vision (Interactive)** | [`packages/barry-ts/demo/vision.html`](../packages/barry-ts/demo/vision.html) | Clickable SVG architecture diagram, filterable Horizon 1 Shipped ledger, Horizon 2–3 roadmap, and 32-system Competitive Landscape Matrix. |
| **Locked ADRs Workbench** | [`packages/barry-ts/demo/questions.html`](../packages/barry-ts/demo/questions.html) | All 14 locked ADRs pre-selected with topic filters, per-question notes, and 1-click Markdown Decision Summary export. |
| **`amadeus` Theory Lab** | [`../../amadeus/packages/amadeus-ts/demo/lab.html`](../../amadeus/packages/amadeus-ts/demo/lab.html) | Neo-Riemannian Tonnetz composer, Fux 1st–5th Florid Counterpoint with live Grand Staff SVG & MusicXML, **Chew Spiral Array 3D Tension SVG + OSC**, **VoSA Voice Streams**, **MTS `.syx` tuning downloads**, and microtonal live worklet. |
| **`amadeus` Studio** | [`../../amadeus/packages/amadeus-ts/demo/index.html`](../../amadeus/packages/amadeus-ts/demo/index.html) | Core algebraic theory explorer for chords, scales, keys, voice-leading, and tuning comparisons. |
