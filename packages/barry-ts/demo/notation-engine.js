/**
 * ADR-012 Hybrid Notation & Full-Score MusicXML / Verovio Engraving Engine for `barry`.
 *
 * - Zero-network inline Grand Staff SVG engraver (treble + bass staves, proper diatonic staff
 *   positions, sharps/flats, ledger lines, barlines, chord symbols & color-coded Barry voices).
 * - On-demand Full-Score Engraving Modal ("🎼 Engrave Full Score") with instant MusicXML 4.0
 *   download (`↓ MusicXML 4.0`) + opt-in lazy Verovio WASM (CDN) renderer (NEVER auto-fetched
 *   on page load so offline/private deployments stay 100% zero-error!).
 */

const LETTER_STEP = { C: 0, D: 1, E: 2, F: 3, G: 4, A: 5, B: 6 };

/** Parse a spelled pitch like `"Bb4"`, `"F#3"`, `"C5"` into `{ step, acc, octave, midi }`. */
export function parseSpelledPitch(raw) {
  if (!raw || typeof raw !== "string") return null;
  const s = raw.trim().replace(/♯/g, "#").replace(/♭/g, "b");
  const m = /^([A-Ga-g])(#{1,2}|b{1,2})?(-?\d)$/.exec(s);
  if (!m) return null;
  const letter = m[1].toUpperCase();
  const accRaw = m[2] || "";
  const octave = parseInt(m[3], 10);
  const step = octave * 7 + LETTER_STEP[letter];
  const basePc = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 }[letter];
  const accSemi = accRaw === "#" ? 1 : accRaw === "##" ? 2 : accRaw === "b" ? -1 : accRaw === "bb" ? -2 : 0;
  const midi = (octave + 1) * 12 + basePc + accSemi;
  const accGlyph = accRaw === "#" ? "♯" : accRaw === "b" ? "♭" : accRaw === "##" ? "𝄪" : accRaw === "bb" ? "𝄫" : "";
  return { step, acc: accGlyph, octave, midi, label: raw };
}

