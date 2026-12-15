// Real-time 32-voice 6-Bus Rust->WASM C-ABI AudioWorkletProcessor (Horizon 4 v2, ADR-002)
// Loads `amadeus_worklet.wasm` over MessagePort (zero COOP/COEP headers!) supporting:
//   - Full v1 compatibility: Rhodes EP (Patch 0) & Warm Piano (Patch 1), CC64 sustain, microtonal Hz
//   - Full v2 6-bus ensemble engine:
//       Bus 0: Suitcase Rhodes EP      Bus 3: Brush & Ride Jazz Drums
//       Bus 1: Grand Piano             Bus 4: Warm Hollowbody Guitar
//       Bus 2: Plucked Upright Bass    Bus 5: Brass/Reed Formant (5-Horn Supersax)
//   - Zero-alloc 256-slot sample-accurate scheduling (`scheduleEvents`, `clearSchedule`)
//   - Per-bus gain/pan/mute (`setBusMix`) & throttled ~19 Hz `busPeaks` VU telemetry
//   - Automatic zero-error pure-JS fallback if WASM is not yet loaded.

const NUM_BUSES = 6;

function normVel(v, fallback = 0.75) {
  const n = Number(v);
  if (!Number.isFinite(n) || n <= 0) return fallback;
  if (n <= 1.0) return Math.max(0.02, Math.min(1.0, n));
  return Math.max(0.02, Math.min(1.0, n / 127));
}

function midiToHz(midi) {
  return 440 * Math.pow(2, (midi - 69) / 12);
}

