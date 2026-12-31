//! `barry-core` — Pure-Rust Barry Harris harmonic and melodic superset built atop `amadeus-core`.
//!
//! Covers both harmonic and melodic pillars in tandem across 38 public modules:
//! - Harmonic: Chromatic Genesis, 3 Diminished Parents, 16-vertex Q4 Hypercube,
//!   Full Bipolar `{-1, 0, +1}^4` Lattice, Monk Retained-Borrow Universal Voicing X-Ray,
//!   Four Brothers, 4 Scales of Chords, 4 Minors & 8 Upper-Structure Triads of a Dominant,
//!   Cross-Parent Modulation Graph (`D0 <-> D1 <-> D2`), 1/2/3-Note Borrowing,
//!   Jazz Voicing Dictionary (Shell / Drop-2 / Drop-3 / Rootless A&B / Quartal / Bud Powell),
//!   Static-Melody Inner Movement, Strudel/Alda Movement Mini-DSL, & Viterbi DP Harmonizer.
//! - Ensemble, Improvisation & Interop: Endless Jazz Radio (`jam`), 6-candidate `TasteCritic`,
//!   5-Horn Supersax Block Soli, Weimar Jazzomat MLU Fingerprinting, Impro-Visor PCFG Grammars
//!   & 12-Cell Vault, Reactive Trading-4s Practice Partner, Dual-Lens `amadeus` vs `barry` Audit,
//!   and bidirectional `irealb://` & Impro-Visor `.ls` chart interop.

#![forbid(unsafe_code)]

pub use amadeus_core as amadeus;

pub mod analysis;
pub mod benchmark;
pub mod borrowing;
pub mod chart;
pub mod chart_interop;
pub mod dual_lens;
pub mod ensemble;
pub mod error;
pub mod expressive;
pub mod genesis;
pub mod geometry;
pub mod grammar;
pub mod guitar;
pub mod jam;
pub mod jam_room;
pub mod lattice;
pub mod melody;
pub mod monograph;
pub mod motif_memory;
pub mod movement;
pub mod nocturnal;
pub mod piano_masters;
pub mod plug_gui;
pub mod practice;
pub mod prolongation;
pub mod reharm;
pub mod rosetta;
pub mod sixth_dim;
pub mod solo_piano;
pub mod soloist;
pub mod standards;
pub mod taste;
pub mod theory;
pub mod trainer;
pub mod voicing_xray;
pub mod voicings;
pub mod weimar;
pub mod workshop;

