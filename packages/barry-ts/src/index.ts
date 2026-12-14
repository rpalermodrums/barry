import init, {
  allBorrows,
  analyzeAndReharmonize,
  arrangeSoloPiece,
  bipolarMorph,
  borrowCards,
  contraryCycleData,
  descendCards,
  descendHalfSteps,
  dominantLattice,
  explainAnyVoicing,
  fourBrothers,
  guitarCycle,
  harmonizedCycle,
  jamCatalog,
  listSoloPieces,
  listStandards,
  mapChordToScales,
  monkCorpus,
  previewJamChorus,
  renderBebopLinePcm,
  renderContraryPcm,
  renderCyclePcm,
  renderDescendPcm,
  renderJamChorus,
  renderLockedHandsStandardPcm,
  renderMetricStartPcm,
  renderSamplerPad,
  renderSoloPiecePcm,
  renderStandardTrioPcm,
  renderUnderMelodyPcm,
  renderVoicingPairPcm,
  renderVoicingPcm,
  renderVoicingStyledPcm,
  renderWorkshopPhrasePcm,
  setJamSoloInstrument,
  setJamSoloStretch,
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
  underMelodyData,
  workshop5432,
  workshopChromaticData,
  workshopFourResolutions,
  workshopHarmonicTransform,
  workshopMetricStart,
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
  const audioCtx = ctx ?? new AudioContext({ sampleRate });
  const frames = Math.floor(pcm.length / 2);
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
    source.onended = () => resolve();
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

export {
  allBorrows,
  analyzeAndReharmonize,
  arrangeSoloPiece,
  bipolarMorph,
  borrowCards,
  contraryCycleData,
  descendCards,
  descendHalfSteps,
  dominantLattice,
  explainAnyVoicing,
  fourBrothers,
  guitarCycle,
  harmonizedCycle,
  jamCatalog,
  listSoloPieces,
  listStandards,
  mapChordToScales,
  monkCorpus,
  previewJamChorus,
  renderBebopLinePcm,
  renderContraryPcm,
  renderCyclePcm,
  renderDescendPcm,
  renderJamChorus,
  renderLockedHandsStandardPcm,
  renderMetricStartPcm,
  renderSamplerPad,
  renderSoloPiecePcm,
  renderStandardTrioPcm,
  renderUnderMelodyPcm,
  renderVoicingPairPcm,
  renderVoicingPcm,
  renderVoicingStyledPcm,
  renderWorkshopPhrasePcm,
  setJamSoloInstrument,
  setJamSoloStretch,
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
  underMelodyData,
  workshop5432,
  workshopChromaticData,
  workshopFourResolutions,
  workshopHarmonicTransform,
  workshopMetricStart,
};
