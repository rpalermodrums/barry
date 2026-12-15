// Real-time Acoustic Mic Pitch-to-MIDI Engine (YIN autocorrelation, zero external deps)
// Supports RMS noise gating, confidence thresholding, onset/offset hysteresis,
// live cents-deviation telemetry, horn transposition (C, Bb +2, Eb +9/-3),
// and a built-in synthetic harmonic test-tone simulator for permissionless testing.

const NOTE_NAMES = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

export const HORN_TRANSPOSITIONS = Object.freeze({
  C: Object.freeze({
    id: "C",
    label: "C (Concert)",
    writtenShift: 0,
    midiShift: 0,
    description: "Concert pitch (piano, guitar, flute, trombone, voice)",
  }),
  Bb: Object.freeze({
    id: "Bb",
    label: "Bb (Tenor / Trumpet +2)",
    writtenShift: 2,
    midiShift: 2,
    description: "Written a major 2nd above concert (+2 semitones)",
  }),
  Eb: Object.freeze({
    id: "Eb",
    label: "Eb (Alto / Bari +9 / -3)",
    writtenShift: 9,
    midiShift: -3,
    description: "Written a major 6th above (+9) / minor 3rd below (-3)",
  }),
});

export function midiToNoteName(midi) {
  if (!Number.isFinite(midi)) return "—";
  const rounded = Math.round(midi);
  const pc = ((rounded % 12) + 12) % 12;
  const oct = Math.floor(rounded / 12) - 1;
  return `${NOTE_NAMES[pc]}${oct}`;
}

export function hzToMidiInfo(hz) {
  if (!Number.isFinite(hz) || hz <= 0) {
    return { midiFloat: null, midi: null, cents: 0, noteName: "—" };
  }
  const midiFloat = 69 + 12 * Math.log2(hz / 440);
  const midi = Math.round(midiFloat);
  const cents = Math.round((midiFloat - midi) * 100);
  return { midiFloat, midi, cents, noteName: midiToNoteName(midi) };
}

export function transposeMidiForHorn(concertMidi, transpositionId = "C", mode = "written") {
  const preset = HORN_TRANSPOSITIONS[transpositionId] || HORN_TRANSPOSITIONS.C;
  const shift = mode === "midi" ? preset.midiShift : preset.writtenShift;
  return concertMidi + shift;
}

/**
 * Pure YIN fundamental frequency estimator (de Cheveigne & Kawahara, 2002).
 * Operates on a mono Float32Array time-domain buffer.
 */
export function detectPitchYin(buffer, sampleRate, opts = {}) {
  const rmsGate = opts.rmsGate ?? 0.014;
  const yinThreshold = opts.yinThreshold ?? 0.15;
  const minHz = opts.minHz ?? 65;   // ~C2 (covers baritone sax, guitar E2, male voice)
  const maxHz = opts.maxHz ?? 1760; // ~A6 (covers trumpet/alto/flute upper register)

  const n = buffer.length;
  let sumSq = 0;
  for (let i = 0; i < n; i++) {
    const s = buffer[i];
    sumSq += s * s;
  }
  const rms = Math.sqrt(sumSq / n);
  if (rms < rmsGate || !Number.isFinite(rms)) {
    return { hz: null, confidence: 0, rms };
  }

  const half = Math.floor(n / 2);
  const tauMin = Math.max(2, Math.floor(sampleRate / maxHz));
  const tauMax = Math.min(half - 2, Math.ceil(sampleRate / minHz));
  if (tauMax <= tauMin) {
    return { hz: null, confidence: 0, rms };
  }

  const diff = new Float32Array(tauMax + 1);
  for (let tau = 1; tau <= tauMax; tau++) {
    let acc = 0;
    for (let j = 0; j < half; j++) {
      const d = buffer[j] - buffer[j + tau];
      acc += d * d;
    }
    diff[tau] = acc;
  }

  // Cumulative mean normalized difference function (CMNDF)
  const cmndf = new Float32Array(tauMax + 1);
  cmndf[0] = 1;
  let runningSum = 0;
  for (let tau = 1; tau <= tauMax; tau++) {
    runningSum += diff[tau];
    cmndf[tau] = runningSum > 0 ? (diff[tau] * tau) / runningSum : 1;
  }

  // Absolute threshold with local-minimum search
  let bestTau = -1;
  for (let tau = tauMin; tau <= tauMax; tau++) {
    if (cmndf[tau] < yinThreshold) {
      while (tau + 1 <= tauMax && cmndf[tau + 1] < cmndf[tau]) {
        tau++;
      }
      bestTau = tau;
      break;
    }
  }

  // Fallback to global minimum if no dip crossed threshold (still gated by confidence below)
  if (bestTau === -1) {
    let minVal = Infinity;
    for (let tau = tauMin; tau <= tauMax; tau++) {
      if (cmndf[tau] < minVal) {
        minVal = cmndf[tau];
        bestTau = tau;
      }
    }
  }

  if (bestTau <= 0) {
    return { hz: null, confidence: 0, rms };
  }

  const confidence = Math.max(0, Math.min(1, 1 - cmndf[bestTau]));

  // Parabolic interpolation around bestTau for sub-sample accuracy
  let refinedTau = bestTau;
  if (bestTau > 1 && bestTau < tauMax) {
    const s0 = cmndf[bestTau - 1];
    const s1 = cmndf[bestTau];
    const s2 = cmndf[bestTau + 1];
    const denom = 2 * (2 * s1 - s2 - s0);
    if (Math.abs(denom) > 1e-9) {
      const delta = (s2 - s0) / denom;
      if (Math.abs(delta) <= 1) {
        refinedTau = bestTau + delta;
      }
    }
  }

  const hz = sampleRate / refinedTau;
  if (!Number.isFinite(hz) || hz < minHz || hz > maxHz) {
    return { hz: null, confidence: 0, rms };
  }
  return { hz, confidence, rms };
}

