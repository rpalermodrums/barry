import assert from "node:assert/strict";
import {
  barry6dim,
  borrow,
  supersax,
  tonnetzWalk,
  movementPattern,
  registerBarryCombinators,
} from "../dist/index.js";

// 1. barry6dim: 8 alternating tonic / dim7 drop-2 voicings
const c6 = barry6dim("C", "major6", { voicing: "drop2" });
assert.equal(c6.events.length, 8, "barry6dim should emit 8 cycle chords");
assert.equal(c6.events[0].midi.length, 4, "each drop-2 chord has 4 voices");
assert.ok(c6.mini.includes("["), "mini-notation should wrap chord stacks");

// Melodic & Harmonic minor 6th-dim support
const cmHarm = barry6dim("C", "harmonic_minor6", { voicing: "close" });
assert.equal(cmHarm.events.length, 8);
assert.ok(cmHarm.events[0].midi.includes(70), "harmonic_minor6 tonic includes b7 (Bb4=70)");

// 2. borrow: 1-note borrow raising 6th (A4 -> Bb4) or 5th -> b6
const b = borrow(["c4", "e4", "g4", "a4"], [3], "up");
assert.equal(b.events.length, 2);
assert.equal(b.events[1].midi[3] - b.events[0].midi[3], 1, "single note raised by 1 semitone");

// 3. supersax: 5-horn closed-voicing block soli with baritone octave double
const sax = supersax(["g5", "f5", "e5", "d5"], "G7", { baritoneDouble: true });
assert.equal(sax.events.length, 4);
assert.equal(sax.events[0].midi.length, 5, "Supersax high melody should produce 5 horns");
assert.equal(
  sax.events[0].midi[4] - sax.events[0].midi[0],
  12,
  "Baritone doubles Alto 1 lead an octave below"
);

// 4. tonnetzWalk: L-P-L-P-L-P hexatonic cycle returns to start triad (B -> Eb -> G -> B)
const hex = tonnetzWalk("B", "LPLPLP", 4);
assert.equal(hex.events.length, 7);
assert.deepEqual(hex.events[0].midi, hex.events[6].midi, "LPLPLP closes the hexatonic cycle");

// 5. movementPattern: Barry Movement Mini-DSL
const mov = movementPattern("C6 ^1 ^2 v1 | G7 ^1 v1", { voicing: "drop2" });
assert.equal(mov.events.length, 7);
assert.ok(mov.toStrudel((s) => `note("${s}")`).startsWith('note("['), "toStrudel adapter works");

// 6. registerBarryCombinators onto a mock Strudel scope
const mockStrudel = {};
registerBarryCombinators(mockStrudel, (s) => ({ mini: s }));
assert.equal(typeof mockStrudel.barry6dim, "function");
assert.equal(typeof mockStrudel.tonnetzWalk, "function");
assert.ok(mockStrudel.barry6dim("F", "major6").mini.includes("["));

console.log("PASS: @barry-jazz/strudel smoke tests (6/6 assertions green)");
