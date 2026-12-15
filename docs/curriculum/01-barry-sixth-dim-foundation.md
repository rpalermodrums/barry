# Kit 01 — Barry Harris 6th-Diminished Foundation

> **Level:** Undergraduate Jazz Theory I–II · Jazz Piano / Comping Lab  
> **Duration:** 2–3 class sessions (150–225 min) + daily SM-2 practice drills  
> **Interactive Studios:** [`story.html`](../../packages/barry-ts/demo/story.html) · [`index.html`](../../packages/barry-ts/demo/index.html) · [`rosetta.html`](../../packages/barry-ts/demo/rosetta.html) · [`practice.html`](../../packages/barry-ts/demo/practice.html)

---

## 1. Learning Objectives

By the end of this module, students will be able to:

1. Derive the **3 Diminished Parents** ($D_0, D_1, D_2$) and **4 Augmented Parents** from the Chromatic and Whole-Tone scales (*Chromatic Genesis*).
2. Construct and voice-lead all **6 Scales of Chords** (`Major 6th-Dim`, `Minor 6th-Dim`, `Melodic Minor 6th-Dim`, `Harmonic Minor 6th-Dim`, `Dom7-Dim`, `Dom7b5-Dim`) in Close, Drop-2, Drop-3, and Drop-2+4 spreads.
3. Explain any `maj7`, `m7`, `m7b5`, `7alt`, or Monk voicing as a **1-, 2-, or 3-note borrow** from its parent 6th-diminished scale — without memorizing separate disconnected chord-scale charts.
4. Apply Barry's core substitutions (**Important Minor**, **Tritone's Minor**, and the **Family of Four Dominants / Four Brothers**) over `ii–V–I` and minor cadences.

---

## 2. Guided Studio Walkthrough

1. **Chromatic Genesis & Breathing (`story.html`)**: Step through Chapters 1–3 with audio on. Have students lower a single note of $D_0$ (`C–Eb–Gb–A`) by half-step to generate all Four Brothers (`B7`, `D7`, `F7`, `Ab7`), then raise a single note to produce the 4 related minor-6ths.
2. **Pro Studio Sandbox (`index.html`)**: Audition `C Major 6th-Dim` in `Drop-2`, then switch to `C Minor 6th-Dim` and `G Dom7-Dim`. Compare how every scale degree alternates strictly between a Tonic 6th/7th chord and the passing Diminished 7th chord.
3. **Rosetta Stone Translation (`rosetta.html`)**: Map familiar Berklee chord-scale labels (`Dorian`, `Lydian`, `Altered`, `Half-Whole Dim`) and classical cadences (`Fr+6`, `Ger+6`, `Neapolitan`) directly into Barry's Diminished/Augmented parents.
4. **Daily Mastery Drills (`practice.html` → Daily Barry Trainer tab)**: Assign 15 minutes/day on `sixth_dim_inversion`, `borrow_chord`, and `dim_parent_ear` categories using SM-2 spaced repetition.

---

## 3. Printable CLI & MusicXML Worksheet Commands

```bash
# 1. Generate a printable C Major 6th-Dim Drop-2 cycle worksheet (MusicXML 4.0 + MIDI + WAV)
cargo run -p barry-cli -- cycle C --kind major6 --spread drop2 \
  --musicxml worksheets/kit01-c-maj6dim-drop2.musicxml \
  --midi worksheets/kit01-c-maj6dim-drop2.mid

# 2. Generate Melodic & Harmonic Minor 6th-Dim comparison sheets
cargo run -p barry-cli -- cycle C --kind minor6 --spread drop2 --musicxml worksheets/kit01-c-min6dim.musicxml

# 3. Inspect chord-to-6th-dim mappings (Important Minor, Tritone's Minor, Four Brothers)
cargo run -p barry-cli -- map Dm7
cargo run -p barry-cli -- map G7alt

# 4. Enumerate all 1- and 2-note borrowings inside C Major 6th-Dim
cargo run -p barry-cli -- borrow C --kind major6 --count 1
cargo run -p barry-cli -- borrow C --kind major6 --count 2

# 5. Voicing X-Ray: decompose a Thelonious Monk retained-borrow voicing
cargo run -p barry-cli -- monk
cargo run -p barry-cli -- xray "C3 E3 Bb3 D4 F#4"
```

---

## 4. Assignment & Grading Rubric (100 Points)

**Student Deliverable:** Submit (a) a written/engraved harmonization of an 8-bar melody using alternating Tonic-6th ↔ Passing-Dim7 Drop-2 voicings with at least two 1-note borrows and one contrary-motion cadence, plus (b) a recorded/MIDI verification via `practice.html` (minimum 80% accuracy on `sixth_dim_inversion` and `borrow_chord` drills).

| Criterion | Exemplary (90–100%) | Proficient (75–89%) | Developing (<75%) | Weight |
|---|---|---|---|---|
| **Scale-of-Chords Accuracy** | Zero wrong chord/dim7 alternations across all 8 bars; exact enharmonic spelling. | 1–2 minor enharmonic or passing-dim7 slips. | Breaks Tonic ↔ Dim7 parity repeatedly. | 30% |
| **Borrowing Fluency** | Clean 1- and 2-note borrows resolving smoothly by half-step; accurate X-Ray labels. | Borrows structurally valid but voice-leading leaps > 5 st. | Static block chords without borrowing. | 25% |
| **Voice-Leading & Spread** | Consistent Drop-2/Drop-3 spacing; zero low-interval muddiness; contrary motion at cadence. | Mostly clean spacing with occasional inner-voice crossing. | Frequent voice crossings or muddy low 3rds. | 25% |
| **Live Ear & Keyboard Drill** | ≥ 85% SM-2 accuracy across `sixth_dim_inversion`, `borrow_chord`, and `dim_parent_ear`. | 70–84% accuracy with steady tempo. | < 70% accuracy or incomplete drills. | 20% |
