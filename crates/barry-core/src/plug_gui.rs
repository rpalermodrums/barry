//! Native DAW Plugin GUI Snapshot, Software RGBA Framebuffer & Vector SVG Renderer (Wave 4D).
//!
//! Shared pure-Rust zero-dependency renderer used by both `barry-plug` (native CLAP/VST3
//! `nih_plug::editor::Editor` 60 FPS framebuffer) and `barry-wasm` (`renderBarryPlugGuiSvg`
//! live interactive preview in `dual-lens.html`).

use std::fmt::Write as _;

use amadeus_core::{PCSet, Pitch, SpelledPitchClass, SpellingPreference};
use serde::{Deserialize, Serialize};

use crate::borrowing::all_borrows;
use crate::ensemble::harmonize_five_horn_supersax;
use crate::genesis::{DiminishedHypercube, DiminishedParent};
use crate::sixth_dim::{SixthDimKind, SixthDimScale, SpreadKind};

/// Immutable snapshot read by the 60 FPS DAW editor or web preview renderer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarryGuiSnapshot {
    /// Tonic pitch class `0..=11` (`C = 0`).
    pub root_pc: u8,
    /// Scale family index `0..=5` (`SixthDimKind::all()`).
    pub scale_idx: u8,
    /// Harmonizer mode index `0..=4` (`Drop2SixthDim`, `OneNoteBorrow`, `TwoNoteBorrow`, `FiveHornSupersax`, `HalfStepSnap`).
    pub mode_idx: u8,
    /// Passing Diminished Parent index `0..=2` (`D0`, `D1`, `D2`).
    pub parent_idx: u8,
    /// Active incoming MIDI notes (`0..=127`).
    pub incoming_midi: Vec<u8>,
    /// Active harmonized output MIDI notes (`0..=127`).
    pub output_midi: Vec<u8>,
    /// Human-readable tonic + 6th-Diminished scale name.
    pub scale_name: String,
    /// Human-readable Barry mode label.
    pub mode_label: String,
    /// Active Diminished Parent label (`"D0 (C°7)"`, `"D1 (Db°7)"`, `"D2 (D°7)"`).
    pub parent_label: String,
    /// Active 4-bit vertex index `0..=15` on the `Q4` Diminished Hypercube.
    pub active_q4_bits: u8,
    /// Eight pitch classes (`0..=11`) of the active Barry 6th-Dim scale.
    pub scale_pcs: [u8; 8],
    /// Eight spelled note names of the active Barry 6th-Dim scale.
    pub scale_names: [String; 8],
}

fn pc_label(pc: u8) -> &'static str {
    const NAMES: [&str; 12] = [
        "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
    ];
    NAMES[(pc % 12) as usize]
}

fn kind_from_idx(idx: u8) -> SixthDimKind {
    match idx % 6 {
        0 => SixthDimKind::Major6Dim,
        1 => SixthDimKind::Minor6Dim,
        2 => SixthDimKind::MelodicMinor6Dim,
        3 => SixthDimKind::HarmonicMinor6Dim,
        4 => SixthDimKind::Dom7Dim,
        _ => SixthDimKind::Dom7b5Dim,
    }
}

/// Human-readable mode label for `barry-plug` mode index `0..=4`.
pub const fn barry_plug_mode_label(mode_idx: u8) -> &'static str {
    match mode_idx % 5 {
        0 => "Drop-2 6th-Dim Harmonizer",
        1 => "1-Note Borrow",
        2 => "2-Note Borrow",
        3 => "5-Horn Supersax Block",
        _ => "Half-Step Scale Snap",
    }
}

