/**
 * @barry-jazz/strudel (v0.3.0)
 *
 * Official Barry Harris 6th-Diminished, Borrowing, 5-Horn Supersax & Neo-Riemannian
 * Tonnetz live-coding combinators compatible with `@strudel/core`.
 */

export type SixthDimKindName =
  | "major6"
  | "minor6"
  | "melodic_minor6"
  | "harmonic_minor6"
  | "dom7"
  | "dom7b5";

export type DropVoicingStyle = "close" | "drop2" | "drop3";

export interface BarryStrudelEvent {
  label: string;
  midi: number[];
  notes: string[];
  mini: string;
}

export interface BarryStrudelPattern {
  kind: string;
  events: BarryStrudelEvent[];
  mini: string;
  toString(): string;
  toStrudel<T = string>(miniFn?: (notation: string) => T): T;
}

export interface Barry6DimOptions {
  octave?: number;
  voicing?: DropVoicingStyle;
  steps?: number;
  descending?: boolean;
}

export interface SupersaxOptions {
  baritoneDouble?: boolean;
  baseOctave?: number;
}

export interface MovementOptions {
  octave?: number;
  voicing?: DropVoicingStyle;
}

const NOTE_NAMES_FLAT = ["c", "db", "d", "eb", "e", "f", "gb", "g", "ab", "a", "bb", "b"] as const;

const PC_MAP: Record<string, number> = {
  c: 0, "b#": 0,
  "c#": 1, db: 1,
  d: 2,
  "d#": 3, eb: 3,
  e: 4, fb: 4,
  f: 5, "e#": 5,
  "f#": 6, gb: 6,
  g: 7,
  "g#": 8, ab: 8,
  a: 9,
  "a#": 10, bb: 10,
  b: 11, cb: 11,
};

const SIXTH_DIM_INTERVALS: Record<SixthDimKindName, readonly number[]> = {
  major6: [0, 2, 4, 5, 7, 8, 9, 11],
  minor6: [0, 2, 3, 5, 7, 8, 9, 11],
  melodic_minor6: [0, 2, 3, 5, 7, 8, 9, 11], // raised #5 passing dim7 spelling
  harmonic_minor6: [0, 2, 3, 5, 7, 8, 10, 11],
  dom7: [0, 2, 4, 5, 7, 8, 10, 11],
  dom7b5: [0, 2, 4, 5, 6, 8, 10, 11],
};

