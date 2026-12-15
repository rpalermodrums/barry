/**
 * Official `@strudel/core` Mini-Notation Bridge for `barry` (ADR-003).
 *
 * Zero-runtime-dependency TypeScript helpers that convert Barry Harris 6th-diminished scales,
 * movement DSL patterns, and voice-led jazz progressions into valid, immediately playable
 * `@strudel/core` mini-notation expressions (e.g. paste directly into https://strudel.cc).
 */

import {
  evalMovementPattern,
  harmonizedCycle,
  voiceLeadProgression,
} from "../pkg/barry_wasm.js";

export type BarryScaleKind = "major6" | "minor6" | "dom7" | "dom7b5";
export type BarrySpreadKind = "close" | "drop2" | "drop3" | "drop24";

export interface StrudelRenderOptions {
  /** Strudel sound / synth name (default `"gm_epiano1"`). */
  synth?: string;
  /** Optional `.slow(n)` cycle factor. */
  slow?: number;
  /** Optional `.cpm(n)` cycles-per-minute directive. */
  cpm?: number;
  /** Wrap in `note("...")` with `.s(...)` chain (default `true`; set `false` for raw mini-notation). */
  wrapExpr?: boolean;
}

/** Convert an `amadeus`/`barry` spelled pitch (e.g. `"Bb4"`, `"F#3"`, `"C4"`) into Strudel note syntax (`"bb4"`, `"f#3"`, `"c4"`). */
export function pitchToStrudel(pitch: string): string {
  return pitch.trim().replace(/♭/g, "b").replace(/♯/g, "#").toLowerCase();
}

/** Convert a slice of spelled pitches into a simultaneous Strudel polyphonic chord token `"[g3,c4,e4,a4]"`. */
export function voicingToStrudelChord(pitches: readonly string[]): string {
  const cleaned = pitches.map(pitchToStrudel).filter(Boolean);
  if (cleaned.length === 0) return "~";
  if (cleaned.length === 1) return cleaned[0];
  return `[${cleaned.join(",")}]`;
}

function wrapStrudel(mini: string, opts: StrudelRenderOptions = {}): string {
  if (opts.wrapExpr === false) return mini;
  const synth = opts.synth ?? "gm_epiano1";
  const parts = [`note("${mini}")`, `.s("${synth}")`];
  if (opts.slow && opts.slow > 0 && opts.slow !== 1) {
    parts.push(`.slow(${opts.slow})`);
  }
  if (opts.cpm && opts.cpm > 0) {
    parts.push(`.cpm(${Number(opts.cpm.toFixed(1))})`);
  }
  return parts.join("");
}

/**
 * Convert an ordered sequence of voicings (`string[][]`) into a valid `@strudel/core`
 * mini-notation expression using angle-bracket bar alternation (`<...>`).
 */
export function voicingSequenceToStrudel(
  voicings: readonly (readonly string[])[],
  opts: StrudelRenderOptions = {},
): string {
  if (voicings.length === 0) {
    return wrapStrudel("~", opts);
  }
  const tokens = voicings.map((v) => voicingToStrudelChord(v));
  const mini = tokens.length > 1 ? `<${tokens.join(" ")}>` : tokens[0];
  return wrapStrudel(mini, opts);
}

interface MovementRow {
  onset_beat: number;
  duration_beats: number;
  pitches: string[];
}

/**
 * Evaluate a Barry Harris Movement Mini-DSL pattern (`"+1 +1 c(+1,-1) [-1 -1] b1"`)
 * via WASM and format its rational-timed voicings into `@strudel/core` mini-notation!
 */
export function movementDslToStrudel(
  tonic: string,
  dsl: string,
  opts: StrudelRenderOptions & {
    kind?: BarryScaleKind;
    spread?: BarrySpreadKind;
    octave?: number;
  } = {},
): string {
  const rows = evalMovementPattern(
    tonic,
    opts.kind ?? "major6",
    opts.spread ?? "drop2",
    opts.octave ?? 4,
    dsl,
  ) as MovementRow[];

  if (!Array.isArray(rows) || rows.length === 0) {
    return wrapStrudel("~", opts);
  }

  // Group equal-beat slots so sub-beat rational subdivisions become `[a b]` inside Strudel!
  const beatBuckets = new Map<number, string[]>();
  for (const r of rows) {
    const beatIdx = Math.floor(r.onset_beat + 1e-6);
    const list = beatBuckets.get(beatIdx) ?? [];
    list.push(voicingToStrudelChord(r.pitches));
    beatBuckets.set(beatIdx, list);
  }
  const maxBeat = Math.max(...beatBuckets.keys());
  const slots: string[] = [];
  for (let b = 0; b <= maxBeat; b++) {
    const bucket = beatBuckets.get(b);
    if (!bucket || bucket.length === 0) {
      slots.push("~");
    } else if (bucket.length === 1) {
      slots.push(bucket[0]);
    } else {
      slots.push(`[${bucket.join(" ")}]`);
    }
  }
  return wrapStrudel(slots.join(" "), opts);
}

/**
 * Convert one of Barry Harris's 4 Scales of Chords (`major6`, `minor6`, `dom7`, `dom7b5`)
 * harmonized cycle into a `@strudel/core` mini-notation expression!
 */
export function sixthDimScaleToStrudel(
  tonic: string,
  kind: BarryScaleKind = "major6",
  spread: BarrySpreadKind = "drop2",
  octave = 4,
  opts: StrudelRenderOptions = {},
): string {
  const cycle = harmonizedCycle(tonic, kind, spread, octave) as string[][];
  return voicingSequenceToStrudel(cycle, opts);
}

interface VoicedSlice {
  pitches: string[];
  chord_symbol: string;
}

/**
 * Voice-lead any jazz chord progression (`["Dm7", "G7", "Cmaj7", "A7alt"]`) in any
 * `JazzVoicingStyle` (`"rootless-ab"`, `"barry-drop2"`, `"so-what"`, `"shell"`, etc.)
 * and emit a ready-to-paste `@strudel/core` mini-notation pattern!
 */
export function progressionToStrudel(
  chords: readonly string[],
  opts: StrudelRenderOptions & {
    style?: string;
    beatsPerChord?: number;
    lowMidi?: number;
    highMidi?: number;
  } = {},
): string {
  if (chords.length === 0) {
    return wrapStrudel("~", opts);
  }
  const slices = voiceLeadProgression(
    [...chords],
    opts.style ?? "rootless-ab",
    opts.beatsPerChord ?? 4,
    opts.lowMidi ?? 48,
    opts.highMidi ?? 76,
  ) as VoicedSlice[];

  const voicings = slices.map((s) => s.pitches);
  return voicingSequenceToStrudel(voicings, opts);
}