// Built-in 4-bar Barry Harris bebop phrase (MIDI concert notes + durations in ms) for simulator testing
const SIM_PHRASE_EVENTS = [
  { midi: 60, ms: 340 }, // C4
  { midi: 64, ms: 260 }, // E4
  { midi: 67, ms: 260 }, // G4
  { midi: 69, ms: 300 }, // A4 (6th)
  { midi: 68, ms: 240 }, // Ab4 (dim passing half-step)
  { midi: 67, ms: 360 }, // G4
  { midi: null, ms: 180 }, // breath
  { midi: 65, ms: 260 }, // F4
  { midi: 64, ms: 260 }, // E4
  { midi: 62, ms: 300 }, // D4
  { midi: 67, ms: 420 }, // G4
  { midi: null, ms: 260 }, // breath
];

export class MicPitchEngine {
  constructor(options = {}) {
    this.rmsGate = options.rmsGate ?? 0.015;
    this.confidenceThreshold = options.confidenceThreshold ?? 0.78;
    this.yinThreshold = options.yinThreshold ?? 0.16;
    this.onsetFrames = options.onsetFrames ?? 2;
    this.offsetFrames = options.offsetFrames ?? 3;
    this.retriggerCents = options.retriggerCents ?? 62;
    this.pollIntervalMs = options.pollIntervalMs ?? 26;
    this.transposition = options.transposition ?? "C";
    this.applyTransposeToMidi = Boolean(options.applyTransposeToMidi ?? false);

    this.onNoteOn = options.onNoteOn || (() => {});
    this.onNoteOff = options.onNoteOff || (() => {});
    this.onMeter = options.onMeter || (() => {});
    this.onStateChange = options.onStateChange || (() => {});

    this.running = false;
    this.simulating = false;
    this._stream = null;
    this._audioCtx = null;
    this._ownsAudioCtx = false;
    this._source = null;
    this._analyser = null;
    this._timeBuf = null;
    this._timer = null;

    // Hysteresis state
    this._activeMidi = null;        // emitted MIDI note currently held
    this._activeConcertMidi = null; // concert MIDI note currently held
    this._candidateMidi = null;
    this._candidateCount = 0;
    this._silentFrames = 0;

    // Synthetic test-tone simulator state
    this._simPhase = 0;
    this._simElapsedMs = 0;
    this._simIndex = 0;
    this._simStepElapsedMs = 0;
    this._simSampleRate = 44100;
    this._simBuf = new Float32Array(2048);
  }

  setTransposition(id) {
    if (HORN_TRANSPOSITIONS[id]) {
      this.transposition = id;
    }
    this._emitState();
  }

  setApplyTransposeToMidi(enabled) {
    this.applyTransposeToMidi = Boolean(enabled);
    this._emitState();
  }

  setThresholds({ rmsGate, confidenceThreshold } = {}) {
    if (Number.isFinite(rmsGate)) this.rmsGate = rmsGate;
    if (Number.isFinite(confidenceThreshold)) this.confidenceThreshold = confidenceThreshold;
  }

  isActive() {
    return this.running || this.simulating;
  }

  async start(sharedAudioCtx = null) {
    this.stop();
    if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
      const err = new Error("Microphone capture requires HTTPS or localhost with getUserMedia.");
      this._emitState("error", err.message);
      throw err;
    }

