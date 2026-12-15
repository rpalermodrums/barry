# Kit 04 — Fux Five-Species Counterpoint & Baroque Figured Bass

> **Level:** Undergraduate Classical Theory II–IV · Counterpoint & Keyboard Harmony  
> **Duration:** 4–5 class sessions (one per species + figured-bass realization)  
> **Interactive Studios:** [`amadeus/lab.html`](../../../amadeus/packages/amadeus-ts/demo/lab.html) · [`amadeus/index.html`](../../../amadeus/packages/amadeus-ts/demo/index.html)

---

## 1. Learning Objectives

By the end of this module, students will be able to:

1. Compose and critique strict **Fux 1st–5th Species Counterpoint** (`1:1` note-against-note, `2:1` half-note passing tones, `4:1` quarter-note diminutions & *nota cambiata*, syncopated `7-6`/`4-3`/`9-8`/`2-3` suspensions, and **5th-Species Florid Counterpoint**) with zero parallel 5ths/8ves.
2. Realize Baroque **Figured Bass** lines (`6`, `64`, `7`, `65`, `43`, `42`, chromatic `#`/`b` alterations) in 4-part SATB obeying classical doubling (never doubling the leading tone or chordal 7th) and tendency-tone resolution.
3. Separate unlabelled polyphonic MIDI scores into coherent Soprano/Alto/Tenor/Bass lines using **Chew & Wu `VoSA`** and analyze Bach chorales in **Humdrum `**kern`** and **RomanText (`.rntxt`)** using explicit `Dialect::Classical` figures (`It+6`, `Fr+6`, `Ger+6`, `N6`).

---

## 2. Guided Studio Walkthrough

1. **Five-Species Counterpoint Lab (`amadeus/lab.html` → Lab 2)**:
   - Choose the classic **Fux D-Dorian Cantus Firmus**. Generate and audition **1st → 2nd → 3rd → 4th (Suspensions) → 5th (Florid)** species on the live 49.8 KB 6-bus Rust/WASM `AudioWorklet` v2.
   - Inspect the live engraved **2-voice Grand Staff SVG** (exact accidentals, cross-barline suspension ties in green, rhythmic diminutions) and click **↓ MusicXML** to open the 2-part score in MuseScore, Dorico, or Finale.
2. **Polyphonic Voice Separation (`amadeus/lab.html` → VoSA Inspector)**: Feed a polyphonic chorale chord progression or MIDI excerpt and inspect how `VoSA` partitions overlapping notes into non-crossing SATB streams.
3. **Core Theory Explorer (`amadeus/index.html`)**: Compare Classical vs. Jazz Roman numeral dialects (`I6` first-inversion triad vs. major 6th) and verify Baroque well-temperaments (`Werckmeister III`, `Vallotti`, `Kirnberger III`).

---

## 3. Printable CLI & MusicXML Worksheet Commands

```bash
# 1. Solve Fux D-Dorian across all 5 species
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- counterpoint --key "D dorian" --species first D4 F4 E4 D4 G4 F4 A4 G4 F4 E4 D4
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- counterpoint --key "D dorian" --species third D4 F4 E4 D4 G4 F4 A4 G4 F4 E4 D4
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- counterpoint --key "D dorian" --species fourth D4 F4 E4 D4 G4 F4 A4 G4 F4 E4 D4
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- counterpoint --key "D dorian" --species fifth D4 F4 E4 D4 G4 F4 A4 G4 F4 E4 D4

# 2. Realize a classic Rule-of-the-Octave / Baroque figured bass line in SATB
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- figured-bass \
  --key "C major" "C3: B2:6 C3: F2:65 G2:7 C3:"

# 3. Run Chew-Wu VoSA polyphonic voice separation on a MIDI / MusicXML / **kern score
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- separate-voices path/to/chorale.krn --max-voices 4

# 4. Contextually spell raw MIDI with Meredith PS13s1 and inspect classical RomanText / **kern
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- spell 61 63 64 66 68 69 72 73
```

---

## 4. Assignment & Grading Rubric (100 Points)

**Student Deliverable:** Submit (a) an original 10-bar **5th-Species Florid Counterpoint** above a provided cantus firmus exported as MusicXML 4.0 (containing ≥ 2 legal prepared suspensions, ≥ 1 *nota cambiata* or stepwise quarter diminution, and a single melodic climax), plus (b) a 4-voice SATB **Figured Bass** realization verified against `amadeus figured-bass`.

| Criterion | Exemplary (90–100%) | Proficient (75–89%) | Developing (<75%) | Weight |
|---|---|---|---|---|
| **Voice-Leading Integrity** | Zero parallel 5ths/8ves, zero direct/hidden 5ths into outer voices, zero voice crossings. | 1 minor hidden 5th or spacing slip. | Multiple parallel 5ths/8ves or crossings. | 30% |
| **Suspension & Dissonance Treatment** | All `7-6`/`4-3`/`9-8`/`2-3` suspensions properly prepared on weak beat and resolved down by step; clean passing/neighbor tones. | 1 weakly prepared suspension or uncompensated leap. | Unresolved dissonances on strong beats. | 25% |
| **Melodic Craft & Florid Variety** | Singable arch with single high climax, balanced rhythmic variety (1st–4th species idioms), idiomatic cadence. | Competent melody with slightly repetitive rhythm. | Aimless leaps or static rhythmic profile. | 25% |
| **Figured Bass Doubling & Spelling** | Exact Baroque doubling (no doubled leading tone/7th); accurate enharmonics (`F#` vs `Gb`, `It+6`/`Ger+6`). | 1 doubling flaw or enharmonic typo. | Incorrect chord realizations or uncancelled tendencies. | 20% |
