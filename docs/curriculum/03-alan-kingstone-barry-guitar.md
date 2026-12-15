# Kit 03 — Alan Kingstone Barry Harris Guitar

> **Level:** Jazz Guitar Studio · Guitar Arranging & Chord-Melody  
> **Duration:** 2–3 studio workshops + daily neck-walking routine  
> **Interactive Studios:** [`practice.html`](../../packages/barry-ts/demo/practice.html) *(Barry Guitar Neck tab)* · [`index.html`](../../packages/barry-ts/demo/index.html)

---

## 1. Learning Objectives

By the end of this module, guitarists will be able to:

1. Walk all **8 alternating inversions** (4 Tonic-6th ↔ 4 Passing-Dim7) of `Maj6 Dim`, `Min6 Dim`, `Dom7 Dim`, and `Dom7b5 Dim` cleanly up the 6-string fretboard in **Drop-2** (`6543`, `5432`, `4321`), **Drop-3** (`6432`, `5321`), and **Drop-2+4** (`6532`, `5421`) string sets.
2. Optimize fingerings using exact **fret-span and playability scores** without sacrificing smooth 4-voice inner-voice movement.
3. Harmonize static melody notes by moving the lower 3 voices through the 6th-diminished scale (*Static-Melody Inner Movement*) and expand/contract outer voices in **contrary motion**.
4. Apply **1- and 2-note borrowing** on guitar grips to produce lush chord-melody arrangements and modern rootless comping voicings.

---

## 2. Guided Studio Walkthrough

1. **Interactive 6-String Neck (`practice.html` → Barry Guitar Neck tab)**:
   - Select `Cmaj6` on `Drop-2` (`4321` top four strings). Toggle between **Note Names** and **Role Badges** (Root / Chord Tone / Dim7 Passing Tone) and click **Walk Full 8-Chord 6th-Dim Scale Up Neck** to hear the alternating grips on the 49.8 KB 6-bus Rust/WASM `AudioWorklet` v2.
   - Switch to `Drop-3` (`6432`) and `Drop-2+4` (`6532`) to compare open-voiced guitar spreads, fret spans, and playability ratings across frets `0–17`.
   - Repeat with `Cm6`, `G7`, and `G7b5` (and practice connecting `Dm6` → `G7` → `Cmaj6` on a single string set!).
2. **Contrary Motion & Under-Melody (`index.html`)**: Practice holding a fixed high-E melody pitch while moving strings `2–4` through alternating 6th-dim and dim7 grips.

---

## 3. Printable CLI & Fretboard Worksheet Commands

```bash
# 1. Solve all 8 inversions of Cmaj6 in Drop-2 (4321), Drop-3 (6432), and Drop-2+4 (6532)
cargo run -p barry-cli -- guitar Cmaj6 --drop drop2 --strings 4321
cargo run -p barry-cli -- guitar Cmaj6 --drop drop3 --strings 6432
cargo run -p barry-cli -- guitar Cmaj6 --drop drop24 --strings 6532

# 2. Compare Minor 6th-Dim and Dominant 7th-Dim cycles on the middle 4 strings (5432)
cargo run -p barry-cli -- fret-cycle C --kind minor6 --spread drop2 --max-span 4
cargo run -p barry-cli -- fret-cycle G --kind dom7 --spread drop2 --max-span 4

# 3. Generate static-melody inner movement & contrary-motion guitar studies
cargo run -p barry-cli -- under-melody C --kind major6 --spread drop2 --steps 4
cargo run -p barry-cli -- contrary C --kind major6 --spread drop2

# 4. Evaluate a Strudel/Alda Barry Movement Mini-DSL exercise
cargo run -p barry-cli -- pattern C --kind major6 "+1 +1 c(+1,-1) [-1 -1] b1"
```

---

## 4. Assignment & Grading Rubric (100 Points)

**Student Deliverable:** Play and record (a) full ascending/descending 8-chord 6th-dim cycles in `Cmaj6` and `Cm6` on both `4321` Drop-2 and `6432` Drop-3 without pausing between grips, plus (b) an 8-bar chord-melody turnaround (`ii–V–I–VI`) incorporating at least one Drop-2+4 spread, one static-melody inner move, and two 1-note borrows.

| Criterion | Exemplary (90–100%) | Proficient (75–89%) | Developing (<75%) | Weight |
|---|---|---|---|---|
| **8-Inversion Neck Fluency** | Clean tone, connected voice-leading, zero muted/buzzing inner voices across frets 0–15. | 1–2 brief hesitations on high-register dim7 shifts. | Breaks flow or skips passing dim7 grips. | 35% |
| **Drop-2 / Drop-3 / Drop-2+4 Mastery** | Idiomatic string-set selection and ergonomic fret spans (≤ 4–5 frets). | Comfortable in Drop-2; uneven transitions in Drop-3/2+4. | Limited to single string set or root-position barres. | 25% |
| **Borrowing & Inner Movement** | Seamless static-melody inner motion and audible half-step borrow resolutions. | Uses 1–2 borrows correctly with minor timing gaps. | Block-chord harmonization without inner motion. | 25% |
| **Time Feel & Dynamic Balance** | Clear top-voice melody projection above balanced inner voices in pocket swing. | Steady tempo with occasional uneven voice balance. | Melody buried inside chord voicings. | 15% |
