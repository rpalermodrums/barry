# Open Educator Curriculum Kits (`amadeus` + `barry` `v0.3.0`)

Six ready-to-teach, clean-room (**`MIT OR Apache-2.0`**) course modules designed for university music theory seminars, jazz improvisation labs, guitar workshops, and computational musicology classes. Every kit pairs **zero-install browser studios** (all 11 interactive web pages — installable as an offline PWA on iPad/desktop) with **reproducible CLI / MusicXML 4.0 / MIDI 2.0 worksheet generators** and **structured grading rubrics**.

---

## Curriculum Index

| # | Kit | Target Level | Primary Interactive Studios | Core CLI & Export Tools |
|---|---|---|---|---|
| **01** | **[Barry Harris 6th-Diminished Foundation](./01-barry-sixth-dim-foundation.md)** | Jazz Theory I–II / Studio Piano | [`story.html`](../../packages/barry-ts/demo/story.html) · [`index.html`](../../packages/barry-ts/demo/index.html) · [`rosetta.html`](../../packages/barry-ts/demo/rosetta.html) | `barry cycle`, `barry borrow`, `barry xray`, `barry map` |
| **02** | **[Bebop Rhythmic Parity & Solo Architecture](./02-bebop-parity-and-solo-architecture.md)** | Jazz Improv I–III / Ensemble | [`practice.html`](../../packages/barry-ts/demo/practice.html) · [`radio.html`](../../packages/barry-ts/demo/radio.html) | `barry descend`, `barry line`, `barry weimar`, `barry grammar`, `barry drill` |
| **03** | **[Alan Kingstone Barry Harris Guitar](./03-alan-kingstone-barry-guitar.md)** | Jazz Guitar Studio / Arranging | [`practice.html`](../../packages/barry-ts/demo/practice.html) *(Guitar Neck tab)* · [`index.html`](../../packages/barry-ts/demo/index.html) | `barry guitar`, `barry fret-cycle`, `barry contrary`, `barry under-melody` |
| **04** | **[Fux Five-Species Counterpoint & Figured Bass](./04-fux-five-species-counterpoint.md)** | Classical Theory II–IV / Composition | [`amadeus/lab.html`](../../../amadeus/packages/amadeus-ts/demo/lab.html) · [`amadeus/index.html`](../../../amadeus/packages/amadeus-ts/demo/index.html) | `amadeus counterpoint`, `amadeus figured-bass`, `amadeus separate-voices` |
| **05** | **[Dual Geometry: Tonnetz, Spiral Array & 4D Q₄](./05-dual-geometry-tonnetz-spiral-q4.md)** | Graduate Theory / Computational MIR | [`geometry.html`](../../packages/barry-ts/demo/geometry.html) · [`dual-lens.html`](../../packages/barry-ts/demo/dual-lens.html) | `barry geometry`, `barry compare`, `barry benchmark-corpus`, `amadeus spiral-tension` |
| **06** | **[Xenharmonic MOS, Wilson CPS & MIDI 2.0](./06-xenharmonic-mos-and-midi2.md)** | Microtonal Theory / Electronic Music | [`amadeus/lab.html`](../../../amadeus/packages/amadeus-ts/demo/lab.html) · [`radio.html`](../../packages/barry-ts/demo/radio.html) | `amadeus xenharmonic`, `amadeus export-mts`, `amadeus export-midi2`, `barry export-midi2` |

---

## Classroom Setup (2 Minutes)

### Browser Studios (Zero Install, Offline PWA Ready)
Serve the workspace directory containing `barry/` and `amadeus/` on a classroom server or local machine (students can also install `practice.html` or `geometry.html` as an offline iPad/desktop PWA):

```bash
cd /path/to/parent-of-barry-and-amadeus
python3 -m http.server 8089 --bind 127.0.0.1
```

### Printable MusicXML 4.0 Worksheets & CLI Grading
```bash
# Build both CLIs once
cargo build --release --manifest-path barry/Cargo.toml -p barry-cli
cargo build --release --manifest-path amadeus/Cargo.toml -p amadeus-cli
```

All generated exercises, contrafacts, and progressions are **100% clean-room CC0 / MIT / Apache-2.0** (see [`docs/copyright-and-boundaries.md`](../copyright-and-boundaries.md)), so instructors can freely print, distribute, and remix worksheets in university LMS platforms.
