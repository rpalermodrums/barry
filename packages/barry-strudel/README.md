# `@barry-jazz/strudel` (`v1.0.0`)

Official Barry Harris 6th-Diminished, Borrowing, 5-Horn Supersax, and Neo-Riemannian Tonnetz live-coding combinators for [Strudel](https://strudel.cc/) (`@strudel/core`).

## Combinators

| Combinator | Description |
|---|---|
| `barry6dim(tonic, kind, options)` | 8-step Barry Harris Scale-of-Chords cycle (`major6`, `minor6`, `melodic_minor6`, `harmonic_minor6`, `dom7`, `dom7b5`) in `close`, `drop2`, or `drop3` voicings. |
| `borrow(baseNotes, indicesOrDeltas, direction)` | 1/2/3-note Barry Harris semitone borrowing from the adjacent passing diminished chord. |
| `supersax(melodyNotes, chordSymbol, options)` | 5-horn Supersax closed-voicing block harmonization with baritone octave doubling. |
| `tonnetzWalk(startTriad, ops, octave)` | Neo-Riemannian `P`/`L`/`R` transformation chains (e.g. `"LPLPLP"` Coltrane hexatonic cycle). |
| `movementPattern(dsl, options)` | Evaluates Barry's Movement Mini-DSL (`"C6 ^1 ^2 v1 | G7 ^1 v1"`) directly into timed chord stacks. |

## Quick Usage in Strudel

```js
import { note } from "@strudel/core";
import { barry6dim, borrow, supersax, tonnetzWalk, movementPattern } from "@barry-jazz/strudel";

// 8-chord C Major 6th-Diminished Drop-2 cycle
note(barry6dim("C", "major6", { voicing: "drop2" }).mini).s("piano");

// 5-horn Supersax soli line over G7
note(supersax(["g5", "f5", "e5", "d5", "b4"], "G7").mini).s("sawtooth");

// Giant Steps / Coltrane hexatonic Tonnetz walk
note(tonnetzWalk("B", "LPLPLP").mini).s("rhodes");

// Barry Movement Mini-DSL
note(movementPattern("C6 ^1 ^2 v1 | Dm7 ^1 | G7 ^1 v1").mini).s("piano");
```

## Verify Locally

```bash
node packages/barry-strudel/test/smoke.mjs
```
