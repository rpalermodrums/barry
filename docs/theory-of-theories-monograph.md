# Theory of Theories: Four-Century 32-Work Empirical Monograph (`1550–1975`)

> **Plain-Language Summary:** Can one mathematical framework explain Palestrina, Bach, Chopin, Charlie Parker, and John Coltrane equally well? Using the lockstep **`v1.0.0` GA** dual-engine workspace (`amadeus-corpus` + `barry-core::monograph`), we evaluated **32 clean-room canonical works** spanning **four centuries (`1550–1975`)** across **five simultaneous theoretical lenses** — Functional Roman / Chord-Scale (`amadeus-core`), Neo-Riemannian Tonnetz `PLR`, Chew 3D Spiral Array, GTTM 50%-Middleground Reduction, and Barry Harris 6th-Diminished / 3-Parent (`D0/D1/D2`) + Drop-2 `L1` + Weimar MLU Entropy. The results show *where* each theory compresses harmony best, *where* classical and bebop geometries diverge, and *why* no single lens tells the whole musical story.

---

## 1. Methodology & Reproducibility

Every metric in this monograph is **100% deterministic and reproducible offline** from the exact `v1.0.0` binaries (no hidden weights, no proprietary datasets, clean-room `MIT OR Apache-2.0`):

```bash
# Reproduce this exact 4-era table & 32-work ledger from the terminal
cd /path/to/barry
cargo run --quiet --offline --bin barry -- monograph --format markdown

# Export raw machine-readable JSON for Jupyter / pandas / matplotlib
cargo run --quiet --offline --bin barry -- monograph --format json > monograph-v1.0.json

# Append your own BYO corpus (.json or .csv) alongside the 32 built-in works
cargo run --quiet --offline --bin barry -- monograph --byo ./my-corpus.json

# Run the standalone amadeus-corpus summary (13-crate amadeus workspace)
cd /path/to/amadeus
cargo run --quiet --offline --bin amadeus -- corpus-summary
```

Also accessible directly from Python (`barry.corpus_monograph_json()`, `barry.corpus_monograph_markdown()`) and browser WebAssembly (`corpusMonographJson()`, `corpusMonographMarkdown()`).

### The Five Simultaneous Lenses

```mermaid
flowchart LR
  C["32 Clean-Room Works\n4 Eras · 1550–1975\n(amadeus-corpus + BYO)"] --> L1["1. Functional / Chord-Scale\n(Modulations · Scales · Chrom. Exc.)"]
  C --> L2["2. Neo-Riemannian Tonnetz\n(Mean PLR Transform Cost)"]
  C --> L3["3. Chew 3D Spiral Array\n(Tensile Strain · Cloud Diameter)"]
  C --> L4["4. GTTM 50% Reduction\n(Hierarchical Backbone Ratio)"]
  C --> L5["5. Barry Harris + Weimar\n(3 Parents · Parsimony · Drop-2 L1 · MLU H)"]
  L1 & L2 & L3 & L4 & L5 --> V["Empirical Multi-Lens Verdict\n82 Barry Collapses · 124 Amadeus Insights · 180 Convergences"]
```

---

## 2. Four-Era × Five-Lens Empirical Summary Table

Measured directly by `barry monograph` (`v1.0.0` GA):

| Era | Works | Modulations | Amadeus Scales | Chrom. Exc. | Mean PLR | Chew Strain | GTTM 50% Ratio | Barry Parents | Parsimony Ratio | Drop-2 L1 (st) | Weimar MLU H (bits) | Barry Collapses / Amadeus Insights / Conv. |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| **I. Renaissance & High Baroque (`1550–1750`)** | 8 | 1.12 | 3.75 | 1.75 | 2.72 | 0.808 | 1.84× | 2.75 | 1.40× | 3.78 | 1.205 | `0 / 39 / 44` |
| **II. Classical & High Romantic (`1750–1900`)** | 8 | 1.62 | 4.50 | 2.75 | 2.20 | 0.839 | 1.92× | 2.75 | 1.69× | 3.51 | 1.325 | `9 / 45 / 34` |
| **III. Golden-Age Swing & Bebop (`1930–1955`)** | 8 | 2.50 | 5.88 | 7.12 | 2.56 | 1.129 | 1.95× | 2.88 | **2.06×** | **3.08** | **1.627** | **`45 / 24 / 48`** |
| **IV. Hard-Bop, Post-Bop & Modal Modernism (`1955–1975`)** | 8 | **3.12** | 3.50 | **8.62** | **2.94** | **1.534** | 1.93× | 2.88 | 1.21× | 3.64 | 1.476 | `28 / 16 / 54` |
| **All Four Centuries (`1550–1975`)** | **32** | **2.09** | **4.41** | **5.06** | **2.60** | **1.077** | **1.91×** | **2.81** | **1.59×** | **3.50** | **1.408** | **`82 / 124 / 180`** |