    try {
      this._stream = await navigator.mediaDevices.getUserMedia({
        audio: {
          echoCancellation: false,
          noiseSuppression: false,
          autoGainControl: false,
        },
        video: false,
      });
    } catch (err) {
      this._emitState("error", `Mic permission denied: ${err.message || err}`);
      throw err;
    }

    if (sharedAudioCtx && sharedAudioCtx.state !== "closed") {
      this._audioCtx = sharedAudioCtx;
      this._ownsAudioCtx = false;
    } else {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      this._audioCtx = new Ctx({ sampleRate: 44100 });
      this._ownsAudioCtx = true;
    }
    if (this._audioCtx.state === "suspended") {
      await this._audioCtx.resume();
    }

    this._source = this._audioCtx.createMediaStreamSource(this._stream);
    this._analyser = this._audioCtx.createAnalyser();
    this._analyser.fftSize = 2048;
    this._analyser.smoothingTimeConstant = 0;
    this._source.connect(this._analyser);
    this._timeBuf = new Float32Array(this._analyser.fftSize);

    this._resetHysteresis();
    this.running = true;
    this.simulating = false;
    this._emitState("mic", "Live acoustic mic listening");

    this._timer = setInterval(() => {
      if (!this.running || !this._analyser) return;
      this._analyser.getFloatTimeDomainData(this._timeBuf);
      this.processFrame(this._timeBuf, this._audioCtx.sampleRate);
    }, this.pollIntervalMs);
  }

  startSimulator() {
    this.stop();
    this._resetHysteresis();
    this._simPhase = 0;
    this._simElapsedMs = 0;
    this._simIndex = 0;
    this._simStepElapsedMs = 0;
    this.simulating = true;
    this.running = false;
    this._emitState("simulator", "Test-tone simulator feeding YIN detector");

    this._timer = setInterval(() => {
      if (!this.simulating) return;
      const ev = SIM_PHRASE_EVENTS[this._simIndex];
      this._simStepElapsedMs += this.pollIntervalMs;
      this._simElapsedMs += this.pollIntervalMs;
      if (this._simStepElapsedMs >= ev.ms) {
        this._simStepElapsedMs = 0;
        this._simIndex = (this._simIndex + 1) % SIM_PHRASE_EVENTS.length;
      }

      const cur = SIM_PHRASE_EVENTS[this._simIndex];
      const buf = this._simBuf;
      const sr = this._simSampleRate;
      if (cur.midi == null) {
        buf.fill(0);
      } else {
        // Slight realistic vibrato (+/- 6 cents) + warm reed harmonics (1st, 2nd, 3rd)
        const vibSemis = Math.sin(this._simElapsedMs * 0.015) * 0.06;
        const hz = 440 * Math.pow(2, (cur.midi + vibSemis - 69) / 12);
        const omega = (2 * Math.PI * hz) / sr;
        let ph = this._simPhase;
        for (let i = 0; i < buf.length; i++) {
          buf[i] = 0.24 * Math.sin(ph) + 0.11 * Math.sin(2 * ph) + 0.05 * Math.sin(3 * ph);
          ph += omega;
        }
        this._simPhase = ph % (2 * Math.PI);
      }
      this.processFrame(buf, sr);
    }, this.pollIntervalMs);
  }

  stop() {
    if (this._timer) {
      clearInterval(this._timer);
      this._timer = null;
    }
    this._flushActiveNote();
    if (this._source) {
      try {
        this._source.disconnect();
      } catch {
        // ignore disconnect errors on teardown
      }
      this._source = null;
    }
    this._analyser = null;
    if (this._stream) {
      for (const track of this._stream.getTracks()) {
        try {
          track.stop();
        } catch {
          // ignore track stop errors
        }
      }
      this._stream = null;
    }
    if (this._ownsAudioCtx && this._audioCtx && this._audioCtx.state !== "closed") {
      this._audioCtx.close().catch(() => {});
    }
    this._audioCtx = null;
    this._ownsAudioCtx = false;

    const wasActive = this.running || this.simulating;
    this.running = false;
    this.simulating = false;
    this._resetHysteresis();

    this.onMeter({
      active: false,
      mode: "idle",
      rms: 0,
      hz: null,
      confidence: 0,
      concertMidi: null,
      writtenMidi: null,
      emittedMidi: null,
      concertNote: "—",
      writtenNote: "—",
      cents: 0,
      transposition: this.transposition,
    });
    if (wasActive) {
      this._emitState("idle", "Acoustic mic off");
    }
  }

  _resetHysteresis() {
    this._activeMidi = null;
    this._activeConcertMidi = null;
    this._candidateMidi = null;
    this._candidateCount = 0;
    this._silentFrames = 0;
  }

  _flushActiveNote() {
    if (this._activeMidi !== null) {
      const m = this._activeMidi;
      this._activeMidi = null;
      this._activeConcertMidi = null;
      this.onNoteOff(m);
    }
  }

  _emitState(mode = null, message = "") {
    const resolvedMode = mode || (this.running ? "mic" : this.simulating ? "simulator" : "idle");
    this.onStateChange({
      mode: resolvedMode,
      active: this.running || this.simulating,
      simulating: this.simulating,
      transposition: this.transposition,
      applyTransposeToMidi: this.applyTransposeToMidi,
      message,
    });
  }

  processFrame(buffer, sampleRate) {
    const det = detectPitchYin(buffer, sampleRate, {
      rmsGate: this.rmsGate,
      yinThreshold: this.yinThreshold,
    });

    const preset = HORN_TRANSPOSITIONS[this.transposition] || HORN_TRANSPOSITIONS.C;
    const valid = det.hz !== null && det.confidence >= this.confidenceThreshold;

    if (!valid) {
      this._candidateMidi = null;
      this._candidateCount = 0;
      this._silentFrames += 1;
      if (this._activeMidi !== null && this._silentFrames >= this.offsetFrames) {
        this._flushActiveNote();
      }
      this.onMeter({
        active: this.running || this.simulating,
        mode: this.simulating ? "simulator" : "mic",
        rms: det.rms,
        hz: null,
        confidence: det.confidence,
        concertMidi: this._activeConcertMidi,
        writtenMidi: this._activeConcertMidi != null ? this._activeConcertMidi + preset.writtenShift : null,
        emittedMidi: this._activeMidi,
        concertNote: this._activeConcertMidi != null ? midiToNoteName(this._activeConcertMidi) : "—",
        writtenNote: this._activeConcertMidi != null ? midiToNoteName(this._activeConcertMidi + preset.writtenShift) : "—",
        cents: 0,
        transposition: this.transposition,
      });
      return;
    }

    this._silentFrames = 0;
    const info = hzToMidiInfo(det.hz);
    const concertMidi = info.midi;
    const writtenMidi = concertMidi + preset.writtenShift;
    const emittedMidi = this.applyTransposeToMidi
      ? concertMidi + preset.midiShift
      : concertMidi;

    const velocity = Math.max(42, Math.min(127, Math.round(44 + Math.min(1, det.rms * 5.2) * 83)));

    if (this._activeConcertMidi !== null) {
      const distCents = Math.abs((info.midiFloat - this._activeConcertMidi) * 100);
      if (distCents <= this.retriggerCents) {
        // Stay locked on current note within hysteresis band
        this._candidateMidi = null;
        this._candidateCount = 0;
      } else {
        if (this._candidateMidi === concertMidi) {
          this._candidateCount += 1;
        } else {
          this._candidateMidi = concertMidi;
          this._candidateCount = 1;
        }
        if (this._candidateCount >= this.onsetFrames) {
          this._flushActiveNote();
          this._activeConcertMidi = concertMidi;
          this._activeMidi = emittedMidi;
          this._candidateMidi = null;
          this._candidateCount = 0;
          this.onNoteOn(emittedMidi, velocity, det.hz, info.cents, {
            concertMidi,
            writtenMidi,
            concertNote: info.noteName,
            writtenNote: midiToNoteName(writtenMidi),
            confidence: det.confidence,
            rms: det.rms,
            transposition: this.transposition,
          });
        }
      }
    } else {
      if (this._candidateMidi === concertMidi) {
        this._candidateCount += 1;
      } else {
        this._candidateMidi = concertMidi;
        this._candidateCount = 1;
      }
      if (this._candidateCount >= this.onsetFrames) {
        this._activeConcertMidi = concertMidi;
        this._activeMidi = emittedMidi;
        this._candidateMidi = null;
        this._candidateCount = 0;
        this.onNoteOn(emittedMidi, velocity, det.hz, info.cents, {
          concertMidi,
          writtenMidi,
          concertNote: info.noteName,
          writtenNote: midiToNoteName(writtenMidi),
          confidence: det.confidence,
          rms: det.rms,
          transposition: this.transposition,
        });
      }
    }

    this.onMeter({
      active: this.running || this.simulating,
      mode: this.simulating ? "simulator" : "mic",
      rms: det.rms,
      hz: det.hz,
      confidence: det.confidence,
      concertMidi,
      writtenMidi,
      emittedMidi: this._activeMidi ?? emittedMidi,
      concertNote: info.noteName,
      writtenNote: midiToNoteName(writtenMidi),
      cents: info.cents,
      transposition: this.transposition,
    });
  }
}

export function createMicPitchEngine(options) {
  return new MicPitchEngine(options);
}
