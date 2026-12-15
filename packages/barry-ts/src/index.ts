import init, {
  adaptiveSwingProfile,
  allBorrows,
  analyzeAndReharmonize,
  analyzeSoloWeimar,
  arrangeSoloPiece,
  benchmarkCorpusJson,
  benchmarkCorpusMarkdown,
  bipolarMorph,
  borrowCards,
  callBarryMcpJson,
  chartTemplates,
  clearJamSoundFont,
  compareChartDualLens,
  compareMidiDualLens,
  compareMusicXmlDualLens,
  computeReactiveBandAdvice,
  contraryCycleData,
  corpusMonographJson,
  corpusMonographMarkdown,
  descendCards,
  descendHalfSteps,
  dominantLattice,
  dualGeometryFrame,
  dualGeometryProgression,
  dualLensBenchmarks,
  evalMovementPattern,
  explainAnyVoicing,
  exportChartMusicXml,
  exportImprovisorLs,
  exportIrealUrl,
  exportJamMidi2Clip,
  exportJamMusicXml,
  exportJamRoomMusicXml,
  fourBrothers,
  generateBarryDrill,
  generateConcertArrangement,
  generateJamBarSlice,
  generatePcfgSolo,
  gradeBarryDrill,
  guitarBarryVoicings,
  guitarCycle,
  harmonizedCycle,
  jamCatalog,
  jamRoomBarFrame,
  learnGrammarFromTake,
  listBebopCells,
  listJazzGrammars,
  listSoloPieces,
  listStandards,
  mapChordToScales,
  monkCorpus,
  parseAbcOrMeiToDualLens,
  parseCustomChart,
  parseImprovisorLs,
  parseIrealUrl,
  previewJamChorus,
  proposeConstrainedSidecarPhrase,
  realizeBebopCell,
  reduceDualLensHierarchy,
  renderBarryPlugGuiSvg,
  renderBebopLinePcm,
  renderClassicalRosetta,
  renderContraryPcm,
  renderCyclePcm,
  renderDescendPcm,
  renderDualLensChartAudio,
  renderEssentialArpeggio,
  renderJamChorus,
  renderLockedHandsStandardPcm,
  renderMetricStartPcm,
  renderModalRosetta,
  renderPrettyChords,
  renderRhythmLab,
  renderSamplerPad,
  renderSoloPiecePcm,
  renderStandardTrioPcm,
  renderUnderMelodyPcm,
  renderVoicingPairPcm,
  renderVoicingPcm,
  renderVoicingStyledPcm,
  renderWorkshopPhrasePcm,
  rosettaBundle,
  setJamCustomChart,
  setJamBassFeel,
  setJamFrontline,
  setJamMinorFlavor,
  setJamPianoMaster,
  setJamSoloInstrument,
  setJamSoloStretch,
  setJamSoloTaste,
  setJamSoundFont,
  setJamSwingOverride,
  setStoryPlaybackOptions,
  storyChapter1Genesis,
  storyChapter2Breathing,
  storyChapter3MonkZoom,
  storyChapter4SwingParity,
  storyConceptStretch,
  storyFullBluesConcert,
  storyMonkDial,
  storyPhrasedBebop,
  storyRootlessBallad,
  storySoloConcert,
  storyStandardConcert,
  storyTextureShowcase,
  storyTurnarounds,
  storyTwoLenses,
  storyWorkshopChromatic,
  storyWorkshopCounterpoint,
  storyWorkshopFourResolutions,
  synthesizeDemoChordProgressionWav,
  tradeFoursRespond,
  transcribeWavBytesToDualLens,
  underMelodyData,
  voiceLeadProgression,
  weimarProfileForStandard,
  workshop5432,
  workshopChromaticData,
  workshopFourResolutions,
  workshopHarmonicTransform,
  workshopMetricStart,
  xrayPolyphonicVoicing,
} from "../pkg/barry_wasm.js";

let initialized = false;

export async function initBarry(wasmInput?: RequestInfo | URL | BufferSource): Promise<void> {
  if (!initialized) {
    await init(wasmInput);
    initialized = true;
  }
}

export function playStereoPcm(
  pcm: Float32Array,
  sampleRate = 44100,
  ctx?: AudioContext,
): Promise<void> {
  const frames = Math.floor(pcm.length / 2);
  if (frames === 0) {
    return Promise.resolve();
  }
  const ownedCtx = !ctx;
  const audioCtx = ctx ?? new AudioContext({ sampleRate });
  const buffer = audioCtx.createBuffer(2, frames, sampleRate);
  const left = buffer.getChannelData(0);
  const right = buffer.getChannelData(1);
  for (let i = 0; i < frames; i++) {
    left[i] = pcm[i * 2];
    right[i] = pcm[i * 2 + 1];
  }
  const source = audioCtx.createBufferSource();
  source.buffer = buffer;
  source.connect(audioCtx.destination);
  return new Promise((resolve) => {
    source.onended = () => {
      if (ownedCtx) {
        audioCtx.close().catch(() => {});
      }
      resolve();
    };
    source.start();
  });
}