function escapeXml(str) {
  return String(str ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

/**
 * Render a crisp multi-system Grand Staff SVG (4 bars per system) directly from bar descriptors:
 * each bar has `{ barNumber, chordSymbol, scaleName, bassPitches, compPitches, leadPitches, counterPitches }`.
 */
export function buildFullScoreSvg(bars, title = "Barry Harris Full Score") {
  const safeBars = Array.isArray(bars) && bars.length > 0 ? bars : [
    { barNumber: 1, chordSymbol: "Cmaj7", scaleName: "C Major 6th-Dim", bassPitches: ["C3"], compPitches: ["E3", "G3", "A3", "C4"], leadPitches: ["E5"], counterPitches: [] },
  ];
  const barsPerSystem = 4;
  const systems = [];
  for (let i = 0; i < safeBars.length; i += barsPerSystem) {
    systems.push(safeBars.slice(i, i + barsPerSystem));
  }

  const width = 940;
  const leftMargin = 62;
  const rightMargin = 20;
  const sysHeight = 168;
  const headerH = 38;
  const totalHeight = headerH + systems.length * sysHeight + 18;
  const lineGap = 8; // 8px between staff lines (4px per diatonic step)
  const stepPx = lineGap / 2;

  const parts = [];
  parts.push(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${totalHeight}" width="100%" style="background:#0b0e16; border-radius:10px; border:1px solid #262e42; display:block;">`);
  parts.push(`<text x="${width / 2}" y="24" text-anchor="middle" fill="#f3f5fa" font-size="14" font-weight="700" font-family="system-ui, -apple-system, sans-serif">${escapeXml(title)}</text>`);

  // Treble bottom line E4 = step 4*7 + 2 = 30; Bass bottom line G2 = step 2*7 + 4 = 18
  const TREBLE_E4_STEP = 30;
  const BASS_G2_STEP = 18;

  systems.forEach((sysBars, sysIdx) => {
    const y0 = headerH + sysIdx * sysHeight;
    const trebleBottomY = y0 + 64; // lines at y0+32, 40, 48, 56, 64
    const bassBottomY = y0 + 132;  // lines at y0+100, 108, 116, 124, 132
    const trebleTopY = trebleBottomY - 4 * lineGap;
    const bassTopY = bassBottomY - 4 * lineGap;
    const usableW = width - leftMargin - rightMargin;
    const barW = usableW / barsPerSystem;

    // System left brace line
    parts.push(`<line x1="${leftMargin}" y1="${trebleTopY}" x2="${leftMargin}" y2="${bassBottomY}" stroke="#94a3b8" stroke-width="2.2"/>`);
    parts.push(`<line x1="${width - rightMargin}" y1="${trebleTopY}" x2="${width - rightMargin}" y2="${bassBottomY}" stroke="#64748b" stroke-width="1.4"/>`);

    // 5 Treble + 5 Bass staff lines
    for (let li = 0; li < 5; li++) {
      const ty = trebleTopY + li * lineGap;
      const by = bassTopY + li * lineGap;
      parts.push(`<line x1="${leftMargin}" y1="${ty}" x2="${width - rightMargin}" y2="${ty}" stroke="#334155" stroke-width="1"/>`);
      parts.push(`<line x1="${leftMargin}" y1="${by}" x2="${width - rightMargin}" y2="${by}" stroke="#334155" stroke-width="1"/>`);
    }

    // Clef glyphs & bar number
    parts.push(`<text x="${leftMargin - 34}" y="${trebleBottomY - 2}" fill="#e2e8f0" font-size="30" font-family="Georgia, serif">𝄞</text>`);
    parts.push(`<text x="${leftMargin - 32}" y="${bassBottomY - 4}" fill="#cbd5e1" font-size="26" font-family="Georgia, serif">𝄢</text>`);
    parts.push(`<text x="${leftMargin - 46}" y="${trebleTopY + 4}" fill="#64748b" font-size="10" font-family="ui-monospace, monospace">${sysBars[0].barNumber ?? (sysIdx * barsPerSystem + 1)}</text>`);

    const drawNote = (pStr, x, color, r = 4.2) => {
      const p = parseSpelledPitch(pStr);
      if (!p) return;
      const useTreble = p.midi >= 60;
      const baseStep = useTreble ? TREBLE_E4_STEP : BASS_G2_STEP;
      const bottomY = useTreble ? trebleBottomY : bassBottomY;
      const topY = useTreble ? trebleTopY : bassTopY;
      const ny = bottomY - (p.step - baseStep) * stepPx;

      // Ledger lines above or below staff
      if (ny > bottomY + 1) {
        for (let ly = bottomY + lineGap; ly <= ny + 1; ly += lineGap) {
          parts.push(`<line x1="${x - 8}" y1="${ly}" x2="${x + 8}" y2="${ly}" stroke="#64748b" stroke-width="1"/>`);
        }
      } else if (ny < topY - 1) {
        for (let ly = topY - lineGap; ly >= ny - 1; ly -= lineGap) {
          parts.push(`<line x1="${x - 8}" y1="${ly}" x2="${x + 8}" y2="${ly}" stroke="#64748b" stroke-width="1"/>`);
        }
      }

      if (p.acc) {
        parts.push(`<text x="${x - 11}" y="${ny + 3.5}" fill="${color}" font-size="11" font-weight="700" font-family="Georgia, serif">${p.acc}</text>`);
      }
      parts.push(`<ellipse cx="${x}" cy="${ny}" rx="${r + 1.1}" ry="${r - 0.3}" transform="rotate(-18 ${x} ${ny})" fill="${color}" stroke="#090b10" stroke-width="0.6"/>`);
    };

    sysBars.forEach((b, bi) => {
      const bx = leftMargin + bi * barW;
      if (bi > 0) {
        parts.push(`<line x1="${bx}" y1="${trebleTopY}" x2="${bx}" y2="${bassBottomY}" stroke="#475569" stroke-width="1.2"/>`);
      }
      // Chord symbol & subtle Barry 6th-dim hint
      parts.push(`<text x="${bx + 10}" y="${y0 + 16}" fill="#f59e0b" font-size="12.5" font-weight="750" font-family="system-ui, sans-serif">${escapeXml(b.chordSymbol || "")}</text>`);
      if (b.scaleName) {
        parts.push(`<text x="${bx + 10}" y="${y0 + 27}" fill="#64748b" font-size="8.5" font-family="system-ui, sans-serif">${escapeXml(String(b.scaleName).slice(0, 26))}</text>`);
      }

      // Bass notes (Sky)
      const bass = (b.bassPitches || []).slice(0, 4);
      bass.forEach((p, idx) => drawNote(p, bx + 26 + idx * ((barW - 40) / Math.max(1, bass.length)), "#38bdf8", 4.0));

      // Comping voicing stack (Gold)
      const comp = (b.compPitches || []).slice(0, 4);
      comp.forEach((p) => drawNote(p, bx + 42, "#f59e0b", 3.9));

      // Counter / Harmony horns (Mint)
      const counter = (b.counterPitches || []).slice(0, 4);
      counter.forEach((p, idx) => drawNote(p, bx + 78 + idx * 24, "#34d399", 3.8));

      // Lead melody / soloist notes (Rose)
      const lead = (b.leadPitches || []).slice(0, 6);
      lead.forEach((p, idx) => drawNote(p, bx + 64 + idx * ((barW - 76) / Math.max(1, lead.length)), "#f43f5e", 4.1));
    });
  });

  parts.push("</svg>");
  return parts.join("");
}

/** Render an inline Grand Staff SVG directly into a container element. */
export function renderInlineGrandStaff(containerEl, { title, bars }) {
  if (!containerEl) return;
  containerEl.innerHTML = buildFullScoreSvg(bars, title);
}

let verovioToolkitPromise = null;

async function loadVerovioOptIn() {
  if (!verovioToolkitPromise) {
    verovioToolkitPromise = (async () => {
      const mod = await import("https://www.verovio.org/javascript/latest/verovio-toolkit-wasm.js");
      const createVerovioModule = mod.default || mod.createVerovioModule;
      const VerovioToolkit = mod.VerovioToolkit || (mod.default && mod.default.VerovioToolkit);
      if (typeof createVerovioModule === "function") {
        const wasmMod = await createVerovioModule();
        return new VerovioToolkit(wasmMod);
      }
      throw new Error("Verovio WASM module format unavailable");
    })().catch((err) => {
      verovioToolkitPromise = null;
      throw err;
    });
  }
  return verovioToolkitPromise;
}

function downloadMusicXml(xmlText, filenameBase) {
  const slug = String(filenameBase || "barry-score")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "") || "barry-score";
  const blob = new Blob([xmlText], { type: "application/vnd.recordare.musicxml+xml;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `${slug}.musicxml`;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

/**
 * Open the ADR-012 Full-Score Engraving Modal with:
 * - Zero-network engraved Grand Staff SVG (Bass / Comp / Counter / Lead)
 * - Instant MusicXML 4.0 download (`↓ Download MusicXML 4.0`)
 * - Opt-in lazy `⚡ Render via Verovio WASM (CDN)` button (never auto-fetched!)
 */
export function openFullScoreModal({ title, subtitle, bars, musicXml }) {
  let modal = document.getElementById("barryFullScoreModal");
  if (!modal) {
    modal = document.createElement("div");
    modal.id = "barryFullScoreModal";
    modal.style.cssText = [
      "position:fixed", "inset:0", "z-index:9999", "background:rgba(5,7,12,0.82)",
      "backdrop-filter:blur(6px)", "display:flex", "align-items:center", "justify-content:center", "padding:18px",
    ].join(";");
    document.body.appendChild(modal);
  }

  const xmlLenKb = ((musicXml || "").length / 1024).toFixed(1);
  modal.innerHTML = `
    <div style="width:min(1040px, 100%); max-height:90vh; overflow:auto; background:#121723; border:1px solid #2b354b; border-radius:16px; padding:18px; display:flex; flex-direction:column; gap:12px; color:#f3f5fa; box-shadow:0 24px 64px rgba(0,0,0,0.6);">
      <div style="display:flex; justify-content:space-between; align-items:center; gap:10px; flex-wrap:wrap;">
        <div>
          <h2 style="margin:0; font-size:1.08rem; color:#f59e0b;">🎼 Full Score Engraving · ${escapeXml(title || "Barry Score")}</h2>
          <div style="font-size:0.78rem; color:#94a3b8; margin-top:2px;">${escapeXml(subtitle || "Hybrid ADR-012 Notation: Zero-Network Grand Staff SVG + MusicXML 4.0 + Opt-In Verovio WASM")}</div>
        </div>
        <div style="display:flex; gap:8px; flex-wrap:wrap; align-items:center;">
          <button id="barryScoreDlXmlBtn" style="padding:7px 12px; border-radius:9px; border:1px solid rgba(52,211,153,0.45); background:rgba(52,211,153,0.14); color:#a7f3d0; font-weight:700; cursor:pointer; font-size:0.8rem;">↓ Download MusicXML 4.0 (${xmlLenKb} KB)</button>
          <button id="barryScoreVerovioBtn" style="padding:7px 12px; border-radius:9px; border:1px solid rgba(56,189,248,0.45); background:rgba(56,189,248,0.14); color:#bae6fd; font-weight:700; cursor:pointer; font-size:0.8rem;">⚡ Render via Verovio WASM (CDN)</button>
          <button id="barryScoreCloseBtn" style="padding:7px 11px; border-radius:9px; border:1px solid #334155; background:#1c2333; color:#e2e8f0; font-weight:700; cursor:pointer; font-size:0.8rem;">✕ Close</button>
        </div>
      </div>
      <div style="display:flex; gap:14px; flex-wrap:wrap; font-size:0.74rem; color:#94a3b8; align-items:center;">
        <span><strong style="color:#f43f5e">● Lead / Melody</strong></span>
        <span><strong style="color:#34d399">● Counter / Harmony Horns</strong></span>
        <span><strong style="color:#f59e0b">● Barry 6th-Dim Comping</strong></span>
        <span><strong style="color:#38bdf8">● Walking Bass</strong></span>
        <span id="barryScoreEngineStatus" style="margin-left:auto; color:#34d399; font-weight:650;">Engine: Inline Zero-Network Grand Staff SVG</span>
      </div>
      <div id="barryScoreCanvasWrap">${buildFullScoreSvg(bars, title)}</div>
      <details style="font-size:0.74rem; color:#94a3b8;">
        <summary style="cursor:pointer; color:#cbd5e1; font-weight:650;">Inspect MusicXML 4.0 Preview (${escapeXml(String((musicXml || "").length))} chars)</summary>
        <pre style="max-height:200px; overflow:auto; background:#090b10; padding:10px; border-radius:8px; border:1px solid #262e42; color:#93c5fd; font-size:0.71rem; margin-top:6px;">${escapeXml((musicXml || "").slice(0, 3500))}${(musicXml || "").length > 3500 ? "\n… (truncated preview — download full .musicxml above)" : ""}</pre>
      </details>
    </div>
  `;
  modal.style.display = "flex";

  modal.querySelector("#barryScoreCloseBtn").onclick = () => { modal.style.display = "none"; };
  modal.onclick = (ev) => { if (ev.target === modal) modal.style.display = "none"; };
  modal.querySelector("#barryScoreDlXmlBtn").onclick = () => downloadMusicXml(musicXml || "", title);

  const verovioBtn = modal.querySelector("#barryScoreVerovioBtn");
  const statusEl = modal.querySelector("#barryScoreEngineStatus");
  const canvasWrap = modal.querySelector("#barryScoreCanvasWrap");
  verovioBtn.onclick = async () => {
    verovioBtn.disabled = true;
    statusEl.textContent = "Loading Verovio WASM from CDN…";
    statusEl.style.color = "#38bdf8";
    try {
      const tk = await loadVerovioOptIn();
      tk.setOptions({ scale: 38, adjustPageHeight: true, pageWidth: 1900, footer: "none", header: "none" });
      tk.loadData(musicXml || "");
      const pageCount = Math.min(4, Math.max(1, tk.getPageCount()));
      let html = "";
      for (let p = 1; p <= pageCount; p++) {
        html += `<div style="background:#ffffff; border-radius:8px; padding:8px; margin-bottom:10px;">${tk.renderToSVG(p)}</div>`;
      }
      canvasWrap.innerHTML = html;
      statusEl.textContent = `✓ Rendered via Verovio WASM (${pageCount} page${pageCount > 1 ? "s" : ""})`;
      statusEl.style.color = "#34d399";
    } catch (err) {
      statusEl.textContent = `Verovio CDN unavailable (${String(err).slice(0, 60)}) — keeping zero-network inline SVG!`;
      statusEl.style.color = "#f59e0b";
    } finally {
      verovioBtn.disabled = false;
    }
  };
}
