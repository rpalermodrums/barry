// Pure-JS Constant-Q (Log-Frequency) Harmonic-Suppressed Polyphonic Chord Detector
// Zero external dependencies. Designed for 3–6 note jazz piano & guitar voicings (C2..C6)
// with 4096-sample Hann-windowed CQT kernel bank, iterative Klapuri-style harmonic peeling,
// stability hysteresis, and deterministic PCM synthesis for headless/permissionless testing.

const NOTE_NAMES = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"];
const MIN_MIDI = 36; // C2 (65.41 Hz)
const MAX_MIDI = 84; // C6 (1046.50 Hz)
const TOP_SPEC_MIDI = 96; // C7 (2093.00 Hz) for harmonic verification
const WINDOW_SIZE = 4096;

// Harmonic overtone offsets (semitones) & acoustic piano/guitar relative decay weights
const HARMONIC_PEEL = [
  { semi: 12, weight: 0.54 }, // 2nd harmonic (octave)
  { semi: 19, weight: 0.34 }, // 3rd harmonic (octave + 5th)
  { semi: 24, weight: 0.22 }, // 4th harmonic (2 octaves)
  { semi: 28, weight: 0.14 }, // 5th harmonic (2 oct + M3)
  { semi: 31, weight: 0.09 }, // 6th harmonic (2 oct + P5)
];

const kernelCache = new Map();

export function midiToHz(midi) {
  return 440 * Math.pow(2, (midi - 69) / 12);
}

export function midiToName(midi) {
  const m = Math.round(midi);
  const pc = ((m % 12) + 12) % 12;
  const oct = Math.floor(m / 12) - 1;
  return `${NOTE_NAMES[pc]}${oct}`;
}

function hannKernelGain(deltaCycles) {
  const x = Math.abs(deltaCycles);
  if (x < 1e-6) return 1.0;
  if (Math.abs(x - 1.0) < 1e-6) return 0.5;
  const denom = Math.PI * x * (1.0 - x * x);
  return Math.abs(Math.sin(Math.PI * x) / denom);
}

function getCqtKernels(sampleRate, bufferLen = WINDOW_SIZE) {
  const key = `${sampleRate}:${bufferLen}`;
  if (kernelCache.has(key)) return kernelCache.get(key);

  const count = TOP_SPEC_MIDI - MIN_MIDI + 1;
  const kernels = new Array(count);
  const qFactor = 34; // Sharp semitone resolution across C2..C6

  for (let i = 0; i < count; i++) {
    const midi = MIN_MIDI + i;
    const hz = midiToHz(midi);
    // Adaptive Constant-Q window length centered in bufferLen
    const idealLen = Math.round((qFactor * sampleRate) / hz);
    const len = Math.max(768, Math.min(bufferLen, idealLen));
    const offset = Math.floor((bufferLen - len) / 2);
    const cosArr = new Float32Array(len);
    const sinArr = new Float32Array(len);
    const omega = (2 * Math.PI * hz) / sampleRate;

    let winSum = 0;
    for (let n = 0; n < len; n++) {
      const w = 0.5 * (1 - Math.cos((2 * Math.PI * n) / (len - 1)));
      winSum += w;
      const angle = omega * n;
      cosArr[n] = w * Math.cos(angle);
      sinArr[n] = w * Math.sin(angle);
    }
    const norm = 2.0 / Math.max(1e-9, winSum);
    for (let n = 0; n < len; n++) {
      cosArr[n] *= norm;
      sinArr[n] *= norm;
    }
    kernels[i] = { midi, hz, offset, len, cosArr, sinArr };
  }

  kernelCache.set(key, kernels);
  return kernels;
}

/**
 * Computes raw log-frequency Constant-Q magnitudes across MIDI 36 (C2) .. MIDI 96 (C7).
 */
