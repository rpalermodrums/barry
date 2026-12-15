//! Chromatic Genesis (1 Chromatic -> 2 Whole-Tone -> 3 Diminished Parents -> 6 Tritones)
//! and the 16-vertex Q4 Diminished Hypercube theorem.

use std::fmt;

use amadeus_core::{Alteration, Chord, ChordQuality, PCSet, SpelledPitchClass, SpellingPreference};
use serde::{Deserialize, Serialize};

/// The two whole-tone cosets of 2Z_12 ("Parents" in Barry Harris's Chromatic Genesis).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WholeToneFamily {
    /// `{C, D, E, F#, Ab, Bb}` = `{0, 2, 4, 6, 8, 10}`
    W0,
    /// `{Db, Eb, F, G, A, B}` = `{1, 3, 5, 7, 9, 11}`
    W1,
}

impl WholeToneFamily {
    pub const fn pcset(self) -> PCSet {
        match self {
            WholeToneFamily::W0 => PCSet::from_mask(0b0101_0101_0101),
            WholeToneFamily::W1 => PCSet::from_mask(0b1010_1010_1010),
        }
    }
}

/// The three unique fully diminished 7th chords (cosets of 3Z_12 — "Mother Chords").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DiminishedParent {
    /// `{C, Eb, Gb, A}` = `{0, 3, 6, 9}`
    D0 = 0,
    /// `{Db, E, G, Bb}` = `{1, 4, 7, 10}`
    D1 = 1,
    /// `{D, F, Ab, B}` = `{2, 5, 8, 11}`
    D2 = 2,
}

impl DiminishedParent {
    pub const ALL: [Self; 3] = [Self::D0, Self::D1, Self::D2];

    pub const fn from_pc(pc: u8) -> Self {
        match pc % 3 {
            0 => Self::D0,
            1 => Self::D1,
            _ => Self::D2,
        }
    }

    pub const fn index(self) -> u8 {
        self as u8
    }

    pub const fn pcs(self) -> [u8; 4] {
        let base = self.index();
        [base, base + 3, base + 6, base + 9]
    }

    pub fn pcset(self) -> PCSet {
        PCSet::from_pcs(self.pcs())
    }

    /// Split into the 2 notes drawn from `W0` and the 2 notes drawn from `W1`.
    pub fn whole_tone_split(self) -> (PCSet, PCSet) {
        let me = self.pcset();
        (me & WholeToneFamily::W0.pcset(), me & WholeToneFamily::W1.pcset())
    }

    /// Lower any 1 note by a half-step -> the 4 Dominant 7th chords ("Family of Four Brothers").
    pub fn dominant_family(self) -> [Chord; 4] {
        let p = self.pcs();
        let make = |idx: usize| -> Chord {
            let root_pc = (p[idx] + 11) % 12;
            Chord::new(
                SpelledPitchClass::from_chroma(root_pc, SpellingPreference::Neutral),
                ChordQuality::Dominant7,
            )
        };
        [make(0), make(1), make(2), make(3)]
    }

    /// Raise any 1 note by a half-step -> 4 Minor 6th chords (equivalently m7b5).
    /// Raising note `x` turns `{x, x+3, x+6, x+9}` into `{x+1, x+3, x+6, x+9}` = `(x+6)m6` (5th is `x+1`).
    pub fn minor6_family(self) -> [Chord; 4] {
        let p = self.pcs();
        let make = |idx: usize| -> Chord {
            // Root of the resulting m6 chord is a tritone away from the raised note
            let root_pc = (p[idx] + 6) % 12;
            Chord::new(
                SpelledPitchClass::from_chroma(root_pc, SpellingPreference::Neutral),
                ChordQuality::Minor6,
            )
        };
        [make(0), make(1), make(2), make(3)]
    }

    /// Lower any 2 adjacent notes by a half-step -> 4 Major 6th chords.
    pub fn major6_family_lower(self) -> [Chord; 4] {
        let p = self.pcs();
        let make = |idx: usize| -> Chord {
            // Lowering p[idx] and p[(idx+3)%4] gives Maj6 rooted at p[idx]-1
            let root_pc = (p[idx] + 11) % 12;
            Chord::new(
                SpelledPitchClass::from_chroma(root_pc, SpellingPreference::Neutral),
                ChordQuality::Major6,
            )
        };
        [make(0), make(1), make(2), make(3)]
    }

