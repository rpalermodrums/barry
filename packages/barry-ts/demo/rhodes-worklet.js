// Real-time 16-voice polyphonic Rhodes Electric Piano AudioWorkletProcessor
// Zero-latency live Web MIDI / QWERTY playback with FM tine sparkle, stereo tremolo & sustain pedal (CC64).

class RhodesWorkletProcessor extends AudioWorkletProcessor {
  constructor() {
    super();
    this.voices = [];
    this.sustain = false;
    this.tremPhase = 0;
    this.port.onmessage = (ev) => {
      const msg = ev.data || {};
      if (msg.type === "noteOn") {
        this.noteOn(msg.midi | 0, msg.vel ?? 96);
      } else if (msg.type === "noteOff") {
        this.noteOff(msg.midi | 0);
      } else if (msg.type === "sustain") {
        this.sustain = !!msg.down;
        if (!this.sustain) {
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
      }
    };
  }

  noteOn(midi, vel) {
    const freq = 440 * Math.pow(2, (midi - 69) / 12);
    const amp = Math.max(0.08, Math.min(1.0, (vel / 127))) * 0.24;
    // Re-trigger same pitch cleanly
    this.voices = this.voices.filter(v => v.midi !== midi || v.age > 0.08);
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
    const sr = sampleRate;
    const dt = 1 / sr;
    const twoPi = Math.PI * 2;

    for (let i = 0; i < left.length; i++) {
      this.tremPhase += twoPi * 3.8 * dt;
      if (this.tremPhase > twoPi) this.tremPhase -= twoPi;
      const tremL = 0.88 + 0.12 * Math.sin(this.tremPhase);
      const tremR = 0.88 - 0.12 * Math.sin(this.tremPhase);

      let sum = 0;
      for (let vi = this.voices.length - 1; vi >= 0; vi--) {
        const v = this.voices[vi];
        v.age += dt;
        const atk = Math.min(1.0, v.age / 0.005);
        const bodyDecay = Math.exp(-v.age * 1.15);
        const tineDecay = Math.exp(-v.age * 11.5);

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
        v.modPhase += twoPi * v.freq * 7.0 * dt;
        const fmIndex = 0.65 * tineDecay * (v.amp / 0.24);
        const body = Math.sin(v.phase + fmIndex * Math.sin(v.modPhase));
        const warm2 = 0.22 * Math.sin(v.phase * 2.0) * Math.exp(-v.age * 2.4);
        const sample = (body + warm2) * v.amp * atk * bodyDecay * v.relEnv;
        sum += sample;
      }

      // Soft tube saturation limiter
      const sat = Math.tanh(sum * 1.15);
      left[i] = sat * tremL;
      if (right !== left) right[i] = sat * tremR;
    }
    return true;
  }
}

registerProcessor("rhodes-worklet-processor", RhodesWorkletProcessor);
