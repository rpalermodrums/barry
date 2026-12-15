//! Dual-Geometry Snapshot Engine (`amadeus` Tonnetz + Chew 3D Spiral Array ↔ `barry` 4D `Q4`
//! Diminished Hypercube + Bipolar `{-1, 0, +1}^4` Borrow Vectors).
//!
//! Produces synchronized geometric coordinates for any chord or progression so interactive
//! canvases (`geometry.html`), CLI inspections, and Python notebooks can render both
//! harmonic universes side-by-side from a single pure-Rust deterministic source of truth.

use std::str::FromStr;

use amadeus_core::{
    closest_spiral_key, cloud_diameter, neo_riemannian_shortest_path, spiral_chord_center,
    spiral_key_center, spiral_pitch_point, tensile_strain, Chord, ChordQuality, Key, KeyMode,
    SpelledPitchClass, TriadNode,
};
use serde::{Deserialize, Serialize};

use crate::chart::parse_custom_chart;
use crate::error::BarryError;
use crate::genesis::{DiminishedHypercube, DiminishedParent};
use crate::sixth_dim::{map_chord_to_scales, SixthDimKind, SixthDimScale};
use crate::standards::lookup_standard;
use crate::theory::{closest_bipolar_origin, BipolarMove};

/// A single pitch-class node placed on the 2D equilateral Neo-Riemannian Tonnetz lattice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TonnetzPoint {
    /// Pitch class `0..=11` (`C = 0`).
    pub pc: u8,
    /// Human-readable pitch-class name (e.g. `"C"`, `"Eb"`).
    pub name: String,
    /// Horizontal Tonnetz coordinate (perfect-fifths axis).
    pub x: f64,
    /// Vertical Tonnetz coordinate (major-thirds equilateral axis).
    pub y: f64,
}

/// Neo-Riemannian Tonnetz representation of a chord's triad skeleton and PLR motion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TonnetzGeometry {
    /// Underlying major or minor triad label (e.g. `"C"`, `"Am"`).
    pub triad_symbol: String,
    /// Triad pitch classes `[root, third, fifth]`.
    pub triad_pcs: [u8; 3],
    /// Exact equilateral triangle vertices on the Tonnetz plane.
    pub vertices: [TonnetzPoint; 3],
    /// Geometric centroid `[x, y]` of the triad triangle.
    pub centroid: [f64; 2],
    /// Shortest Neo-Riemannian P/L/R transformation from the previous chord, if provided.
    pub plr_transform: Option<String>,
    /// Number of elementary P/L/R steps from the previous chord (`0` if same or first chord).
    pub plr_distance: usize,
    /// Individual P/L/R operator tokens (e.g. `["L", "R"]`).
    pub plr_ops: Vec<String>,
}

/// A single pitch class projected onto Elaine Chew's 3D Spiral Array helix (`r = 1, h = sqrt(2/15)`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpiralPitchPoint {
    /// Pitch class `0..=11`.
    pub pc: u8,
    /// Spelled pitch-class name.
    pub name: String,
    /// Helix X coordinate.
    pub x: f64,
    /// Helix Y coordinate.
    pub y: f64,
    /// Helix Z (vertical fifths-line height) coordinate.
    pub z: f64,
}

/// Chew 3D Spiral Array snapshot for a chord relative to its tonal key center.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpiralArrayGeometry {
    /// 3D Center of Effect `[x, y, z]` of the active chord.
    pub chord_ce: [f64; 3],
    /// 3D Center of Effect `[x, y, z]` of the tonal key.
    pub key_ce: [f64; 3],
    /// 3D Spiral Array coordinates of each constituent chord tone.
    pub pitch_points: Vec<SpiralPitchPoint>,
    /// Euclidean 3D Tensile Strain between `chord_ce` and `key_ce`.
    pub tensile_strain: f64,
    /// Maximum pairwise 3D Euclidean diameter across chord tones.
    pub cloud_diameter: f64,
    /// Nearest major/minor key on the Spiral Array to `chord_ce`.
    pub closest_key: String,
}

