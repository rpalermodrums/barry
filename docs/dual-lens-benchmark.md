# Empirical Dual-Lens Corpus Benchmark (`barry-dual-lens-v0.2`)

> **TL;DR:** Running `amadeus` (functional Roman-numeral harmony, Chew 3D Spiral Array tension, Bill Evans Rootless A/B voice-leading) head-to-head against `barry` (Barry Harris 6th-Diminished & 3-Parent Diminished Genesis, Drop-2 voice-leading, Weimar MLU fingerprinting) across five clean-room idiomatic styles shows a **1.81× mean harmonic parsimony compression** (peaking at **2.50×** on Chopin-style Romantic chromaticism and **2.27×** on Coltrane/Giant Steps major-third portals) and **41.6% tighter voice-leading L1 distance** (`2.91` vs. `4.98` semitones/change).

---

## 1. Methodology & Clean-Room Corpus Design

To test Barry Harris's *"Theory of Theories"* parsimony hypothesis reproducibly without bundling any copyrighted compositions (**ADR-014**), `crates/barry-core/src/benchmark.rs` defines the deterministic, 100% clean-room CC0 benchmark corpus **`barry-dual-lens-v0.2`**:

- **5 Representative Musical Idioms (60 bars, 97 chords total):**
  1. **Baroque Chorale Cadences (Bach-style)** — 8 bars, 16 chords (diatonic functional cadences, secondary dominants, passing diminished chords).
  2. **Romantic Chromaticism (Chopin-style)** — 8 bars, 16 chords (chromatic mediants, augmented-sixth / tritone-sub linear bass motion, mode mixture).
  3. **Classic Bebop (Rhythm Changes A+B)** — 16 bars, 24 chords (turnarounds, `iii–vi–ii–V` chains, cycle-of-fifths dominant bridge).
  4. **Post-Bop Coltrane / Giant Steps** — 16 bars, 26 chords (symmetric major-third tonal portals modulating rapidly across `B`, `G`, and `Eb`).
  5. **Monk Quartal & Altered Blues** — 12 bars, 15 chords (dominant blues framework with retained-borrow rubs, altered dominants, and angular harmonic rhythm).