/// Build a complete [`BarryGuiSnapshot`] from raw plugin parameters and active incoming MIDI notes.
pub fn barry_plug_gui_snapshot(
    root_pc: u8,
    scale_idx: u8,
    mode_idx: u8,
    incoming_midi: &[u8],
    explicit_output_midi: Option<&[u8]>,
) -> BarryGuiSnapshot {
    let root = root_pc % 12;
    let spc = SpelledPitchClass::from_chroma(root, SpellingPreference::Flat);
    let kind = kind_from_idx(scale_idx);
    let scale = SixthDimScale::new(spc, kind);
    let passing_dim = scale.passing_dim_parent();
    let parent_idx = passing_dim.index();

    let mut scale_pcs = [0u8; 8];
    let mut scale_names: [String; 8] = std::array::from_fn(|_| String::new());
    for deg in 0..8 {
        let p = scale.pitch_at_step(deg as i32, 4);
        scale_pcs[deg] = p.chroma();
        scale_names[deg] = p.spc().to_string();
    }

    let mut clean_in: Vec<u8> = incoming_midi
        .iter()
        .copied()
        .filter(|&m| m <= 127)
        .collect();
    clean_in.sort_unstable();
    clean_in.dedup();

    let output_midi: Vec<u8> = if let Some(out) = explicit_output_midi {
        let mut v: Vec<u8> = out.iter().copied().filter(|&m| m <= 127).collect();
        v.sort_unstable();
        v.dedup();
        v
    } else if clean_in.is_empty() {
        // Show the tonic Drop-2 voicing preview when idle so the plugin GUI is immediately informative!
        scale
            .chord_at(0, SpreadKind::Drop2, 4)
            .pitches()
            .iter()
            .filter_map(|p| p.midi())
            .collect()
    } else {
        let mut out = Vec::new();
        for &m in &clean_in {
            let p = Pitch::from_midi(m, SpellingPreference::Flat)
                .unwrap_or_else(|_| Pitch::from_coords(0, 4));
            match mode_idx % 5 {
                3 => {
                    out.push(m);
                    for hp in harmonize_five_horn_supersax(p, &scale.tonic_chord()) {
                        if let Some(hm) = hp.midi() {
                            out.push(hm);
                        }
                    }
                }
                1 | 2 => {
                    let count = if mode_idx % 5 == 1 { 1 } else { 2 };
                    let base_v = scale.chord_at(0, SpreadKind::Drop2, 4);
                    let borrows = all_borrows(&base_v, &scale, count);
                    if let Some(bv) = borrows.first() {
                        for bp in bv.voicing.pitches() {
                            if let Some(bm) = bp.midi() {
                                out.push(bm);
                            }
                        }
                    } else {
                        out.push(m);
                    }
                }
                4 => {
                    // Half-step snap to nearest scale pitch
                    let pc = m % 12;
                    if scale_pcs.contains(&pc) {
                        out.push(m);
                    } else {
                        out.push(m.saturating_add(1).min(127));
                    }
                }
                _ => {
                    let step = scale.step_of_pitch(p, 4).unwrap_or(0);
                    let v = scale.chord_at(step, SpreadKind::Drop2, 4);
                    let top = v.pitches().last().and_then(|tp| tp.midi()).unwrap_or(m);
                    let oct_shift = (((i32::from(m) - i32::from(top)) as f64) / 12.0).round() as i32 * 12;
                    for vp in v.pitches() {
                        if let Some(vm) = vp.midi() {
                            let shifted = (i32::from(vm) + oct_shift).clamp(24, 108) as u8;
                            out.push(shifted);
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    };

    // Locate active Q4 vertex from output pitch classes
    let out_pcset = PCSet::from_pcs(output_midi.iter().map(|&m| m % 12));
    let cube = DiminishedHypercube::new(passing_dim);
    let active_q4_bits = cube.vertex_of(out_pcset).unwrap_or_else(|| {
        let mut best_b = 0u8;
        let mut best_score = -1i32;
        for b in 0..16u8 {
            let overlap = (cube.vertex_pcset(b) & out_pcset).len() as i32;
            if overlap > best_score {
                best_score = overlap;
                best_b = b;
            }
        }
        best_b
    });

    let parent_label = match passing_dim {
        DiminishedParent::D0 => "D0 (C°7: C Eb Gb A)".to_string(),
        DiminishedParent::D1 => "D1 (Db°7: Db E G Bb)".to_string(),
        DiminishedParent::D2 => "D2 (D°7: D F Ab B)".to_string(),
    };

    BarryGuiSnapshot {
        root_pc: root,
        scale_idx: scale_idx % 6,
        mode_idx: mode_idx % 5,
        parent_idx,
        incoming_midi: clean_in,
        output_midi,
        scale_name: format!("{} {}", pc_label(root), kind.name()),
        mode_label: barry_plug_mode_label(mode_idx).to_string(),
        parent_label,
        active_q4_bits,
        scale_pcs,
        scale_names,
    }
}

/// Deterministic 4D→3D→2D stereographic projection of a `Q4` hypercube vertex (`bits in 0..16`)
/// into normalized coordinates `[-1.0, +1.0]^2`.
fn project_q4_vertex(bits: u8) -> (f64, f64) {
    let x4 = if (bits & 1) != 0 { 1.0 } else { -1.0 };
    let y4 = if (bits & 2) != 0 { 1.0 } else { -1.0 };
    let z4 = if (bits & 4) != 0 { 1.0 } else { -1.0 };
    let w4 = if (bits & 8) != 0 { 1.0 } else { -1.0 };

    // Rotate gently in XW and YZ planes for crisp isometric 4D tesseract separation
    let a = 0.58_f64;
    let b = 0.42_f64;
    let xr = x4 * a.cos() - w4 * a.sin();
    let wr = x4 * a.sin() + w4 * a.cos();
    let yr = y4 * b.cos() - z4 * b.sin();
    let zr = y4 * b.sin() + z4 * b.cos();

    let persp4 = 2.6 / (3.4 - wr);
    let x3 = xr * persp4;
    let y3 = yr * persp4;
    let z3 = zr * persp4;

    let persp3 = 2.2 / (3.6 - z3);
    ((x3 * persp3).clamp(-1.0, 1.0), (y3 * persp3).clamp(-1.0, 1.0))
}

struct Canvas<'a> {
    buf: &'a mut [u32],
    w: usize,
    h: usize,
}

impl Canvas<'_> {
    fn fill_rect(&mut self, x0: usize, y0: usize, rw: usize, rh: usize, color: u32) {
        let x1 = (x0 + rw).min(self.w);
        let y1 = (y0 + rh).min(self.h);
        for y in y0..y1 {
            let row = y * self.w;
            for x in x0..x1 {
                self.buf[row + x] = color;
            }
        }
    }

    fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: u32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            if x0 >= 0 && y0 >= 0 && (x0 as usize) < self.w && (y0 as usize) < self.h {
                self.buf[(y0 as usize) * self.w + (x0 as usize)] = color;
            }
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, color: u32) {
        let r2 = r * r;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r2 {
                    let x = cx + dx;
                    let y = cy + dy;
                    if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
                        self.buf[(y as usize) * self.w + (x as usize)] = color;
                    }
                }
            }
        }
    }
}