*(Complementing the 5-idiom benchmark in [`docs/dual-lens-benchmark.md`](./dual-lens-benchmark.md), where longer choruses reached `1.81×` mean parsimony and `-41.6%` Drop-2 L1 reduction vs. Rootless A/B.)*

---

## 3. Five Cross-Century Musicological Findings

1. **Monotonic Four-Century Tonal Strain Expansion (`0.808 → 0.839 → 1.129 → 1.534`):**
   Chew's 3D Spiral Array tensile strain rises monotonically across every historical epoch — nearly doubling from Renaissance/Baroque modality (`0.808`) to Post-Bop & Modal Modernism (`1.534`), peaking at **`2.228`** in `pm-07` (*Lydian-Minor Chromatic Urge*) and **`1.857`** in `pm-01` (*Three-Tonic Major-Third Matrix*). Modulation density tracks the same arc (`1.12 → 1.62 → 2.50 → 3.12`), while chromatic excursions expand nearly fivefold (`1.75 → 8.62`).
2. **Where Barry's 3-Parent Genesis Maximizes Compression (`2.06×` in Golden-Age Swing & Bebop):**
   Conventional chord-scale cataloging balloons from `3.75` distinct scales in Baroque music to **`5.88`** in Swing/Bebop (peaking at `7` scales in `sb-06` *Bird Blues Descent* and `sb-07` *Dim-to-ii-V Descent*). Barry Harris's 3 Diminished Parents ($D_0, D_1, D_2$) remain mathematically bounded at $\le 3$ parents (`2.81` overall mean), yielding **`2.06×` mean parsimony** in Era III, the tightest Drop-2 voice-leading of any era (**`3.08` semitones/change**), and **`45` Barry Collapses** vs. `24` Amadeus insights.
3. **Where Neo-Riemannian `PLR` & Classical Functional Analysis Shine (`2.20` PLR in Classical/Romantic):**
   Mean Tonnetz `PLR` step cost reaches its historical **minimum (`2.20`)** in Era II (*Classical & High Romantic*, dropping to **`1.82`** in `cr-07` *Brahms Third-Relation Ballade* and **`2.00`** in `cr-01` *Haydn*, `cr-06` *Schumann*, and `cr-08` *Liszt*). Because hexatonic and chromatic-mediant shifts travel short `P`/`L`/`R` distances on the triadic Tonnetz, `amadeus`'s Neo-Riemannian & functional lenses register `39` (Era I) and `45` (Era II) distinct insights where triadic voice-leading dominates over 6th-diminished borrowing.
4. **The Post-Bop Modal Bifurcation (`pm-01` vs. `pm-03`):**
   Era IV splits sharply between chromatic/multi-tonic post-bop (`pm-01`, `pm-05`, `pm-06`, `pm-07`, `pm-08`, where Barry 3-Parent compression still collapses chromatic pivots cleanly) and static modal planing (`pm-03` *Dorian Half-Step Modal Shift*, `1` scale vs. `3` parents → `0.33×` compression, `3.80` PLR; `pm-04` *Modal Planing Dialogue*, `11` convergent bars). This empirically validates **ADR-006 ("Barry as Rosetta Lens")**: modal/quartal idioms are best analyzed *jointly* with `amadeus`'s functional/pitch-class tools rather than forced through a single doctrinal lens.
5. **Universal Hierarchical Invariance (`GTTM 50% = 1.84×..1.95×`):**
   Across all 425 years, Lerdahl–Jackendoff GTTM 50%-Middleground structural reduction stays remarkably invariant (`1.84×` to `1.95×`, overall mean **`1.91×`**), confirming that metric/duration/harmonic salience preserves a coherent structural backbone from Palestrina (`1567`) through modal modernism (`1965`), while Weimar MLU entropy peaks in Golden-Age Bebop (**`1.627` bits**).

