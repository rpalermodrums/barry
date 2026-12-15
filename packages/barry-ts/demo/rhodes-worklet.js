// Real-time 16-voice polyphonic Rust->WASM C-ABI AudioWorkletProcessor (ADR-002)
// Loads `amadeus_worklet.wasm` over MessagePort (zero COOP/COEP headers!) supporting
// Patch 0 (Rhodes FM Tine EP) & Patch 1 (Warm Acoustic Piano), CC64 sustain, and microtonal Hz,
// with automatic zero-error fallback to pure-JS Rhodes DSP if WASM is not yet loaded.

class RhodesWorkletProcessor extends AudioWorkletProcessor {
  constructor() {
    super();
    this.wasm = null;
    this.patchId = 0;
    this.voices = [];
    this.sustain = false;
    this.tremPhase = 0;

    this.port.onmessage = (ev) => {
      const msg = ev.data || {};
      if (msg.type === "loadWasm" && msg.wasmBytes) {
        this.loadWasm(msg.wasmBytes);
      } else if (msg.type === "setPatch") {
        this.patchId = (msg.patchId | 0) & 1;
        if (this.wasm && typeof this.wasm.set_patch === "function") {
          this.wasm.set_patch(this.patchId >>> 0);
        }
      } else if (msg.type === "noteOn") {
        const midi = msg.midi | 0;
        const vel = msg.vel ?? 96;
        if (this.wasm) {
          const vNorm = Math.max(0.05, Math.min(1.0, vel / 127));
          this.wasm.note_on(midi >>> 0, vNorm);
        } else {
          this.noteOn(midi, vel);
        }
      } else if (msg.type === "noteOnHz") {
        const tag = (msg.tag ?? msg.midi ?? 60) | 0;
        const hz = Number(msg.freqHz || 440);
        const vel = msg.vel ?? 96;
        if (this.wasm && typeof this.wasm.note_on_hz === "function") {
          const vNorm = Math.max(0.05, Math.min(1.0, vel / 127));
          this.wasm.note_on_hz(tag >>> 0, hz, vNorm);
        } else {
          this.noteOn(tag, vel);
        }
      } else if (msg.type === "noteOff") {
        const midi = msg.midi | 0;
        if (this.wasm) {
          this.wasm.note_off(midi >>> 0);
        } else {
          this.noteOff(midi);
        }
      } else if (msg.type === "sustain") {
        this.sustain = !!msg.down;
        if (this.wasm) {
          this.wasm.set_sustain(this.sustain ? 1 : 0);
        } else if (!this.sustain) {
          for (const v of this.voices) {
            if (v.sustained) {
              v.released = true;
              v.sustained = false;
            }
          }
        }
      } else if (msg.type === "panic") {
        this.voices = [];
        this.sustain = false;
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
        this.wasm = ex;
        this.wasmMemBuf = null;
        this.leftView = null;
        this.rightView = null;
        this.voices = [];
        this.port.postMessage({ type: "wasmReady", ok: true, sampleRate });
      } else {
        this.port.postMessage({ type: "wasmReady", ok: false, error: "missing C-ABI exports" });
      }
    } catch (err) {
      this.port.postMessage({ type: "wasmReady", ok: false, error: String(err) });
    }
  }

  noteOn(midi, vel) {
    const freq = 440 * Math.pow(2, (midi - 69) / 12);
    const amp = Math.max(0.08, Math.min(1.0, vel / 127)) * 0.24;
    this.voices = this.voices.filter((v) => v.midi !== midi || v.age > 0.08);
    if (this.voices.length >= 16) this.voices.shift();
    this.voices.push({
      midi,
      freq,
      amp,
      phase: 0,
      modPhase: 0,
      age: 0,
      released: false,
      sustained: false,
      relEnv: 1.0,
    });
  }

  noteOff(midi) {
    for (const v of this.voices) {
      if (v.midi === midi && !v.released) {
        if (this.sustain) v.sustained = true;
        else v.released = true;
      }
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
      return true;
    }

    const sr = sampleRate;
    const dt = 1 / sr;
    const twoPi = Math.PI * 2;
    const isPiano = this.patchId === 1;

    for (let i = 0; i < left.length; i++) {
      this.tremPhase += twoPi * 3.8 * dt;
      if (this.tremPhase > twoPi) this.tremPhase -= twoPi;
      const tremL = isPiano ? 1.0 : 0.88 + 0.12 * Math.sin(this.tremPhase);
      const tremR = isPiano ? 1.0 : 0.88 - 0.12 * Math.sin(this.tremPhase);

      let sum = 0;
      for (let vi = this.voices.length - 1; vi >= 0; vi--) {
        const v = this.voices[vi];
        v.age += dt;
        const atk = Math.min(1.0, v.age / (isPiano ? 0.003 : 0.005));
        const bodyDecay = Math.exp(-v.age * (isPiano ? 1.55 : 1.15));
        const tineDecay = Math.exp(-v.age * (isPiano ? 14.0 : 11.5));

        if (v.released) {
          v.relEnv *= 0.9982;
          if (v.relEnv < 0.0008) {
            this.voices.splice(vi, 1);
            continue;
          }
        }
        if (bodyDecay < 0.0008) {
          this.voices.splice(vi, 1);
          continue;
        }

        v.phase += twoPi * v.freq * dt;
        v.modPhase += twoPi * v.freq * (isPiano ? 3.0 : 7.0) * dt;
        const fmIndex = (isPiano ? 0.45 : 0.65) * tineDecay * (v.amp / 0.24);
        const body = Math.sin(v.phase + fmIndex * Math.sin(v.modPhase));
        const warm2 = (isPiano ? 0.34 : 0.22) * Math.sin(v.phase * 2.0) * Math.exp(-v.age * 2.4);
        const sample = (body + warm2) * v.amp * atk * bodyDecay * v.relEnv;
        sum += sample;
      }

      const sat = Math.tanh(sum * 1.15);
      left[i] = sat * tremL;
      if (right !== left) right[i] = sat * tremR;
    }
    return true;
  }
}

registerProcessor("rhodes-worklet-processor", RhodesWorkletProcessor);
