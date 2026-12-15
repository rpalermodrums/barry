# Kit 05 — Dual Geometry: Tonnetz, Spiral Array & 4D Q₄ Hypercube

> **Level:** Advanced Undergraduate / Graduate Music Theory & Computational Musicology  
> **Duration:** 2–3 seminar sessions + quantitative corpus lab  
> **Interactive Studios:** [`geometry.html`](../../packages/barry-ts/demo/geometry.html) · [`dual-lens.html`](../../packages/barry-ts/demo/dual-lens.html) · [`amadeus/lab.html`](../../../amadeus/packages/amadeus-ts/demo/lab.html)

---

## 1. Learning Objectives

By the end of this module, students will be able to:

1. Navigate **Neo-Riemannian Tonnetz** transformations (`P`, `L`, `R`, and compound `PL`/`LP`/`SLIDE`) as exact parsimonious triad moves on a 2D pitch-class lattice.
2. Compute and interpret **Elaine Chew's 3D Spiral Array** ($r = 1,\; h = \sqrt{2/15}$) tonal tension metrics — **Center of Effect (CE)**, **Cloud Diameter**, **Cloud Momentum**, and **Tensile Strain** — across tonal and chromatic modulations.
3. Visualize Barry Harris's **4D $Q_4$ Diminished Hypercube** (16 vertices per parent $D_0, D_1, D_2$) and **Bipolar $\{-1, 0, +1\}^4$ Borrow Vectors** to see how chromatic mediants, tritone substitutions, and Major-3rd Coltrane portals compress into a single Diminished Parent.
4. Design and interpret an **Empirical Dual-Lens Corpus Experiment** comparing functional Roman-numeral analysis against Barry's 3-Parent compression (reproducing our [`docs/dual-lens-benchmark.md`](../dual-lens-benchmark.md) findings: `1.81×` mean parsimony, `-41.6%` tighter Drop-2 L1 voice-leading).

---

## 2. Guided Studio Walkthrough

1. **Dual-Geometry Interactive Canvas (`geometry.html`)**:
   - Load **Giant Steps** and press **Play**: watch the left **Chew 3D Spiral Array** tensile strain spike to `~1.29` across the `B → G → Eb` major-third portals while the right **4D $Q_4$ Hypercube** stays anchored across minimal Diminished Parent switches (`2.27×` compression).
   - Switch to **Chopin Chromatic** (`2.50×` compression) and click directly on individual **Tonnetz triangles** (left) and **$Q_4$ hypercube vertices** (right) to audition Neo-Riemannian `P`/`L`/`R` moves vs. Barry 1-note semitone borrows side by side.
2. **Head-to-Head Dual-Lens Comparator (`dual-lens.html`)**: Drop any `.mid` or `.musicxml` score to compare bar-by-bar functional Roman numerals + Tonnetz steps (`amadeus`) against Barry 6th-Dim scales + Diminished Parents (`barry`), then click **🎼 Engrave Full Score** to inspect the MusicXML 4.0 Grand Staff.
3. **Spiral Array Tension Curves (`amadeus/lab.html`)**: Plot multi-window Tensile Strain, Cloud Diameter, and Cloud Momentum curves and export live **OSC 1.0** telemetry packets (`/amadeus/tension`).

---

## 3. Printable CLI & Computational Lab Commands

```bash
# 1. Inspect a Dual-Geometry snapshot (Tonnetz + Spiral Array + 4D Q4 Hypercube)
cargo run -p barry-cli -- geometry "Dm7 G7 Cmaj7 A7alt"

# 2. Run head-to-head Dual-Lens comparisons across all 6 cross-genre benchmarks
cargo run -p barry-cli -- compare --list
cargo run -p barry-cli -- compare --benchmark giant-steps
cargo run -p barry-cli -- compare --benchmark chopin-em-prelude

# 3. Reproduce the full 5-idiom Empirical Dual-Lens Corpus Benchmark (Markdown & JSON)
cargo run -p barry-cli -- benchmark-corpus
cargo run -p barry-cli -- benchmark-corpus --format json > dual-lens-data.json

# 4. Compute Chew 3D Spiral Array tension curves directly from amadeus-cli
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- spiral-tension --key "C major" Cmaj7 Eb7 Abmaj7 B7 Emaj7
```

---

## 4. Assignment & Grading Rubric (100 Points)

**Student Deliverable:** Choose one 16–32 bar chromatic work (Baroque chorale, Romantic prelude, or Post-Bop jazz form), analyze it in both `geometry.html` and `dual-lens.html` (or via `amadeus-py` / `barry-py` in Python), and submit a 2–3 page quantitative comparison explaining *where* functional/Spiral-Array analysis offers superior explanatory power and *where* Barry's 3-Parent / $Q_4$ hypercube yields stronger parsimony.

| Criterion | Exemplary (90–100%) | Proficient (75–89%) | Developing (<75%) | Weight |
|---|---|---|---|---|
| **Geometric Accuracy (Tonnetz & Q₄)** | Correctly derives `P`/`L`/`R` chains, $D_0/D_1/D_2$ parent assignments, and Bipolar borrow vectors. | 1–2 minor label errors on chromatic pivots. | Confuses Tonnetz axes or diminished parents. | 30% |
| **Spiral Array Quantitative Rigor** | Accurately interprets Tensile Strain, Cloud Diameter, and Cloud Momentum peaks relative to formal modulations. | Reports metrics accurately with shallow musical commentary. | Misinterprets tension metrics or omits data. | 25% |
| **Dual-Lens Synthesis & Critique** | Articulates a nuanced, evidence-backed verdict showing why both lenses are complementary. | Clear comparison but favors one framework uncritically. | Descriptive summary without analytical comparison. | 25% |
| **Reproducibility** | Includes exact CLI/Python commands or exported JSON/MusicXML artifacts reproducing every figure. | Partial commands or missing parameter details. | Unreproducible numbers. | 20% |