---

## 4. Complete 32-Work Multi-Lens Ledger (`rb-01` .. `pm-08`)

| ID | Year | Title | Era | Key | Chords | Mods | Am. Scales | PLR | Chew Strain | GTTM 50% | Barry Parents | Comp. | Drop-2 L1 | MLU H | Verdict |
| --- | ---: | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `rb-01` | 1567 | Palestrina Modal Cadence | `renaissance-baroque` | D minor | 11 | 1 | 2 | 2.60 | 0.827 | 1.83× | 3 | 0.67× | 4.00 | 1.371 | Amadeus Functional/Tonnetz Insight (PLR 2.60, strain 0.83) |
| `rb-02` | 1638 | Monteverdi Lamento Tetrachord | `renaissance-baroque` | A minor | 9 | 0 | 3 | 3.50 | 0.845 | 1.80× | 3 | 1.00× | 4.25 | 1.000 | Amadeus Functional/Tonnetz Insight (PLR 3.50, strain 0.85) |
| `rb-03` | 1700 | Corelli Folia Sequence | `renaissance-baroque` | D minor | 9 | 2 | 3 | 2.75 | 0.747 | 1.80× | 2 | 1.50× | 4.50 | 1.500 | Amadeus Functional/Tonnetz Insight (PLR 2.75, strain 0.75) |
| `rb-04` | 1680 | Pachelbel Canon Ground | `renaissance-baroque` | D major | 9 | 0 | 4 | 2.50 | 0.778 | 1.80× | 3 | 1.33× | 4.00 | 1.000 | Amadeus Functional/Tonnetz Insight (PLR 2.50, strain 0.78) |
| `rb-05` | 1711 | Vivaldi Minor Concerto Circle | `renaissance-baroque` | A minor | 11 | 2 | 4 | 2.80 | 0.839 | 1.83× | 3 | 1.33× | 3.60 | 0.971 | Amadeus Functional/Tonnetz Insight (PLR 2.80, strain 0.84) |
| `rb-06` | 1725 | Bach Chorale Cadential Study | `renaissance-baroque` | C major | 12 | 2 | 6 | 2.18 | 0.829 | 2.00× | 3 | 2.00× | 2.91 | 1.459 | Amadeus Functional/Tonnetz Insight (PLR 2.18, strain 0.83) |
| `rb-07` | 1722 | Bach C-Minor Lament Prelude | `renaissance-baroque` | C minor | 11 | 0 | 4 | 2.60 | 0.757 | 1.83× | 2 | 2.00× | 3.40 | 0.971 | Amadeus Functional/Tonnetz Insight (PLR 2.60, strain 0.76) |
| `rb-08` | 1720 | Handel Keyboard Passacaglia | `renaissance-baroque` | G minor | 11 | 2 | 4 | 2.80 | 0.839 | 1.83× | 3 | 1.33× | 3.60 | 1.371 | Amadeus Functional/Tonnetz Insight (PLR 2.80, strain 0.84) |
| `cr-01` | 1780 | Haydn Sonata Exposition | `classical-romantic` | G major | 11 | 2 | 3 | 2.00 | 0.785 | 1.83× | 3 | 1.00× | 4.00 | 1.371 | Amadeus Functional/Tonnetz Insight (PLR 2.00, strain 0.78) |
| `cr-02` | 1784 | Mozart Galant Period | `classical-romantic` | C major | 12 | 0 | 4 | 2.54 | 0.760 | 2.00× | 3 | 1.33× | 4.00 | 1.459 | Amadeus Functional/Tonnetz Insight (PLR 2.55, strain 0.76) |
| `cr-03` | 1804 | Beethoven Heroic Modulation | `classical-romantic` | Eb major | 11 | 2 | 4 | 2.20 | 0.807 | 1.83× | 3 | 1.33× | 4.00 | 0.971 | Amadeus Functional/Tonnetz Insight (PLR 2.20, strain 0.81) |
| `cr-04` | 1827 | Schubert Hexatonic Mediant Shift | `classical-romantic` | C major | 11 | 3 | 5 | 2.40 | 0.949 | 1.83× | 3 | 1.67× | 3.40 | 0.971 | Amadeus Functional/Tonnetz Insight (PLR 2.40, strain 0.95) |
| `cr-05` | 1839 | Chopin Chromatic Prelude | `classical-romantic` | E minor | 10 | 2 | 4 | 2.67 | 0.803 | 2.00× | 2 | 2.00× | 3.56 | 1.500 | Amadeus Functional/Tonnetz Insight (PLR 2.67, strain 0.80) |
| `cr-06` | 1838 | Schumann Romantic Sequence | `classical-romantic` | F major | 10 | 2 | 5 | 2.00 | 0.850 | 2.00× | 2 | 2.50× | 2.44 | 1.500 | Balanced Dual-Lens Convergence (4 convergent bars, Drop-2 L1 2.44) |
| `cr-07` | 1878 | Brahms Third-Relation Ballade | `classical-romantic` | D major | 12 | 0 | 6 | 1.82 | 0.784 | 2.00× | 3 | 2.00× | 2.91 | 1.459 | Amadeus Functional/Tonnetz Insight (PLR 1.82, strain 0.78) |
| `cr-08` | 1860 | Liszt Chromatic Mediants | `classical-romantic` | A minor | 11 | 2 | 5 | 2.00 | 0.975 | 1.83× | 3 | 1.67× | 3.80 | 1.371 | Amadeus Functional/Tonnetz Insight (PLR 2.00, strain 0.97) |
| `sb-01` | 1930 | Rhythm Changes A-Section | `swing-bebop` | Bb major | 15 | 0 | 6 | 2.43 | 0.800 | 1.88× | 3 | 2.00× | 3.43 | 1.794 | Amadeus Functional/Tonnetz Insight (PLR 2.43, strain 0.80) |
| `sb-02` | 1945 | Autumn Minor-Major Cycle | `swing-bebop` | G minor | 13 | 1 | 5 | 2.67 | 0.819 | 1.86× | 2 | 2.50× | 3.25 | 1.794 | Balanced Dual-Lens Convergence (5 convergent bars, Drop-2 L1 3.25) |
| `sb-03` | 1939 | Five-Key Standard Cycle | `swing-bebop` | Ab major | 14 | 3 | 6 | 2.38 | 1.152 | 2.00× | 3 | 2.00× | 3.54 | 1.459 | Amadeus Functional/Tonnetz Insight (PLR 2.38, strain 1.15) |
| `sb-04` | 1938 | Cherokee Bridge Cycle | `swing-bebop` | Bb major | 14 | 3 | 5 | 2.08 | 1.683 | 2.00× | 3 | 1.67× | 2.77 | 1.459 | Barry 3-Parent Collapse (5 scales → 3 parents, 1.67× compression) |
| `sb-05` | 1946 | Bebop Bird Changes | `swing-bebop` | F major | 14 | 2 | 6 | 2.62 | 0.876 | 2.00× | 3 | 2.00× | 3.23 | 1.459 | Barry 3-Parent Collapse (6 scales → 3 parents, 2.00× compression) |
| `sb-06` | 1951 | Bird Blues Descent | `swing-bebop` | F major | 16 | 4 | 7 | 2.80 | 1.037 | 2.00× | 3 | 2.33× | 2.60 | 1.794 | Barry 3-Parent Collapse (7 scales → 3 parents, 2.33× compression) |
| `sb-07` | 1944 | Dim-to-ii-V Descent | `swing-bebop` | Bb major | 15 | 3 | 7 | 2.79 | 0.981 | 1.88× | 3 | 2.33× | 2.79 | 1.794 | Barry 3-Parent Collapse (7 scales → 3 parents, 2.33× compression) |
| `sb-08` | 1930 | Ballad Half-Step Bridge | `swing-bebop` | Db major | 16 | 4 | 5 | 2.73 | 1.685 | 2.00× | 3 | 1.67× | 3.00 | 1.459 | Barry 3-Parent Collapse (5 scales → 3 parents, 1.67× compression) |
| `pm-01` | 1959 | Three-Tonic Major-Third Matrix | `postbop-modal` | B major | 15 | 3 | 5 | 2.29 | 1.857 | 1.88× | 3 | 1.67× | 3.71 | 1.459 | Barry 3-Parent Collapse (5 scales → 3 parents, 1.67× compression) |
| `pm-02` | 1959 | Coltrane Substitution Cycle | `postbop-modal` | D major | 14 | 4 | 5 | 2.08 | 1.453 | 2.00× | 3 | 1.67× | 4.46 | 1.794 | Amadeus Functional/Tonnetz Insight (PLR 2.08, strain 1.45) |
| `pm-03` | 1959 | Dorian Half-Step Modal Shift | `postbop-modal` | D minor | 11 | 3 | 1 | 3.80 | 1.121 | 1.83× | 3 | 0.33× | 3.80 | 0.971 | Amadeus Functional/Tonnetz Insight (PLR 3.80, strain 1.12) |
| `pm-04` | 1961 | Modal Planing Dialogue | `postbop-modal` | D minor | 11 | 3 | 2 | 3.60 | 1.287 | 1.83× | 3 | 0.67× | 4.00 | 1.371 | Balanced Dual-Lens Convergence (11 convergent bars, Drop-2 L1 4.00) |
| `pm-05` | 1965 | Quartal Suspended Cycle | `postbop-modal` | D major | 8 | 2 | 2 | 3.43 | 1.653 | 2.00× | 2 | 1.00× | 3.14 | 1.500 | Barry 3-Parent Collapse (2 scales → 2 parents, 1.00× compression) |
| `pm-06` | 1965 | Non-Functional Pivot Dance | `postbop-modal` | Eb major | 13 | 4 | 5 | 2.33 | 1.571 | 1.86× | 3 | 1.67× | 2.67 | 1.794 | Barry 3-Parent Collapse (5 scales → 3 parents, 1.67× compression) |
| `pm-07` | 1964 | Lydian-Minor Chromatic Urge | `postbop-modal` | F# minor | 12 | 4 | 4 | 2.91 | 2.228 | 2.00× | 3 | 1.33× | 3.46 | 1.459 | Barry 3-Parent Collapse (4 scales → 3 parents, 1.33× compression) |
| `pm-08` | 1964 | Chromatic Minor-Major Noir | `postbop-modal` | C minor | 14 | 2 | 4 | 3.08 | 1.100 | 2.00× | 3 | 1.33× | 3.85 | 1.459 | Barry 3-Parent Collapse (4 scales → 3 parents, 1.33× compression) |