export function computeCqtSpectrum(buffer, sampleRate = 44100) {
  const n = buffer.length;
  let sumSq = 0;
  for (let i = 0; i < n; i++) {
    const s = buffer[i];
    sumSq += s * s;
  }
  const rms = Math.sqrt(sumSq / Math.max(1, n));

  const kernels = getCqtKernels(sampleRate, n);
  const mags = new Float32Array(kernels.length);

  for (let k = 0; k < kernels.length; k++) {
    const { offset, len, cosArr, sinArr } = kernels[k];
    let re = 0;
    let im = 0;
    for (let i = 0; i < len; i++) {
      const sample = buffer[offset + i];
      re += sample * cosArr[i];
      im -= sample * sinArr[i];
    }
    mags[k] = Math.hypot(re, im);
  }

  return { rms, mags, minMidi: MIN_MIDI, maxMidi: TOP_SPEC_MIDI };
}

/**
 * Pure-JS harmonic-suppressed polyphonic chord detector on a mono Float32Array frame.
 * Returns sorted detected MIDI notes (`C2..C6`), note names, confidence, and CQT magnitudes.
 */
export function detectPolyphonicChord(buffer, sampleRate = 44100, options = {}) {
  const rmsGate = options.rmsGate ?? 0.012;
  const maxNotes = options.maxNotes ?? 6;
  const relativeThreshold = options.relativeThreshold ?? 0.26;
  const minAbsMag = options.minAbsMag ?? 0.018;

  const { rms, mags } = computeCqtSpectrum(buffer, sampleRate);
  if (rms < rmsGate || !Number.isFinite(rms)) {
    return { midiNotes: [], noteNames: [], rms, confidence: 0, mags };
  }

  const residual = new Float32Array(mags);
  const playBins = MAX_MIDI - MIN_MIDI + 1;

  let globalPeak = 0;
  for (let i = 0; i < playBins; i++) {
    if (residual[i] > globalPeak) globalPeak = residual[i];
  }
  if (globalPeak < minAbsMag) {
    return { midiNotes: [], noteNames: [], rms, confidence: 0, mags };
  }

  const kernels = getCqtKernels(sampleRate, buffer.length);
  const picked = [];
  const pickedSet = new Set();
  const stopFloor = Math.max(minAbsMag, globalPeak * relativeThreshold);

  function peelSinusoidAt(binIdx, amp) {
    if (binIdx < 0 || binIdx >= residual.length || amp <= 0) return;
    const srcHz = kernels[binIdx].hz;
    residual[binIdx] = Math.max(0, residual[binIdx] - amp);
    for (let d = -2; d <= 2; d++) {
      if (d === 0) continue;
      const nb = binIdx + d;
      if (nb < 0 || nb >= residual.length) continue;
      const deltaCycles = (Math.abs(kernels[nb].hz - srcHz) * kernels[nb].len) / sampleRate;
      const leak = amp * hannKernelGain(deltaCycles) * 1.15;
      if (leak > 0.001) {
        residual[nb] = Math.max(0, residual[nb] - leak);
      }
    }
  }

  for (let iter = 0; iter < maxNotes; iter++) {
    let bestIdx = -1;
    let bestScore = 0;

    for (let i = 0; i < playBins; i++) {
      if (pickedSet.has(i)) continue;
      const base = residual[i];
      if (base < stopFloor) continue;

      // Local spectral peak suppression: ignore weak window skirt directly adjacent to a much louder bin
      const left = i > 0 ? residual[i - 1] : 0;
      const right = i + 1 < residual.length ? residual[i + 1] : 0;
      if (base < left * 0.72 || base < right * 0.72) continue;

      // Fundamental salience combines fundamental energy with harmonic support
      // (weighted gently toward lower fundamentals so f0 is peeled before its overtones)
      let harmonicSupport = 0;
      for (const h of HARMONIC_PEEL) {
        const hi = i + h.semi;
        if (hi < residual.length) {
          harmonicSupport += Math.min(base, residual[hi]) * h.weight * 0.45;
        }
      }
      const lowBias = 1.0 + (playBins - i) * 0.002;
      const score = (base + harmonicSupport) * lowBias;

      if (score > bestScore) {
        bestScore = score;
        bestIdx = i;
      }
    }

    if (bestIdx === -1) break;

    const fundAmp = residual[bestIdx];
    picked.push(MIN_MIDI + bestIdx);
    pickedSet.add(bestIdx);

    // Peel fundamental + exact theoretical Hann main-lobe skirt on adjacent bins
    peelSinusoidAt(bestIdx, fundAmp * 1.05);

    // Subtract expected acoustic overtones + their Hann skirts so 2nd–6th partials do not false-trigger
    for (const h of HARMONIC_PEEL) {
      const hi = bestIdx + h.semi;
      if (hi < residual.length) {
        peelSinusoidAt(hi, fundAmp * h.weight * 1.12);
      }
    }
  }

  picked.sort((a, b) => a - b);

  // Confidence metric: fraction of initial playable-band energy accounted for by picked notes
  let pickedEnergy = 0;
  for (const m of picked) {
    pickedEnergy += mags[m - MIN_MIDI];
  }
  const confidence = picked.length > 0
    ? Math.max(0, Math.min(1, pickedEnergy / Math.max(1e-6, globalPeak * picked.length * 0.85)))
    : 0;

  return {
    midiNotes: picked,
    noteNames: picked.map(midiToName),
    rms,
    confidence,
    mags,
  };
}