class RhodesWorkletProcessor extends AudioWorkletProcessor {
  constructor() {
    super();
    this.wasm = null;
    this.hasV2 = false;
    this.wasmMemBuf = null;
    this.leftView = null;
    this.rightView = null;

    this.patchId = 0;
    this.sustain = false;
    this.tremPhase = 0;

    // Cached per-bus mix (reapplied automatically when WASM loads)
    this.busMix = Array.from({ length: NUM_BUSES }, () => ({
      gain: 1.0,
      pan: 0.0,
      muted: false,
    }));

    // Pure-JS fallback voices & scheduled events
    this.voices = [];
    this.jsSchedule = [];
    this.jsBusPeaks = new Float32Array(NUM_BUSES);
    this.peakFrameCounter = 0;
    this.sentZeroPeaks = true;

    this.port.onmessage = (ev) => {
      const msg = ev.data || {};
      const type = msg.type;

      if (type === "loadWasm" || type === "wasm") {
        const bytes = msg.wasmBytes || msg.bytes || msg.buffer;
        if (bytes) this.loadWasm(bytes);
      } else if (type === "setPatch" || type === "patch") {
        const p = msg.patchId ?? msg.patch ?? 0;
        this.patchId = (p | 0) & 1;
        if (this.wasm && typeof this.wasm.set_patch === "function") {
          this.wasm.set_patch(this.patchId >>> 0);
        }
      } else if (type === "noteOn") {
        const midi = msg.midi | 0;
        const vNorm = normVel(msg.vel ?? msg.velocity, 0.76);
        if (this.wasm && typeof this.wasm.note_on === "function") {
          this.wasm.note_on(midi >>> 0, vNorm);
        } else {
          this.jsNoteOn(this.patchId, midi, midiToHz(midi), vNorm, 0);
        }
      } else if (type === "noteOnHz") {
        const tag = (msg.tag ?? msg.midi ?? 60) | 0;
        const hz = Number(msg.hz ?? msg.freqHz ?? 440);
        const vNorm = normVel(msg.vel ?? msg.velocity, 0.76);
        if (this.wasm && typeof this.wasm.note_on_hz === "function") {
          this.wasm.note_on_hz(tag >>> 0, hz, vNorm);
        } else {
          this.jsNoteOn(this.patchId, tag, hz, vNorm, 0);
        }
      } else if (type === "noteOff") {
        const tag = (msg.midi ?? msg.tag ?? 0) | 0;
        if (this.wasm && typeof this.wasm.note_off === "function") {
          this.wasm.note_off(tag >>> 0);
        } else {
          this.jsNoteOff(-1, tag);
        }
      } else if (type === "busNoteOn") {
        const bus = Math.max(0, Math.min(NUM_BUSES - 1, msg.bus | 0));
        const midi = msg.midi | 0;
        const vNorm = normVel(msg.velocity ?? msg.vel, 0.76);
        if (this.wasm && typeof this.wasm.bus_note_on === "function") {
          this.wasm.bus_note_on(bus >>> 0, midi >>> 0, vNorm);
        } else if (this.wasm && typeof this.wasm.note_on === "function") {
          this.wasm.note_on(midi >>> 0, vNorm);
        } else {
          this.jsNoteOn(bus, midi, midiToHz(midi), vNorm, 0);
        }
      } else if (type === "busNoteOnHz") {
        const bus = Math.max(0, Math.min(NUM_BUSES - 1, msg.bus | 0));
        const tag = (msg.tag ?? msg.midi ?? 60) | 0;
        const hz = Number(msg.hz ?? msg.freqHz ?? midiToHz(tag));
        const vNorm = normVel(msg.velocity ?? msg.vel, 0.76);
        if (this.wasm && typeof this.wasm.bus_note_on_hz === "function") {
          this.wasm.bus_note_on_hz(bus >>> 0, tag >>> 0, hz, vNorm);
        } else if (this.wasm && typeof this.wasm.note_on_hz === "function") {
          this.wasm.note_on_hz(tag >>> 0, hz, vNorm);
        } else {
          this.jsNoteOn(bus, tag, hz, vNorm, 0);
        }
      } else if (type === "busNoteOff") {
        const bus = Math.max(0, Math.min(NUM_BUSES - 1, msg.bus | 0));
        const tag = (msg.tag ?? msg.midi ?? 0) | 0;
        if (this.wasm && typeof this.wasm.bus_note_off === "function") {
          this.wasm.bus_note_off(bus >>> 0, tag >>> 0);
        } else if (this.wasm && typeof this.wasm.note_off === "function") {
          this.wasm.note_off(tag >>> 0);
        } else {
          this.jsNoteOff(bus, tag);
        }
      } else if (type === "setBusMix") {
        const bus = Math.max(0, Math.min(NUM_BUSES - 1, msg.bus | 0));
        const gain = Number.isFinite(Number(msg.gain)) ? Math.max(0, Math.min(2.0, Number(msg.gain))) : this.busMix[bus].gain;
        const pan = Number.isFinite(Number(msg.pan)) ? Math.max(-1.0, Math.min(1.0, Number(msg.pan))) : this.busMix[bus].pan;
        const muted = msg.muted === undefined ? this.busMix[bus].muted : Boolean(msg.muted);
        this.busMix[bus] = { gain, pan, muted };
        if (this.wasm && typeof this.wasm.set_bus_mix === "function") {
          this.wasm.set_bus_mix(bus >>> 0, gain, pan, muted ? 1 : 0);
        }
      } else if (type === "scheduleEvents") {
        const events = Array.isArray(msg.events) ? msg.events : [];
        for (let i = 0; i < events.length; i++) {
          const e = events[i];
          if (!e) continue;
          const bus = Math.max(0, Math.min(NUM_BUSES - 1, e.bus | 0));
          const tag = (e.tag ?? e.midi ?? 60) | 0;
          const hz = Number(e.hz ?? (Number.isFinite(e.midi) ? midiToHz(e.midi) : 440));
          const vNorm = normVel(e.velocity ?? e.vel, 0.72);
          const delayFrames = Math.max(0, Math.round(Number(e.delayFrames) || 0));
          const durationFrames = Math.max(64, Math.round(Number(e.durationFrames) || Math.round(sampleRate * 0.25)));
          if (this.wasm && typeof this.wasm.schedule_bus_note_hz === "function") {
            this.wasm.schedule_bus_note_hz(
              bus >>> 0,
              tag >>> 0,
              hz,
              vNorm,
              delayFrames >>> 0,
              durationFrames >>> 0
            );
          } else {
            this.jsSchedule.push({ bus, tag, hz, vNorm, delayFrames, durationFrames });
            if (this.jsSchedule.length > 256) this.jsSchedule.shift();
          }
        }
      } else if (type === "clearSchedule") {
        this.jsSchedule.length = 0;
        if (this.wasm && typeof this.wasm.clear_schedule === "function") {
          this.wasm.clear_schedule();
        }
      } else if (type === "sustain") {
        this.sustain = !!(msg.down ?? msg.value);
        if (this.wasm && typeof this.wasm.set_sustain === "function") {
          this.wasm.set_sustain(this.sustain ? 1 : 0);
        } else if (!this.sustain) {
          for (const v of this.voices) {
            if (v.sustained) {
              v.released = true;
              v.sustained = false;
            }
          }
        }
      } else if (type === "panic") {
        this.voices.length = 0;
        this.jsSchedule.length = 0;
        this.sustain = false;
        if (this.wasm && typeof this.wasm.clear_schedule === "function") {
          this.wasm.clear_schedule();
        }
        if (this.wasm && typeof this.wasm.panic === "function") {
          this.wasm.panic();
        }
      }
    };
  }