---

## 5. Scaling to Local BYO Corpora (1,000+ Works)

In strict compliance with **[ADR-014](./decisions.md)** and [`copyright-and-boundaries.md`](./copyright-and-boundaries.md), `amadeus-corpus` and `barry-core::monograph` never bundle copyrighted Real Book charts, iReal packs, or third-party SQLite databases. Instead, researchers can ingest arbitrary local directories at runtime:

- **Humdrum `**kern` (e.g., 371 Bach Chorales), DCML `.rntxt` (Beethoven/Mozart/Chopin), `.abc`, `.mei`, `.musicxml`:** via `amadeus_corpus::analyze_corpus_directory(dir, default_era)` and `amadeus-py`'s GIL-releasing `rayon` batch runner.
- **Custom Jazz / Weimar Corpora (`.json` or `.csv`):** via `barry monograph --byo ./my-corpus.json` (`barry_core::monograph::parse_byo_corpus_works`).

---

## Related Documentation
- **[5-Idiom Dual-Lens Benchmark (`dual-lens-benchmark.md`)](./dual-lens-benchmark.md)** — Focused 60-bar / 97-chord chorus comparison (`1.81×` parsimony, `-41.6%` Drop-2 L1).
- **[Technical Architecture (`architecture.md`)](./architecture.md)** — Layered dual-engine crate topology & `amadeus-corpus` / `barry-core::monograph` pipeline.
- **[Future Vision (`future-vision.md`)](./future-vision.md)** — Full `v1.0.0` GA milestone ledger across Horizons 1–5.
- **[Interactive Dual-Lens Studio (`packages/barry-ts/demo/dual-lens.html`)](../packages/barry-ts/demo/dual-lens.html)** — Audition and compare `amadeus` vs. `barry` live in Chrome.