/// Summary of one vertex among the 16 vertices of a `Q4` Diminished Hypercube.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Q4VertexSummary {
    /// 4-bit hypercube address `0..=15`.
    pub bits: u8,
    /// Binary bitstring label (`"0000"`..`"1111"`).
    pub bit_label: String,
    /// Barry Harris chord family (`"DimLow"`, `"Minor6"`, `"Major6"`, `"Dom7b5"`, `"Dom7"`, `"DimHigh"`).
    pub class_name: String,
    /// Canonical chord symbol for this vertex (e.g. `"C6"`, `"G7"`, `"Dm6"`).
    pub symbol: String,
    /// Pitch classes (`0..=11`) of this 4-note vertex.
    pub pcs: Vec<u8>,
    /// Playable mid-register MIDI note numbers for instant audition.
    pub midi: Vec<u8>,
    /// 4D hypercube coordinates in `{-1.0, +1.0}^4`.
    pub coords4d: [f64; 4],
    /// `true` if this vertex is the active chord's location in `Q4`.
    pub is_active: bool,
}

/// One voice-leading semitone arrow from a Diminished Parent (`D0`/`D1`/`D2`) voice into the chord.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BorrowArrow {
    /// Index `0..=3` in the diminished parent's 4 voices.
    pub parent_voice_index: usize,
    /// Source pitch class in the diminished parent.
    pub from_pc: u8,
    /// Human-readable source pitch-class name.
    pub from_name: String,
    /// Destination pitch class after applying the bipolar move.
    pub to_pc: u8,
    /// Human-readable destination pitch-class name.
    pub to_name: String,
    /// Semitone delta (`-1`, `0`, or `+1`).
    pub delta_semitones: i8,
    /// Direction token (`"lower"`, `"hold"`, or `"raise"`).
    pub direction: String,
}

/// Barry Harris 4D `Q4` Diminished Hypercube + Bipolar `{-1, 0, +1}^4` representation of a chord.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Q4HypercubeGeometry {
    /// Passing diminished chord defining the `Q4` hypercube (`"D0"`, `"D1"`, or `"D2"`).
    pub passing_dim: String,
    /// Numeric index `0`, `1`, or `2` of `passing_dim`.
    pub passing_dim_index: u8,
    /// Pitch classes of `passing_dim`.
    pub passing_dim_pcs: [u8; 4],
    /// Nearest Bipolar Diminished Parent (`"D0"`, `"D1"`, or `"D2"`).
    pub parent_dim: String,
    /// Numeric index `0`, `1`, or `2` of `parent_dim`.
    pub parent_dim_index: u8,
    /// Pitch classes of `parent_dim`.
    pub parent_dim_pcs: [u8; 4],
    /// Active 4-bit vertex address `0..=15` inside the `Q4` hypercube.
    pub vertex_bits: u8,
    /// Active 4-bit binary string (`"0000"`..`"1111"`).
    pub vertex_bit_label: String,
    /// Active vertex family name.
    pub vertex_class: String,
    /// 4D coordinates in `{-1.0, +1.0}^4` of the active vertex.
    pub coords4d: [f64; 4],
    /// Signed Bipolar `{-1, 0, +1}^4` perturbation vector from `parent_dim`.
    pub bipolar_vector: [i8; 4],
    /// Structural Bipolar class name (e.g. `"DominantBrother"`, `"Major6Lower"`).
    pub bipolar_class: String,
    /// Active Barry 6th-Diminished scale label (e.g. `"C major 6th diminished"`).
    pub scale_family: String,
    /// Active `SixthDimKind` enum name (e.g. `"Major6Dim"`).
    pub scale_kind: String,
    /// 8 pitch classes of the active 6th-Diminished scale.
    pub scale_degrees_pcs: [u8; 8],
    /// 8 spelled pitch-class names of the active 6th-Diminished scale.
    pub scale_degrees_names: [String; 8],
    /// Exact semitone borrow arrows from `parent_dim` voices into the active chord.
    pub borrow_arrows: Vec<BorrowArrow>,
    /// All 16 vertices of this `Q4` hypercube (each with playable MIDI for interactive audition).
    pub vertices: Vec<Q4VertexSummary>,
    /// All 32 undirected Hamming-1 edges `[u, v]` of `Q4`.
    pub edges: Vec<[u8; 2]>,
}