  async loadWasm(wasmBytes) {
    try {
      const result = await WebAssembly.instantiate(wasmBytes, {});
      const ex = result.instance.exports;
      if (
        ex &&
        ex.memory &&
        typeof ex.init === "function" &&
        typeof ex.process === "function" &&
        typeof ex.out_left_ptr === "function" &&
        typeof ex.out_right_ptr === "function"
      ) {
        ex.init(sampleRate);
        if (typeof ex.set_patch === "function") {
          ex.set_patch(this.patchId >>> 0);
        }
        if (typeof ex.set_sustain === "function") {
          ex.set_sustain(this.sustain ? 1 : 0);
        }
        const hasV2 =
          typeof ex.bus_note_on === "function" &&
          typeof ex.schedule_bus_note_hz === "function" &&
          typeof ex.set_bus_mix === "function" &&
          typeof ex.bus_peak === "function";

        if (typeof ex.set_bus_mix === "function") {
          for (let b = 0; b < NUM_BUSES; b++) {
            const m = this.busMix[b];
            ex.set_bus_mix(b >>> 0, m.gain, m.pan, m.muted ? 1 : 0);
          }
        }

        this.wasm = ex;
        this.hasV2 = hasV2;
        this.wasmMemBuf = null;
        this.leftView = null;
        this.rightView = null;
        this.voices.length = 0;
        this.jsSchedule.length = 0;
        this.port.postMessage({ type: "wasmReady", ok: true, sampleRate, v2: hasV2 });
      } else {
        this.port.postMessage({ type: "wasmReady", ok: false, error: "missing C-ABI exports" });
      }
    } catch (err) {
      this.port.postMessage({ type: "wasmReady", ok: false, error: String(err) });
    }
  }

  jsNoteOn(bus, tag, hz, vNorm, autoOffFrames = 0) {
    const amp = Math.max(0.05, Math.min(1.0, vNorm)) * 0.24;
    if (this.voices.length >= 32) this.voices.shift();
    this.voices.push({
      bus,
      tag,
      freq: Math.max(20, Math.min(14000, hz || 440)),
      amp,
      phase: 0,
      modPhase: 0,
      age: 0,
      framesLeft: autoOffFrames > 0 ? autoOffFrames : -1,
      released: false,
      sustained: false,
      relEnv: 1.0,
    });
  }

  jsNoteOff(bus, tag) {
    for (let i = 0; i < this.voices.length; i++) {
      const v = this.voices[i];
      if ((bus < 0 || v.bus === bus) && v.tag === tag && !v.released) {
        if (this.sustain && bus <= 1) v.sustained = true;
        else v.released = true;
      }
    }
  }

  emitPeaksIfDue(frames) {
    this.peakFrameCounter += frames;
    // ~19 Hz at 44.1 kHz / 48 kHz (every ~2304 frames)
    if (this.peakFrameCounter < 2304) return;
    this.peakFrameCounter = 0;

    const peaks = [0, 0, 0, 0, 0, 0];
    let maxP = 0;
    if (this.wasm && typeof this.wasm.bus_peak === "function") {
      for (let b = 0; b < NUM_BUSES; b++) {
        const p = Number(this.wasm.bus_peak(b >>> 0)) || 0;
        peaks[b] = p;
        if (p > maxP) maxP = p;
      }
    } else {
      for (let b = 0; b < NUM_BUSES; b++) {
        const p = this.jsBusPeaks[b];
        peaks[b] = p;
        if (p > maxP) maxP = p;
        this.jsBusPeaks[b] = 0;
      }
    }

    if (maxP > 0.0005) {
      this.sentZeroPeaks = false;
      this.port.postMessage({ type: "busPeaks", peaks });
    } else if (!this.sentZeroPeaks) {
      this.sentZeroPeaks = true;
      this.port.postMessage({ type: "busPeaks", peaks });
    }
  }

