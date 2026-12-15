# Kit 02 — Bebop Rhythmic Parity & Solo Architecture

> **Level:** Undergraduate / Graduate Jazz Improvisation I–III  
> **Duration:** 3–4 class sessions + weekly Trading-4s lab  
> **Interactive Studios:** [`practice.html`](../../packages/barry-ts/demo/practice.html) *(Trading 4s + Acoustic Mic YIN + Band Reactivity)* · [`radio.html`](../../packages/barry-ts/demo/radio.html) *(Concert Arcs + Taste Critic)*

---

## 1. Learning Objectives

By the end of this module, students will be able to:

1. Apply Barry Harris's **Descending Half-Step Parity Rules** across Major, Dominant, and Minor scales so chord tones land cleanly on downbeats regardless of starting degree (`1`, `3`, `5`, `7` vs. `2`, `4`, `6`).
2. Construct idiomatic bebop phrases combining **Chords-Up / Scale-Down**, **Octave-Drop Pivots**, **5-4-3-2 degree triggers**, and **barline guide-tone enclosures**.
3. Interpret empirical **Weimar / Jazzomat (`MeloSpy`)** solo diagnostics — 8-slot Beat-Class Histogram, Syncopation Index, Interval Shannon Entropy, and Pfleiderer & Frieler **Midlevel Units (MLUs)** — to self-diagnose rhythmic stiffness or scalar monotony.
4. Improvise dynamically across a **6-section Concert Arc** (`Intro → Head → Solo Build → Trading 4s → 5-Horn Shout → Tag`) and respond to real-time **ReaLJam-style Band Reactivity** over either MIDI or an **Acoustic Mic** (`C`, `Bb`, or `Eb` horns).

---

## 2. Guided Studio Walkthrough

1. **Concert Architecture & Adaptive Swing (`radio.html`)**: Enable **Concert Arc Mode** and **Adaptive Swing Micro-Timing**. Track how the 6-pillar **Taste Critic** and golden-ratio climax bar shape motif callbacks, harmonic clarity, and breath/space across sections.
2. **Live Trading-4s with MIDI or Acoustic Mic (`practice.html`)**:
   - Horn, guitar, and vocal players activate **Acoustic Mic Pitch-to-MIDI** (`mic-pitch.js`), select their transposition (`C` Concert, `Bb` Tenor/Trumpet, `Eb` Alto/Bari), and verify the live cents tuner.
   - Paste a standard `irealb://` URL or Impro-Visor `.ls` chart to generate an instant **Barry Harmonic X-Ray**, then trade 4s while monitoring the live **Band Reactivity** HUD (pocket swing ratio, sparsity/answer mode) and post-take **Weimar Fingerprint**.
3. **Grammar Learner Loop**: Extract a probabilistic jazz grammar (PCFG) from a student's own 4-bar take and replay their style over a brand-new progression to expose unconscious rhythmic and intervallic habits.

---

## 3. Printable CLI & Analysis Worksheet Commands

```bash
# 1. Verify descending half-step rules across Major, Dominant & Minor
cargo run -p barry-cli -- descend G --start G5 --family dominant
cargo run -p barry-cli -- descend C --start C5 --family major

# 2. Generate, audit, and export a 3-part jazz trio over a ii-V-I-VI turnaround
cargo run -p barry-cli -- line Dm7 G7 Cmaj7 A7alt --play

# 3. Inspect empirical Weimar MLU fingerprint on a built-in standard
cargo run -p barry-cli -- weimar autumn-leaves

# 4. Browse all 12 canonical Bebop Cells and realize one over G7
cargo run -p barry-cli -- cells
cargo run -p barry-cli -- cells --id barry-5432 --chord G7

# 5. Generate a declarative PCFG solo in Bird / Barry / Miles / Coltrane styles
cargo run -p barry-cli -- grammar --list
cargo run -p barry-cli -- grammar --name BarryBebop Dm7 G7 Cmaj7 A7alt

# 6. Export a full 6-section Concert Arc arrangement
cargo run -p barry-cli -- concert autumn-leaves
```

---

## 4. Assignment & Grading Rubric (100 Points)

**Student Deliverable:** Perform two 16-bar Trading-4s choruses in `practice.html` (via MIDI keyboard or Acoustic Mic) over a `ii–V–I` standard or Jazz Blues, screenshot/export the **Weimar Solo Fingerprint** + **Barry Parity Audit**, and transcribe one 4-bar phrase showing exact half-step placements and guide-tone target resolutions.

| Criterion | Exemplary (90–100%) | Proficient (75–89%) | Developing (<75%) | Weight |
|---|---|---|---|---|
| **Rhythmic Parity & Guide-Tone Targets** | ≥ 85% downbeat chord-tone alignment; intentional half-step insertions on descending lines. | 70–84% parity; occasional off-grid chromatic skips. | Frequent parity breaks; unclear harmonic outline. | 30% |
| **Weimar MLU & Rhythmic Balance** | Balanced mix of `Line`, `Arpeggio`, `Lick`, and `Void` (breath); healthy offbeat syncopation (`0.28–0.45`). | Audible phrases but overly dense (little `Void`) or purely stepwise. | Uniform running eighth notes with no phrasing breath. | 25% |
| **Dynamic Band Reactivity** | Clear call-and-response with Barry's reactive comping and solo replies; builds climax across bars 9–14. | Responsive on most trades; modest dynamic arc. | Plays independently of band density or cues. | 25% |
| **Written Transcription & Analysis** | Accurate rhythmic notation with labeled `5-4-3-2`, pivot, enclosure, and half-step rule annotations. | Correct notes with 1–2 missing rule labels. | Incomplete transcription or mislabeled rules. | 20% |
