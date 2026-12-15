//! Adversarial `proptest!` Parser & Symbolic Guard Fuzzing Gate for `barry-core` (Wave 5E.1).
//!
//! Hammers every text parser, chart importer, movement DSL evaluator, voicing X-Ray coach,
//! Dual-Geometry analyzer, GTTM reducer, and ADR-010 expressive sidecar guard with arbitrary
//! random inputs — proving **0 panics, 0 hangs, and strict safety invariants**.

use barry_core::{
    dual_geometry_frame, eval_movement_pattern, parse_custom_chart, parse_improvisor_ls,
    parse_ireal_url, reduce_dual_lens_hierarchy, validate_sidecar_output, xray_polyphonic_voicing,
    ExpressiveSidecarRequest, ExpressiveSidecarResponse, SidecarNoteEvent, SixthDimScale,
    SpreadKind,
};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn fuzz_parse_custom_chart_never_panics(input in "\\PC{0,256}") {
        let _ = parse_custom_chart(&input);
    }

    #[test]
    fn fuzz_parse_ireal_url_never_panics(input in "\\PC{0,256}") {
        let _ = parse_ireal_url(&input);
        let prefixed = format!("irealb://{input}");
        let _ = parse_ireal_url(&prefixed);
    }

    #[test]
    fn fuzz_parse_improvisor_ls_never_panics(input in "\\PC{0,256}") {
        let _ = parse_improvisor_ls(&input);
    }

    #[test]
    fn fuzz_eval_movement_pattern_never_panics(pattern in "\\PC{0,128}") {
        let scale = SixthDimScale::major6(amadeus_core::SpelledPitchClass::C);
        let start = scale.chord_at(0, SpreadKind::Drop2, 4);
        let _ = eval_movement_pattern(&start, &scale, &pattern);
    }

    #[test]
    fn fuzz_xray_polyphonic_voicing_never_panics(
        notes in prop::collection::vec(0u8..=127u8, 0..16),
        ctx in prop::option::of("\\PC{0,24}"),
        nxt in prop::option::of("\\PC{0,24}"),
    ) {
        let rep = xray_polyphonic_voicing(&notes, ctx.as_deref(), nxt.as_deref());
        prop_assert!(!rep.note_names.is_empty());
        prop_assert!(rep.dim_parent_index <= 2);
    }

    #[test]
    fn fuzz_dual_geometry_and_reduction_never_panic(
        chord in "\\PC{0,32}",
        key in "\\PC{0,24}",
        threshold in -2.0f64..3.0f64,
    ) {
        let _ = dual_geometry_frame(&chord, &key, None);
        let _ = reduce_dual_lens_hierarchy(&chord, threshold);
    }

    #[test]
    fn fuzz_validate_sidecar_output_always_enforces_pitch_invariance(
        base_pitch in 36u8..=96u8,
        mutated_pitch in 0u8..=127u8,
        drift in -5.0f64..5.0f64,
        vel in 0u8..=255u8,
        micro_ms in -200.0f64..200.0f64,
        swing in -1.0f64..2.0f64,
    ) {
        let req = ExpressiveSidecarRequest {
            protocol_version: "barry-expressive/1.0".into(),
            tempo_bpm: 140.0,
            style: "bebop".into(),
            chord_symbols: vec!["C6".into()],
            notes: vec![SidecarNoteEvent {
                pitch_midi: base_pitch,
                start_beat: 1.0,
                duration_beats: 0.5,
                velocity: 84,
                micro_offset_ms: 0.0,
            }],
        };
        let resp = ExpressiveSidecarResponse {
            engine: "fuzz-adversary".into(),
            notes: vec![SidecarNoteEvent {
                pitch_midi: mutated_pitch,
                start_beat: 1.0 + drift,
                duration_beats: 0.5,
                velocity: vel,
                micro_offset_ms: micro_ms,
            }],
            swing_ratio: swing,
            confidence: 0.5,
        };
        let guard = validate_sidecar_output(&req, &resp);
        // Hard invariant: sanitized output ALWAYS preserves exact symbolic MIDI pitch & safe bounds!
        prop_assert_eq!(guard.sanitized_notes.len(), 1);
        prop_assert_eq!(guard.sanitized_notes[0].pitch_midi, base_pitch);
        prop_assert!((1..=127).contains(&guard.sanitized_notes[0].velocity));
        prop_assert!((-45.0..=45.0).contains(&guard.sanitized_notes[0].micro_offset_ms));
        if mutated_pitch != base_pitch {
            prop_assert!(!guard.accepted);
        }
    }
}