/// Software-render a `width × height` `0xAABBGGRR` / `0xAARRGGBB` RGBA framebuffer of the
/// `barry-plug` DAW GUI (60 FPS zero-external-dep renderer for native `Editor` embedding).
pub fn render_barry_plug_gui_rgba(
    snap: &BarryGuiSnapshot,
    width: usize,
    height: usize,
) -> Vec<u32> {
    let w = width.clamp(160, 1920);
    let h = height.clamp(100, 1200);
    let mut buf = vec![0xFF0B_1020_u32; w * h];
    let mut cv = Canvas {
        buf: &mut buf,
        w,
        h,
    };

    // Header bar
    let hdr_h = (h / 7).max(24);
    cv.fill_rect(0, 0, w, hdr_h, 0xFF14_1C33);
    // Gold accent hairline
    cv.fill_rect(0, hdr_h, w, 2, 0xFFF5_9E0B);

    // Left panel: Q4 Diminished Hypercube projection
    let pad = 12usize;
    let left_w = (w * 42) / 100;
    let panel_y = hdr_h + pad;
    let panel_h = h.saturating_sub(hdr_h + pad * 2);
    cv.fill_rect(pad, panel_y, left_w.saturating_sub(pad), panel_h, 0xFF11_182D);

    let cx = (pad + left_w / 2) as f64;
    let cy = (panel_y + panel_h / 2) as f64;
    let rad = (left_w.min(panel_h) as f64) * 0.36;

    let mut pts = [(0i32, 0i32); 16];
    for (b, slot) in pts.iter_mut().enumerate() {
        let (px, py) = project_q4_vertex(b as u8);
        *slot = ((cx + px * rad).round() as i32, (cy + py * rad).round() as i32);
    }

    // 32 Q4 edges
    for u in 0..16u8 {
        for bit in 0..4u8 {
            let v = u ^ (1 << bit);
            if u < v {
                let (x0, y0) = pts[u as usize];
                let (x1, y1) = pts[v as usize];
                let is_adj = u == snap.active_q4_bits || v == snap.active_q4_bits;
                let col = if is_adj { 0xFFF5_9E0B } else { 0xFF2B_3B5E };
                cv.draw_line(x0, y0, x1, y1, col);
            }
        }
    }

    // 16 Q4 vertices
    for (b, &(vx, vy)) in pts.iter().enumerate() {
        let active = b as u8 == snap.active_q4_bits;
        let col = if active {
            0xFFF5_9E0B // Gold active vertex
        } else {
            match b.count_ones() {
                0 | 4 => 0xFFA7_8BFA, // Dim mother poles
                1 | 3 => 0xFF38_BDF8, // m6 / Dom7
                _ => 0xFF34_D399,     // Maj6 / Dom7b5
            }
        };
        cv.fill_circle(vx, vy, if active { 6 } else { 3 }, col);
    }

    // Right panel: 8-degree 6th-Dim pills + 2-octave keyboard strip (C3=48 .. B4=71)
    let right_x = left_w + pad;
    let right_w = w.saturating_sub(right_x + pad);
    cv.fill_rect(right_x, panel_y, right_w, panel_h, 0xFF11_182D);

    // 8 scale-degree pills along top of right panel
    let pill_y = panel_y + 12;
    let pill_h = (panel_h / 6).max(16);
    let pill_w = (right_w.saturating_sub(18)) / 8;
    for deg in 0..8 {
        let px = right_x + 8 + deg * pill_w;
        let pc = snap.scale_pcs[deg];
        let is_in = snap.incoming_midi.iter().any(|&m| m % 12 == pc);
        let is_out = snap.output_midi.iter().any(|&m| m % 12 == pc);
        let col = if is_in {
            0xFF38_BDF8
        } else if is_out {
            0xFFF5_9E0B
        } else if deg % 2 == 0 {
            0xFF1E_3A5F
        } else {
            0xFF3B_1F4A
        };
        cv.fill_rect(px, pill_y, pill_w.saturating_sub(4), pill_h, col);
    }

    // 2-octave keyboard (14 white keys across C3..B4)
    let kb_y = pill_y + pill_h + 16;
    let kb_h = panel_h.saturating_sub(pill_h + 40).max(40);
    let white_pcs = [0u8, 2, 4, 5, 7, 9, 11];
    let white_w = (right_w.saturating_sub(16)) / 14;
    let mut wi = 0usize;
    for oct in 0..2u8 {
        for &wpc in &white_pcs {
            let midi = 48 + oct * 12 + wpc;
            let kx = right_x + 8 + wi * white_w;
            let is_in = snap.incoming_midi.contains(&midi);
            let is_out = snap.output_midi.contains(&midi);
            let col = if is_in {
                0xFF38_BDF8
            } else if is_out {
                0xFFF5_9E0B
            } else {
                0xFFE2_E8F0
            };
            cv.fill_rect(kx, kb_y, white_w.saturating_sub(2), kb_h, col);
            wi += 1;
        }
    }
    // Black keys overlaid
    let black_slots: [(usize, u8); 5] = [(0, 1), (1, 3), (3, 6), (4, 8), (5, 10)];
    let bk_h = (kb_h * 60) / 100;
    let bk_w = (white_w * 64) / 100;
    for oct in 0..2u8 {
        for &(slot, bpc) in &black_slots {
            let midi = 48 + oct * 12 + bpc;
            let kx = right_x + 8 + (oct as usize * 7 + slot) * white_w + (white_w * 68) / 100;
            let is_in = snap.incoming_midi.contains(&midi);
            let is_out = snap.output_midi.contains(&midi);
            let col = if is_in {
                0xFF02_84C7
            } else if is_out {
                0xFFD9_7706
            } else {
                0xFF0F_172A
            };
            cv.fill_rect(kx, kb_y, bk_w.max(4), bk_h, col);
        }
    }

    buf
}