export async function playCycle(
  tonic: string,
  kind: "major6" | "minor6" | "dom7" | "dom7b5" = "major6",
  spread: "close" | "drop2" | "drop3" | "drop24" = "drop2",
  octave = 4,
  bpm = 128,
): Promise<void> {
  await initBarry();
  const pcm = renderCyclePcm(tonic, kind, spread, octave, bpm);
  await playStereoPcm(pcm);
}

export async function playBebopLine(
  chords: string[],
  opts: { startPitch?: string; beatsPerChord?: number; bpm?: number; swing?: number; seed?: number } = {},
): Promise<void> {
  await initBarry();
  const pcm = renderBebopLinePcm(
    chords,
    opts.startPitch ?? "A4",
    opts.beatsPerChord ?? 4,
    opts.bpm ?? 185,
    opts.swing ?? 0.62,
    opts.seed ?? 1,
  );
  await playStereoPcm(pcm);
}

export async function playStandardTrio(
  slug: string,
  opts: { soloVoice?: "all" | "melody" | "comp" | "bass"; bpm?: number; swing?: number; seed?: number } = {},
): Promise<void> {
  await initBarry();
  const pcm = renderStandardTrioPcm(
    slug,
    opts.soloVoice ?? "all",
    opts.bpm ?? 164,
    opts.swing ?? 0.62,
    opts.seed ?? 1,
  );
  await playStereoPcm(pcm);
}

/**
 * Sample-accurate 10-Channel Pro Mode Web MIDI output bridge for streaming Barry's full ensemble:
 * `Ch 1` (0) Bass, `Ch 2` (1) Comp, `Ch 3` (2) Lead H1, `Ch 4` (3) Counter H2, `Ch 5` (4) Horn 3,
 * `Ch 6` (5) Horn 4, `Ch 7` (6) Bari Sax / Horn 5, `Ch 8` (7) Guide-Tone Pad, `Ch 9` (8) Sampler Chops,
 * `Ch 10` (9) GM Drums — straight into Ableton Live, Logic, or hardware synths via IAC Driver / USB MIDI.
 */