/**
 * Deterministic harmonic-rich jazz piano/Rhodes chord PCM synthesizer for Node & browser testing.
 * Includes realistic 2nd–5th partials so harmonic-peeling suppression is genuinely exercised.
 */
export function synthesizeTestChordPcm(midiNotes, sampleRate = 44100, numSamples = WINDOW_SIZE) {
  const notes = Array.isArray(midiNotes) ? midiNotes.filter(Number.isFinite) : [];
  const buf = new Float32Array(numSamples);
  if (notes.length === 0) return buf;

  const partials = [
    { mult: 1, amp: 1.0 },
    { mult: 2, amp: 0.44 },
    { mult: 3, amp: 0.24 },
    { mult: 4, amp: 0.13 },
    { mult: 5, amp: 0.06 },
  ];
  const scale = 0.55 / Math.sqrt(notes.length);

  for (let ni = 0; ni < notes.length; ni++) {
    const hz = midiToHz(notes[ni]);
    const phaseOff = ni * 1.137;
    for (const p of partials) {
      const f = hz * p.mult;
      if (f >= sampleRate * 0.45) continue;
      const omega = (2 * Math.PI * f) / sampleRate;
      const amp = scale * p.amp;
      for (let i = 0; i < numSamples; i++) {
        buf[i] += amp * Math.sin(omega * i + phaseOff);
      }
    }
  }
  return buf;
}

const SIM_CHORD_PRESETS = [
  { label: "Bill Evans Rootless Dm9", midi: [53, 57, 60, 64] },
  { label: "G7b9 via Bm6", midi: [55, 59, 62, 65, 68] },
  { label: "Barry Cmaj6 Drop-2", midi: [48, 55, 57, 64] },
  { label: "Red Garland Block Cmaj9", midi: [52, 55, 59, 62] },
];

export class PolyChordMicEngine {
  constructor(options = {}) {
    this.rmsGate = options.rmsGate ?? 0.014;
    this.stableFrames = options.stableFrames ?? 2;
    this.pollIntervalMs = options.pollIntervalMs ?? 85;
    this.maxNotes = options.maxNotes ?? 6;

    this.onChord = options.onChord || (() => {});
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

    // Stability hysteresis state
    this._candidateSig = "";
    this._candidateCount = 0;
    this._lastEmittedSig = "";
    this._simIndex = 0;
    this._simStepCount = 0;
  }

  isActive() {
    return this.running || this.simulating;
  }

