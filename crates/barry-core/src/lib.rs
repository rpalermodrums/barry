//! `barry-core` — Pure-Rust Barry Harris harmonic and melodic superset built atop `amadeus-core`.
//!
//! Covers both pillars in tandem:
//! - Harmonic: Chromatic Genesis, 3 Diminished Parents, 16-vertex Q4 Hypercube,
//!   Four Brothers, 4 Scales of Chords, Chord-to-Scale Mapping (Important Minor /
//!   Tritone's Minor), 1/2/3-Note Borrowing, Static-Melody Inner Movement, Contrary Motion,
//!   Guitar Drop-2/Drop-3 Cycles, & Viterbi DP Harmonizer.
//! - Melodic: Verified Rhythmic Parity Half-Step Engine, Octave-Drop Pivots,
//!   Parent Diminished Arpeggios, Chords-Up/Scale-Down, 5-4-3-2 Degree Triggers,
//!   Barline Guide-Tone Enclosures, 3-Part Jazz Trio Arrangement, & Built-In Standards Corpus.

#![forbid(unsafe_code)]

pub use amadeus_core as amadeus;

pub mod analysis;
pub mod borrowing;
pub mod error;
pub mod genesis;
pub mod melody;
pub mod movement;
pub mod reharm;
pub mod sixth_dim;
pub mod standards;

pub use analysis::{
    analyze_progression, audit_melody, MelodyAuditReport, ProgressionAnalysis, SpanAnalysis,
};
pub use borrowing::{
    all_borrows, borrow, expand_static_chord, explain_as_borrow, BorrowExplanation,
    BorrowedVoicing, StepDir,
};
pub use error::BarryError;
pub use genesis::{
    are_brothers, diminished_parent_of, four_brothers, DiminishedHypercube, DiminishedParent,
    HypercubeVertexClass, WholeToneFamily,
};
pub use melody::{
    build_trio_arrangement, chords_up_scale_down, descend_with_half_steps,
    diminished_arpeggio_on_dom, enclose, generate_bebop_line, pattern_5432, pivot_arpeggio,
    valid_half_step_rules, AnnotatedPitch, BebopLine, BebopPhrase, BebopScaleFamily,
    EnclosurePattern, HalfStepRuleSpec, ToneRole, TrioArrangement,
};
pub use movement::{
    contrary_motion_cycle, guitar_drop_cycle, harmonize_melody, move_under_melody, move_voices,
    reduce_voices, step_contrary, step_parallel, HarmonizeConfig, HarmonizationResult,
    HarmonizedSlice, Texture,
};
pub use reharm::{reharmonize_progression, ReharmCandidate, ReharmTechnique};
pub use sixth_dim::{
    important_minor, map_chord_to_scales, tritones_minor, DegreeRole, MappingRole, ScaleMapping,
    SixthDimKind, SixthDimScale, SpreadKind,
};
pub use standards::{builtin_standards, lookup_standard, JazzStandard};
