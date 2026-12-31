//! Integration tests for melody-led nocturnal reharmonization (`barry_core::nocturnal`).

use barry_core::{
    nocturnal_reharm, score_vocal_pocket_clarity, BassNote, CandidateFamily, ClashSeverity,
    LeadMelodyNote, NocturnalMood, NocturnalReharmRequest, PluckPattern, PluckRole,
};

/// Four-bar A-minor vocal line: sustained notes plus one marked passing tone.
fn minor_vocal() -> Vec<LeadMelodyNote> {
    vec![
        LeadMelodyNote::new(0.0, 2.0, 69),
        LeadMelodyNote::new(2.0, 2.0, 72),
        LeadMelodyNote::new(4.0, 4.0, 76),
        LeadMelodyNote::new(8.0, 2.0, 74),
        LeadMelodyNote::new(10.0, 2.0, 72),
        LeadMelodyNote::new(12.0, 1.75, 71),
        LeadMelodyNote::passing(13.75, 0.25, 68),
        LeadMelodyNote::new(14.0, 2.0, 69),
    ]
}

/// `1 -> 2 -> 3 -> 3` bassline in A minor (A1, B1, C2, C2).
fn one_two_three_bass() -> Vec<BassNote> {
    [(0.0, 33u8), (4.0, 35), (8.0, 36), (12.0, 36)]
        .iter()
        .map(|&(o, p)| BassNote {
            onset_beats: o,
            midi_pitch: p,
        })
        .collect()
}

/// Independent re-check: any voiced pitch exactly 1 or 13 semitones from a non-passing note.
fn independent_clashes(voicing: &[u8], melody: &[LeadMelodyNote], start: f64, end: f64) -> usize {
    melody
        .iter()
        .filter(|n| !n.passing && n.onset_beats < end && n.onset_beats + n.duration_beats > start)
        .map(|n| {
            voicing
                .iter()
                .filter(|&&p| {
                    let d = (p as i16 - n.midi_pitch as i16).abs();
                    d == 1 || d == 13
                })
                .count()
        })
        .sum()
}

#[test]
fn multi_bar_minor_melody_has_zero_semitone_or_b9_clashes() {
    for mood in [
        NocturnalMood::NocturnalMinor,
        NocturnalMood::MinorSixthDim,
        NocturnalMood::PhrygianTurnaround,
        NocturnalMood::ExtendedDominant,
    ] {
        let req = NocturnalReharmRequest::new(minor_vocal(), "A", mood);
        let rep = nocturnal_reharm(&req).unwrap();
        assert_eq!(rep.windows.len(), 4);
        assert_eq!(rep.unresolved_windows, 0, "{mood:?}");
        assert_eq!(rep.hard_clash_count, 0, "{mood:?}");
        for w in &rep.windows {
            let sel = w.selected.as_ref().unwrap();
            let end = w.start_beats + w.duration_beats;
            assert_eq!(
                independent_clashes(&sel.voicing, &req.melody, w.start_beats, end),
                0,
                "{mood:?} window {} voicing {:?}",
                w.start_beats,
                sel.voicing
            );
            assert!(sel
                .clash_findings
                .iter()
                .all(|f| f.severity != ClashSeverity::Hard));
        }
    }
}

#[test]
fn every_tonic_stays_clash_free() {
    for tonic in ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"] {
        let mel: Vec<LeadMelodyNote> = [(0.0, 4.0, 64u8), (4.0, 4.0, 67), (8.0, 4.0, 71)]
            .iter()
            .map(|&(o, d, p)| LeadMelodyNote::new(o, d, p))
            .collect();
        let req = NocturnalReharmRequest::new(mel, tonic, NocturnalMood::NocturnalMinor);
        let rep = nocturnal_reharm(&req).unwrap();
        assert_eq!(rep.hard_clash_count, 0, "tonic {tonic}");
        for w in &rep.windows {
            if let Some(s) = &w.selected {
                assert_eq!(
                    independent_clashes(
                        &s.voicing,
                        &req.melody,
                        w.start_beats,
                        w.start_beats + w.duration_beats
                    ),
                    0,
                    "tonic {tonic}"
                );
            }
        }
    }
}

#[test]
fn fixed_one_two_three_bassline_is_honored_exactly() {
    let mut req = NocturnalReharmRequest::new(minor_vocal(), "A", NocturnalMood::NocturnalMinor);
    req.bass = one_two_three_bass();
    let rep = nocturnal_reharm(&req).unwrap();
    assert!(rep.bass_constraints_satisfied);
    let basses: Vec<u8> = rep
        .windows
        .iter()
        .map(|w| w.selected.as_ref().unwrap().voicing[0])
        .collect();
    assert_eq!(basses, vec![33, 35, 36, 36]);
    for w in &rep.windows {
        assert!(w.selected.as_ref().unwrap().bass_is_fixed);
    }
    assert_eq!(rep.hard_clash_count, 0);
}