export class BarryWebMidiOut {
  private access: MIDIAccess | null = null;
  public output: MIDIOutput | null = null;
  public enabledChannels = new Set<number>([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);

  async connect(): Promise<MIDIOutput[]> {
    const nav = navigator as Navigator & { requestMIDIAccess?: () => Promise<MIDIAccess> };
    if (!nav.requestMIDIAccess) {
      throw new Error("Web MIDI API not supported in this browser");
    }
    this.access = await nav.requestMIDIAccess();
    const outs = [...this.access.outputs.values()];
    if (!this.output && outs.length > 0) {
      this.output = outs[0];
    }
    return outs;
  }

  selectPort(portId: string): void {
    this.allNotesOff();
    this.output = this.access?.outputs.get(portId) ?? null;
  }

  /** Schedule a slice of stride-5 `midiEvents` (`[startSec, durSec, ch, note, vel, ...]`) onto the active output. */
  scheduleWindow(
    midiEvents: Float64Array,
    cursorIndex: number,
    chorusStartAudioSec: number,
    audioNowSec: number,
    perfNowMs: number,
    lookaheadSec = 0.14,
  ): number {
    if (!this.output) return cursorIndex;
    const perfOriginMs = perfNowMs - audioNowSec * 1000;
    let idx = cursorIndex;
    while (idx + 4 < midiEvents.length) {
      const evStartAudio = chorusStartAudioSec + midiEvents[idx];
      if (evStartAudio > audioNowSec + lookaheadSec) break;
      const durSec = midiEvents[idx + 1];
      const ch = midiEvents[idx + 2] | 0;
      const note = midiEvents[idx + 3] | 0;
      const vel = midiEvents[idx + 4] | 0;
      idx += 5;
      if (evStartAudio < audioNowSec - 0.06) continue;
      if (!this.enabledChannels.has(ch)) continue;
      const onMs = Math.max(perfNowMs, perfOriginMs + evStartAudio * 1000);
      const offMs = onMs + Math.max(30, durSec * 1000);
      this.output.send([0x90 | (ch & 0x0f), note & 0x7f, vel & 0x7f], onMs);
      this.output.send([0x80 | (ch & 0x0f), note & 0x7f, 0], offMs);
    }
    return idx;
  }

  allNotesOff(): void {
    if (!this.output) return;
    for (let ch = 0; ch < 16; ch++) {
      try {
        this.output.send([0xb0 | ch, 123, 0]);
        this.output.send([0xb0 | ch, 120, 0]);
      } catch {
        // ignore disconnected port errors
      }
    }
  }
}

export {
  adaptiveSwingProfile,
  allBorrows,
  analyzeAndReharmonize,
  analyzeSoloWeimar,
  arrangeSoloPiece,
  benchmarkCorpusJson,
  benchmarkCorpusMarkdown,
  bipolarMorph,
  borrowCards,
  callBarryMcpJson,
  chartTemplates,
  clearJamSoundFont,
  compareChartDualLens,
  compareMidiDualLens,
  compareMusicXmlDualLens,
  computeReactiveBandAdvice,
  contraryCycleData,
  corpusMonographJson,
  corpusMonographMarkdown,
  descendCards,
  descendHalfSteps,
  dominantLattice,
  dualGeometryFrame,
  dualGeometryProgression,
  dualLensBenchmarks,
  evalMovementPattern,
  explainAnyVoicing,
  exportChartMusicXml,
  exportImprovisorLs,
  exportIrealUrl,
  exportJamMidi2Clip,
  exportJamMusicXml,
  exportJamRoomMusicXml,
  fourBrothers,
  generateBarryDrill,
  generateConcertArrangement,
  generateJamBarSlice,
  generatePcfgSolo,
  gradeBarryDrill,
  guitarBarryVoicings,
  guitarCycle,
  harmonizedCycle,
  jamCatalog,
  jamRoomBarFrame,
  learnGrammarFromTake,
  listBebopCells,
  listJazzGrammars,
  listSoloPieces,
  listStandards,
  mapChordToScales,
  monkCorpus,
  parseAbcOrMeiToDualLens,
  parseCustomChart,
  parseImprovisorLs,
  parseIrealUrl,
  previewJamChorus,
  proposeConstrainedSidecarPhrase,
  realizeBebopCell,
  reduceDualLensHierarchy,
  renderBarryPlugGuiSvg,
  renderBebopLinePcm,
  renderClassicalRosetta,
  renderContraryPcm,
  renderCyclePcm,
  renderDescendPcm,
  renderDualLensChartAudio,
  renderEssentialArpeggio,
  renderJamChorus,
  renderLockedHandsStandardPcm,
  renderMetricStartPcm,
  renderModalRosetta,
  renderPrettyChords,
  renderRhythmLab,
  renderSamplerPad,
  renderSoloPiecePcm,
  renderStandardTrioPcm,
  renderUnderMelodyPcm,
  renderVoicingPairPcm,
  renderVoicingPcm,
  renderVoicingStyledPcm,
  renderWorkshopPhrasePcm,
  rosettaBundle,
  setJamCustomChart,
  setJamBassFeel,
  setJamFrontline,
  setJamMinorFlavor,
  setJamPianoMaster,
  setJamSoloInstrument,
  setJamSoloStretch,
  setJamSoloTaste,
  setJamSoundFont,
  setJamSwingOverride,
  setStoryPlaybackOptions,
  storyChapter1Genesis,
  storyChapter2Breathing,
  storyChapter3MonkZoom,
  storyChapter4SwingParity,
  storyConceptStretch,
  storyFullBluesConcert,
  storyMonkDial,
  storyPhrasedBebop,
  storyRootlessBallad,
  storySoloConcert,
  storyStandardConcert,
  storyTextureShowcase,
  storyTurnarounds,
  storyTwoLenses,
  storyWorkshopChromatic,
  storyWorkshopCounterpoint,
  storyWorkshopFourResolutions,
  synthesizeDemoChordProgressionWav,
  tradeFoursRespond,
  transcribeWavBytesToDualLens,
  underMelodyData,
  voiceLeadProgression,
  weimarProfileForStandard,
  workshop5432,
  workshopChromaticData,
  workshopFourResolutions,
  workshopHarmonicTransform,
  workshopMetricStart,
  xrayPolyphonicVoicing,
};

export {
  movementDslToStrudel,
  pitchToStrudel,
  progressionToStrudel,
  sixthDimScaleToStrudel,
  voicingSequenceToStrudel,
  voicingToStrudelChord,
} from "./strudel-bridge.js";
export type {
  BarryScaleKind,
  BarrySpreadKind,
  StrudelRenderOptions,
} from "./strudel-bridge.js";