    /// Lower 2 tritone-opposite notes by a half-step -> 2 Dominant 7b5 chords (each T6-symmetric).
    pub fn dom7b5_family(self) -> [Chord; 2] {
        let p = self.pcs();
        let make = |idx: usize| -> Chord {
            let root_pc = (p[idx] + 11) % 12;
            let mut c = Chord::new(
                SpelledPitchClass::from_chroma(root_pc, SpellingPreference::Neutral),
                ChordQuality::Dominant7,
            );
            c.alterations.insert(Alteration::Flat5);
            c
        };
        [make(0), make(1)]
    }

    /// Transform this diminished parent by raising bits in `raise_mask` and lowering bits in `lower_mask` (`0..16`).
    pub fn transform(self, raise_mask: u8, lower_mask: u8) -> PCSet {
        let p = self.pcs();
        let mut out = PCSet::EMPTY;
        for (i, &p_pc) in p.iter().enumerate() {
            let bit = 1u8 << i;
            let mut pc = p_pc;
            if (raise_mask & bit) != 0 {
                pc = (pc + 1) % 12;
            } else if (lower_mask & bit) != 0 {
                pc = (pc + 11) % 12;
            }
            out = out.with_pc(pc);
        }
        out
    }
}

impl fmt::Display for DiminishedParent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiminishedParent::D0 => write!(f, "D0 (C°7: C Eb Gb A)"),
            DiminishedParent::D1 => write!(f, "D1 (Db°7: Db E G Bb)"),
            DiminishedParent::D2 => write!(f, "D2 (D°7: D F Ab B)"),
        }
    }
}

/// Find the parent diminished 7th chord whose 1-note lowering produces `dom7` (i.e. `{3, 5, b7, b9}`).
pub fn diminished_parent_of(chord: &Chord) -> Option<DiminishedParent> {
    if !matches!(
        chord.quality,
        ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4
    ) {
        return None;
    }
    // Lowering root+1 yields root => parent contains root+1
    Some(DiminishedParent::from_pc((chord.root.chroma() + 1) % 12))
}

/// Return Barry Harris's "Family of Four Dominants" (Four Brothers) sharing the same diminished parent.
pub fn four_brothers(chord: &Chord) -> Option<[Chord; 4]> {
    Some(diminished_parent_of(chord)?.dominant_family())
}

/// True if two dominant chords belong to the same Family of Four Brothers (roots separated by 0, 3, 6, or 9 semitones).
pub fn are_brothers(a: &Chord, b: &Chord) -> bool {
    match (diminished_parent_of(a), diminished_parent_of(b)) {
        (Some(pa), Some(pb)) => pa == pb,
        _ => false,
    }
}

/// Classification of every vertex in the 16-vertex Q4 hypercube interleaving with a passing diminished chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HypercubeVertexClass {
    DimLow,
    Minor6,
    Major6,
    Dom7b5,
    Dom7,
    DimHigh,
}

/// The complete 16-vertex 4-bit hypercube `Q4 = {0, 1}^4` of all 4-note chords strictly
/// interleaving 1-to-1 with a fixed passing diminished chord `passing_dim`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DiminishedHypercube {
    pub passing_dim: DiminishedParent,
}

impl DiminishedHypercube {
    pub const fn new(passing_dim: DiminishedParent) -> Self {
        Self { passing_dim }
    }

    /// The `0`-bit diminished chord (1 semitone above each tone of `passing_dim`).
    pub const fn low_dim(self) -> DiminishedParent {
        DiminishedParent::from_pc((self.passing_dim.index() + 1) % 3)
    }

    /// The `1`-bit diminished chord (2 semitones above each tone of `passing_dim`).
    pub const fn high_dim(self) -> DiminishedParent {
        DiminishedParent::from_pc((self.passing_dim.index() + 2) % 3)
    }

    /// Pitch-class set for vertex `bits in 0..16`.
    pub fn vertex_pcset(self, bits: u8) -> PCSet {
        let lo = self.low_dim().pcs();
        let hi = self.high_dim().pcs();
        // Pair each gap i: lo[i] (bit=0) vs hi[i] (bit=1) where hi[i] = (lo[i] + 1) % 12
        let mut pcs = PCSet::EMPTY;
        for (i, &lo_pc) in lo.iter().enumerate() {
            let pc = if (bits & (1 << i)) == 0 {
                lo_pc
            } else {
                (lo_pc + 1) % 12
            };
            let _ = hi; // hi is guaranteed to be { (lo[i]+1)%12 }
            pcs = pcs.with_pc(pc);
        }
        pcs
    }