/// Synchronized dual-lens geometric frame combining `amadeus` (Tonnetz + Spiral Array) and `barry` (`Q4`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualGeometryFrame {
    /// Canonical chord symbol analyzed.
    pub chord_symbol: String,
    /// Reference tonal key label (e.g. `"C major"`, `"G minor"`).
    pub key_label: String,
    /// Chord pitch classes (`0..=11`).
    pub chord_pcs: Vec<u8>,
    /// Playable close/mid-register MIDI voicing (`48..=79`) for immediate audition.
    pub chord_midi: Vec<u8>,
    /// Concise human-readable dual-geometry narrative summary.
    pub summary: String,
    /// `amadeus` Neo-Riemannian Tonnetz geometry.
    pub tonnetz: TonnetzGeometry,
    /// `amadeus` Chew 3D Spiral Array geometry.
    pub spiral: SpiralArrayGeometry,
    /// `barry` 4D `Q4` Diminished Hypercube & Bipolar geometry.
    pub q4: Q4HypercubeGeometry,
}

/// Complete sequence of synchronized dual-geometry frames across a progression or standard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualGeometryProgression {
    /// Progression or standard title.
    pub title: String,
    /// Reference key label.
    pub key_label: String,
    /// Ordered sequence of chord frames.
    pub frames: Vec<DualGeometryFrame>,
    /// Mean Chew 3D Spiral Array Tensile Strain across all frames.
    pub mean_tensile_strain: f64,
    /// Total Neo-Riemannian P/L/R step count summed across all transitions.
    pub total_plr_steps: usize,
    /// Number of Barry Diminished Parent (`D0`/`D1`/`D2`) switches across transitions.
    pub parent_switches: usize,
}

fn pc_name(pc: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
    ];
    NAMES[(pc % 12) as usize].to_string()
}

