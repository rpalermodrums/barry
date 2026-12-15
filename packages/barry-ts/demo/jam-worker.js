import init, {
  clearJamSoundFont,
  renderJamChorus,
  setJamCustomChart,
  setJamFrontline,
  setJamSoloInstrument,
  setJamSoloStretch,
  setJamSoloTaste,
  setJamSoundFont,
  setJamSwingOverride,
} from "../pkg/barry_wasm.js";

const ready = init();

self.onmessage = async (ev) => {
  const { id, type, spec, bytes, program } = ev.data;
  try {
    await ready;
    if (type === "setSf2") {
      const info = setJamSoundFont(new Uint8Array(bytes), Number(program || 0));
      self.postMessage({ id, ok: true, data: info });
      return;
    }
    if (type === "clearSf2") {
      clearJamSoundFont();
      self.postMessage({ id, ok: true, data: { loaded: false } });
      return;
    }
    const t0 = performance.now();
    setJamSwingOverride(Number(spec.swingOverride || 0));
    setJamSoloStretch(spec.soloStretch || "auto");
    setJamSoloTaste(spec.soloTaste || "storyteller");
    setJamFrontline(spec.frontlineMode || "single");
    setJamSoloInstrument(spec.soloInstrument || "auto");
    setJamCustomChart(spec.songSlug === "__custom__" ? (spec.customChart || "") : "");
    const data = renderJamChorus(
      spec.songSlug,
      spec.compStyle,
      spec.soloMode,
      spec.chorusIndex,
      spec.seed,
      spec.transposeSemitones,
      spec.tempoScale,
      spec.patchMode,
      spec.drumsEnabled,
      spec.bassEnabled,
      spec.compEnabled,
      spec.soloEnabled
    );
    const renderMs = Math.round(performance.now() - t0);
    // Zero-copy transfer of the stereo Float32Array PCM + MIDI bytes + live MIDI events back to the main thread!
    const transfers = [];
    if (data.pcm && data.pcm.buffer) transfers.push(data.pcm.buffer);
    if (data.midiBytes && data.midiBytes.buffer) transfers.push(data.midiBytes.buffer);
    if (data.midiEvents && data.midiEvents.buffer) transfers.push(data.midiEvents.buffer);
    self.postMessage({ id, ok: true, renderMs, data }, transfers);
  } catch (err) {
    self.postMessage({ id, ok: false, error: String(err) });
  }
};