export function parsePitchClass(token: string): number {
  const m = token.trim().toLowerCase().match(/^([a-g][#b]?)/);
  if (!m) throw new Error(`Invalid pitch class: ${token}`);
  const pc = PC_MAP[m[1]];
  if (pc === undefined) throw new Error(`Unknown pitch class: ${token}`);
  return pc;
}

export function parseNoteToMidi(note: string | number): number {
  if (typeof note === "number") return Math.max(0, Math.min(127, Math.round(note)));
  const m = note.trim().toLowerCase().match(/^([a-g][#b]?)(-?\d+)$/);
  if (!m) {
    const pc = parsePitchClass(note);
    return 60 + pc;
  }
  const pc = PC_MAP[m[1]];
  const oct = parseInt(m[2], 10);
  return Math.max(0, Math.min(127, (oct + 1) * 12 + pc));
}

export function midiToNoteName(midi: number): string {
  const clamped = Math.max(0, Math.min(127, Math.round(midi)));
  const pc = ((clamped % 12) + 12) % 12;
  const oct = Math.floor(clamped / 12) - 1;
  return `${NOTE_NAMES_FLAT[pc]}${oct}`;
}

export function formatChordMini(midi: number[]): string {
  const sorted = [...midi].sort((a, b) => a - b);
  return `[${sorted.map(midiToNoteName).join(",")}]`;
}

function applyDropVoicing(close4: number[], style: DropVoicingStyle): number[] {
  const s = [...close4].sort((a, b) => a - b);
  if (s.length < 4 || style === "close") return s;
  if (style === "drop2") {
    return [s[2] - 12, s[0], s[1], s[3]].sort((a, b) => a - b);
  }
  // drop3
  return [s[1] - 12, s[0], s[2], s[3]].sort((a, b) => a - b);
}

function makePattern(kind: string, events: BarryStrudelEvent[]): BarryStrudelPattern {
  const mini = events.map((e) => e.mini).join(" ");
  return {
    kind,
    events,
    mini,
    toString() {
      return mini;
    },
    toStrudel<T = string>(miniFn?: (notation: string) => T): T {
      if (typeof miniFn === "function") return miniFn(mini);
      return mini as unknown as T;
    },
  };
}

/**
 * Generate a Barry Harris 8-step 6th-Diminished Scale-of-Chords cycle in Strudel mini-notation.
 * Alternates tonic inversions (even steps) and passing dim7 inversions (odd steps).
 */
export function barry6dim(
  tonic = "C",
  kind: SixthDimKindName = "major6",
  options: Barry6DimOptions = {}
): BarryStrudelPattern {
  const rootPc = parsePitchClass(tonic);
  const intervals = SIXTH_DIM_INTERVALS[kind] ?? SIXTH_DIM_INTERVALS.major6;
  const octave = options.octave ?? 4;
  const voicing = options.voicing ?? "drop2";
  const steps = Math.max(1, Math.min(16, options.steps ?? 8));
  const descending = Boolean(options.descending);

  const scaleMidi = (stepIdx: number): number => {
    const octShift = Math.floor(stepIdx / 8);
    const deg = ((stepIdx % 8) + 8) % 8;
    return (octave + 1 + octShift) * 12 + rootPc + intervals[deg];
  };

  const events: BarryStrudelEvent[] = [];
  for (let i = 0; i < steps; i++) {
    const step = descending ? steps - 1 - i : i;
    const close4 = [
      scaleMidi(step),
      scaleMidi(step + 2),
      scaleMidi(step + 4),
      scaleMidi(step + 6),
    ];
    const midi = applyDropVoicing(close4, voicing);
    const isDim = step % 2 === 1;
    events.push({
      label: `${tonic.toUpperCase()} ${kind} #${step + 1} (${isDim ? "°7" : "Tonic"})`,
      midi,
      notes: midi.map(midiToNoteName),
      mini: formatChordMini(midi),
    });
  }

  return makePattern(`barry6dim:${tonic}:${kind}`, events);
}

/**
 * Apply Barry Harris 1/2/3-note borrowing to a base chord voicing.
 * `deltas` can be a signed semitone array (e.g. `[0, 0, 0, 1]`) or indices + direction (`"up" | "down"`).
 */
export function borrow(
  baseNotes: (string | number)[],
  indicesOrDeltas: number[],
  direction: "up" | "down" | "signed" = "up"
): BarryStrudelPattern {
  const baseMidi = baseNotes.map(parseNoteToMidi).sort((a, b) => a - b);
  const morphed = [...baseMidi];

  if (direction === "signed") {
    for (let i = 0; i < Math.min(morphed.length, indicesOrDeltas.length); i++) {
      morphed[i] += Math.max(-2, Math.min(2, Math.trunc(indicesOrDeltas[i])));
    }
  } else {
    const step = direction === "down" ? -1 : 1;
    for (const idx of indicesOrDeltas) {
      if (idx >= 0 && idx < morphed.length) {
        morphed[idx] += step;
      }
    }
  }

  const events: BarryStrudelEvent[] = [
    {
      label: "Base Voicing",
      midi: baseMidi,
      notes: baseMidi.map(midiToNoteName),
      mini: formatChordMini(baseMidi),
    },
    {
      label: `Borrowed (${direction})`,
      midi: morphed,
      notes: morphed.map(midiToNoteName),
      mini: formatChordMini(morphed),
    },
  ];
  return makePattern("borrow", events);
}

function inferScaleForChordSymbol(symbol: string): { tonicPc: number; kind: SixthDimKindName } {
  const trimmed = symbol.trim();
  const rootPc = parsePitchClass(trimmed);
  const tail = trimmed.replace(/^[A-Ga-g][#b]?/, "").toLowerCase();
  if (tail.includes("7b5") || tail.includes("7#11")) return { tonicPc: rootPc, kind: "dom7b5" };
  if (tail.startsWith("m7") || tail.startsWith("min7") || tail.startsWith("m6") || tail.startsWith("m")) {
    if (tail.includes("maj7")) return { tonicPc: rootPc, kind: "melodic_minor6" };
    return { tonicPc: rootPc, kind: "minor6" };
  }
  if (tail.startsWith("7") || tail.includes("9") || tail.includes("13") || tail.includes("alt")) {
    return { tonicPc: rootPc, kind: "dom7" };
  }
  return { tonicPc: rootPc, kind: "major6" };
}

/**
 * Harmonize a melody line into a 5-horn Supersax closed-voicing soli block
 * (`Alto 1` lead + 3 alternating Barry 6th-Dim inner voices + `Baritone` doubling lead an octave below).
 */
export function supersax(
  melodyNotes: (string | number)[],
  chordSymbol = "C6",
  options: SupersaxOptions = {}
): BarryStrudelPattern {
  const { tonicPc, kind } = inferScaleForChordSymbol(chordSymbol);
  const intervals = SIXTH_DIM_INTERVALS[kind];
  const baritoneDouble = options.baritoneDouble ?? true;

  // Build ordered 8-note scale table across MIDI 24..108
  const ladder: number[] = [];
  for (let oct = 1; oct <= 8; oct++) {
    for (const iv of intervals) {
      ladder.push(oct * 12 + tonicPc + iv);
    }
  }

  const events: BarryStrudelEvent[] = melodyNotes.map((raw, idx) => {
    const lead = parseNoteToMidi(raw);
    // Find nearest scale degree at or below lead
    let nearestIdx = 0;
    let bestDist = 999;
    for (let i = 0; i < ladder.length; i++) {
      const d = Math.abs(ladder[i] - lead);
      if (d < bestDist) {
        bestDist = d;
        nearestIdx = i;
      }
    }
    const v2 = ladder[Math.max(0, nearestIdx - 2)];
    const v3 = ladder[Math.max(0, nearestIdx - 4)];
    const v4 = ladder[Math.max(0, nearestIdx - 6)];
    const horns = [v4, v3, v2, lead];
    if (baritoneDouble) {
      const bari = Math.max(40, lead - 12);
      if (bari < v4 - 1) horns.unshift(bari);
    }
    const midi = [...new Set(horns)].sort((a, b) => a - b);
    return {
      label: `Supersax #${idx + 1} (${midiToNoteName(lead)} over ${chordSymbol})`,
      midi,
      notes: midi.map(midiToNoteName),
      mini: formatChordMini(midi),
    };
  });

  return makePattern(`supersax:${chordSymbol}`, events);
}

interface TriadState {
  rootPc: number;
  isMajor: boolean;
}

function parseTriad(symbol: string): TriadState {
  const rootPc = parsePitchClass(symbol);
  const tail = symbol.trim().replace(/^[A-Ga-g][#b]?/, "").toLowerCase();
  const isMajor = !(tail.startsWith("m") && !tail.startsWith("maj"));
  return { rootPc, isMajor };
}

function applyPlr(t: TriadState, op: string): TriadState {
  switch (op.toUpperCase()) {
    case "P":
      return { rootPc: t.rootPc, isMajor: !t.isMajor };
    case "L":
      return t.isMajor
        ? { rootPc: (t.rootPc + 4) % 12, isMajor: false }
        : { rootPc: (t.rootPc + 8) % 12, isMajor: true };
    case "R":
      return t.isMajor
        ? { rootPc: (t.rootPc + 9) % 12, isMajor: false }
        : { rootPc: (t.rootPc + 3) % 12, isMajor: true };
    default:
      return t;
  }
}

function triadToMidi(t: TriadState, octave = 4): number[] {
  const base = (octave + 1) * 12 + t.rootPc;
  return [base, base + (t.isMajor ? 4 : 3), base + 7];
}

/**
 * Walk the Neo-Riemannian Tonnetz via any sequence of `P`, `L`, `R` operations
 * (e.g. `tonnetzWalk("C", "LPLPLP")` yields the exact Coltrane/hexatonic pole cycle).
 */
export function tonnetzWalk(
  startTriad = "C",
  ops: string | string[] = "LRPL",
  octave = 4
): BarryStrudelPattern {
  let state = parseTriad(startTriad);
  const opList = Array.isArray(ops)
    ? ops.flatMap((s) => s.toUpperCase().split("")).filter((c) => "PLR".includes(c))
    : ops.toUpperCase().split("").filter((c) => "PLR".includes(c));

  const formatLabel = (t: TriadState, opTag: string) =>
    `${NOTE_NAMES_FLAT[t.rootPc].toUpperCase()}${t.isMajor ? "" : "m"}${opTag ? ` (${opTag})` : ""}`;

  const events: BarryStrudelEvent[] = [];
  const startMidi = triadToMidi(state, octave);
  events.push({
    label: formatLabel(state, "Start"),
    midi: startMidi,
    notes: startMidi.map(midiToNoteName),
    mini: formatChordMini(startMidi),
  });

  for (const op of opList) {
    state = applyPlr(state, op);
    const midi = triadToMidi(state, octave);
    events.push({
      label: formatLabel(state, op),
      midi,
      notes: midi.map(midiToNoteName),
      mini: formatChordMini(midi),
    });
  }

  return makePattern(`tonnetzWalk:${startTriad}`, events);
}

/**
 * Evaluate Barry Harris's Movement Mini-DSL (e.g. `"C6 ^1 ^2 v1 | G7 ^1 v1"`)
 * into a timed Strudel chord progression pattern.
 *
 * Supported movement tokens after a chord symbol:
 * - `^N` : move N steps up the chord's 6th-Diminished scale
 * - `vN` : move N steps down the chord's 6th-Diminished scale
 * - `0` or `.` : hold current inversion
 */
export function movementPattern(
  dsl: string,
  options: MovementOptions = {}
): BarryStrudelPattern {
  const octave = options.octave ?? 4;
  const voicing = options.voicing ?? "drop2";
  const tokens = dsl
    .replace(/\|/g, " ")
    .split(/\s+/)
    .map((t) => t.trim())
    .filter(Boolean);

  let currentChord = "C6";
  let currentScale = inferScaleForChordSymbol(currentChord);
  let currentStep = 0;
  const events: BarryStrudelEvent[] = [];

  const emitStep = (label: string) => {
    const intervals = SIXTH_DIM_INTERVALS[currentScale.kind];
    const scaleMidi = (stepIdx: number): number => {
      const octShift = Math.floor(stepIdx / 8);
      const deg = ((stepIdx % 8) + 8) % 8;
      return (octave + 1 + octShift) * 12 + currentScale.tonicPc + intervals[deg];
    };
    const close4 = [
      scaleMidi(currentStep),
      scaleMidi(currentStep + 2),
      scaleMidi(currentStep + 4),
      scaleMidi(currentStep + 6),
    ];
    const midi = applyDropVoicing(close4, voicing);
    events.push({
      label,
      midi,
      notes: midi.map(midiToNoteName),
      mini: formatChordMini(midi),
    });
  };

  for (const tok of tokens) {
    if (/^\^\d*$/.test(tok)) {
      const delta = tok.length > 1 ? parseInt(tok.slice(1), 10) : 1;
      currentStep += delta;
      emitStep(`${currentChord} ${tok}`);
    } else if (/^v\d*$/i.test(tok)) {
      const delta = tok.length > 1 ? parseInt(tok.slice(1), 10) : 1;
      currentStep -= delta;
      emitStep(`${currentChord} ${tok}`);
    } else if (tok === "." || tok === "0") {
      emitStep(`${currentChord} hold`);
    } else {
      currentChord = tok;
      currentScale = inferScaleForChordSymbol(tok);
      currentStep = 0;
      emitStep(currentChord);
    }
  }

  return makePattern("movementPattern", events);
}

/**
 * Register all 5 Barry Harris combinators directly onto a `@strudel/core` namespace or `globalThis`.
 */
export function registerBarryCombinators(
  target: Record<string, unknown> = globalThis as unknown as Record<string, unknown>,
  miniFn?: (notation: string) => unknown
): Record<string, unknown> {
  const wrap =
    <A extends unknown[]>(fn: (...args: A) => BarryStrudelPattern) =>
    (...args: A) =>
      miniFn ? fn(...args).toStrudel(miniFn) : fn(...args);

  target.barry6dim = wrap(barry6dim);
  target.borrow = wrap(borrow);
  target.supersax = wrap(supersax);
  target.tonnetzWalk = wrap(tonnetzWalk);
  target.movementPattern = wrap(movementPattern);
  return target;
}

export default {
  barry6dim,
  borrow,
  supersax,
  tonnetzWalk,
  movementPattern,
  registerBarryCombinators,
  parsePitchClass,
  parseNoteToMidi,
  midiToNoteName,
  formatChordMini,
};
