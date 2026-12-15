# Kit 06 — Xenharmonic MOS, Wilson CPS & MIDI 2.0 Microtonality

> **Level:** Advanced Theory · Electronic Music · Microtonal Composition & Music Technology  
> **Duration:** 2–3 lab sessions  
> **Interactive Studios:** [`amadeus/lab.html`](../../../amadeus/packages/amadeus-ts/demo/lab.html) *(Xenharmonic MOS/CPS + Microtonal Ear + MTS `.syx` + MIDI 2.0 `.midi2`)* · [`radio.html`](../../packages/barry-ts/demo/radio.html) *(MIDI 2.0 Export)*

---

## 1. Learning Objectives

By the end of this module, students will be able to:

1. Contrast historical **Just Intonation (5-Limit JI)**, **Pythagorean**, **Quarter-Comma Meantone**, and Baroque **Well-Temperaments** (`Werckmeister III`, `Vallotti`, `Kirnberger III`) in exact cents deviation and acoustic beating.
2. Construct Erv Wilson **Moment of Symmetry (MOS)** scales (`L`/`s` step signatures and bright-to-dark modes) in `12-`, `19-`, `22-`, `31-`, and `53-EDO` using `amadeus-xenharmonic`'s 128-bit `EdoSet`.
3. Build **Wilson Combination Product Sets (CPS)** — including the 6-note **Hexany** (`[1, 3, 5, 7]` choose 2) and 20-note **Eikosany** (`[1, 3, 5, 7, 9, 11]` choose 3) — and verify comma vanishing in **Regular Temperaments** (*Meantone*, *Porcupine*, *Miracle*, *Blackwood*).
4. Deliver exact microtonal pitches into modern hardware and DAWs across all three wire standards (**ADR-008**): **MPE MIDI** (`±0.29¢`), **408-byte MIDI Tuning Standard `.syx` / MTS-ESP** (`~0.0061¢`), and **native MIDI 2.0 UMP Pitch 7.25 `.midi2` Clip Files** (`~0.000003¢`).

---

## 2. Guided Studio Walkthrough

1. **Microtonal Ear & Well-Temperaments (`amadeus/lab.html` → Tuning Lab)**:
   - Audition a `C` major triad and `F#` major triad via the live 49.8 KB 6-bus Rust/WASM `AudioWorklet` v2 (`note_on_hz`) across `12-TET`, `5-Limit JI` (`E4 = -13.69¢`), `Quarter-Comma Meantone`, `Werckmeister III`, `Vallotti`, and `31-EDO` (hearing the exact `C#4 != Db4` enharmonic diesis!).
   - Click **↓ `.syx`** on any temperament row to download a spec-compliant 408-byte MTS Bulk Tuning Dump ready for hardware synths and DAWs.
2. **Xenharmonic MOS & Wilson CPS Explorer (`amadeus/lab.html`)**:
   - Generate a `31-EDO` Meantone MOS (`5L 2s` diatonic, `7L 3s` decatonic) or a `22-EDO` Porcupine MOS (`7L 1s`) and audition every mode live via `note_on_hz`.
   - Load the **Wilson Hexany** (`[1, 3, 5, 7]` choose 2) to hear symmetrical Just Intonation triadic lattices with zero conventional tonic gravity.
   - Click **↓ `.midi2` (MIDI 2.0 UMP Clip)** to export native 64-bit UMP Pitch 7.25 clips (and compare with `radio.html`'s **↓ `.midi2`** export for jazz arrangements).

---

## 3. Printable CLI & Studio Worksheet Commands

```bash
# 1. Explore Erv Wilson MOS scales, Wilson CPS Hexany/Eikosany, and Regular Temperaments
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- xenharmonic --edo 31 --gen 18 --size 7
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- xenharmonic --cps 1,3,5,7 --choose 2
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- xenharmonic --temperaments

# 2. Export a 408-byte MIDI Tuning Standard (.syx) Bulk Tuning Dump for 31-EDO or 5-Limit JI
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- export-mts --tuning ji5 --out ji5.syx
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- export-mts --tuning edo31 --out edo31.syx

# 3. Export a native MIDI 2.0 UMP Clip File (.midi2) with Pitch 7.25 microtonal precision
cargo run --manifest-path ../amadeus/Cargo.toml -p amadeus-cli -- export-midi2 Cmaj7 Dm7 G7 --tuning edo31 --out study.midi2
cargo run -p barry-cli -- export-midi2 autumn-leaves --out autumn-leaves.midi2
```

---

## 4. Assignment & Grading Rubric (100 Points)

**Student Deliverable:** Compose a 16-bar microtonal etude in either (a) a non-12-EDO **Moment of Symmetry** scale (`19-`, `22-`, or `31-EDO`) or (b) a **Wilson Hexany** Just Intonation lattice. Export the etude as BOTH a **`.midi2` (MIDI 2.0 UMP Clip)** and a **408-byte MTS `.syx`** tuning table (or MPE `.mid`), accompanied by a 1-page tuning sheet specifying the generator, `L`/`s` step pattern, vanished comma(s), and cent table.

| Criterion | Exemplary (90–100%) | Proficient (75–89%) | Developing (<75%) | Weight |
|---|---|---|---|---|
| **Xenharmonic Structure Accuracy** | Exact MOS `L`/`s` signature or Wilson CPS ratios verified via `amadeus xenharmonic`; vanished comma mathematically explained. | Correct scale degrees with minor ratio/cent documentation gaps. | Inconsistent step pattern or broken tuning table. | 30% |
| **Musical Exploitation of Tuning** | Idiomatically uses intervals impossible in 12-TET (e.g., 31-EDO neutral 3rds/harmonic 7ths or Hexany harmonic/subharmonic triads). | Clean texture but writes mostly 12-TET clichés. | Pitch choices feel random rather than tuning-aware. | 30% |
| **Wire-Format Delivery (`.midi2` / `.syx` / MPE)** | Valid decodable `.midi2` UMP Pitch 7.25 clip + verified 408-byte MTS `.syx` checksum (or MPE `.mid`) matching the written cent table. | One export format valid; minor channel/header issue in secondary export. | Exports quantized to 12-TET or malformed bytes. | 25% |
| **Documentation & Listening Notes** | Clear cent-deviation table and reflective acoustic comparison against 12-TET. | Accurate table with brief listening notes. | Missing cent table or reflection. | 15% |
