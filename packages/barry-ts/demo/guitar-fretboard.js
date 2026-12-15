// Alan Kingstone Barry Harris Guitar Fretboard Explorer (Drop-2, Drop-3, Drop-2+4)
// Interactive 6-string SVG guitar neck (E2 A2 D3 G3 B3 E4, frets 0..17) with click-to-audition,
// 8-chord 6th-Dim Scale-of-Chords neck walker, and seamless WASM integration via
// `barry.guitarBarryVoicings(chordSymbol, dropType, stringSet)`.

const OPEN_STRING_MIDI = [40, 45, 50, 55, 59, 64]; // 6:E2, 5:A2, 4:D3, 3:G3, 2:B3, 1:E4
const STRING_LABELS_LOW_TO_HIGH = ["E6", "A5", "D4", "G3", "B2", "e1"];
const NOTE_NAMES = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"];
const FRET_COUNT = 17;
const SINGLE_INLAYS = new Set([3, 5, 7, 9, 15, 17]);

const DROP_STRING_SETS = {
  drop2: [
    { value: "4321", label: "Top 4 (D-G-B-e · 4321)" },
    { value: "5432", label: "Mid 4 (A-D-G-B · 5432)" },
    { value: "6543", label: "Low 4 (E-A-D-G · 6543)" },
  ],
  drop3: [
    { value: "5321", label: "High Drop-3 (A-G-B-e · 5321)" },
    { value: "6432", label: "Low Drop-3 (E-D-G-B · 6432)" },
  ],
  drop24: [
    { value: "5421", label: "High Drop-2+4 (A-D-B-e · 5421)" },
    { value: "6532", label: "Low Drop-2+4 (E-A-G-B · 6532)" },
  ],
};

const PRESET_CHORDS = ["Cmaj6", "Cm6", "G7", "G7b5", "Dm6", "F#m6"];

const ROOT_PC_MAP = {
  C: 0, "B#": 0,
  "C#": 1, Db: 1,
  D: 2,
  "D#": 3, Eb: 3,
  E: 4, Fb: 4,
  F: 5, "E#": 5,
  "F#": 6, Gb: 6,
  G: 7,
  "G#": 8, Ab: 8,
  A: 9,
  "A#": 10, Bb: 10,
  B: 11, Cb: 11,
};

function pcToName(pc) {
  return NOTE_NAMES[((pc % 12) + 12) % 12];
}