/// Render a crisp, scalable vector SVG of the `barry-plug` DAW Plugin GUI showing:
/// - 4D→2D projected `Q4` Diminished Hypercube (`16` vertices, `32` edges, active vertex glow)
/// - 8-degree Barry Harris 6th-Diminished scale pills (`Tonic` vs `Passing °7`)
/// - 2-octave interactive keyboard strip lighting incoming (sky blue) → harmonized output (amber gold)
/// - Active Tonic, Scale Family, Barry Mode, and `D0`/`D1`/`D2` Diminished Parent badges.
pub fn render_barry_plug_gui_svg(snap: &BarryGuiSnapshot) -> String {
    let w = 680.0_f64;
    let h = 340.0_f64;
    let mut svg = String::with_capacity(6144);
    let _ = write!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="100%" style="background:#0b1020;border-radius:14px;border:1px solid #26334d;font-family:system-ui,-apple-system,sans-serif">"##
    );

    // Header
    let _ = write!(
        svg,
        r##"<rect x="0" y="0" width="{w}" height="46" fill="#131c33"/><line x1="0" y1="46" x2="{w}" y2="46" stroke="#f59e0b" stroke-width="1.5"/>"##
    );
    let _ = write!(
        svg,
        r##"<text x="16" y="29" fill="#fde68a" font-size="14" font-weight="800">BARRY-PLUG · CLAP / VST3</text>"##
    );
    let _ = write!(
        svg,
        r##"<rect x="218" y="11" width="196" height="24" rx="12" fill="rgba(56,189,248,0.16)" stroke="#38bdf8" stroke-width="1"/><text x="316" y="27" text-anchor="middle" fill="#bae6fd" font-size="11" font-weight="700">{}</text>"##,
        snap.scale_name
    );
    let _ = write!(
        svg,
        r##"<rect x="424" y="11" width="166" height="24" rx="12" fill="rgba(245,158,11,0.18)" stroke="#f59e0b" stroke-width="1"/><text x="507" y="27" text-anchor="middle" fill="#fde68a" font-size="10.5" font-weight="700">{}</text>"##,
        snap.mode_label
    );
    let _ = write!(
        svg,
        r##"<rect x="598" y="11" width="68" height="24" rx="12" fill="rgba(52,211,153,0.16)" stroke="#34d399" stroke-width="1"/><text x="632" y="27" text-anchor="middle" fill="#a7f3d0" font-size="10.5" font-weight="700">60 FPS</text>"##
    );

    // Left Card: Q4 Hypercube
    let _ = write!(
        svg,
        r##"<rect x="14" y="58" width="248" height="268" rx="11" fill="#10182b" stroke="#24324d" stroke-width="1"/><text x="26" y="78" fill="#a78bfa" font-size="11" font-weight="700">4D Q4 HYPERCUBE · {}</text>"##,
        snap.parent_label
    );

    let cx = 138.0_f64;
    let cy = 192.0_f64;
    let rad = 86.0_f64;
    let mut pts = [(0.0_f64, 0.0_f64); 16];
    for (b, slot) in pts.iter_mut().enumerate() {
        let (px, py) = project_q4_vertex(b as u8);
        *slot = (cx + px * rad, cy + py * rad);
    }

    for u in 0..16u8 {
        for bit in 0..4u8 {
            let v = u ^ (1 << bit);
            if u < v {
                let (x0, y0) = pts[u as usize];
                let (x1, y1) = pts[v as usize];
                let adj = u == snap.active_q4_bits || v == snap.active_q4_bits;
                let (col, sw, op) = if adj {
                    ("#f59e0b", "1.8", "0.9")
                } else {
                    ("#475569", "0.9", "0.45")
                };
                let _ = write!(
                    svg,
                    r##"<line x1="{x0:.1}" y1="{y0:.1}" x2="{x1:.1}" y2="{y1:.1}" stroke="{col}" stroke-width="{sw}" opacity="{op}"/>"##
                );
            }
        }
    }

    for (b, &(vx, vy)) in pts.iter().enumerate() {
        let active = b as u8 == snap.active_q4_bits;
        let col = if active {
            "#fbbf24"
        } else {
            match b.count_ones() {
                0 | 4 => "#a78bfa",
                1 | 3 => "#38bdf8",
                _ => "#34d399",
            }
        };
        if active {
            let _ = write!(
                svg,
                r##"<circle cx="{vx:.1}" cy="{vy:.1}" r="11" fill="rgba(251,191,36,0.22)" stroke="#fbbf24" stroke-width="1.4"/>"##
            );
        }
        let r = if active { 5.5 } else { 3.2 };
        let _ = write!(
            svg,
            r##"<circle cx="{vx:.1}" cy="{vy:.1}" r="{r}" fill="{col}"/>"##
        );
    }
    let _ = write!(
        svg,
        r##"<text x="138" y="314" text-anchor="middle" fill="#94a3b8" font-size="10">Active Vertex: Q4[{:04b}] · 16 vertices / 32 edges</text>"##,
        snap.active_q4_bits
    );

    // Right Card: 8-Degree 6th-Dim Strip + 2-Octave Keyboard
    let _ = write!(
        svg,
        r##"<rect x="274" y="58" width="392" height="268" rx="11" fill="#10182b" stroke="#24324d" stroke-width="1"/><text x="288" y="78" fill="#38bdf8" font-size="11" font-weight="700">8-DEGREE 6TH-DIM SCALE &amp; LIVE HARMONIZER</text>"##
    );

    // 8 degree pills
    for deg in 0..8 {
        let px = 288.0 + (deg as f64) * 46.0;
        let pc = snap.scale_pcs[deg];
        let is_in = snap.incoming_midi.iter().any(|&m| m % 12 == pc);
        let is_out = snap.output_midi.iter().any(|&m| m % 12 == pc);
        let (fill, stroke, text_col) = if is_in {
            ("rgba(56,189,248,0.32)", "#38bdf8", "#e0f2fe")
        } else if is_out {
            ("rgba(245,158,11,0.30)", "#f59e0b", "#fef3c7")
        } else if deg % 2 == 0 {
            ("rgba(30,58,95,0.55)", "#334155", "#cbd5e1")
        } else {
            ("rgba(88,28,135,0.42)", "#6b21a8", "#e9d5ff")
        };
        let role_tag = if deg % 2 == 0 { "T" } else { "°7" };
        let _ = write!(
            svg,
            r##"<rect x="{px:.1}" y="90" width="40" height="36" rx="7" fill="{fill}" stroke="{stroke}" stroke-width="1.2"/><text x="{cxp:.1}" y="106" text-anchor="middle" fill="{text_col}" font-size="12" font-weight="800">{}</text><text x="{cxp:.1}" y="120" text-anchor="middle" fill="#94a3b8" font-size="9">{role_tag}</text>"##,
            snap.scale_names[deg],
            cxp = px + 20.0
        );
    }

    // 2-octave keyboard (C3=48 .. B4=71)
    let kb_x = 288.0_f64;
    let kb_y = 142.0_f64;
    let white_w = 26.0_f64;
    let white_h = 122.0_f64;
    let white_pcs = [0u8, 2, 4, 5, 7, 9, 11];
    let mut wi = 0usize;
    for oct in 0..2u8 {
        for &wpc in &white_pcs {
            let midi = 48 + oct * 12 + wpc;
            let kx = kb_x + (wi as f64) * white_w;
            let is_in = snap.incoming_midi.contains(&midi);
            let is_out = snap.output_midi.contains(&midi);
            let fill = if is_in {
                "#38bdf8"
            } else if is_out {
                "#f59e0b"
            } else {
                "#e2e8f0"
            };
            let _ = write!(
                svg,
                r##"<rect x="{kx:.1}" y="{kb_y:.1}" width="{ww:.1}" height="{white_h:.1}" rx="3" fill="{fill}" stroke="#1e293b" stroke-width="1"/>"##,
                ww = white_w - 1.5
            );
            wi += 1;
        }
    }
    let black_slots: [(usize, u8); 5] = [(0, 1), (1, 3), (3, 6), (4, 8), (5, 10)];
    let bk_w = 16.0_f64;
    let bk_h = 74.0_f64;
    for oct in 0..2u8 {
        for &(slot, bpc) in &black_slots {
            let midi = 48 + oct * 12 + bpc;
            let kx = kb_x + ((oct as usize * 7 + slot) as f64) * white_w + 17.5;
            let is_in = snap.incoming_midi.contains(&midi);
            let is_out = snap.output_midi.contains(&midi);
            let fill = if is_in {
                "#0284c7"
            } else if is_out {
                "#d97706"
            } else {
                "#0f172a"
            };
            let _ = write!(
                svg,
                r##"<rect x="{kx:.1}" y="{kb_y:.1}" width="{bk_w:.1}" height="{bk_h:.1}" rx="2.5" fill="{fill}" stroke="#334155" stroke-width="1"/>"##
            );
        }
    }

    // Legend & active notes readout
    let in_lbl: Vec<String> = snap
        .incoming_midi
        .iter()
        .map(|&m| format!("{}{}", pc_label(m % 12), (i32::from(m) / 12) - 1))
        .collect();
    let out_lbl: Vec<String> = snap
        .output_midi
        .iter()
        .map(|&m| format!("{}{}", pc_label(m % 12), (i32::from(m) / 12) - 1))
        .collect();
    let in_str = if in_lbl.is_empty() {
        "Idle (Tonic Preview)".to_string()
    } else {
        in_lbl.join(" ")
    };
    let out_str = out_lbl.join(" ");
    let _ = write!(
        svg,
        r##"<circle cx="294" cy="286" r="4.5" fill="#38bdf8"/><text x="304" y="290" fill="#bae6fd" font-size="10.5" font-weight="600">In: {in_str}</text><circle cx="294" cy="306" r="4.5" fill="#f59e0b"/><text x="304" y="310" fill="#fde68a" font-size="10.5" font-weight="700">Out ({} voices): {out_str}</text>"##,
        snap.output_midi.len()
    );

    svg.push_str("</svg>");
    svg
}
