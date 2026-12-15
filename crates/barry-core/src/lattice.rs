//! Barry Harris's Complete Dominant Color Lattice & Cross-Parent Modulation Graph:
//! - All 4 Minor-6th Scales of any Dominant 7th (raising each of the 4 voices of its Diminished Parent!)
//! - All 8 Upper-Structure Triads (4 Major + 4 Minor) generated from a single Diminished Parent
//! - Cross-Parent Modulation Graph (`D0 <-> D1 <-> D2`) explaining Coltrane Changes, Monk side-slips, & turnarounds.

use amadeus_core::{Chord, Interval, Pitch, SpelledPitchClass, SpellingPreference};
use serde::{Deserialize, Serialize};

use crate::genesis::{diminished_parent_of, DiminishedParent};
use crate::sixth_dim::{SixthDimScale, SpreadKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DominantMinorRole {
    /// Minor 6th on 5th (`Dm6` over `G7`): rootless `G9/13` — Barry's "Important Minor"
    ImportantMinorOn5th,
    /// Minor 6th on b2 (`Abm6` over `G7`): full Altered `7alt` (`b9, #9, b5, b13`) — "Tritone's Minor"
    TritonesMinorOnB2,
    /// Minor 6th on b7 (`Fm6` over `G7`): dark `G7(b9, b13)` minor-IV pull
    MinorOnFlat7,
    /// Minor 6th on 3rd (`Bm6` over `G7`): bright cross-brother color (Important Minor of `E7`)
    MinorOn3rd,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DominantMinorColor {
    pub role: DominantMinorRole,
    pub scale: SixthDimScale,
    pub minor6_symbol: String,
    pub tensions_over_dom: String,
    pub rationale: String,
    /// Canonical voiced chord over the dominant bass (LH bass + RH minor-6th Drop-2).
    pub voicing_over_bass: Vec<String>,
    /// Smooth 2-chord resolution into the tonic (`I6` or `Im6`).
    pub resolution_voicing: Vec<String>,
}

/// Derive ALL FOUR Minor-6th scales living inside a Dominant 7th chord's Diminished Parent!
/// Mathematically, raising each of the 4 notes of `diminished_parent_of(dom7)` by 1 semitone yields
/// the exact 4 Minor-6th chords: `5th` (Important Minor), `b2` (Tritone's Minor), `b7` (Minor-IV), and `3rd` (Bright Brother).
pub fn dominant_four_minors(dom7: &Chord) -> [DominantMinorColor; 4] {
    let r = dom7.root;
    let bass = r.in_octave(2);
    let tonic_root = r.transpose(Interval::P4).simplify(); // G7 -> C

    let specs: [(DominantMinorRole, Interval, &str, &str, bool); 4] = [
        (
            DominantMinorRole::ImportantMinorOn5th,
            Interval::P5,
            "5, b7, 9, 13 (rootless Dom9/13)",
            "Important Minor (m6 on 5th): raise b9 of parent dim7 -> natural 9 + 13!",
            false,
        ),
        (
            DominantMinorRole::TritonesMinorOnB2,
            Interval::MINOR_2,
            "b9, 3, b13, b7 -> full 7alt (b9/#9/#11/b13)",
            "Tritone's Minor (m6 on b2): raise 5th of parent dim7 -> b13 + full altered color!",
            false,
        ),
        (
            DominantMinorRole::MinorOnFlat7,
            Interval::MINOR_7,
            "b7, b9, 11, 5 (dark minor-IV pull)",
            "Minor-IV Brother (m6 on b7): raise 3rd of parent dim7 -> poignant pull to minor tonic!",
            true,
        ),
        (
            DominantMinorRole::MinorOn3rd,
            Interval::MAJOR_3,
            "3, 5, M7, 13 (bright E7 brother color)",
            "Bright Brother Minor (m6 on 3rd): raise b7 of parent dim7 -> Important Minor of the +M6 Brother!",
            false,
        ),
    ];

    specs.map(|(role, iv, tensions, rationale, to_minor)| {
        let m_root = r.transpose(iv).simplify();
        let scale = SixthDimScale::minor6(m_root);
        let rh = scale.chord_at(0, SpreadKind::Drop2, 4);
        let mut voicing_over_bass = vec![bass.to_string()];
        for &p in rh.pitches() {
            voicing_over_bass.push(p.to_string());
        }

        let res_scale = if to_minor {
            SixthDimScale::minor6(tonic_root)
        } else {
            SixthDimScale::major6(tonic_root)
        };
        let res_rh = res_scale.chord_at(0, SpreadKind::Drop2, 4);
        let mut resolution_voicing = vec![tonic_root.in_octave(2).to_string()];
        for &p in res_rh.pitches() {
            resolution_voicing.push(p.to_string());
        }

        DominantMinorColor {
            role,
            scale,
            minor6_symbol: format!("{m_root}m6"),
            tensions_over_dom: tensions.to_string(),
            rationale: rationale.to_string(),
            voicing_over_bass,
            resolution_voicing,
        }
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TriadDirection {
    /// Lower 1 note of a 3-note dim7 subset -> 4 Major Triads (roots = Four Dominant Brothers!)
    LowerToMajor,
    /// Raise 1 note of a 3-note dim7 subset -> 4 Minor Triads (roots = Four Minor-6th Sisters!)
    RaiseToMinor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiminishedTriad {
    pub symbol: String,
    pub direction: TriadDirection,
    pub root_pc: u8,
    pub pcs: [u8; 3],
    pub upper_structure_label: String,
    pub voicing_over_dom: Vec<String>,
    pub resolution_voicing: Vec<String>,
}

/// Derive ALL EIGHT Upper-Structure Triads (4 Major + 4 Minor) from a single Dominant 7th's
/// Diminished Parent!
/// - Lowering 1 voice from each 3-note subset of `B°7` -> `G, Bb, Db, E` Major Triads (US I, bIII, bV, VI!)
/// - Raising 1 voice from each 3-note subset of `B°7` -> `Dm, Fm, Abm, Bm` Minor Triads (US v, bvii, bii, iii!)
pub fn dominant_eight_triads(dom7: &Chord) -> Vec<DiminishedTriad> {
    let parent = diminished_parent_of(dom7)
        .unwrap_or_else(|| DiminishedParent::from_pc((dom7.root.chroma() + 1) % 12));
    let r_pc = dom7.root.chroma();
    let bass = dom7.root.in_octave(2);
    let tritone_3 = dom7.root.in_octave(3) + Interval::MAJOR_3;
    let tritone_7 = dom7.root.in_octave(3) + Interval::MINOR_7;

    let tonic_root = dom7.root.transpose(Interval::P4).simplify();
    let res_scale = SixthDimScale::major6(tonic_root);
    let res_v = res_scale.chord_at(0, SpreadKind::Drop2, 4);
    let mut resolution = vec![tonic_root.in_octave(2).to_string()];
    for &p in res_v.pitches() {
        resolution.push(p.to_string());
    }

    let interval_roman = |semi: u8, is_minor: bool| -> &'static str {
        match (semi % 12, is_minor) {
            (0, false) => "US I (1, 3, 5 — triad root)",
            (3, false) => "US bIII (#9, 5, b7 — blues/minor brother)",
            (6, false) => "US bV (b5, b7, b9 — tritone brother)",
            (9, false) => "US VI (13, b9, 3 — classic 13b9!)",
            (7, true) => "US v (5, b7, 9 — Important Minor triad)",
            (10, true) => "US bvii (b7, b9, 11 — Minor-IV pull)",
            (1, true) => "US bii (b9, 3, b13 — Tritone's Minor alt!)",
            (4, true) => "US iii (3, 5, M7 — bright cross-brother)",
            _ => "Upper-Structure Triad",
        }
    };

    let build_triad_pitches = |pcs: [u8; 3]| -> Vec<Pitch> {
        let mut out: Vec<Pitch> = Vec::with_capacity(3);
        for (i, pc) in pcs.iter().enumerate() {
            let spc = SpelledPitchClass::from_chroma(*pc, SpellingPreference::Neutral);
            let mut p = spc.in_octave(4);
            if i > 0 && p.semitones() < out[i - 1].semitones() {
                p = p + Interval::P8;
            }
            out.push(p);
        }
        out
    };

    let mut out = Vec::with_capacity(8);
    let p = parent.pcs();

    // 4 Major Triads: lower each parent note p[i] by 1 -> root = (p[i] + 11) % 12, triad = {root, root+4, root+7}
    for &p_pc in &p {
        let root_pc = (p_pc + 11) % 12;
        let pcs = [root_pc, (root_pc + 4) % 12, (root_pc + 7) % 12];
        let root_spc = SpelledPitchClass::from_chroma(root_pc, SpellingPreference::Neutral);
        let rel = (root_pc + 12 - r_pc) % 12;
        let mut voicing = vec![bass.to_string(), tritone_3.to_string(), tritone_7.to_string()];
        for tp in build_triad_pitches(pcs) {
            voicing.push(tp.to_string());
        }
        out.push(DiminishedTriad {
            symbol: format!("{root_spc}"),
            direction: TriadDirection::LowerToMajor,
            root_pc,
            pcs,
            upper_structure_label: interval_roman(rel, false).to_string(),
            voicing_over_dom: voicing,
            resolution_voicing: resolution.clone(),
        });
    }

    // 4 Minor Triads: raise each parent note p[i] by 1 -> 5th = (p[i] + 1) % 12, root = (p[i] + 6) % 12, triad = {root, root+3, root+7}
    for &p_pc in &p {
        let root_pc = (p_pc + 6) % 12;
        let pcs = [root_pc, (root_pc + 3) % 12, (root_pc + 7) % 12];
        let root_spc = SpelledPitchClass::from_chroma(root_pc, SpellingPreference::Neutral);
        let rel = (root_pc + 12 - r_pc) % 12;
        let mut voicing = vec![bass.to_string(), tritone_3.to_string(), tritone_7.to_string()];
        for tp in build_triad_pitches(pcs) {
            voicing.push(tp.to_string());
        }
        out.push(DiminishedTriad {
            symbol: format!("{root_spc}m"),
            direction: TriadDirection::RaiseToMinor,
            root_pc,
            pcs,
            upper_structure_label: interval_roman(rel, true).to_string(),
            voicing_over_dom: voicing,
            resolution_voicing: resolution.clone(),
        });
    }

    // Sort cleanly by relative interval to dom root (Maj first, then Min)
    out.sort_by_key(|t| {
        let dir_ord = if t.direction == TriadDirection::LowerToMajor { 0 } else { 1 };
        let rel = (t.root_pc + 12 - r_pc) % 12;
        (dir_ord, rel)
    });
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ParentHopKind {
    /// Same Diminished Parent (Four Brothers / 6th-Dim internal move)
    SameParent,
    /// +1 mod 3 parent shift (ascending half-step / descending major 3rd — Coltrane / Monk side-slip!)
    StepUpMod3,
    /// -1 mod 3 parent shift (descending half-step / ascending major 3rd — V -> I resolution!)
    StepDownMod3,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParentTransition {
    pub chord: String,
    pub scale_used: String,
    pub parent: DiminishedParent,
    pub hop_from_prev: Option<ParentHopKind>,
    pub commentary: String,
}

/// Map any chord progression into its exact sequence of Diminished Parent hops (`D0 <-> D1 <-> D2`),
/// revealing Coltrane's three-tonic symmetry, Monk's half-step side-slips, and Four-Brothers locks!
pub fn cross_parent_hops(chords: &[Chord]) -> Vec<ParentTransition> {
    let mut out = Vec::with_capacity(chords.len());
    let mut prev: Option<DiminishedParent> = None;

    for c in chords {
        let primary = crate::sixth_dim::map_chord_to_scales(c)
            .into_iter()
            .next()
            .map(|m| m.scale)
            .unwrap_or_else(|| SixthDimScale::major6(c.root));
        let parent = diminished_parent_of(c).unwrap_or_else(|| primary.passing_dim_parent());

        let (hop, commentary) = match prev {
            None => (
                None,
                format!("Anchor in {parent} via {primary}"),
            ),
            Some(p) => {
                let diff = (parent.index() + 3 - p.index()) % 3;
                match diff {
                    0 => (
                        Some(ParentHopKind::SameParent),
                        format!("Shared parent {parent} — Four-Brothers / same-scale glide!"),
                    ),
                    1 => (
                        Some(ParentHopKind::StepUpMod3),
                        format!("{p:?} -> {parent:?} (+1 mod 3: Coltrane M3 / chromatic side-slip)"),
                    ),
                    _ => (
                        Some(ParentHopKind::StepDownMod3),
                        format!("{p:?} -> {parent:?} (-1 mod 3: cadential V->I / descending pivot)"),
                    ),
                }
            }
        };

        out.push(ParentTransition {
            chord: c.to_string(),
            scale_used: primary.to_string(),
            parent,
            hop_from_prev: hop,
            commentary,
        });
        prev = Some(parent);
    }
    out
}