fn dim_code(parent: DiminishedParent) -> String {
    format!("D{}", parent.index())
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn coords4d_of(bits: u8) -> [f64; 4] {
    [
        if (bits & 1) != 0 { 1.0 } else { -1.0 },
        if (bits & 2) != 0 { 1.0 } else { -1.0 },
        if (bits & 4) != 0 { 1.0 } else { -1.0 },
        if (bits & 8) != 0 { 1.0 } else { -1.0 },
    ]
}

fn playable_midi_from_pcs(root_pc: u8, pcs: &[u8]) -> Vec<u8> {
    let mut ordered: Vec<u8> = Vec::with_capacity(pcs.len());
    if pcs.contains(&(root_pc % 12)) {
        ordered.push(root_pc % 12);
    }
    for &pc in pcs {
        let p = pc % 12;
        if !ordered.contains(&p) {
            ordered.push(p);
        }
    }
    if ordered.is_empty() {
        return vec![60, 64, 67, 69];
    }
    let mut midi = Vec::with_capacity(ordered.len());
    let mut cur = 52u8 + ((ordered[0] + 12 - (52 % 12)) % 12);
    if cur > 63 {
        cur -= 12;
    }
    midi.push(cur);
    for &pc in &ordered[1..] {
        let mut next = (cur / 12) * 12 + pc;
        while next <= cur {
            next += 12;
        }
        midi.push(next.min(84));
        cur = next;
    }
    midi
}

fn parse_key_loose(key_str: &str, fallback_root: SpelledPitchClass, is_minor: bool) -> Key {
    let trimmed = key_str.trim();
    if !trimmed.is_empty() {
        if let Ok(k) = Key::from_str(trimmed) {
            return k;
        }
        let lower = trimmed.to_ascii_lowercase();
        let mode = if lower.ends_with('m') && !lower.ends_with("maj") || lower.contains("min") {
            KeyMode::Minor
        } else {
            KeyMode::Major
        };
        let root_tok = trimmed
            .split_whitespace()
            .next()
            .unwrap_or(trimmed)
            .trim_end_matches("maj")
            .trim_end_matches("min")
            .trim_end_matches('m');
        if let Ok(spc) = SpelledPitchClass::from_str(root_tok) {
            return Key::new(spc, mode);
        }
    }
    Key::new(
        fallback_root,
        if is_minor {
            KeyMode::Minor
        } else {
            KeyMode::Major
        },
    )
}

/// Map a pitch class `0..=11` to a compact fifths-index in `[-5, +6]` centered around `C = 0`.
fn fifths_index(pc: u8) -> i32 {
    // 7 * k ≡ pc (mod 12) => k = (7 * pc) % 12 (since 7*7 = 49 ≡ 1 mod 12)
    let k = (7 * i32::from(pc % 12)) % 12;
    if k > 6 {
        k - 12
    } else {
        k
    }
}

fn build_tonnetz(chord: &Chord, prev: Option<&Chord>) -> TonnetzGeometry {
    let triad = TriadNode::from_chord(chord).unwrap_or(TriadNode {
        root_pc: chord.root.chroma(),
        is_major: !matches!(
            chord.quality,
            ChordQuality::Minor
                | ChordQuality::Minor6
                | ChordQuality::Minor7
                | ChordQuality::MinorMajor7
                | ChordQuality::HalfDiminished7
                | ChordQuality::Diminished
                | ChordQuality::Diminished7
        ),
    });

    let r = triad.root_pc % 12;
    let t = (r + if triad.is_major { 4 } else { 3 }) % 12;
    let f = (r + 7) % 12;
    let h = 3.0_f64.sqrt() / 2.0;

    let rx = f64::from(fifths_index(r));
    let ry = 0.0_f64;
    let (tx, ty) = if triad.is_major {
        (rx + 0.5, ry + h)
    } else {
        (rx + 0.5, ry - h)
    };
    let (fx, fy) = (rx + 1.0, ry);

    let vertices = [
        TonnetzPoint {
            pc: r,
            name: pc_name(r),
            x: round3(rx),
            y: round3(ry),
        },
        TonnetzPoint {
            pc: t,
            name: pc_name(t),
            x: round3(tx),
            y: round3(ty),
        },
        TonnetzPoint {
            pc: f,
            name: pc_name(f),
            x: round3(fx),
            y: round3(fy),
        },
    ];
    let centroid = [
        round3((rx + tx + fx) / 3.0),
        round3((ry + ty + fy) / 3.0),
    ];

    let (plr_transform, plr_distance, plr_ops) = if let Some(prev_chord) = prev {
        if let Some(path) = neo_riemannian_shortest_path(prev_chord, chord) {
            let ops_vec: Vec<String> = if path.distance == 0 {
                vec![]
            } else {
                path.ops.chars().map(|c| c.to_string()).collect()
            };
            let label = match path.named_compound {
                Some(ref name) if path.distance > 0 => format!("{} ({name})", path.ops),
                Some(ref name) => name.clone(),
                None => path.ops.clone(),
            };
            (Some(label), path.distance, ops_vec)
        } else {
            (None, 0, vec![])
        }
    } else {
        (None, 0, vec![])
    };

    let triad_symbol = if triad.is_major {
        pc_name(r)
    } else {
        format!("{}m", pc_name(r))
    };

    TonnetzGeometry {
        triad_symbol,
        triad_pcs: [r, t, f],
        vertices,
        centroid,
        plr_transform,
        plr_distance,
        plr_ops,
    }
}

fn build_spiral(chord: &Chord, key: &Key) -> SpiralArrayGeometry {
    let chord_ce_pt = spiral_chord_center(chord);
    let key_ce_pt = spiral_key_center(key);
    let spcs: Vec<SpelledPitchClass> = chord.pitch_classes();
    let pitch_points: Vec<SpiralPitchPoint> = spcs
        .iter()
        .map(|&spc| {
            let pt = spiral_pitch_point(spc);
            SpiralPitchPoint {
                pc: spc.chroma(),
                name: spc.to_string(),
                x: round3(pt.x),
                y: round3(pt.y),
                z: round3(pt.z),
            }
        })
        .collect();

    let ts = round3(tensile_strain(chord_ce_pt, key));
    let cd = round3(cloud_diameter(&spcs));
    let (nearest_key, _) = closest_spiral_key(chord_ce_pt);

    SpiralArrayGeometry {
        chord_ce: [
            round3(chord_ce_pt.x),
            round3(chord_ce_pt.y),
            round3(chord_ce_pt.z),
        ],
        key_ce: [round3(key_ce_pt.x), round3(key_ce_pt.y), round3(key_ce_pt.z)],
        pitch_points,
        tensile_strain: ts,
        cloud_diameter: cd,
        closest_key: nearest_key.to_string(),
    }
}

fn build_q4(chord: &Chord) -> Q4HypercubeGeometry {
    let chord_pcset = chord.pcset();

    // Primary Barry 6th-Diminished scale mapping for this chord
    let scale = map_chord_to_scales(chord)
        .into_iter()
        .next()
        .map(|m| m.scale)
        .unwrap_or_else(|| match chord.quality {
            ChordQuality::Minor
            | ChordQuality::Minor6
            | ChordQuality::Minor7
            | ChordQuality::MinorMajor7
            | ChordQuality::HalfDiminished7 => SixthDimScale::minor6(chord.root),
            ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4 => {
                SixthDimScale::dom7(chord.root)
            }
            _ => SixthDimScale::major6(chord.root),
        });

    let passing_dim = scale.passing_dim_parent();
    let cube = DiminishedHypercube::new(passing_dim);

    // Bipolar closest origin over D0/D1/D2
    let bipolar = closest_bipolar_origin(chord_pcset);
    let parent_dim = bipolar.parent;
    let parent_pcs = parent_dim.pcs();
    let bipolar_vector: [i8; 4] = [
        bipolar.moves[0].delta(),
        bipolar.moves[1].delta(),
        bipolar.moves[2].delta(),
        bipolar.moves[3].delta(),
    ];

    let borrow_arrows: Vec<BorrowArrow> = parent_pcs
        .iter()
        .enumerate()
        .map(|(i, &from_pc)| {
            let mv = bipolar.moves[i];
            let delta = mv.delta();
            let to_pc = ((i16::from(from_pc) + i16::from(delta) + 12) % 12) as u8;
            let direction = match mv {
                BipolarMove::Lower => "lower",
                BipolarMove::Hold => "hold",
                BipolarMove::Raise => "raise",
            };
            BorrowArrow {
                parent_voice_index: i,
                from_pc,
                from_name: pc_name(from_pc),
                to_pc,
                to_name: pc_name(to_pc),
                delta_semitones: delta,
                direction: direction.to_string(),
            }
        })
        .collect();

    // Locate the active vertex inside Q4 (exact match if 4-note chord interleaves with passing_dim,
    // otherwise maximal PC overlap with the chord).
    let active_bits = cube.vertex_of(chord_pcset).unwrap_or_else(|| {
        let mut best_bits = 0u8;
        let mut best_score = -1i32;
        for bits in 0..16u8 {
            let vpcs = cube.vertex_pcset(bits);
            let overlap = (vpcs & chord_pcset).len() as i32;
            let root_bonus = i32::from(vpcs.contains(chord.root.chroma()));
            let score = overlap * 10 + root_bonus;
            if score > best_score {
                best_score = score;
                best_bits = bits;
            }
        }
        best_bits
    });

    let (active_class, _) = cube.classify_vertex(active_bits);

    // All 16 vertices of Q4
    let mut vertices = Vec::with_capacity(16);
    for bits in 0..16u8 {
        let (vclass, vchord) = cube.classify_vertex(bits);
        let vpcs: Vec<u8> = cube.vertex_pcset(bits).to_vec();
        let vmidi = playable_midi_from_pcs(vchord.root.chroma(), &vpcs);
        vertices.push(Q4VertexSummary {
            bits,
            bit_label: format!("{bits:04b}"),
            class_name: format!("{vclass:?}"),
            symbol: vchord.to_string(),
            pcs: vpcs,
            midi: vmidi,
            coords4d: coords4d_of(bits),
            is_active: bits == active_bits,
        });
    }

    // All 32 Hamming-1 edges of Q4
    let mut edges = Vec::with_capacity(32);
    for u in 0..16u8 {
        for bit in 0..4u8 {
            let v = u ^ (1 << bit);
            if u < v {
                edges.push([u, v]);
            }
        }
    }

    // 8 degrees of the active 6th-Diminished scale
    let mut scale_degrees_pcs = [0u8; 8];
    let mut scale_degrees_names: [String; 8] = std::array::from_fn(|_| String::new());
    for step in 0..8 {
        let p = scale.pitch_at_step(step as i32, 4);
        scale_degrees_pcs[step] = p.chroma();
        scale_degrees_names[step] = p.spc().to_string();
    }

    let scale_kind = match scale.kind {
        SixthDimKind::Major6Dim => "Major6Dim",
        SixthDimKind::Minor6Dim => "Minor6Dim",
        SixthDimKind::Dom7Dim => "Dom7Dim",
        SixthDimKind::Dom7b5Dim => "Dom7b5Dim",
        SixthDimKind::MelodicMinor6Dim => "MelodicMinor6Dim",
        SixthDimKind::HarmonicMinor6Dim => "HarmonicMinor6Dim",
    };

    Q4HypercubeGeometry {
        passing_dim: dim_code(passing_dim),
        passing_dim_index: passing_dim.index(),
        passing_dim_pcs: passing_dim.pcs(),
        parent_dim: dim_code(parent_dim),
        parent_dim_index: parent_dim.index(),
        parent_dim_pcs: parent_pcs,
        vertex_bits: active_bits,
        vertex_bit_label: format!("{active_bits:04b}"),
        vertex_class: format!("{active_class:?}"),
        coords4d: coords4d_of(active_bits),
        bipolar_vector,
        bipolar_class: format!("{:?}", bipolar.class),
        scale_family: format!("{} {}", scale.tonic, scale.kind.name()),
        scale_kind: scale_kind.to_string(),
        scale_degrees_pcs,
        scale_degrees_names,
        borrow_arrows,
        vertices,
        edges,
    }
}

/// Compute a synchronized Dual-Geometry snapshot (`amadeus` Tonnetz + Chew 3D Spiral Array ↔
/// `barry` 4D `Q4` Hypercube + Bipolar Borrow Vectors) for a single chord symbol.
pub fn dual_geometry_frame(
    chord_symbol: &str,
    key_str: &str,
    prev_chord: Option<&str>,
) -> Result<DualGeometryFrame, BarryError> {
    let chord = Chord::from_str(chord_symbol.trim())?;
    let prev = match prev_chord {
        Some(s) if !s.trim().is_empty() => Some(Chord::from_str(s.trim())?),
        _ => None,
    };
    let is_minor = matches!(
        chord.quality,
        ChordQuality::Minor
            | ChordQuality::Minor6
            | ChordQuality::Minor7
            | ChordQuality::MinorMajor7
            | ChordQuality::HalfDiminished7
    );
    let key = parse_key_loose(key_str, chord.root, is_minor);

    let tonnetz = build_tonnetz(&chord, prev.as_ref());
    let spiral = build_spiral(&chord, &key);
    let q4 = build_q4(&chord);

    let chord_pcs: Vec<u8> = chord.pcset().to_vec();
    let chord_midi = playable_midi_from_pcs(chord.root.chroma(), &chord_pcs);
    let plr_note = match &tonnetz.plr_transform {
        Some(t) => format!("PLR={t}"),
        None => "Origin".to_string(),
    };
    let summary = format!(
        "{chord} in {key}: Tonnetz {} ({plr_note}), Spiral Strain {:.3} ↔ Barry Q4[{}] ({}, parent {}, scale {})",
        tonnetz.triad_symbol,
        spiral.tensile_strain,
        q4.vertex_bit_label,
        q4.vertex_class,
        q4.parent_dim,
        q4.scale_family
    );

    Ok(DualGeometryFrame {
        chord_symbol: chord.to_string(),
        key_label: key.to_string(),
        chord_pcs,
        chord_midi,
        summary,
        tonnetz,
        spiral,
        q4,
    })
}

/// Compute a synchronized Dual-Geometry progression across a built-in standard ID
/// (e.g. `"autumn-leaves"`, `"giant-steps"`) or custom chord chart text
/// (barlines `|`, commas, spaces, iReal URLs, or Impro-Visor `.ls` leadsheets).
pub fn dual_geometry_progression(chart_text: &str) -> Result<DualGeometryProgression, BarryError> {
    let trimmed = chart_text.trim();
    if trimmed.is_empty() {
        return Err(BarryError::InvalidHalfStepRule(
            "Empty chart or progression string".into(),
        ));
    }

    let normalized_slug = trimmed.to_ascii_lowercase().replace([' ', '_'], "-");
    let alias_slug = match normalized_slug.as_str() {
        "giant-steps" | "coltrane" | "coltrane-cycles" => "giant-steps-cycle",
        "all-the-things-you-are" => "all-the-things",
        other => other,
    };

    let (title, key_label, chord_symbols): (String, String, Vec<String>) =
        if alias_slug == "chopin-chromatic" {
            let syms = vec![
                "Em", "Em7", "F#m7b5", "B7", "Em", "Cmaj7", "F#dim7", "B7",
                "Em", "Am7", "D7", "Gmaj7", "Cmaj7", "F#m7b5", "B7", "Em6",
            ]
            .into_iter()
            .map(ToString::to_string)
            .collect();
            (
                "Chopin Chromatic Descending Study".to_string(),
                "E minor".to_string(),
                syms,
            )
        } else if let Some(std_chart) = lookup_standard(alias_slug) {
            let syms: Vec<String> = std_chart
                .progression
                .events()
                .iter()
                .map(|ev| ev.value.to_string())
                .collect();
            (std_chart.title, std_chart.key_name, syms)
        } else if let Ok(custom) = parse_custom_chart(trimmed) {
            let syms: Vec<String> = custom
                .progression
                .events()
                .iter()
                .map(|ev| ev.value.to_string())
                .collect();
            if syms.is_empty() {
                return Err(BarryError::InvalidHalfStepRule(
                    "Chart contained no parseable chords".into(),
                ));
            }
            (custom.title, custom.key_label, syms)
        } else {
            let tokens: Vec<String> = trimmed
                .split(|c: char| c == '|' || c == ',' || c == ';' || c.is_whitespace())
                .map(str::trim)
                .filter(|t| !t.is_empty() && *t != "%" && *t != "/")
                .map(ToString::to_string)
                .collect();
            if tokens.is_empty() {
                return Err(BarryError::InvalidHalfStepRule(
                    "No chord symbols found in progression".into(),
                ));
            }
            // Infer key from the last chord (standard cadence convention) or first chord
            let last_chord = Chord::from_str(&tokens[tokens.len() - 1])
                .or_else(|_| Chord::from_str(&tokens[0]))?;
            let is_min = matches!(
                last_chord.quality,
                ChordQuality::Minor | ChordQuality::Minor6 | ChordQuality::Minor7
            );
            let inferred_key = Key::new(
                last_chord.root,
                if is_min {
                    KeyMode::Minor
                } else {
                    KeyMode::Major
                },
            );
            (
                "Custom Dual-Geometry Progression".to_string(),
                inferred_key.to_string(),
                tokens,
            )
        };

    // Cap overly long charts to 64 chords for interactive canvas responsiveness while preserving full choruses.
    let limited: Vec<String> = chord_symbols.into_iter().take(64).collect();
    let mut frames = Vec::with_capacity(limited.len());
    let mut prev_sym: Option<&str> = None;
    let mut strain_sum = 0.0_f64;
    let mut total_plr_steps = 0usize;
    let mut parent_switches = 0usize;
    let mut last_parent: Option<u8> = None;

    for sym in &limited {
        let frame = dual_geometry_frame(sym, &key_label, prev_sym)?;
        strain_sum += frame.spiral.tensile_strain;
        total_plr_steps += frame.tonnetz.plr_distance;
        if let Some(prev_p) = last_parent {
            if prev_p != frame.q4.parent_dim_index {
                parent_switches += 1;
            }
        }
        last_parent = Some(frame.q4.parent_dim_index);
        prev_sym = Some(sym.as_str());
        frames.push(frame);
    }

    let mean_tensile_strain = if frames.is_empty() {
        0.0
    } else {
        round3(strain_sum / frames.len() as f64)
    };

    Ok(DualGeometryProgression {
        title,
        key_label,
        frames,
        mean_tensile_strain,
        total_plr_steps,
        parent_switches,
    })
}
