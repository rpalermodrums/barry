# `barry` Documentation Hub

Welcome to the documentation for **`barry`** — the mathematically complete, pure-Rust **Barry Harris 6th-Diminished & Modern Jazz Superset** built cleanly atop [`amadeus`](../../amadeus).

---

## Core Guides & Technical References

| Document | Audience | What You Will Find |
|---|---|---|
| **[Project README](../README.md)** | Everyone | Plain-language overview, why `barry` + `amadeus` exist, quickstarts (Web Studio, Rust, Python, TypeScript/WASM, CLI, DAW CLAP+VST3 plugins), crate map, and all 10 interactive demos. |
| **[Technical Architecture](./architecture.md)** | Contributors & Systems Engineers | Deep-dive with Mermaid diagrams: `amadeus` ↔ `barry` layered boundary, Dual-Layer `Timeline` vs. `amadeus-score` IR, 30 KB Rust→WASM `AudioWorklet` C-ABI `MessagePort` pipeline, 10-Ch Web MIDI + opt-in `.sf2`, Hybrid Notation, and `nih-plug` CLAP+VST3 MIDI-FX plugins. |
| **[Architecture Decision Records (`decisions.md`)](./decisions.md)** | Maintainers & Architects | All **14 / 14 locked strategic decisions** (`ADR-001` through `ADR-014`), including Dual-Layer `amadeus-score` (ADR-001), C-ABI AudioWorklet (ADR-002), `@strudel/core` bridge (ADR-003), `Dialect::Classical`/`Jazz` (ADR-004), `nih-plug` CLAP+VST3 (ADR-007), and clean-room decoupling (ADR-014). |
| **[Future Vision & Roadmap](./future-vision.md)** | Maintainers & Community | Completed Horizon 1 ledger, Next Wave (Horizon 2: public alpha publishing, MTS-ESP Master, Ableton Link, Acoustic Mic Trading-4s, deeper craft, Dual-Lens corpus benchmark), and Horizon 3 long arc. |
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
| **Endless Radio & Sampler** | [`packages/barry-ts/demo/radio.html`](../packages/barry-ts/demo/radio.html) | Continuous jazz bandstand, 5-Horn Supersax Block, 6-pillar Taste Critic, 10-Ch Pro Web MIDI Out, opt-in local `.sf2`, 1-click Copy Strudel Pattern, and Grand Staff Score Engraving / MusicXML 4.0 export. |
| **Trade 4s Practice Partner** | [`packages/barry-ts/demo/practice.html`](../packages/barry-ts/demo/practice.html) | Live Web MIDI Trading-4s powered by the 30 KB Rust→WASM `AudioWorklet` (Rhodes EP / Warm Piano), paste any `irealb://` URL or `.ls` chart for instant Barry X-Ray, and live Weimar MLU + Barry parity coaching. |
| **Dual Lens (`amadeus` vs `barry`)** | [`packages/barry-ts/demo/dual-lens.html`](../packages/barry-ts/demo/dual-lens.html) | Head-to-head functional/Neo-Riemannian Tonnetz vs. Barry 6th-Dim & 3-Parent Genesis comparator on benchmarks, charts, or dropped `.mid`/`.musicxml` files + Full-Score MusicXML engraving. |
| **Theory of Theories (Rosetta Stone)** | [`packages/barry-ts/demo/rosetta.html`](../packages/barry-ts/demo/rosetta.html) | Dual Genesis (3 Diminished + 4 Augmented Parents), 14-Mode & Classical Rosetta catalogs, Double-Diminished scale, and interactive key audition. |
| **Guided Story Tour** | [`packages/barry-ts/demo/story.html`](../packages/barry-ts/demo/story.html) | Interactive narrative walkthrough of Chromatic Genesis, 6th-Dim breathing, Monk retained-borrow zoom, and swing rhythmic parity. |
| **Pro Studio Workbench** | [`packages/barry-ts/demo/index.html`](../packages/barry-ts/demo/index.html) | Direct interactive sandbox for 6th-dim cycles, 1/2/3-note borrowings, guitar Drop-2/3 fretboards, contrary motion, and bebop line auditing. |
| **Future Vision (Interactive)** | [`packages/barry-ts/demo/vision.html`](../packages/barry-ts/demo/vision.html) | Clickable SVG architecture diagram, filterable Horizon 1 Shipped ledger, Horizon 2–3 roadmap, and 32-system Competitive Landscape Matrix. |
| **Locked ADRs Workbench** | [`packages/barry-ts/demo/questions.html`](../packages/barry-ts/demo/questions.html) | All 14 locked ADRs pre-selected with topic filters, per-question notes, and 1-click Markdown Decision Summary export. |
| **`amadeus` Theory Lab** | [`../../amadeus/packages/amadeus-ts/demo/lab.html`](../../amadeus/packages/amadeus-ts/demo/lab.html) | Neo-Riemannian Tonnetz composer, Fux 1st/2nd/4th-Species Counterpoint with live Grand Staff SVG & MusicXML export, microtonal ear (`note_on_hz` live worklet), and SF2 audition. |
| **`amadeus` Studio** | [`../../amadeus/packages/amadeus-ts/demo/index.html`](../../amadeus/packages/amadeus-ts/demo/index.html) | Core algebraic theory explorer for chords, scales, keys, voice-leading, and tuning comparisons. |