    /// Locate a 4-note pitch-class set inside this hypercube, returning its 4-bit address `0..16`.
    pub fn vertex_of(self, pcs: PCSet) -> Option<u8> {
        if pcs.len() != 4 || !(pcs & self.passing_dim.pcset()).is_empty() {
            return None;
        }
        let lo = self.low_dim().pcs();
        let mut bits = 0u8;
        for (i, &p0) in lo.iter().enumerate() {
            let p1 = (p0 + 1) % 12;
            match (pcs.contains(p0), pcs.contains(p1)) {
                (true, false) => {}
                (false, true) => bits |= 1 << i,
                _ => return None,
            }
        }
        Some(bits)
    }

    /// Classify any vertex `bits in 0..16` into its exact Barry Harris chord family and canonical `Chord`.
    pub fn classify_vertex(self, bits: u8) -> (HypercubeVertexClass, Chord) {
        let b = bits & 0x0F;
        let lo = self.low_dim().pcs();
        let spc = |pc: u8| SpelledPitchClass::from_chroma(pc, SpellingPreference::Neutral);

        match b.count_ones() {
            0 => (
                HypercubeVertexClass::DimLow,
                Chord::new(spc(lo[0]), ChordQuality::Diminished7),
            ),
            4 => (
                HypercubeVertexClass::DimHigh,
                Chord::new(spc((lo[0] + 1) % 12), ChordQuality::Diminished7),
            ),
            1 => {
                // Raised bit i => m6 rooted at (lo[i] + 6) % 12 (whose 5th is lo[i]+1)
                let i = b.trailing_zeros() as usize;
                let root_pc = (lo[i] + 6) % 12;
                (
                    HypercubeVertexClass::Minor6,
                    Chord::new(spc(root_pc), ChordQuality::Minor6),
                )
            }
            3 => {
                // Unset bit i => Dom7 rooted at lo[i] (lowered from lo[i]+1)
                let unset = (!b) & 0x0F;
                let i = unset.trailing_zeros() as usize;
                let root_pc = lo[i];
                (
                    HypercubeVertexClass::Dom7,
                    Chord::new(spc(root_pc), ChordQuality::Dominant7),
                )
            }
            2 => {
                // Opposite bits: 0b0101 (5) or 0b1010 (10) => Dom7b5!
                if b == 0b0101 || b == 0b1010 {
                    let i = if b == 0b0101 { 1 } else { 0 };
                    let mut c = Chord::new(spc(lo[i]), ChordQuality::Dominant7);
                    c.alterations.insert(Alteration::Flat5);
                    (HypercubeVertexClass::Dom7b5, c)
                } else {
                    // Two adjacent bits set: e.g. 0b0110 (bits 1,2 set, bits 0,3 unset) -> C6 rooted at lo[0]
                    // Find gap i where bit i is 0 and bit (i+1)%4 is 1 => root is lo[i]!
                    let mut root_idx = 0;
                    for i in 0..4 {
                        let cur = (b >> i) & 1;
                        let nxt = (b >> ((i + 1) % 4)) & 1;
                        if cur == 0 && nxt == 1 {
                            root_idx = i;
                            break;
                        }
                    }
                    (
                        HypercubeVertexClass::Major6,
                        Chord::new(spc(lo[root_idx]), ChordQuality::Major6),
                    )
                }
            }
            _ => unreachable!(),
        }
    }

    /// Four single-semitone voice-leading neighbors of vertex `bits`: `(neighbor_bits, moved_gap, delta_semitones)`.
    pub fn neighbors(self, bits: u8) -> [(u8, u8, i8); 4] {
        let b = bits & 0x0F;
        let edge = |i: u8| {
            let nb = b ^ (1 << i);
            let delta = if (b & (1 << i)) == 0 { 1 } else { -1 };
            (nb, i, delta)
        };
        [edge(0), edge(1), edge(2), edge(3)]
    }

    /// Minimal single-semitone voice-leading path between two vertices in `Q4`.
    pub fn shortest_path(self, from: u8, to: u8) -> Vec<u8> {
        let mut cur = from & 0x0F;
        let target = to & 0x0F;
        let mut path = vec![cur];
        for i in 0..4 {
            let bit = 1u8 << i;
            if (cur & bit) != (target & bit) {
                cur ^= bit;
                path.push(cur);
            }
        }
        path
    }
}