  process(_inputs, outputs) {
    const out = outputs[0];
    if (!out || out.length === 0) return true;
    const left = out[0];
    const right = out[1] || out[0];
    const frames = Math.min(128, left.length);

    if (this.wasm) {
      this.wasm.process(frames >>> 0);
      const buf = this.wasm.memory.buffer;
      if (this.wasmMemBuf !== buf || !this.leftView || this.leftView.length < frames) {
        this.wasmMemBuf = buf;
        const lPtr = this.wasm.out_left_ptr() >>> 0;
        const rPtr = this.wasm.out_right_ptr() >>> 0;
        this.leftView = new Float32Array(buf, lPtr, 128);
        this.rightView = new Float32Array(buf, rPtr, 128);
      }
      if (frames === 128) {
        left.set(this.leftView);
        if (right !== left) right.set(this.rightView);
      } else {
        for (let i = 0; i < frames; i++) {
          left[i] = this.leftView[i];
          if (right !== left) right[i] = this.rightView[i];
        }
      }
      this.emitPeaksIfDue(frames);
      return true;
    }

    // Pure-JS 6-bus fallback synthesis (with sample-accurate fallback scheduler)
    const sr = sampleRate;
    const dt = 1 / sr;
    const twoPi = Math.PI * 2;

    for (let i = 0; i < left.length; i++) {
      // Drain JS scheduled events
      for (let si = this.jsSchedule.length - 1; si >= 0; si--) {
        const ev = this.jsSchedule[si];
        if (ev.delayFrames <= 0) {
          this.jsNoteOn(ev.bus, ev.tag, ev.hz, ev.vNorm, ev.durationFrames);
          this.jsSchedule.splice(si, 1);
        } else {
          ev.delayFrames -= 1;
        }
      }

      this.tremPhase += twoPi * 3.8 * dt;
      if (this.tremPhase > twoPi) this.tremPhase -= twoPi;

      let sumL = 0;
      let sumR = 0;

      for (let vi = this.voices.length - 1; vi >= 0; vi--) {
        const v = this.voices[vi];
        v.age += dt;
        if (v.framesLeft > 0) {
          v.framesLeft -= 1;
          if (v.framesLeft === 0) v.released = true;
        }

        const isDrum = v.bus === 3;
        const decayRate = isDrum ? 14.0 : v.bus === 2 ? 2.6 : v.bus === 4 ? 2.1 : v.bus === 1 ? 1.55 : 1.15;
        const atk = Math.min(1.0, v.age / (isDrum ? 0.001 : 0.005));
        const bodyDecay = Math.exp(-v.age * decayRate);

        if (v.released) {
          v.relEnv *= 0.9978;
          if (v.relEnv < 0.0008) {
            this.voices.splice(vi, 1);
            continue;
          }
        }
        if (bodyDecay < 0.0008) {
          this.voices.splice(vi, 1);
          continue;
        }

        let sample = 0;
        if (isDrum) {
          const noise = Math.sin(v.age * 43991 + v.tag * 13.7) * 0.6;
          sample = (v.tag <= 38 ? Math.sin(v.phase) + noise * 0.35 : noise) * v.amp * atk * bodyDecay;
          v.phase += twoPi * (v.tag <= 36 ? 68 : 190) * dt;
        } else {
          v.phase += twoPi * v.freq * dt;
          v.modPhase += twoPi * v.freq * (v.bus === 1 ? 3.0 : v.bus === 5 ? 2.0 : 7.0) * dt;
          const tineDecay = Math.exp(-v.age * 11.5);
          const fmIndex = (v.bus === 2 ? 0.18 : 0.55) * tineDecay;
          const body = Math.sin(v.phase + fmIndex * Math.sin(v.modPhase));
          const warm2 = 0.25 * Math.sin(v.phase * 2.0) * Math.exp(-v.age * 2.4);
          sample = (body + warm2) * v.amp * atk * bodyDecay * v.relEnv;
        }

        const mix = this.busMix[v.bus] || { gain: 1.0, pan: 0.0, muted: false };
        if (mix.muted) continue;
        const scaled = sample * mix.gain;
        const absS = Math.abs(scaled);
        if (absS > this.jsBusPeaks[v.bus]) this.jsBusPeaks[v.bus] = absS;

        const panL = Math.cos(((mix.pan + 1) * Math.PI) / 4);
        const panR = Math.sin(((mix.pan + 1) * Math.PI) / 4);
        sumL += scaled * panL;
        sumR += scaled * panR;
      }

      left[i] = Math.tanh(sumL * 1.15);
      if (right !== left) right[i] = Math.tanh(sumR * 1.15);
    }

    this.emitPeaksIfDue(frames);
    return true;
  }
}

registerProcessor("rhodes-worklet-processor", RhodesWorkletProcessor);