function parseChordFamily(chordSymbol) {
  const clean = String(chordSymbol || "Cmaj6").trim();
  const m = clean.match(/^([A-Ga-g])([#b]?)(.*)$/);
  const letter = m ? m[1].toUpperCase() : "C";
  const acc = m ? m[2] : "";
  const suffix = (m ? m[3] : "maj6").toLowerCase();
  const rootName = `${letter}${acc}`;
  const rootPc = ROOT_PC_MAP[rootName] ?? 0;

  // Determine which of the 4 Barry Harris 6th-Dim scales applies
  if (suffix.includes("7b5") || suffix.includes("7#11") || suffix.includes("alt")) {
    return {
      chord: clean,
      rootPc,
      rootName,
      family: "Dom7b5Dim",
      scale_name: `${rootName} Dominant 7b5 Diminished`,
      scaleIntervals: [0, 2, 4, 6, 8, 9, 10, 11], // R, 2, 3, b5, #5, 6, b7, 7 (dim passing)
      chordRoles: ["R", "3", "b5", "b7"],
      dimRoles: ["2", "b6", "6", "7"],
    };
  }
  if (suffix.startsWith("m") && !suffix.startsWith("maj")) {
    return {
      chord: clean,
      rootPc,
      rootName,
      family: "Minor6Dim",
      scale_name: `${rootName} Minor 6th Diminished`,
      scaleIntervals: [0, 2, 3, 5, 7, 8, 9, 11], // R, 2, b3, 4, 5, b6, 6, 7
      chordRoles: ["R", "b3", "5", "6"],
      dimRoles: ["2", "4", "b6", "7"],
    };
  }
  if (suffix.includes("7") && !suffix.includes("maj")) {
    return {
      chord: clean,
      rootPc,
      rootName,
      family: "Dom7Dim",
      scale_name: `${rootName} Dominant 7th Diminished`,
      scaleIntervals: [0, 2, 4, 5, 7, 8, 10, 11], // R, 2, 3, 4, 5, b6, b7, 7
      chordRoles: ["R", "3", "5", "b7"],
      dimRoles: ["2", "4", "b6", "7"],
    };
  }
  return {
    chord: clean,
    rootPc,
    rootName,
    family: "Major6Dim",
    scale_name: `${rootName} Major 6th Diminished`,
    scaleIntervals: [0, 2, 4, 5, 7, 8, 9, 11], // R, 2, 3, 4, 5, b6, 6, 7
    chordRoles: ["R", "3", "5", "6"],
    dimRoles: ["2", "4", "b6", "7"],
  };
}

function stringSetToIndices(stringSet) {
  // String numbers '6'..'1' -> 0-based low-to-high index (6->0, 5->1, 4->2, 3->3, 2->4, 1->5)
  const chars = String(stringSet || "4321").split("").filter(c => c >= "1" && c <= "6");
  const idx = chars.map(c => 6 - Number(c)).sort((a, b) => a - b);
  return idx.length === 4 ? idx : [2, 3, 4, 5];
}

// Pure-JS Alan Kingstone Drop-2/3/2+4 fallback solver (used only if WASM export is unavailable)
function computeFallbackGuitarVoicings(chordSymbol, dropType = "drop2", stringSet = "4321") {
  const info = parseChordFamily(chordSymbol);
  const scalePcs = info.scaleIntervals.map(iv => (info.rootPc + iv) % 12);
  const sIndices = stringSetToIndices(stringSet);

  // Drop permutation from close position [v0, v1, v2, v3] (lowest to highest)
  function applyDrop(closeNotes) {
    const [n0, n1, n2, n3] = closeNotes;
    if (dropType === "drop3") {
      // Drop 3rd voice from top (n1) down an octave
      return [n1 - 12, n0, n2, n3].sort((a, b) => a - b);
    }
    if (dropType === "drop24") {
      // Drop 2nd (n2) and 4th (n0) from top down an octave
      return [n0 - 12, n2 - 12, n1, n3].sort((a, b) => a - b);
    }
    // Drop-2: drop 2nd voice from top (n2) down an octave
    return [n2 - 12, n0, n1, n3].sort((a, b) => a - b);
  }

  const voicings = [];
  for (let step = 0; step < 8; step++) {
    const isDim = step % 2 === 1;
    // Build close-position 4-note chord starting at scale degree `step` (every other degree of 8-note scale)
    const pcs = [0, 2, 4, 6].map(off => scalePcs[(step + off) % 8]);
    const roleSet = isDim ? info.dimRoles : info.chordRoles;
    const roleByPc = new Map();
    for (let i = 0; i < 4; i++) {
      roleByPc.set(scalePcs[(isDim ? 1 : 0) + i * 2], roleSet[i]);
    }

    // Build ascending close voicing starting around MIDI 60
    const close = [];
    let cursor = 60 + pcs[0];
    close.push(cursor);
    for (let i = 1; i < 4; i++) {
      let next = Math.floor(cursor / 12) * 12 + pcs[i];
      while (next <= cursor) next += 12;
      close.push(next);
      cursor = next;
    }

    const dropped = applyDrop(close);
    // Find best octave shift fitting on the chosen 4 strings within frets 0..17
    let best = null;
    for (const octShift of [-24, -12, 0, 12, 24]) {
      const shifted = dropped.map(n => n + octShift);
      const frets = [null, null, null, null, null, null];
      let valid = true;
      const usedFrets = [];
      for (let i = 0; i < 4; i++) {
        const sIdx = sIndices[i];
        const f = shifted[i] - OPEN_STRING_MIDI[sIdx];
        if (f < 0 || f > FRET_COUNT) {
          valid = false;
          break;
        }
        frets[sIdx] = f;
        usedFrets.push(f);
      }
      if (!valid) continue;
      const nonZero = usedFrets.filter(f => f > 0);
      const minFret = nonZero.length ? Math.min(...nonZero) : 0;
      const maxFret = Math.max(...usedFrets);
      const span = nonZero.length ? maxFret - minFret : 0;
      const targetCenter = 3 + step * 1.4;
      const avgFret = usedFrets.reduce((a, b) => a + b, 0) / usedFrets.length;
      const score = Math.max(0, Math.min(100, Math.round(100 - span * 12 - Math.abs(avgFret - targetCenter) * 1.6)));
      if (!best || score > best.playability_score) {
        best = {
          inversion: step + 1,
          is_diminished: isDim,
          label: isDim
            ? `Step ${step + 1} · Dim7 Passing (${pcToName(pcs[0])}°7)`
            : `Step ${step + 1} · ${info.chord} Inv ${Math.floor(step / 2) + 1}`,
          frets,
          midi_notes: shifted,
          note_names: shifted.map(m => pcToName(m % 12)),
          roles: shifted.map(m => roleByPc.get(m % 12) || (isDim ? "dim" : "tone")),
          min_fret: minFret,
          max_fret: maxFret,
          span,
          playability_score: score,
        };
      }
    }
    if (best) voicings.push(best);
  }

  return {
    chord: info.chord,
    family: info.family,
    scale_name: info.scale_name,
    drop_type: dropType,
    string_set: stringSet,
    voicings,
    _source: "js-fallback",
  };
}

/**
 * Normalizes a voicing's `frets` array into 6-element low-to-high [E6, A5, D4, G3, B2, e1]
 * with `null` for muted strings and integer `0..17` for sounded strings.
 */
function normalizeFretsLowToHigh(voicing) {
  const raw = Array.isArray(voicing.frets) ? voicing.frets : [];
  if (raw.length !== 6) return [null, null, null, null, null, null];
  const clean = raw.map(v => (v === null || v === undefined || v < 0 ? null : Number(v)));
  const midiSet = new Set(Array.isArray(voicing.midi_notes) ? voicing.midi_notes : []);
  if (midiSet.size === 0) return clean;

  let lowHighMatches = 0;
  let highLowMatches = 0;
  for (let i = 0; i < 6; i++) {
    if (clean[i] !== null) {
      if (midiSet.has(OPEN_STRING_MIDI[i] + clean[i])) lowHighMatches++;
      if (midiSet.has(OPEN_STRING_MIDI[5 - i] + clean[i])) highLowMatches++;
    }
  }
  if (highLowMatches > lowHighMatches) {
    return [...clean].reverse();
  }
  return clean;
}

function shortNoteBadge(name) {
  return String(name || "").replace(/\d+$/, "").slice(0, 3);
}

function shortRoleBadge(role) {
  const clean = String(role || "").replace(/\s*\(.*?\)\s*/g, "").trim();
  if (clean.includes("/")) return clean.split("/")[0].slice(0, 3);
  return clean.slice(0, 3);
}

function renderGuitarNeckSvg(voicing, labelMode = "note") {
  const frets = voicing ? normalizeFretsLowToHigh(voicing) : [null, null, null, null, null, null];
  const isDim = Boolean(voicing && voicing.is_diminished);

  // Map MIDI -> { name, role } from voicing payload
  const metaByMidi = new Map();
  if (voicing && Array.isArray(voicing.midi_notes)) {
    voicing.midi_notes.forEach((m, idx) => {
      metaByMidi.set(m, {
        name: (voicing.note_names && voicing.note_names[idx]) || pcToName(m % 12),
        role: (voicing.roles && voicing.roles[idx]) || (isDim ? "dim" : "tone"),
      });
    });
  }

  const width = 940;
  const height = 224;
  const nutX = 68;
  const topY = 28;
  const stringGap = 28;
  const boardH = stringGap * 5;
  const fretSpacing = (width - nutX - 24) / FRET_COUNT;

  const parts = [];
  parts.push(`<svg viewBox="0 0 ${width} ${height}" width="100%" style="display:block; max-width:100%; height:auto; user-select:none;">`);
  // Rosewood fingerboard background
  parts.push(`<rect x="${nutX}" y="${topY - 10}" width="${width - nutX - 18}" height="${boardH + 20}" rx="8" fill="#171322" stroke="#362e4d" stroke-width="1.4"/>`);
  // Ivory nut
  parts.push(`<rect x="${nutX - 6}" y="${topY - 10}" width="7" height="${boardH + 20}" rx="2" fill="#e7dec8"/>`);

  // Fret wires, inlays & fret numbers
  for (let f = 1; f <= FRET_COUNT; f++) {
    const x = nutX + f * fretSpacing;
    const midX = x - fretSpacing / 2;
    parts.push(`<line x1="${x.toFixed(1)}" y1="${topY - 10}" x2="${x.toFixed(1)}" y2="${topY + boardH + 10}" stroke="#3e3657" stroke-width="${f === 12 ? 2.2 : 1.3}"/>`);

    if (SINGLE_INLAYS.has(f)) {
      parts.push(`<circle cx="${midX.toFixed(1)}" cy="${(topY + boardH / 2).toFixed(1)}" r="4.6" fill="#2e2845"/>`);
    } else if (f === 12) {
      parts.push(`<circle cx="${midX.toFixed(1)}" cy="${(topY + stringGap * 1.5).toFixed(1)}" r="4.6" fill="#3b3358"/>`);
      parts.push(`<circle cx="${midX.toFixed(1)}" cy="${(topY + stringGap * 3.5).toFixed(1)}" r="4.6" fill="#3b3358"/>`);
    }

    if (f === 1 || SINGLE_INLAYS.has(f) || f === 12) {
      parts.push(`<text x="${midX.toFixed(1)}" y="${topY + boardH + 30}" text-anchor="middle" fill="#9e97b3" font-size="11" font-weight="700">${f}</text>`);
    }
  }

  // Highlight active span bracket if voicing present
  if (voicing && Number.isFinite(voicing.min_fret) && Number.isFinite(voicing.max_fret) && voicing.max_fret > 0) {
    const x0 = nutX + Math.max(0, voicing.min_fret - 1) * fretSpacing + 3;
    const x1 = nutX + voicing.max_fret * fretSpacing - 3;
    const spanColor = isDim ? "rgba(251, 113, 133, 0.14)" : "rgba(52, 211, 153, 0.12)";
    const borderColor = isDim ? "rgba(251, 113, 133, 0.35)" : "rgba(52, 211, 153, 0.32)";
    if (x1 > x0) {
      parts.push(`<rect x="${x0.toFixed(1)}" y="${topY - 8}" width="${(x1 - x0).toFixed(1)}" height="${boardH + 16}" rx="6" fill="${spanColor}" stroke="${borderColor}" stroke-width="1"/>`);
    }
  }

  // Strings (high e1 on top row=0, low E6 on bottom row=5)
  for (let sLowIdx = 0; sLowIdx < 6; sLowIdx++) {
    const visualRow = 5 - sLowIdx; // sLowIdx=5 (e1) -> top (row 0); sLowIdx=0 (E6) -> bottom (row 5)
    const y = topY + visualRow * stringGap;
    const gauge = 1.0 + (5 - sLowIdx) * 0.34;
    const fret = frets[sLowIdx];

    parts.push(`<line x1="${nutX}" y1="${y}" x2="${width - 20}" y2="${y}" stroke="${fret === null ? "#4b4466" : "#a89ec2"}" stroke-width="${gauge.toFixed(2)}"/>`);
    parts.push(`<text x="16" y="${y + 4}" fill="#9e97b3" font-size="11.5" font-weight="750">${STRING_LABELS_LOW_TO_HIGH[sLowIdx]}</text>`);

    if (fret === null) {
      parts.push(`<text x="${nutX - 24}" y="${y + 4.5}" text-anchor="middle" fill="#6b6384" font-size="14" font-weight="800">×</text>`);
    } else if (fret === 0) {
      const midi = OPEN_STRING_MIDI[sLowIdx];
      const meta = metaByMidi.get(midi) || { name: pcToName(midi % 12), role: isDim ? "°7" : "tone" };
      const stroke = isDim ? "#fb7185" : (meta.role === "R" || meta.role === "1" ? "#f59e0b" : "#34d399");
      const badge = labelMode === "role" ? shortRoleBadge(meta.role) : shortNoteBadge(meta.name);
      parts.push(`
        <g class="gtr-note-dot" data-midi="${midi}" style="cursor:pointer">
          <title>${meta.name} · ${meta.role} (Open String)</title>
          <circle cx="${nutX - 22}" cy="${y}" r="10.5" fill="#14121c" stroke="${stroke}" stroke-width="2.4"/>
          <text x="${nutX - 22}" y="${y + 3.8}" text-anchor="middle" fill="${stroke}" font-size="9" font-weight="850">${badge}</text>
        </g>
      `);
    } else if (fret >= 1 && fret <= FRET_COUNT) {
      const midi = OPEN_STRING_MIDI[sLowIdx] + fret;
      const meta = metaByMidi.get(midi) || { name: pcToName(midi % 12), role: isDim ? "°7" : "tone" };
      const cx = nutX + (fret - 0.5) * fretSpacing;
      const isRoot = meta.role === "R" || meta.role === "1" || meta.role === "root";
      const fill = isDim ? "#fb7185" : (isRoot ? "#f59e0b" : "#34d399");
      const textFill = "#0c0b10";
      const badge = labelMode === "role" ? shortRoleBadge(meta.role) : shortNoteBadge(meta.name);
      parts.push(`
        <g class="gtr-note-dot" data-midi="${midi}" style="cursor:pointer">
          <title>${meta.name} · ${meta.role} (Fret ${fret})</title>
          <circle cx="${cx.toFixed(1)}" cy="${y}" r="11.5" fill="${fill}" stroke="#0c0b10" stroke-width="1.8"/>
          <text x="${cx.toFixed(1)}" y="${y + 3.8}" text-anchor="middle" fill="${textFill}" font-size="9.5" font-weight="900">${badge}</text>
        </g>
      `);
    }
  }

  parts.push(`</svg>`);
  return parts.join("");
}

export function createGuitarFretboard(options) {
  const {
    container,
    barry = {},
    ensureAudio = async () => {},
    noteOn = () => {},
    noteOff = () => {},
    onChordSelect = () => {},
  } = options;

  if (!container) {
    throw new Error("createGuitarFretboard requires a container element");
  }

  let chordSymbol = "Cmaj6";
  let dropType = "drop2";
  let stringSet = "4321";
  let labelMode = "note"; // "note" | "role"
  let currentData = null;
  let selectedIdx = 0;
  let walkTimer = null;
  let walking = false;
  let activeTimeouts = [];

  container.innerHTML = `
    <div style="display:flex; flex-direction:column; gap:12px;">
      <div class="row" style="justify-content:space-between;">
        <div>
          <strong style="font-size:1.02rem; color:var(--gold)">🎸 Alan Kingstone Barry Harris Guitar Fretboard Explorer</strong>
          <span class="pill sky" id="gtrSolverPill" style="margin-left:8px;">Ready</span>
        </div>
        <div class="row" style="gap:6px;">
          <button id="gtrWalkBtn" class="btn-primary">▶ Walk Full 8-Chord 6th-Dim Scale Up Neck</button>
          <button id="gtrStrumBtn" class="btn-gold">🔊 Strum Grip</button>
          <button id="gtrLabelModeBtn" title="Toggle between Note Names and Chord Roles/Degrees">🏷️ Labels: Notes</button>
        </div>
      </div>

      <div class="row">
        <label style="font-size:0.78rem; color:var(--muted)">Chord:
          <input id="gtrChordInput" type="text" value="Cmaj6" style="width:104px; background:var(--soft); color:var(--text); border:1px solid var(--border); border-radius:8px; padding:6px 9px; font-size:0.84rem; font-weight:750;" />
        </label>
        <div class="row" id="gtrPresetRow" style="gap:5px;">
          ${PRESET_CHORDS.map(c => `<button class="gtr-preset-btn" data-chord="${c}" style="padding:5px 10px; font-size:0.76rem;">${c}</button>`).join("")}
        </div>
        <label style="font-size:0.78rem; color:var(--muted); margin-left:auto;">Drop:
          <select id="gtrDropSel">
            <option value="drop2" selected>Drop-2</option>
            <option value="drop3">Drop-3</option>
            <option value="drop24">Drop-2+4</option>
          </select>
        </label>
        <label style="font-size:0.78rem; color:var(--muted)">String Set:
          <select id="gtrStringSetSel"></select>
        </label>
      </div>

      <div class="row" style="justify-content:space-between; font-size:0.78rem; color:var(--muted);">
        <span id="gtrScaleMeta">Scale: —</span>
        <div class="row" style="gap:10px; font-size:0.74rem;">
          <span><strong style="color:#f59e0b">● Gold</strong> = Root</span>
          <span><strong style="color:#34d399">● Mint</strong> = 6th / Chord Tone</span>
          <span><strong style="color:#fb7185">● Rose</strong> = Dim7 Passing Chord</span>
          <span><strong>○</strong> Open · <strong>×</strong> Muted</span>
        </div>
      </div>

      <div id="gtrSvgHost" style="background:var(--soft); border:1px solid var(--border); border-radius:12px; padding:10px; overflow-x:auto;"></div>

      <div id="gtrVoicingGrid" style="display:grid; grid-template-columns:repeat(auto-fill, minmax(136px, 1fr)); gap:7px;"></div>
    </div>
  `;

  const solverPill = container.querySelector("#gtrSolverPill");
  const walkBtn = container.querySelector("#gtrWalkBtn");
  const strumBtn = container.querySelector("#gtrStrumBtn");
  const labelModeBtn = container.querySelector("#gtrLabelModeBtn");
  const chordInput = container.querySelector("#gtrChordInput");
  const dropSel = container.querySelector("#gtrDropSel");
  const stringSetSel = container.querySelector("#gtrStringSetSel");
  const scaleMeta = container.querySelector("#gtrScaleMeta");
  const svgHost = container.querySelector("#gtrSvgHost");
  const voicingGrid = container.querySelector("#gtrVoicingGrid");

  function syncStringSetOptions() {
    const sets = DROP_STRING_SETS[dropType] || DROP_STRING_SETS.drop2;
    stringSetSel.innerHTML = sets
      .map(s => `<option value="${s.value}">${s.label}</option>`)
      .join("");
    if (!sets.some(s => s.value === stringSet)) {
      stringSet = sets[0].value;
    }
    stringSetSel.value = stringSet;
  }

  function clearScheduledStrums() {
    for (const t of activeTimeouts) clearTimeout(t);
    activeTimeouts = [];
  }

  async function strumMidiList(midis, holdMs = 720) {
    if (!Array.isArray(midis) || midis.length === 0) return;
    await ensureAudio();
    const sorted = [...midis].sort((a, b) => a - b);
    sorted.forEach((m, idx) => {
      const tOn = setTimeout(() => noteOn(m, 92), idx * 28);
      const tOff = setTimeout(() => noteOff(m), idx * 28 + holdMs);
      activeTimeouts.push(tOn, tOff);
    });
  }

  function queryVoicings() {
    let data = null;
    let usingWasm = false;
    if (barry && typeof barry.guitarBarryVoicings === "function") {
      try {
        const raw = barry.guitarBarryVoicings(chordSymbol, dropType, stringSet);
        data = typeof raw === "string" ? JSON.parse(raw) : raw;
        usingWasm = Boolean(data && Array.isArray(data.voicings) && data.voicings.length > 0);
      } catch {
        data = null;
      }
    }
    if (!data || !Array.isArray(data.voicings) || data.voicings.length === 0) {
      data = computeFallbackGuitarVoicings(chordSymbol, dropType, stringSet);
      usingWasm = false;
    }
    currentData = data;
    if (selectedIdx >= data.voicings.length) selectedIdx = 0;

    solverPill.textContent = usingWasm ? "✓ Rust/WASM Kingstone Solver" : "JS Kingstone Preview";
    solverPill.className = usingWasm ? "pill mint" : "pill gold";
    render();
  }

  function render() {
    if (!currentData) return;
    const voicings = currentData.voicings || [];
    const active = voicings[selectedIdx] || voicings[0] || null;

    scaleMeta.innerHTML = active
      ? `<strong>${currentData.scale_name || currentData.chord}</strong> · ${String(currentData.drop_type || dropType).toUpperCase()} (${currentData.string_set || stringSet}) · Active: <span style="color:${active.is_diminished ? "var(--rose)" : "var(--mint)"}">${active.label}</span> · Frets ${active.min_fret}–${active.max_fret} (span ${active.span}, playability ${Math.round(active.playability_score)}/100)`
      : `No playable voicings found for ${chordSymbol}`;

    svgHost.innerHTML = renderGuitarNeckSvg(active, labelMode);
    svgHost.querySelectorAll(".gtr-note-dot").forEach(el => {
      el.addEventListener("click", async (ev) => {
        ev.stopPropagation();
        const m = Number(el.dataset.midi);
        if (!Number.isFinite(m)) return;
        await ensureAudio();
        noteOn(m, 98);
        const t = setTimeout(() => noteOff(m), 520);
        activeTimeouts.push(t);
      });
    });

    voicingGrid.innerHTML = voicings
      .map((v, idx) => {
        const isSel = idx === selectedIdx;
        const accent = v.is_diminished ? "var(--rose)" : "var(--mint)";
        const bg = isSel
          ? (v.is_diminished ? "rgba(251,113,133,0.18)" : "rgba(52,211,153,0.18)")
          : "var(--soft)";
        const border = isSel ? accent : "var(--border)";
        const notesStr = (v.note_names || []).join(" ");
        return `
          <button class="gtr-voicing-card" data-idx="${idx}" style="text-align:left; padding:8px 9px; border-radius:9px; background:${bg}; border:1.5px solid ${border}; display:flex; flex-direction:column; gap:3px;">
            <div style="display:flex; justify-content:space-between; align-items:center; width:100%;">
              <span style="font-size:0.73rem; font-weight:800; color:${accent};">#${idx + 1} ${v.is_diminished ? "Dim7" : "6th/7th"}</span>
              <span style="font-size:0.68rem; color:var(--muted);">f${v.min_fret}–${v.max_fret}</span>
            </div>
            <div style="font-size:0.76rem; color:var(--text); font-weight:700;">${notesStr}</div>
            <div style="font-size:0.68rem; color:var(--muted);">Span ${v.span} · Score ${Math.round(v.playability_score)}</div>
          </button>
        `;
      })
      .join("");

    voicingGrid.querySelectorAll(".gtr-voicing-card").forEach(btn => {
      btn.addEventListener("click", () => {
        stopWalk();
        selectedIdx = Number(btn.dataset.idx);
        render();
        const v = currentData.voicings[selectedIdx];
        if (v) {
          strumMidiList(v.midi_notes, 760);
          onChordSelect(currentData.chord, currentData.scale_name, v);
        }
      });
    });

    container.querySelectorAll(".gtr-preset-btn").forEach(btn => {
      const match = btn.dataset.chord.toLowerCase() === chordSymbol.toLowerCase();
      btn.style.borderColor = match ? "var(--gold)" : "var(--border)";
      btn.style.color = match ? "#fde68a" : "var(--text)";
    });
  }

  function stopWalk() {
    walking = false;
    if (walkTimer) {
      clearInterval(walkTimer);
      walkTimer = null;
    }
    clearScheduledStrums();
    walkBtn.textContent = "▶ Walk Full 8-Chord 6th-Dim Scale Up Neck";
    walkBtn.classList.remove("playing");
  }

  async function startWalk() {
    if (!currentData || !currentData.voicings || currentData.voicings.length === 0) return;
    await ensureAudio();
    stopWalk();
    walking = true;
    walkBtn.textContent = "■ Stop Neck Walk";
    walkBtn.classList.add("playing");

    // Walk up 0..7, then peak pause, then gracefully resolve
    let step = 0;
    const total = currentData.voicings.length;
    const playStep = () => {
      if (!walking) return;
      selectedIdx = step % total;
      render();
      const v = currentData.voicings[selectedIdx];
      if (v) {
        strumMidiList(v.midi_notes, 640);
        onChordSelect(currentData.chord, currentData.scale_name, v);
      }
      step += 1;
      if (step >= total) {
        setTimeout(() => {
          if (walking) stopWalk();
        }, 760);
        clearInterval(walkTimer);
        walkTimer = null;
      }
    };
    playStep();
    walkTimer = setInterval(playStep, 760);
  }

  // Event wiring
  walkBtn.addEventListener("click", () => (walking ? stopWalk() : startWalk()));
  strumBtn.addEventListener("click", () => {
    const v = currentData && currentData.voicings && currentData.voicings[selectedIdx];
    if (v) strumMidiList(v.midi_notes, 820);
  });
  labelModeBtn.addEventListener("click", () => {
    labelMode = labelMode === "note" ? "role" : "note";
    labelModeBtn.textContent = labelMode === "note" ? "🏷️ Labels: Notes" : "🏷️ Labels: Roles";
    render();
  });
  chordInput.addEventListener("change", () => {
    stopWalk();
    chordSymbol = chordInput.value.trim() || "Cmaj6";
    selectedIdx = 0;
    queryVoicings();
  });
  chordInput.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter") {
      ev.preventDefault();
      stopWalk();
      chordSymbol = chordInput.value.trim() || "Cmaj6";
      selectedIdx = 0;
      queryVoicings();
    }
  });
  container.querySelectorAll(".gtr-preset-btn").forEach(btn => {
    btn.addEventListener("click", () => {
      stopWalk();
      chordSymbol = btn.dataset.chord;
      chordInput.value = chordSymbol;
      selectedIdx = 0;
      queryVoicings();
      const v = currentData && currentData.voicings && currentData.voicings[0];
      if (v) strumMidiList(v.midi_notes, 700);
    });
  });
  dropSel.addEventListener("change", () => {
    stopWalk();
    dropType = dropSel.value;
    syncStringSetOptions();
    selectedIdx = 0;
    queryVoicings();
  });
  stringSetSel.addEventListener("change", () => {
    stopWalk();
    stringSet = stringSetSel.value;
    selectedIdx = 0;
    queryVoicings();
  });

  syncStringSetOptions();
  queryVoicings();

  return {
    refresh: queryVoicings,
    setChord(sym) {
      stopWalk();
      chordSymbol = String(sym || "Cmaj6").trim();
      chordInput.value = chordSymbol;
      selectedIdx = 0;
      queryVoicings();
    },
    stopWalk,
    dispose: stopWalk,
  };
}