  async start(sharedAudioCtx = null) {
    this.stop();
    if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
      const err = new Error("Polyphonic mic requires HTTPS or localhost with getUserMedia.");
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
    this._analyser.fftSize = WINDOW_SIZE;
    this._analyser.smoothingTimeConstant = 0;
    this._source.connect(this._analyser);
    this._timeBuf = new Float32Array(WINDOW_SIZE);

    this._resetHysteresis();
    this.running = true;
    this.simulating = false;
    this._emitState("mic", "Listening for polyphonic piano/guitar grips (C2..C6)");

    this._timer = setInterval(() => {
      if (!this.running || !this._analyser) return;
      this._analyser.getFloatTimeDomainData(this._timeBuf);
      this.processFrame(this._timeBuf, this._audioCtx.sampleRate);
    }, this.pollIntervalMs);
  }

  /**
   * Feeds a single synthesized harmonic-rich grip directly through the real CQT detector.
   */
  analyzeSyntheticGrip(midiNotes, sampleRate = 44100) {
    const pcm = synthesizeTestChordPcm(midiNotes, sampleRate, WINDOW_SIZE);
    const res = detectPolyphonicChord(pcm, sampleRate, {
      rmsGate: this.rmsGate,
      maxNotes: this.maxNotes,
    });
    this.onMeter({ active: true, mode: "simulator", ...res });
    if (res.midiNotes.length > 0) {
      this._lastEmittedSig = res.midiNotes.join(",");
      this.onChord(res);
    }
    return res;
  }

  startSimulator() {
    this.stop();
    this._resetHysteresis();
    this._simIndex = 0;
    this._simStepCount = 0;
    this.simulating = true;
    this.running = false;
    this._emitState("simulator", "CQT polyphonic simulator cycling jazz voicings");

    const runTick = () => {
      if (!this.simulating) return;
      const preset = SIM_CHORD_PRESETS[this._simIndex];
      const pcm = synthesizeTestChordPcm(preset.midi, 44100, WINDOW_SIZE);
      this.processFrame(pcm, 44100);
      this._simStepCount += 1;
      if (this._simStepCount >= 18) {
        this._simStepCount = 0;
        this._simIndex = (this._simIndex + 1) % SIM_CHORD_PRESETS.length;
      }
    };
    runTick();
    this._timer = setInterval(runTick, this.pollIntervalMs);
  }

  stop() {
    if (this._timer) {
      clearInterval(this._timer);
      this._timer = null;
    }
    if (this._source) {
      try { this._source.disconnect(); } catch {}
      this._source = null;
    }
    this._analyser = null;
    if (this._stream) {
      for (const track of this._stream.getTracks()) {
        try { track.stop(); } catch {}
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
    this.onMeter({ active: false, mode: "idle", rms: 0, midiNotes: [], noteNames: [], confidence: 0 });
    if (wasActive) this._emitState("idle", "Polyphonic mic off");
  }

  _resetHysteresis() {
    this._candidateSig = "";
    this._candidateCount = 0;
    this._lastEmittedSig = "";
  }

  _emitState(mode, message) {
    this.onStateChange({
      mode,
      active: this.running || this.simulating,
      simulating: this.simulating,
      message,
    });
  }

  processFrame(buffer, sampleRate) {
    const res = detectPolyphonicChord(buffer, sampleRate, {
      rmsGate: this.rmsGate,
      maxNotes: this.maxNotes,
    });

    this.onMeter({
      active: this.running || this.simulating,
      mode: this.simulating ? "simulator" : "mic",
      ...res,
    });

    const sig = res.midiNotes.join(",");
    if (res.midiNotes.length === 0) {
      this._candidateSig = "";
      this._candidateCount = 0;
      return;
    }

    if (sig === this._candidateSig) {
      this._candidateCount += 1;
    } else {
      this._candidateSig = sig;
      this._candidateCount = 1;
    }

    if (this._candidateCount >= this.stableFrames && sig !== this._lastEmittedSig) {
      this._lastEmittedSig = sig;
      this.onChord(res);
    }
  }
}

export function createPolyChordMicEngine(options) {
  return new PolyChordMicEngine(options);
}