#[test]
fn selected_voicings_leave_the_vocal_pocket_open() {
    let mut req = NocturnalReharmRequest::new(minor_vocal(), "A", NocturnalMood::MinorSixthDim);
    req.bass = one_two_three_bass();
    let rep = nocturnal_reharm(&req).unwrap();
    for w in &rep.windows {
        let s = w.selected.as_ref().unwrap();
        assert!(s.pocket.has_sub_bass, "{:?}", s.voicing);
        assert!(s.pocket.has_chest_anchor, "{:?}", s.voicing);
        assert_eq!(s.pocket.mid_cluster_penalty, 0.0, "{:?}", s.voicing);
        // Close mid-register drop-2 style voicing of the same pitch classes is muddier.
        let muddy = [48u8, 52, 55, 59, 62];
        let m = score_vocal_pocket_clarity(&muddy, None, &w.active_melody_pitches, None);
        assert!(s.pocket.score > m.score, "{} vs {}", s.pocket.score, m.score);
    }
    assert!(rep.mean_pocket_clarity > 80.0, "{}", rep.mean_pocket_clarity);
}

#[test]
fn nocturnal_minor_avoids_bright_major_tonic() {
    let req = NocturnalReharmRequest::new(minor_vocal(), "A", NocturnalMood::NocturnalMinor);
    let rep = nocturnal_reharm(&req).unwrap();
    for w in &rep.windows {
        let s = w.selected.as_ref().unwrap();
        assert_ne!(s.family, CandidateFamily::MajorTonic);
        let major_tonic = s.root_pc == 9
            && s.chord_pitch_classes.iter().any(|p| p == "A")
            && s.chord_pitch_classes.iter().any(|p| p == "Db");
        assert!(!major_tonic, "{} is a bright major tonic", s.label);
    }
}

#[test]
fn phrygian_mood_pivots_bii_over_dominant_bass() {
    let mut req = NocturnalReharmRequest::new(
        vec![LeadMelodyNote::new(0.0, 4.0, 74)],
        "A",
        NocturnalMood::PhrygianTurnaround,
    );
    req.bass = vec![BassNote {
        onset_beats: 0.0,
        midi_pitch: 40,
    }];
    let rep = nocturnal_reharm(&req).unwrap();
    let s = rep.windows[0].selected.as_ref().unwrap();
    assert_eq!(s.family, CandidateFamily::PhrygianTurnaround, "{}", s.label);
    assert_eq!(s.voicing[0], 40);
}

#[test]
fn unavoidable_clash_is_reported_not_silently_accepted() {
    // A fixed bass one semitone under a held melody note can never be made clean.
    let mut req = NocturnalReharmRequest::new(
        vec![LeadMelodyNote::new(0.0, 4.0, 41)],
        "A",
        NocturnalMood::NocturnalMinor,
    );
    req.bass = vec![BassNote {
        onset_beats: 0.0,
        midi_pitch: 40,
    }];
    let rep = nocturnal_reharm(&req).unwrap();
    assert_eq!(rep.unresolved_windows, 1);
    assert!(rep.windows[0].selected.is_none());
    assert!(rep.windows[0].rejected_count > 0);
}

#[test]
fn pattern_realization_ee_and_ah_silences_downbeats_except_phrase_start() {
    let mut req = NocturnalReharmRequest::new(minor_vocal(), "A", NocturnalMood::NocturnalMinor);
    req.pattern = Some(PluckPattern::EeAndAhOffbeat);
    let rep = nocturnal_reharm(&req).unwrap();
    assert!(!rep.pluck_events.is_empty());
    for e in &rep.pluck_events {
        if e.onset_beats.fract() == 0.0 {
            assert_eq!(e.onset_beats, 0.0);
            assert_eq!(e.role, PluckRole::Anchor);
        }
    }
    let beat_four: Vec<_> = rep
        .pluck_events
        .iter()
        .filter(|e| e.onset_beats >= 4.0 && e.onset_beats < 4.25)
        .collect();
    assert!(beat_four.is_empty(), "downbeat of bar 2 must be silent");
}

#[test]
fn reharm_is_deterministic_and_request_round_trips_json() {
    let json = r#"{
        "melody": [
            {"onset_beats": 0.0, "duration_beats": 4.0, "midi_pitch": 69},
            {"onset_beats": 4.0, "duration_beats": 4.0, "midi_pitch": 72, "passing": false}
        ],
        "tonic": "A",
        "mood": "phrygian_turnaround",
        "pattern": "two_step",
        "bass": [{"onset_beats": 0.0, "midi_pitch": 33}, {"onset_beats": 4.0, "midi_pitch": 35}]
    }"#;
    let req: NocturnalReharmRequest = serde_json::from_str(json).unwrap();
    assert_eq!(req.pattern, Some(PluckPattern::TwoStepPluck));
    let a = nocturnal_reharm(&req).unwrap();
    let b = nocturnal_reharm(&req).unwrap();
    assert_eq!(a, b);
    assert!(a.pluck_events.iter().any(|e| e.onset_beats == 1.5));
    let again: NocturnalReharmRequest =
        serde_json::from_str(&serde_json::to_string(&req).unwrap()).unwrap();
    assert_eq!(again, req);
}