pub use analysis::{
    analyze_progression, audit_melody, MelodyAuditReport, ProgressionAnalysis, SpanAnalysis,
};
pub use benchmark::{
    run_dual_lens_corpus_benchmark, CorpusBenchmarkReport, CorpusIdiomMetrics,
};
pub use borrowing::{
    all_borrows, borrow, expand_static_chord, explain_as_borrow, BorrowExplanation,
    BorrowedVoicing, StepDir,
};
pub use chart::{
    builtin_chart_templates, parse_custom_chart, ChartBarXray, ChartTemplate, CustomChart,
};
pub use chart_interop::{
    export_improvisor_ls, export_ireal_url, obfusc50, parse_improvisor_ls,
    parse_improvisor_ls_with_melody, parse_ireal_url, percent_decode, percent_encode,
    IREAL_OBFUSC_PREFIX,
};
pub use dual_lens::{
    builtin_dual_lens_benchmarks, compare_chart_dual_lens, compare_notes_dual_lens,
    compare_progression_dual_lens, DualLensBar, DualLensBenchmark, DualLensParsimony,
    DualLensReport, LensRelation,
};
pub use ensemble::{
    apply_frontline_arrangement, harmonize_barry_horn_below, harmonize_five_horn_supersax,
    FrontlineArrangement, FrontlineMode,
};
pub use error::BarryError;
pub use expressive::{
    apply_adaptive_swing_to_beat, compute_reactive_comping, empirical_swing_ratio,
    format_swing_ratio, instrument_groove_profile, validate_sidecar_output,
    DeterministicFallbackEngine, ExpressiveEngine, ExpressiveSidecarRequest,
    ExpressiveSidecarResponse, GrooveRole, InstrumentGrooveProfile, ReactiveBandAdvice,
    SidecarGuardReport, SidecarNoteEvent, EMPIRICAL_SWING_CURVE,
};
pub use genesis::{
    are_brothers, diminished_parent_of, four_brothers, DiminishedHypercube, DiminishedParent,
    HypercubeVertexClass, WholeToneFamily,
};
pub use geometry::{
    dual_geometry_frame, dual_geometry_progression, BorrowArrow, DualGeometryFrame,
    DualGeometryProgression, Q4HypercubeGeometry, Q4VertexSummary, SpiralArrayGeometry,
    SpiralPitchPoint, TonnetzGeometry, TonnetzPoint,
};
pub use grammar::{
    builtin_bebop_cells, builtin_jazz_grammars, generate_pcfg_solo, learn_grammar_from_notes,
    realize_cell_over_chord, AbstractRole, AbstractToken, BebopCell, CellContext, GrammarRule,
    GrammarSymbol, JazzGrammar, Slope,
};
pub use guitar::{
    solve_barry_guitar_voicings, GuitarBarryGrip, GuitarBarryStudy, GuitarDropType,
    GuitarStringSet, GUITAR_OPEN_MIDI, MAX_GUITAR_FRET,
};
pub use jam::{
    generate_ballad_rubato, generate_concert_arrangement, generate_jam_bar_slice,
    generate_jam_chorus, generate_jam_chorus_for_standard, midi_channel_for_voice, BarSliceEvent,
    CompingStyle, ConcertArrangement, ConcertSection, ConcertSectionKind, JamBarSlice, JamChorus,
    JamCue, JamNote, JamRequest, MinorSixthDimFlavor, ProgressionBarInfo, SamplerPadInfo, SoloMode,
};
pub use jam_room::{jam_room_bar_frame, JamRoomBarFrame, JamRoomPeer, RecordedRoomNote};
pub use lattice::{
    cross_parent_hops, dominant_eight_triads, dominant_four_minors, DiminishedTriad,
    DominantMinorColor, DominantMinorRole, ParentHopKind, ParentTransition, TriadDirection,
};
pub use melody::{
    all_5432_phrases, build_trio_arrangement, chords_up_scale_down, chromatic_scale_rule,
    descend_with_half_steps, diminished_arpeggio_on_dom, enclose, generate_bebop_line,
    pattern_5432, pivot_arpeggio, valid_half_step_rules, AnnotatedPitch, BebopLine, BebopPhrase,
    BebopScaleFamily, EnclosurePattern, HalfStepRuleSpec, ToneRole, TrioArrangement,
};
pub use monograph::{
    analyze_monograph_work, parse_byo_corpus_works, run_four_century_monograph,
    run_monograph_with_extra, CorpusMonographReport, MonographEraSummary, MonographWorkMetrics,
};
pub use motif_memory::{
    choose_motif_transform, develop_motif_over_chord, extract_motif_seed, step_motif_memory,
    DevelopedMotifNote, MotifBadge, MotifSeed, MotifState,
    MotifTransform as MotifMemoryTransform,
};
pub use movement::{
    contrary_motion_cycle, eval_movement_pattern, guitar_drop_cycle, harmonize_melody,
    move_under_melody, move_voices, reduce_voices, step_contrary, step_parallel, HarmonizeConfig,
    HarmonizationResult, HarmonizedSlice, Texture,
};
pub use nocturnal::{
    audit_melody_clashes, default_vocal_midi_range, hz_to_midi, nocturnal_reharm,
    realize_pluck_pattern, score_vocal_pocket_clarity, BassNote, CandidateFamily,
    CandidateReport, ClashFinding, ClashKind, ClashSeverity, HarmonicWindow,
    MelodyNote as LeadMelodyNote, MelodyWeight, NocturnalMood, NocturnalReharmReport,
    NocturnalReharmRequest, PluckEvent, PluckOptions, PluckPattern, PluckRole, VocalPocketScore,
    VoicedWindow, WindowReport,
};
pub use piano_masters::{
    beats_to_rational, generate_bass_master_bar, generate_piano_master_bar, BassFeelMode,
    MasterNote, PianoMasterStyle,
};
pub use plug_gui::{
    barry_plug_gui_snapshot, barry_plug_mode_label, render_barry_plug_gui_rgba,
    render_barry_plug_gui_svg, BarryGuiSnapshot,
};
pub use practice::{
    respond_to_player_fours, PlayerNote, PlayerTakeAudit, ReactiveTradeResponse,
};
pub use prolongation::{
    build_dual_lens_hierarchy_from_report, reduce_dual_lens_hierarchy, reduce_dual_lens_timeline,
    BarryProlongationComparison, DualLensHierarchyReport, HierarchyTreeNode, ReducedPlaybackNote,
};
pub use reharm::{reharmonize_progression, ReharmCandidate, ReharmTechnique};
pub use rosetta::{
    augmented_three_majors, augmented_three_minors, classical_rosetta_catalog,
    double_diminished_scale, essential_scale_arpeggios, explain_chord_via_rosetta,
    modal_rosetta_catalog, pretty_chord_waterfall, rhythm_before_notes_demo, AugmentedChildTriad,
    AugmentedParent, ClassicalRosettaEntry, DoubleDiminishedScale, EssentialArpeggio,
    ModalRosettaEntry, PrettyChordStep, RhythmLabMode,
};
pub use sixth_dim::{
    important_minor, map_chord_to_scales, tritones_minor, DegreeRole, MappingRole, ScaleMapping,
    SixthDimKind, SixthDimScale, SpreadKind,
};
pub use solo_piano::{
    arrange_solo_piano, builtin_solo_pieces, harmonize_line_locked_hands, lookup_solo_piece,
    ChordMelodyPiece, MelodyNote, SoloPianoArrangement, SoloPianoSlice, SoloStyle,
};
pub use soloist::{
    improvise_barry_solo, improvise_barry_solo_extended, improvise_barry_solo_with_taste,
    PhraseWindow, SoloStretch, SoloistChorus, SoloistNote, SoloistStyle,
};
pub use standards::{builtin_standards, lookup_standard, JazzStandard};
pub use taste::{
    critique_solo_taste, motif_kernel_library, MotifKernel, MotifTransform, TasteCritique,
    TasteProfile,
};
pub use theory::{
    bipolar_morph, closest_bipolar_origin, explain_any_voicing, monk_voicing_corpus, BipolarClass,
    BipolarMorphResult, BipolarMove, LhAnchorKind, MonkVoicingStudy, RetainedBorrowRub,
    UniversalVoicingProof,
};
pub use trainer::{
    generate_barry_drill, grade_barry_drill, BarryDrill, BarryDrillGrade, DrillChoice,
};
pub use voicing_xray::{xray_polyphonic_voicing, VoicingResolutionCard, VoicingXrayReport};
pub use voicings::{
    voice_chord_style, voice_lead_progression_style, JazzVoicingStyle, VoicedChordSlice,
};
pub use weimar::{
    analyze_chorus_weimar, analyze_solo_weimar, ContourArchetype, MidlevelCategory, MidlevelUnit,
    WeimarArchetypeMatch, WeimarSoloProfile,
};
pub use workshop::{
    barry_chromatic_scale, collapse_ii_v_to_dominant, contrary_split_cycle,
    descend_with_metric_start, four_resolutions_to_tonic, generate_phrased_bebop_line,
    insert_diminished_bridges, put_minor_in_front_of_dominants, sixth_dim_triads,
    sixth_dim_two_voice, triads_up_scale_down, valid_rules_for_metric_start, ChromaticSkipStyle,
    ContrarySplit, HomeResolution, MetricStart, MotionMode, TwoVoiceMode,
};