- **Measurements Computed per Idiom:**
  - **Functional Changes (`amadeus`)**: Number of distinct functional chord-symbol transitions.
  - **Parent Changes (`barry`)**: Number of transitions across Barry Harris's 3 Diminished Parents ($D_0, D_1, D_2$).
  - **Parsimony Ratio**: $\text{Functional Changes} / \text{Parent Changes}$ (higher = stronger compression under Barry's 3-parent lens).
  - **Voice-Leading L1 Distance**: Total semitone displacement per chord change comparing `amadeus`/jazz **Bill Evans Rootless Auto-AB** vs. **Barry 6th-Diminished Drop-2**.
  - **Chew Spiral Array 3D Tonal Tension** (`amadeus-core::spiral_array`, exact helix $r = 1,\; h = \sqrt{2/15}$):
    - *Tensile Strain*: Euclidean distance from local chord Center of Effect (CE) to the active key center.
    - *Cloud Diameter*: Maximum pairwise 3D distance within a window's pitch cloud.
    - *Cloud Momentum*: Step-to-step CE movement velocity across harmonic changes.
  - **Weimar / Jazzomat Solo Metrics** (`barry-core::weimar`): Interval Shannon entropy (bits) and Lerdahl-Jackendoff syncopation index over deterministic idiomatic solos.

---

## 2. Measured Results (`barry benchmark-corpus`)

All figures below were measured directly from `cargo run -p barry-cli -- benchmark-corpus` (`v1.0.0`):

| Idiom | Bars | Chords | Func Chg (`amadeus`) | Parent Chg (`barry`) | Parsimony | Parents/Bar | L1 Rootless | L1 Barry Drop-2 | Spiral Tensile Strain | Spiral Cloud Diam | Spiral Momentum | Weimar Entropy (bits) | Weimar Syncopation |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **Baroque Chorale Cadences (Bach-style)** | 8 | 16 | 15 | 10 | **1.50×** | 1.25 | 5.07 | **3.07** | 0.672 | 2.406 | 0.990 | 3.19 | 0.40 |
| **Romantic Chromaticism (Chopin-style)** | 8 | 16 | 15 | 6 | **2.50×** | 0.75 | 6.07 | **2.73** | 0.812 | 2.669 | 1.266 | 3.10 | 0.35 |
| **Classic Bebop (Rhythm Changes A+B)** | 16 | 24 | 19 | 14 | **1.36×** | 0.88 | 3.96 | **2.30** | 0.835 | 2.702 | 0.949 | 3.40 | 0.34 |
| **Post-Bop Coltrane / Giant Steps** | 16 | 26 | 25 | 11 | **2.27×** | 0.69 | 4.92 | **3.32** | 1.288 | 2.521 | 1.557 | 3.06 | 0.32 |
| **Monk Quartal & Altered Blues** | 12 | 15 | 14 | 10 | **1.40×** | 0.83 | 4.86 | **3.14** | 0.697 | 3.557 | 1.118 | 3.36 | 0.31 |
| **Corpus Mean** | **12** | **19.4** | **17.6** | **10.2** | **1.81×** | **0.88** | **4.98** | **2.91** | **0.861** | **2.771** | **1.176** | **3.22** | **0.34** |

---

## 3. Key Empirical Findings

1. **Where Barry Harris Compression Peaks (`2.27×`–`2.50×`)**:
   - **Romantic Chromaticism (`2.50×`, `0.75` parents/bar)** and **Post-Bop Coltrane / Giant Steps (`2.27×`, `0.69` parents/bar)** exhibit the highest compression ratios. Rapid chromatic mediants, tritone substitutions, and major-third key portals frequently share the exact same underlying Diminished Parent ($D_0, D_1,$ or $D_2$), collapsing 15–25 distinct chord labels into 6–11 parent regions.
2. **Chew Spiral Array Captures Tonal Tension Monotonically**:
   - 3D **Tensile Strain** cleanly separates functional diatonicism (**0.672** Baroque Chorale) and blues grounding (**0.697** Monk Blues) from chromatic Romantic modulation (**0.812**), Bebop turnarounds (**0.835**), and Coltrane's symmetric major-third leaps (**1.288** — nearly double Baroque strain, with peak **Cloud Momentum 1.557**).
   - **Cloud Diameter** peaks on **Monk Quartal & Altered Blues (`3.557`)**, accurately reflecting Monk's wide altered-tension and retained-borrow harmonic clouds even over a low-strain blues tonic.
3. **Barry 6th-Diminished Drop-2 Achieves 41.6% Tighter Voice-Leading**:
   - Across all five idioms, Barry Drop-2 averages **`2.91` semitones/change** vs. **`4.98` semitones/change** for Bill Evans Rootless Auto-AB — dropping as low as **`2.30` st/change** on Classic Bebop Rhythm Changes and **`2.73` st/change** (a **55% reduction** from `6.07`) on Chopin-style Romantic chromaticism.
4. **Why Dual-Lens Beats Either Theory Alone**:
   - **Baroque, Romantic & Post-Bop**: Barry's 3-Parent / 6th-Dim lens shines by exposing hidden symmetric voice-leading rails across dense chromaticism.
   - **Classic Bebop & Monk Altered Blues**: Both lenses are strictly complementary — `amadeus` captures the macro functional cadence (`ii–V–I` / blues form) and Spiral Array tension arc, while `barry` explains local 1/2-note borrows, passing diminished bridges, and inner-voice color.

---

## 4. Reproducing & Extending the Benchmark

### CLI
```bash
# Print Markdown table + per-idiom verdicts
cargo run -p barry-cli -- benchmark-corpus

# Machine-readable JSON output
cargo run -p barry-cli -- benchmark-corpus --format json
```

### TypeScript / WebAssembly
```ts
import { initBarry, benchmarkCorpusJson, benchmarkCorpusMarkdown } from "@rpalermodrums/barry";

await initBarry();
const report = JSON.parse(benchmarkCorpusJson());
console.log(benchmarkCorpusMarkdown());
```

### Extending to User-Local External Corpora (ADR-014)
To run this exact Dual-Lens pipeline over external research datasets you hold locally (e.g., **KernScores `**kern`**, **DCML `.rntxt`**, or a locally downloaded **Weimar Jazz Database `wjazzd.db`**), feed decoded timelines through `amadeus-py`'s parallel `analyze_corpus_batch` (`rayon`) and `barry-core`'s `compare_notes_dual_lens` / `analyze_solo_weimar` without bundling third-party data into Git.
