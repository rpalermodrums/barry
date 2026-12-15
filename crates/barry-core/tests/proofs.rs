//! Exhaustive mathematical proofs and golden jazz-standard verification for `barry-core`.

use amadeus_core::{
    Chord, Key, Meter, Pitch, Rational, SpelledPitchClass, SpellingPreference, TimedEvent, Timeline,
};
use barry_core::{
    all_5432_phrases, analyze_progression, are_brothers, arrange_solo_piano, audit_melody,
    barry_chromatic_scale, bipolar_morph, build_trio_arrangement, builtin_solo_pieces,
    builtin_standards, chromatic_scale_rule, collapse_ii_v_to_dominant, contrary_motion_cycle,
    contrary_split_cycle, cross_parent_hops, descend_with_half_steps, descend_with_metric_start,
    diminished_arpeggio_on_dom, dominant_eight_triads, dominant_four_minors, explain_any_voicing,
    explain_as_borrow, four_brothers, four_resolutions_to_tonic, generate_bebop_line,
    generate_phrased_bebop_line, guitar_drop_cycle, harmonize_line_locked_hands, harmonize_melody,
    important_minor, insert_diminished_bridges, monk_voicing_corpus, move_under_melody,
    put_minor_in_front_of_dominants, reharmonize_progression, sixth_dim_triads,
    sixth_dim_two_voice, triads_up_scale_down, tritones_minor, valid_half_step_rules,
    BebopScaleFamily, BipolarClass, BipolarMove, ChromaticSkipStyle, ContrarySplit,
    DiminishedHypercube, DiminishedParent, HarmonizeConfig, HypercubeVertexClass, LhAnchorKind,
    MetricStart, MotionMode, SixthDimKind, SixthDimScale, SoloStyle, SpreadKind, TriadDirection,
    TwoVoiceMode,
};

/// Exhaustive 48-vertex proof of the Q4 Diminished Hypercube Theorem across all 3 diminished parents.
#[test]
fn exhaustive_48_vertex_q4_hypercube_theorem() {
    let mut dim_low = 0usize;
    let mut dim_high = 0usize;
    let mut m6 = 0usize;
    let mut maj6 = 0usize;
    let mut dom7b5 = 0usize;
    let mut dom7 = 0usize;

    for parent in DiminishedParent::ALL {
        let cube = DiminishedHypercube::new(parent);
        for bits in 0..16u8 {
            let pcs = cube.vertex_pcset(bits);
            // Strictly disjoint from passing_dim
            assert!((pcs & parent.pcset()).is_empty());
            assert_eq!(pcs.len(), 4);
            // Exact inverse lookup
            assert_eq!(cube.vertex_of(pcs), Some(bits));

            let (cls, chord) = cube.classify_vertex(bits);
            assert_eq!(
                chord.pcset(),
                pcs,
                "classified chord {chord} mismatch for parent {parent} bits {bits:04b}"
            );
            match cls {
                HypercubeVertexClass::DimLow => dim_low += 1,
                HypercubeVertexClass::DimHigh => dim_high += 1,
                HypercubeVertexClass::Minor6 => m6 += 1,
                HypercubeVertexClass::Major6 => maj6 += 1,
                HypercubeVertexClass::Dom7b5 => dom7b5 += 1,
                HypercubeVertexClass::Dom7 => dom7 += 1,
            }
        }
    }

    assert_eq!(dim_low + dim_high, 6);
    assert_eq!(m6, 12);
    assert_eq!(maj6, 12);
    assert_eq!(dom7b5, 6);
    assert_eq!(dom7, 12);
    assert_eq!(dim_low + dim_high + m6 + maj6 + dom7b5 + dom7, 48);
}

/// Exhaustive 12-key proof that ALL 7 diatonic 7th chords of every Major key emerge as
/// exact 0-, 1-, 2-, or 3-note borrows from the passing diminished chord inside Major 6th Diminished.
#[test]
fn exhaustive_12_key_diatonic_borrowing_proof() {
    let expected_from_dim = [1u8, 2, 2, 1, 3, 0, 3]; // Imaj7, ii7, iii7, IVmaj7, V7, vi7, viiø7
    let expected_minimal = [1u8, 2, 2, 1, 1, 0, 1]; // V7 & viiø7 are 1-note borrows from dim7!
    for chroma in 0..12u8 {
        let tonic = SpelledPitchClass::from_chroma(chroma, SpellingPreference::Neutral);
        let key = Key::major(tonic);
        let scale = SixthDimScale::major6(tonic);
        for (idx, (&exp_dim, &exp_min)) in expected_from_dim
            .iter()
            .zip(expected_minimal.iter())
            .enumerate()
        {
            let chord = key.diatonic_seventh((idx + 1) as u8).unwrap();
            let expl = explain_as_borrow(chord.pcset(), &scale).unwrap_or_else(|| {
                panic!("failed to explain {chord} in {scale}")
            });
            assert_eq!(
                expl.borrowed_from_dim_count, exp_dim,
                "dim-borrow count mismatch for {chord} in {scale}"
            );
            assert_eq!(
                expl.borrow_count, exp_min,
                "minimal borrow count mismatch for {chord} in {scale}"
            );
        }
    }
}

/// Verify T6 symmetry of Dominant 7b5 Diminished, Four Brothers, Important Minor, and Tritone's Minor.
#[test]
fn four_brothers_important_minor_and_t6_symmetry() {
    let g7: Chord = "G7".parse().unwrap();
    let db7: Chord = "Db7".parse().unwrap();
    let bb7: Chord = "Bb7".parse().unwrap();
    let e7: Chord = "E7".parse().unwrap();
    let c7: Chord = "C7".parse().unwrap();

    assert!(are_brothers(&g7, &db7));
    assert!(are_brothers(&g7, &bb7));
    assert!(are_brothers(&g7, &e7));
    assert!(!are_brothers(&g7, &c7));
    assert_eq!(four_brothers(&g7).unwrap().len(), 4);

    // Important Minor on G7 = Dm6 Dim; Tritone's Minor on G7 = Abm6 Dim
    assert_eq!(important_minor(&g7).tonic.to_string(), "D");
    assert_eq!(important_minor(&g7).kind, SixthDimKind::Minor6Dim);
    assert_eq!(tritones_minor(&g7).tonic.to_string(), "Ab");

    // C7b5 Dim and Gb7b5 Dim have the exact same 8 pitch classes (T6 symmetry)
    let c7b5 = SixthDimScale::dom7b5(SpelledPitchClass::C);
    let gb7b5 = SixthDimScale::dom7b5(SpelledPitchClass::GB);
    assert_eq!(c7b5.as_scale().pcset(), gb7b5.as_scale().pcset());
    assert_eq!(c7b5.as_scale().pcset().len(), 8);
}

/// Exhaustive rhythmic parity proof across all 12 keys × all scale families × all 7 starting degrees × all valid half-step rules!
#[test]
fn exhaustive_rhythmic_parity_proof() {
    for family in [
        BebopScaleFamily::Dominant,
        BebopScaleFamily::Major,
        BebopScaleFamily::Minor6,
        BebopScaleFamily::Dorian,
    ] {
        for chroma in 0..12u8 {
            let tonic = SpelledPitchClass::from_chroma(chroma, SpellingPreference::Neutral);
            let base = family.base_scale(tonic);
            let mut ct_pcs: Vec<u8> = family
                .chord_tone_degrees()
                .iter()
                .map(|&d| base.degree(d as i32).unwrap().chroma())
                .collect();
            if family == BebopScaleFamily::Major {
                ct_pcs.push(base.degree(7).unwrap().chroma());
            }

            for deg in 1..=7u8 {
                let start_spc = base.degree(deg as i32).unwrap();
                let start_pitch = start_spc.in_octave(5);
                let rules = valid_half_step_rules(family, deg).unwrap();
                assert!(!rules.is_empty());

                for rule in rules {
                    // Use 17 notes (2 octaves): for 1-HS rules from chord tones, 100% of downbeats are chord tones!
                    // For 0-HS rules from non-chord tones (like deg 6), parity locks immediately after crossing 1->b7 (or 6->5)
                    // and hits chord tones on every downbeat in the resolution half of the first octave.
                    let phrase = descend_with_half_steps(
                        tonic,
                        family,
                        start_pitch,
                        17,
                        Some(rule.half_step_count),
                    )
                    .unwrap();

                    if rule.start_is_chord_tone && rule.half_step_count == 1 {
                        // Strict 100% lock on EVERY downbeat across two full octaves!
                        assert!(
                            (phrase.downbeat_chord_tone_ratio - 1.0).abs() < 1e-9,
                            "1-HS parity must be 100% for {tonic} {family:?} deg={deg}: got {}",
                            phrase.downbeat_chord_tone_ratio
                        );
                    } else {
                        // Every valid Barry Harris rule must land strong chord tones on downbeats
                        let evs = phrase.timeline.events();
                        let downbeat_hits = evs
                            .iter()
                            .step_by(2)
                            .filter(|e| ct_pcs.contains(&e.value.pitch.chroma()))
                            .count();
                        assert!(
                            downbeat_hits >= 4,
                            "expected >= 4 chord-tone downbeats across 2 octaves for {tonic} {family:?} deg={deg} hs={}, got {downbeat_hits}",
                            rule.half_step_count
                        );
                    }
                }
            }
        }
    }
}

/// Golden Jazz Standard Test: Autumn Leaves / Rhythm Changes ii-V-I harmonization + bebop solo + audit + reharm.
#[test]
fn golden_ii_v_i_harmonization_bebop_line_and_audit() {
    let prog = Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::from_int(4), "Dm7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(4), Rational::from_int(4), "G7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "Cmaj7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(12), Rational::from_int(4), "A7alt".parse::<Chord>().unwrap()),
    ]);

    let analysis = analyze_progression(&prog);
    assert_eq!(analysis.spans.len(), 4);
    assert!(analysis.spans[0].ii_v_merged_with_next);

    // Generate a 4-bar bebop line and audit it
    let line = generate_bebop_line(&prog, Meter::COMMON, "A4".parse().unwrap(), 42).unwrap();
    assert_eq!(line.timeline.len(), 32); // 16 beats = 32 eighth notes
    assert!(
        line.downbeat_chord_tone_ratio >= 0.70,
        "expected strong downbeat chord-tone alignment, got {}",
        line.downbeat_chord_tone_ratio
    );

    let mel_tl = line.timeline.map_values(|ap| ap.pitch);
    let audit = audit_melody(&mel_tl, &prog, Meter::COMMON);
    assert_eq!(audit.total_downbeats, 16);

    // Harmonize a 4-note melody over the progression in Drop-2
    let melody = Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::from_int(2), "F4".parse::<Pitch>().unwrap()),
        TimedEvent::new(Rational::from_int(2), Rational::from_int(2), "A4".parse::<Pitch>().unwrap()),
        TimedEvent::new(Rational::from_int(4), Rational::from_int(2), "B4".parse::<Pitch>().unwrap()),
        TimedEvent::new(Rational::from_int(6), Rational::from_int(2), "F4".parse::<Pitch>().unwrap()),
        TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "E4".parse::<Pitch>().unwrap()),
        TimedEvent::new(Rational::from_int(12), Rational::from_int(4), "G4".parse::<Pitch>().unwrap()),
    ]);
    let harm = harmonize_melody(
        &melody,
        &prog,
        &HarmonizeConfig {
            spread: SpreadKind::Drop2,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(harm.timeline.len(), 6);
    for (ev, mel_ev) in harm.timeline.events().iter().zip(melody.events().iter()) {
        assert!(ev.value.voicing.top().is_enharmonic(mel_ev.value));
    }

    // Reharmonization candidates always include unchanged baseline + Barry variants
    let cands = reharmonize_progression(&prog);
    assert!(cands.len() >= 5);
}

#[test]
fn static_melody_contrary_motion_and_guitar_drop2_cycle() {
    let c_maj6 = SixthDimScale::major6(SpelledPitchClass::C);
    let start = c_maj6.chord_at(0, SpreadKind::Drop2, 4);

    // Move 3 lower voices downward while pinning top melody pitch A4
    let under = move_under_melody(&start, &c_maj6, 4, -1);
    assert!(under.len() >= 4);
    for v in &under {
        assert_eq!(v.top(), start.top(), "melody pitch must remain pinned");
    }

    // Contrary-motion expansion: outer span must strictly grow on each step
    let contrary = contrary_motion_cycle(&c_maj6, SpreadKind::Drop2, 4, 3, true);
    assert!(contrary.len() >= 3);
    for w in contrary.windows(2) {
        assert!(w[1].span_semitones() > w[0].span_semitones());
    }

    // Alan Kingstone guitar Drop-2 cycle across C major 6th diminished
    let guitar = guitar_drop_cycle(&c_maj6, SpreadKind::Drop2, 3, 4);
    let playable_count = guitar.iter().filter(|(_, f)| f.is_some()).count();
    assert!(
        playable_count >= 5,
        "expected >= 5 playable Drop-2 guitar shapes in cycle, got {playable_count}"
    );
}

#[test]
fn all_five_builtin_standards_trio_and_melody_harmonization() {
    let g7: Chord = "G7".parse().unwrap();
    let dim_arp = diminished_arpeggio_on_dom(&g7, 4, true);
    assert_eq!(dim_arp.timeline.len(), 4);

    let standards = builtin_standards();
    assert_eq!(standards.len(), 10);
    // Verify EVERY built-in standard uses its canonical FULL form (12, 16, 32, 36, or 64 bars)!
    let expected_bars: [(&str, i64); 10] = [
        ("autumn-leaves", 32),
        ("rhythm-changes", 32),
        ("all-the-things", 36),
        ("jazz-blues", 12),
        ("cherokee-bridge", 64),
        ("blue-bossa", 16),
        ("so-what-modal", 32),
        ("giant-steps-cycle", 16),
        ("minor-blues", 12),
        ("dusty-rhodes-loop", 16),
    ];
    for (slug, bars) in expected_bars {
        let s = standards.iter().find(|x| x.slug == slug).unwrap();
        assert_eq!(
            s.progression.total_duration(),
            Rational::from_int(bars * 4),
            "{slug} must be its exact full {bars}-bar form"
        );
        if let Some(ref mel) = s.melody {
            assert_eq!(
                mel.total_duration(),
                Rational::from_int(bars * 4),
                "{slug} head melody must span the complete {bars}-bar form"
            );
        }
    }
    for std in standards {
        let line = generate_bebop_line(&std.progression, Meter::COMMON, std.start_solo_pitch, 7)
            .unwrap_or_else(|e| panic!("bebop line failed on {}: {e}", std.slug));
        assert!(!line.timeline.is_empty());
        assert!(
            line.downbeat_chord_tone_ratio >= 0.65,
            "weak downbeat ratio on {}: {}",
            std.slug,
            line.downbeat_chord_tone_ratio
        );

        let trio = build_trio_arrangement(&std.progression, &line, SpreadKind::Drop2);
        assert!(!trio.bass.is_empty());
        assert!(!trio.comp.is_empty());
        assert_eq!(trio.melody.len(), line.timeline.len());

        if let Some(mel) = &std.melody {
            let harm = harmonize_melody(mel, &std.progression, &HarmonizeConfig::default())
                .unwrap_or_else(|e| panic!("harmonize failed on {}: {e}", std.slug));
            assert_eq!(harm.timeline.len(), mel.len());
        }
    }
}

/// Exhaustive 243-state Bipolar Genesis proof (`{-1, 0, +1}^4` × 3 Diminished Parents)
/// PLUS full Universal Voicing X-Ray proof of all 10 canonical Thelonious Monk solo voicings!
#[test]
fn exhaustive_bipolar_243_lattice_and_monk_voicing_proofs() {
    let mut total_states = 0usize;
    let mut dom_brothers = 0usize;
    let mut m6_sisters = 0usize;
    let mut maj6_lo = 0usize;
    let mut maj6_hi = 0usize;
    let mut dom7b5 = 0usize;
    let mut quartals = 0usize;
    let mut monk_clusters = 0usize;

    for parent in DiminishedParent::ALL {
        for m0 in BipolarMove::ALL {
            for m1 in BipolarMove::ALL {
                for m2 in BipolarMove::ALL {
                    for m3 in BipolarMove::ALL {
                        let res = bipolar_morph(parent, [m0, m1, m2, m3], 4);
                        total_states += 1;
                        match res.class {
                            BipolarClass::DominantBrother => dom_brothers += 1,
                            BipolarClass::Minor6Sister => m6_sisters += 1,
                            BipolarClass::Major6Lower => maj6_lo += 1,
                            BipolarClass::Major6Raise => maj6_hi += 1,
                            BipolarClass::Dom7b5Tritone => dom7b5 += 1,
                            BipolarClass::ContraryQuartal => quartals += 1,
                            BipolarClass::MonkClusterRub => monk_clusters += 1,
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    assert_eq!(total_states, 243);
    assert_eq!(dom_brothers, 12);
    assert_eq!(m6_sisters, 12);
    assert_eq!(maj6_lo, 12);
    assert_eq!(maj6_hi, 12);
    assert_eq!(dom7b5, 12); // 6 lower opposite + 6 raise opposite across 3 parents
    assert!(quartals >= 12, "quartals must emerge from contrary +1/-1 moves");
    assert!(monk_clusters >= 12, "Monk minor-2nd clusters must emerge from bipolar moves");

    // Verify ALL 10 canonical Thelonious Monk solo voicings decompose cleanly!
    let corpus = monk_voicing_corpus();
    assert_eq!(corpus.len(), 10);

    let ruby_end = corpus.iter().find(|c| c.id == "ruby-ending-m7-rub").unwrap();
    assert_eq!(ruby_end.proof.lh_anchor, LhAnchorKind::OpenTenth);
    assert!(
        ruby_end.proof.retained_borrows.iter().any(|r| r.is_tight_minor_second),
        "Ruby ending must detect tight minor-2nd Retained Borrow (E4 vs F4)"
    );

    let ruby_346 = corpus.iter().find(|c| c.id == "ruby-346-cluster").unwrap();
    assert!(
        ruby_346.proof.retained_borrows.iter().any(|r| r.actual_interval_semitones == 1),
        "Ruby [3-4-6] cluster must detect E3 vs F3 minor-2nd Retained Borrow"
    );

    let ask_wt = corpus.iter().find(|c| c.id == "ask-me-now-whole-tone").unwrap();
    assert!(ask_wt.proof.is_pure_whole_tone, "Ask Me Now Db7#5 must prove pure Whole-Tone W1 parent");

    let epistrophy = corpus.iter().find(|c| c.id == "epistrophy-sharp9-bite").unwrap();
    assert!(
        epistrophy.proof.retained_borrows.iter().any(|r| r.actual_interval_semitones == 1),
        "Epistrophy D7#9 must detect F3 vs F#3 minor-2nd rub"
    );

    // Every Monk voicing has a valid Clean-Barry A/B counterpart!
    for item in &corpus {
        assert!(item.proof.clean_barry_counterpart.len() >= 4, "missing A/B counterpart on {}", item.id);
    }

    // Free-form arbitrary chord check (Bill Evans So What quartal voicing!)
    let so_what: Vec<Pitch> = ["E3", "A3", "D4", "G4", "B4"]
        .iter()
        .map(|s| s.parse().unwrap())
        .collect();
    let sw_proof = explain_any_voicing(&so_what);
    assert!(sw_proof.scale_coverage_pct >= 80);
}

/// Exhaustive 12-key proof of Barry Harris's 4 Minors and 8 Upper-Structure Triads per Dominant 7th!
#[test]
fn dominant_four_minors_and_eight_upper_triads_proof() {
    for chroma in 0..12u8 {
        let root = SpelledPitchClass::from_chroma(chroma, SpellingPreference::Neutral);
        let dom7 = Chord::new(root, amadeus_core::ChordQuality::Dominant7);
        let minors = dominant_four_minors(&dom7);
        assert_eq!(minors.len(), 4);
        // The 4 minor-6th roots must be separated by exact minor thirds (5th, b7, b2, 3rd)!
        let mut m_pcs: Vec<u8> = minors.iter().map(|m| m.scale.tonic.chroma()).collect();
        m_pcs.sort();
        let expected_rel = [(chroma + 1) % 12, (chroma + 4) % 12, (chroma + 7) % 12, (chroma + 10) % 12];
        let mut exp_sorted = expected_rel.to_vec();
        exp_sorted.sort();
        assert_eq!(m_pcs, exp_sorted);

        let triads = dominant_eight_triads(&dom7);
        assert_eq!(triads.len(), 8);
        assert_eq!(triads.iter().filter(|t| t.direction == TriadDirection::LowerToMajor).count(), 4);
        assert_eq!(triads.iter().filter(|t| t.direction == TriadDirection::RaiseToMinor).count(), 4);
    }
}

/// Verify Coltrane 3-Parent Modulation Graph + Two-Hand Solo Piano Arranger across all 3 pieces × all 3 styles!
#[test]
fn coltrane_three_parent_modulation_and_solo_piano_styles_proof() {
    let gs_chords: Vec<Chord> = ["Bmaj7", "D7", "Gmaj7", "Bb7", "Ebmaj7"]
        .iter()
        .map(|s| s.parse().unwrap())
        .collect();
    let hops = cross_parent_hops(&gs_chords);
    assert_eq!(hops.len(), 5);
    let unique_parents: std::collections::BTreeSet<DiminishedParent> =
        hops.iter().map(|h| h.parent).collect();
    assert_eq!(unique_parents.len(), 3, "Giant Steps must visit all 3 diminished parents D0, D1, D2!");

    let pieces = builtin_solo_pieces();
    assert_eq!(pieces.len(), 3);
    for piece in &pieces {
        let clean = arrange_solo_piano(piece, SoloStyle::CleanBarry);
        let monk = arrange_solo_piano(piece, SoloStyle::MonkBite);
        let locked = arrange_solo_piano(piece, SoloStyle::LockedHands);

        assert!(clean.inner_motion_count >= 1, "{} CleanBarry must inject inner-voice motion", piece.slug);
        assert!(monk.retained_rub_count >= 1, "{} MonkBite must inject Monk retained-borrow rubs", piece.slug);
        assert_eq!(locked.slices.len(), piece.melody.len());
        // Verify exact octave melody doubling in LockedHands!
        for sl in &locked.slices {
            assert!(
                sl.lh_pitches.iter().any(|p| p.semitones() == sl.melody_pitch.semitones() - 12),
                "LockedHands LH must double melody an octave below!"
            );
        }
    }
}

/// Verify Chromatic Scale Rules, full 5-4-3-2 phrases, and Locked-Hands harmonization of a bebop solo!
#[test]
fn chromatic_rules_5432_and_locked_hands_bebop_proof() {
    let chrom = chromatic_scale_rule(
        SpelledPitchClass::G,
        BebopScaleFamily::Dominant,
        "G5".parse().unwrap(),
        false,
        9,
    );
    assert_eq!(chrom.timeline.len(), 9);
    assert!(chrom.downbeat_chord_tone_ratio >= 0.80);

    let g7: Chord = "G7".parse().unwrap();
    let phrases = all_5432_phrases(&g7, 4).unwrap();
    assert_eq!(phrases.len(), 5);
    for ph in &phrases {
        assert_eq!(ph.timeline.len(), 8);
    }

    let prog = Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::from_int(4), "Dm7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(4), Rational::from_int(4), "G7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "Cmaj7".parse().unwrap()),
    ]);
    let line = generate_bebop_line(&prog, Meter::COMMON, "A4".parse().unwrap(), 11).unwrap();
    let locked = harmonize_line_locked_hands(&line, &prog);
    assert_eq!(locked.len(), line.timeline.len());
    for (lh_ev, mel_ev) in locked.events().iter().zip(line.timeline.events().iter()) {
        assert_eq!(lh_ev.value.top().semitones(), mel_ev.value.pitch.semitones());
        assert_eq!(lh_ev.value.bottom().semitones(), mel_ev.value.pitch.semitones() - 12);
    }
}

/// Exhaustive 12-key proof of Barry Harris's TRUE Chromatic Scale Rule (natural half-step skip):
/// Every single downbeat across all 12 keys × ascending & descending × both skip styles is an exact diatonic scale tone!
#[test]
fn exhaustive_barry_chromatic_skip_theorem() {
    for chroma in 0..12u8 {
        let tonic = SpelledPitchClass::from_chroma(chroma, SpellingPreference::Neutral);
        let scale = BebopScaleFamily::Major.base_scale(tonic);
        for asc in [true, false] {
            for style in [ChromaticSkipStyle::DiatonicVault, ChromaticSkipStyle::ChromaticNeighbor] {
                let ph = barry_chromatic_scale(tonic, BebopScaleFamily::Major, 4, asc, style);
                assert_eq!(ph.timeline.len(), 15);
                // Check every single downbeat (indices 0, 2, 4, ..., 14) is an exact scale degree!
                for ev in ph.timeline.events().iter().step_by(2) {
                    assert!(
                        scale.degree_of(ev.value.pitch.spc()).is_some(),
                        "downbeat {} not in {scale}",
                        ev.value.pitch
                    );
                }
                // Must contain exactly 2 natural half-step skips (E-F and B-C)!
                let skips = ph
                    .timeline
                    .events()
                    .iter()
                    .filter(|e| e.value.role == barry_core::ToneRole::PivotTone)
                    .count();
                assert_eq!(skips, 2, "major scale must trigger exactly 2 natural half-step skips!");
            }
        }
    }
}

/// Exhaustive proof of Barry's Upbeat ("starting on the 'and'") & Ornamental Triplet Parity Theorem!
#[test]
fn exhaustive_upbeat_and_triplet_parity_theorem() {
    for family in [BebopScaleFamily::Dominant, BebopScaleFamily::Major] {
        for chroma in 0..12u8 {
            let tonic = SpelledPitchClass::from_chroma(chroma, SpellingPreference::Neutral);
            let base = family.base_scale(tonic);
            for deg in 1..=7u8 {
                let start = base.degree(deg as i32).unwrap().in_octave(5);
                let up = descend_with_metric_start(tonic, family, start, MetricStart::UpbeatAnd, 11, None).unwrap();
                assert_eq!(up.timeline.events()[0].onset, Rational::EIGHTH, "Upbeat must start on beat 1&");
                // Non-chord-tone upbeat starts (2, 4, 6) immediately land beat 2 on a chord tone -> 100% downbeat lock!
                if !family.chord_tone_degrees().contains(&deg)
                    && (family != BebopScaleFamily::Major || deg != 7)
                {
                    assert!(
                        up.downbeat_chord_tone_ratio >= 0.80,
                        "upbeat non-CT start deg={deg} in {tonic} {family:?} should lock downbeats, got {}",
                        up.downbeat_chord_tone_ratio
                    );
                }

                let trip = descend_with_metric_start(tonic, family, start, MetricStart::TripletOrnament, 8, None).unwrap();
                assert_eq!(trip.timeline.events()[0].duration, Rational::new(1, 3).unwrap());
                assert_eq!(trip.timeline.events()[3].onset, Rational::ONE, "descent must launch cleanly on beat 2");
            }
        }
    }
}

/// Verify 2-Voice (3rds/6ths, Parallel/Contrary), 3-Voice Close & Open Triads, and Orchestral Contrary Splits!
#[test]
fn two_voice_three_voice_and_contrary_split_counterpoint_proof() {
    let sd = SixthDimScale::major6(SpelledPitchClass::C);
    let thirds = sixth_dim_two_voice(sd, TwoVoiceMode::Thirds, MotionMode::Parallel, 4);
    let sixths = sixth_dim_two_voice(sd, TwoVoiceMode::Sixths, MotionMode::Parallel, 4);
    let contrary_6 = sixth_dim_two_voice(sd, TwoVoiceMode::Sixths, MotionMode::Contrary, 4);
    assert_eq!(thirds.len(), 9);
    assert_eq!(sixths.len(), 9);
    assert_eq!(contrary_6.len(), 9);

    let close_tri = sixth_dim_triads(sd, false, 4);
    let open_tri = sixth_dim_triads(sd, true, 4);
    assert_eq!(close_tri.len(), 9);
    assert_eq!(open_tri.len(), 9);
    assert!(open_tri[0].span_semitones() > close_tri[0].span_semitones());

    for split in [
        ContrarySplit::TwoUpTwoDown,
        ContrarySplit::ThreeUpOneDown,
        ContrarySplit::OneUpThreeDown,
    ] {
        let seq = contrary_split_cycle(sd, split, SpreadKind::Drop2, 4, 4);
        assert!(seq.len() >= 4);
        assert!(seq.last().unwrap().span_semitones() > seq[0].span_semitones());
    }
}

/// Verify Barry's Four Resolutions to Home, Minor-in-Front-of-Dominant, ii-V Collapse, and Diminished Bridges!
#[test]
fn four_resolutions_minor_before_dominant_and_diminished_bridges_proof() {
    let res = four_resolutions_to_tonic(SpelledPitchClass::C);
    assert_eq!(res.len(), 4);
    assert!(res[0].approach_symbol.contains("G6"));
    assert!(res[1].approach_symbol.contains("Fm6"));
    assert!(res[2].approach_symbol.contains("Dm6"));
    assert!(res[3].approach_symbol.contains("Abm6"));

    // Rhythm Changes bridge: D7 | G7 | C7 | F7 -> expand to 8 chords (ii-V each), then collapse back to 4!
    let bridge = Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::from_int(4), "D7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(4), Rational::from_int(4), "G7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "C7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(12), Rational::from_int(4), "F7".parse().unwrap()),
    ]);
    let expanded = put_minor_in_front_of_dominants(&bridge);
    assert_eq!(expanded.len(), 8);
    assert_eq!(expanded.events()[0].value.to_string(), "Am7");
    assert_eq!(expanded.events()[2].value.to_string(), "Dm7");

    let collapsed = collapse_ii_v_to_dominant(&expanded);
    assert_eq!(collapsed.len(), 4);
    assert_eq!(collapsed.events()[0].value.to_string(), "D7");

    // Diminished Bridges: Cmaj7 -> Dm7 -> Em7 -> Cmaj7 => inserts C#°7 and D#°7!
    let walk = Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::from_int(4), "Cmaj7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(4), Rational::from_int(4), "Dm7".parse().unwrap()),
        TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "Em7".parse().unwrap()),
    ]);
    let bridged = insert_diminished_bridges(&walk);
    assert_eq!(bridged.len(), 5);
    assert_eq!(bridged.events()[1].value.quality, amadeus_core::ChordQuality::Diminished7);
    assert_eq!(bridged.events()[3].value.quality, amadeus_core::ChordQuality::Diminished7);
}

/// Verify Triads-Up/Scale-Down and Human-Phrased Bebop Soloing (real triplets, upbeat launches, & breathing rests)!
#[test]
fn human_phrased_bebop_with_triplets_rests_and_upbeats_proof() {
    let tri = triads_up_scale_down(SpelledPitchClass::G, BebopScaleFamily::Dominant, 1, 4).unwrap();
    assert_eq!(tri.timeline.len(), 8);

    let autumn = builtin_standards().into_iter().find(|s| s.slug == "autumn-leaves").unwrap();
    let phrased = generate_phrased_bebop_line(&autumn.progression, Meter::COMMON, autumn.start_solo_pitch, 3).unwrap();
    assert!(
        phrased.devices_used.iter().any(|d| d.contains("upbeat_and_launch")),
        "human phrased solo must include upbeat 'and' launches"
    );
    assert!(
        phrased.devices_used.iter().any(|d| d.contains("breathing_rest")),
        "human phrased solo must include breathing rests"
    );
    assert!(
        phrased.timeline.events().iter().any(|e| e.duration == Rational::new(1, 3).unwrap()),
        "human phrased solo must contain authentic eighth-note triplets!"
    );
    assert!(
        phrased.downbeat_chord_tone_ratio >= 0.70,
        "human phrased solo must preserve strong downbeat lock, got {}",
        phrased.downbeat_chord_tone_ratio
    );
}

#[test]
fn continuous_jam_comping_soloing_and_sampler_proof() {
    use barry_core::{generate_jam_chorus, CompingStyle, JamRequest, SoloMode};

    let styles = [
        CompingStyle::SwingSyncopated,
        CompingStyle::FourBeatPulse,
        CompingStyle::RootlessFloat,
        CompingStyle::BossaClave,
        CompingStyle::BoomBapChops,
        CompingStyle::OpenTenthRub,
    ];
    let modes = [
        SoloMode::CompOnly,
        SoloMode::BebopSolo,
        SoloMode::LockedHands,
        SoloMode::TradingFours,
        SoloMode::SamplerChop,
    ];

    // Every built-in standard works across rotating comping styles, solo modes, and key transpositions
    for (idx, std) in builtin_standards().iter().enumerate() {
        let style = styles[idx % styles.len()];
        let mode = modes[idx % modes.len()];
        let shift = ((idx as i8 % 5) - 2) * 2;
        let req = JamRequest {
            song_slug: std.slug.clone(),
            comp_style: style,
            solo_mode: mode,
            solo_stretch: barry_core::SoloStretch::AutoBuild,
            solo_taste: barry_core::TasteProfile::Storyteller,
            frontline_mode: barry_core::FrontlineMode::SingleSoloist,
            chorus_index: (idx as u32) + 1,
            seed: 42 + idx as u64,
            transpose_semitones: shift,
            bpm_override: None,
            swing_override: None,
            bass_enabled: true,
            comp_enabled: true,
            solo_enabled: true,
            custom_chart: None,
            ..JamRequest::default()
        };
        let ch = generate_jam_chorus(&req).unwrap();
        assert!(!ch.notes.is_empty(), "empty notes on {}", std.slug);
        assert!(!ch.cues.is_empty(), "empty cues on {}", std.slug);
        assert_eq!(ch.sampler_pads.len(), 8, "must always generate 8 sampler pads");
        assert!(ch.total_beats >= 16.0);
    }

    // Verify SamplerChop re-sequences 8 pads and two distinct seeds produce different improvisations
    let s1 = generate_jam_chorus(&JamRequest {
        song_slug: "dusty-rhodes-loop".into(),
        comp_style: CompingStyle::BoomBapChops,
        solo_mode: SoloMode::SamplerChop,
        chorus_index: 1,
        seed: 101,
        ..Default::default()
    })
    .unwrap();
    let s2 = generate_jam_chorus(&JamRequest {
        song_slug: "dusty-rhodes-loop".into(),
        comp_style: CompingStyle::BoomBapChops,
        solo_mode: SoloMode::SamplerChop,
        chorus_index: 2,
        seed: 202,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(s1.pad_sequence.len(), 8);
    assert_eq!(s1.groove_name, "boombap");
    assert_ne!(s1.notes, s2.notes, "different seeds/choruses must generate fresh variations");
}

#[test]
fn barry_master_soloist_contour_and_barline_resolution_proof() {
    use barry_core::{improvise_barry_solo_extended, SoloStretch, SoloistStyle};

    for std in builtin_standards() {
        for style in [SoloistStyle::Lyrical, SoloistStyle::Bebop, SoloistStyle::BluesSoul] {
            for stretch in [
                SoloStretch::Inside,
                SoloStretch::Develop,
                SoloStretch::Stretch,
                SoloStretch::GoHard,
            ] {
                let chorus = improvise_barry_solo_extended(
                    &std.progression,
                    std.start_solo_pitch,
                    style,
                    stretch,
                    if stretch == SoloStretch::GoHard { 4 } else { 3 },
                    77,
                );
                assert!(!chorus.notes.is_empty(), "empty solo on {} ({style:?}/{stretch:?})", std.slug);
                assert!(!chorus.devices_used.is_empty());
                assert_eq!(
                    chorus.throughline_pitches.len(),
                    std.progression.len(),
                    "baked-in guide-tone throughline must span every chord on {}",
                    std.slug
                );
                assert!(
                    chorus.over_barline_phrase_count >= 2,
                    "over-the-barline phrasing must be baked into every solo on {} ({style:?}/{stretch:?}), got {}",
                    std.slug,
                    chorus.over_barline_phrase_count
                );

                // Verify genuine bidirectional melodic arches (both ascending & descending motion)
                let mut asc = 0usize;
                let mut desc = 0usize;
                for w in chorus.notes.windows(2) {
                    let diff = w[1].pitch.semitones() as i32 - w[0].pitch.semitones() as i32;
                    if diff > 0 { asc += 1; }
                    if diff < 0 { desc += 1; }
                    assert!(
                        diff.abs() <= 14,
                        "jagged leap of {diff} semitones on {} ({style:?}/{stretch:?})",
                        std.slug
                    );
                }
                assert!(
                    asc >= 3 && desc >= 3,
                    "solo must form true ascending/descending arches on {} ({style:?}/{stretch:?}), got asc={asc} desc={desc}",
                    std.slug
                );
                assert!(
                    chorus.barline_resolution_rate >= 0.70,
                    "barline guide-tone resolution must be >= 70% on {} ({style:?}/{stretch:?}), got {}",
                    std.slug,
                    chorus.barline_resolution_rate
                );
                assert!(
                    chorus.phrase_windows.len() >= 2,
                    "solo must organize into multiple phrasing windows on {} ({style:?}/{stretch:?}), got {}",
                    std.slug,
                    chorus.phrase_windows.len()
                );
                if std.progression.total_duration().to_f64() >= 64.0 {
                    let breathing_gaps = chorus
                        .phrase_windows
                        .windows(2)
                        .filter(|w| (w[1].start_beat - w[0].end_beat) >= 1.5)
                        .count();
                    assert!(
                        breathing_gaps >= 2,
                        "full-form solo must include real >= 1.5-beat breathing rests on {} ({style:?}/{stretch:?}), got {breathing_gaps}",
                        std.slug
                    );
                }
                if stretch == SoloStretch::Stretch && std.progression.total_duration().to_f64() >= 128.0 {
                    assert!(
                        chorus.double_time_note_count >= 4,
                        "Stretch mode on full standard {} must include real double-time 16th flurries",
                        std.slug
                    );
                }
                if stretch == SoloStretch::GoHard && std.progression.total_duration().to_f64() >= 128.0 {
                    assert!(
                        chorus.double_time_note_count >= 8,
                        "GoHard mode on full standard {} must unleash Sheets-of-Sound double-time 16th cascades, got {}",
                        std.slug,
                        chorus.double_time_note_count
                    );
                    assert!(
                        chorus.extension_techniques.iter().any(|t| {
                            t.contains("Coltrane") || t.contains("Quartal") || t.contains("Sheets")
                        }),
                        "GoHard mode on {} must report extreme harmonic/melodic extension tags, got {:?}",
                        std.slug,
                        chorus.extension_techniques
                    );
                }
            }
        }
    }

    // Verify AutoBuild progressive multi-chorus escalation (Ch 1 Inside -> Ch 2 Develop -> Ch 3 Stretch -> Ch 4 GoHard)
    // plus genuine bebop dynamic articulation (ghosted passing tones + accented upbeat peaks!)
    {
        let al = barry_core::lookup_standard("autumn-leaves").unwrap();
        let c1 = improvise_barry_solo_extended(&al.progression, al.start_solo_pitch, SoloistStyle::Bebop, SoloStretch::AutoBuild, 1, 9);
        let c2 = improvise_barry_solo_extended(&al.progression, al.start_solo_pitch, SoloistStyle::Bebop, SoloStretch::AutoBuild, 2, 9);
        let c3 = improvise_barry_solo_extended(&al.progression, al.start_solo_pitch, SoloistStyle::Bebop, SoloStretch::AutoBuild, 3, 9);
        let c4 = improvise_barry_solo_extended(&al.progression, al.start_solo_pitch, SoloistStyle::Bebop, SoloStretch::AutoBuild, 4, 9);
        assert_eq!(c1.effective_stretch, SoloStretch::Inside);
        assert_eq!(c2.effective_stretch, SoloStretch::Develop);
        assert_eq!(c3.effective_stretch, SoloStretch::Stretch);
        assert_eq!(c4.effective_stretch, SoloStretch::GoHard);
        assert!(c3.double_time_note_count >= 4);
        assert!(c4.double_time_note_count >= 12, "Ch 4 GoHard must unleash Sheets of Sound, got {}", c4.double_time_note_count);
        assert!(c3.extension_techniques.len() >= 3);
        assert!(c4.extension_techniques.iter().any(|t| t.contains("Coltrane") || t.contains("Quartal") || t.contains("Sheets")));
        let has_ghost = c2.notes.iter().any(|n| n.velocity <= 78);
        let has_accent = c2.notes.iter().any(|n| n.velocity >= 98);
        assert!(has_ghost && has_accent, "bebop articulation must span ghosted passing notes and crisp accents");

        // Verify GoHard Jam Chorus drives McCoy Quartal & Upper-Structure Polychord comping + +7% energy lift!
        let gh_jam = barry_core::generate_jam_chorus(&barry_core::JamRequest {
            song_slug: "autumn-leaves".into(),
            comp_style: barry_core::CompingStyle::SwingSyncopated,
            solo_mode: barry_core::SoloMode::BebopSolo,
            solo_stretch: SoloStretch::GoHard,
            chorus_index: 4,
            seed: 42,
            ..Default::default()
        })
        .unwrap();
        assert!(
            gh_jam.cues.iter().any(|c| c.comp_activity.contains("Polychord") || c.comp_activity.contains("Quartal")),
            "GoHard jam chorus must report McCoy Quartal / Upper-Structure Polychord comping!"
        );
        assert!(
            gh_jam.bpm > al.default_bpm,
            "GoHard jam chorus must carry natural +7% post-bop energy lift ({} vs {})",
            gh_jam.bpm,
            al.default_bpm
        );

        // Verify NO 4-bar dead-air holes on 32-bar standards & genuine 8-bar section boundary crossings!
        let max_gap = c2
            .phrase_windows
            .windows(2)
            .map(|w| w[1].start_beat - w[0].end_beat)
            .fold(0.0_f64, f64::max);
        assert!(
            max_gap <= 9.5,
            "solo must not leave multi-bar dead-air holes; max breathing gap was {max_gap} beats"
        );
        let section_crossings = [32.0, 64.0, 96.0]
            .iter()
            .filter(|&&seam| c2.phrase_windows.iter().any(|w| w.start_beat < seam && w.end_beat > seam + 0.1))
            .count();
        assert!(
            section_crossings >= 2,
            "soloist must genuinely bridge 8-bar section seams over the barline, got {section_crossings}"
        );
    }

    // Verify walking bass NEVER plays a clashing natural 5th (`E`) over `Am7b5` on beat 2/3!
    {
        use barry_core::{generate_jam_chorus, CompingStyle, JamRequest, SoloMode};
        let ch = generate_jam_chorus(&JamRequest {
            song_slug: "autumn-leaves".into(),
            comp_style: CompingStyle::SwingSyncopated,
            solo_mode: SoloMode::CompOnly,
            chorus_index: 1,
            seed: 42,
            ..Default::default()
        })
        .unwrap();
        // Bar 5 (beats 16..20) of Autumn Leaves is `Am7b5` (root=A=9, b5=Eb=3; natural 5th E=4 MUST NOT appear on beat 17 or 18!)
        for n in &ch.notes {
            if n.voice_index == 0 {
                let b = n.onset.to_f64();
                if (b - 17.0).abs() < 0.05 || (b - 18.0).abs() < 0.05 {
                    assert_ne!(
                        n.pitch.chroma(),
                        4,
                        "walking bass played clashing natural 5th (E) over Am7b5 at beat {b}"
                    );
                }
            }
        }
    }

    // Verify interactive comping listens to soloist breathing space & sets up 8-bar periods!
    {
        use barry_core::{generate_jam_chorus, CompingStyle, JamRequest, SoloMode};
        let convo = generate_jam_chorus(&JamRequest {
            song_slug: "autumn-leaves".into(),
            comp_style: CompingStyle::SwingSyncopated,
            solo_mode: SoloMode::BebopSolo,
            chorus_index: 2,
            seed: 42,
            swing_override: Some(0.66),
            ..Default::default()
        })
        .unwrap();
        assert!((convo.swing_ratio - 0.66).abs() < 1e-6);
        assert!(
            convo.cues.iter().any(|c| c.comp_activity.contains("Soloist Leading")),
            "interactive comping must duck while soloist speaks"
        );
        assert!(
            convo.cues.iter().any(|c| c.comp_activity.contains("8-Bar Section Setup")),
            "interactive comping must kick 8-bar section setups with the drummer"
        );
    }

    // Verify clean comping styles NEVER produce accidental minor-2nd high clusters!
    use barry_core::{generate_jam_chorus, CompingStyle, JamRequest, SoloMode};
    for style in [
        CompingStyle::SwingSyncopated,
        CompingStyle::RootlessFloat,
        CompingStyle::BossaClave,
        CompingStyle::FourBeatPulse,
        CompingStyle::BoomBapChops,
    ] {
        let ch = generate_jam_chorus(&JamRequest {
            song_slug: "autumn-leaves".into(),
            comp_style: style,
            solo_mode: SoloMode::CompOnly,
            chorus_index: 1,
            seed: 42,
            ..Default::default()
        })
        .unwrap();
        // Group simultaneous comping voices (`voice_index 1..=4`) and verify zero minor-2nd or top major-2nd clusters!
        let mut by_onset: std::collections::BTreeMap<Rational, Vec<i16>> = std::collections::BTreeMap::new();
        for n in &ch.notes {
            if (1..=4).contains(&n.voice_index) {
                by_onset.entry(n.onset).or_default().push(n.pitch.semitones());
            }
        }
        for (on, mut ms) in by_onset {
            ms.sort_unstable();
            ms.dedup();
            for w in ms.windows(2) {
                assert!(
                    w[1] - w[0] >= 2,
                    "accidental minor-2nd cluster ({:?}) in clean style {style:?} at onset {on}",
                    ms
                );
            }
            if ms.len() >= 3 {
                let top_gap = ms[ms.len() - 1] - ms[ms.len() - 2];
                assert!(
                    top_gap >= 3,
                    "accidental high major-2nd cluster ({:?}) in clean style {style:?} at onset {on}",
                    ms
                );
            }
        }
    }
}

#[test]
fn taste_and_solo_construction_architecture_proof() {
    use barry_core::{improvise_barry_solo_with_taste, SoloStretch, SoloistStyle, TasteProfile};

    let al = barry_core::lookup_standard("autumn-leaves").unwrap();
    let rc = barry_core::lookup_standard("rhythm-changes").unwrap();
    let jb = barry_core::lookup_standard("jazz-blues").unwrap();

    // 1. Verify all 4 TasteProfiles on Autumn Leaves & Rhythm Changes produce high-craft TasteCritiques!
    let mut al_silences = std::collections::BTreeMap::new();
    for taste in [
        TasteProfile::Storyteller,
        TasteProfile::Minimalist,
        TasteProfile::Architect,
        TasteProfile::Virtuoso,
    ] {
        for std in [&al, &rc, &jb] {
            let solo = improvise_barry_solo_with_taste(
                &std.progression,
                std.start_solo_pitch,
                SoloistStyle::Bebop,
                SoloStretch::Develop,
                taste,
                2,
                42,
            );
            let crit = solo
                .taste_critique
                .as_ref()
                .expect("taste_critique must be attached by generate-and-audition selector");
            assert!(
                crit.overall_score >= 76.0,
                "taste score too low on {} ({taste:?}): {:.1} — {}",
                std.slug,
                crit.overall_score,
                crit.verdict
            );
            assert!(
                solo.barline_resolution_rate >= 0.72,
                "barline resolution must stay >= 72% on {} ({taste:?}), got {}",
                std.slug,
                solo.barline_resolution_rate
            );
            for w in solo.notes.windows(2) {
                let diff = (w[1].pitch.semitones() as i32 - w[0].pitch.semitones() as i32).abs();
                assert!(
                    diff <= 14,
                    "jagged leap {diff} st on {} ({taste:?})",
                    std.slug
                );
            }
            if std.slug == "autumn-leaves" {
                println!("[Taste Benchmark · Autumn Leaves · {:<11?}] {}", taste, crit.verdict);
                println!(
                    "    space={:.0} climax={:.0} motif={:.0} rhythm={:.0} sing={:.0} t/r={:.0}",
                    crit.space_balance,
                    crit.climax_architecture,
                    crit.motivic_cohesion,
                    crit.rhythmic_variety,
                    crit.melodic_singability,
                    crit.tension_release
                );
                al_silences.insert(taste.short_id(), crit.silence_ratio);
            }
        }
    }

    // 2. Prove Minimalist (Miles) genuinely leaves measurably MORE space than Virtuoso (Bird/Trane)!
    let min_sil = al_silences["minimalist"];
    let virt_sil = al_silences["virtuoso"];
    assert!(
        min_sil >= virt_sil + 0.08,
        "Minimalist must leave significantly more breathing silence than Virtuoso (min={:.2} vs virt={:.2})",
        min_sil,
        virt_sil
    );

    // 3. Prove Storyteller & Architect achieve genuine pitch-contour motivic recall + Golden-Ratio climax!
    for taste in [TasteProfile::Storyteller, TasteProfile::Architect] {
        let s = improvise_barry_solo_with_taste(
            &al.progression,
            al.start_solo_pitch,
            SoloistStyle::Bebop,
            SoloStretch::Develop,
            taste,
            2,
            42,
        );
        let crit = s.taste_critique.as_ref().unwrap();
        assert!(
            crit.motif_recall_count >= 2,
            "{taste:?} must exhibit >= 2 verified pitch-contour motif recalls, got {}",
            crit.motif_recall_count
        );
        assert!(
            crit.climax_architecture >= 72.0,
            "{taste:?} must achieve strong Golden-Ratio climax architecture (>= 72), got {:.1}",
            crit.climax_architecture
        );
    }

    // 4. Prove TasteProfiles compose orthogonally with GO HARD (e.g. Miles Minimalist GO HARD & Architect GO HARD)!
    for taste in [TasteProfile::Minimalist, TasteProfile::Architect, TasteProfile::Virtuoso] {
        let gh = improvise_barry_solo_with_taste(
            &al.progression,
            al.start_solo_pitch,
            SoloistStyle::Bebop,
            SoloStretch::GoHard,
            taste,
            4,
            99,
        );
        let crit = gh.taste_critique.as_ref().unwrap();
        println!("[Taste Benchmark · Autumn Leaves GO HARD · {:<11?}] {}", taste, crit.verdict);
        assert!(crit.overall_score >= 72.0);
        assert!(gh.double_time_note_count >= 8);
    }
}

#[test]
fn multi_voice_counterpoint_and_barry_horn_section_proof() {
    use barry_core::{
        generate_jam_chorus, CompingStyle, FrontlineMode, JamRequest, SoloMode, SoloStretch,
        TasteProfile,
    };

    // 1. Counterpoint Duet: emits independent Voice 6 counterlines + breathing-rest answers!
    let duet = generate_jam_chorus(&JamRequest {
        song_slug: "autumn-leaves".into(),
        comp_style: CompingStyle::SwingSyncopated,
        solo_mode: SoloMode::BebopSolo,
        solo_stretch: SoloStretch::Develop,
        solo_taste: TasteProfile::Storyteller,
        frontline_mode: FrontlineMode::CounterpointDuet,
        chorus_index: 2,
        seed: 42,
        ..Default::default()
    })
    .unwrap();
    let v5_duet: Vec<_> = duet.notes.iter().filter(|n| n.voice_index == 5).collect();
    let v6_duet: Vec<_> = duet.notes.iter().filter(|n| n.voice_index == 6).collect();
    assert!(!v5_duet.is_empty(), "CounterpointDuet must preserve Lead Voice 5");
    assert!(
        v6_duet.len() >= 10,
        "CounterpointDuet must weave substantial independent Voice 6 counterpoint, got {}",
        v6_duet.len()
    );
    assert!(
        duet.cues.iter().any(|c| !c.counter_pitches.is_empty()),
        "CounterpointDuet cues must expose counter_pitches for live Grand Staff display"
    );

    // 2. Two-Horn Barry 6th-Dim Soli & Three-Horn Supersax Shout:
    //    Verify exact voice counts AND ZERO harsh minor-2nd / major-2nd (< 3 st) horn rubs!
    for (mode, expected_voices) in [
        (FrontlineMode::TwoHornSoli, 2usize),
        (FrontlineMode::ThreeHornShout, 3usize),
    ] {
        let ch = generate_jam_chorus(&JamRequest {
            song_slug: "autumn-leaves".into(),
            comp_style: CompingStyle::SwingSyncopated,
            solo_mode: SoloMode::BebopSolo,
            solo_stretch: SoloStretch::Develop,
            solo_taste: TasteProfile::Storyteller,
            frontline_mode: mode,
            chorus_index: 2,
            seed: 42,
            ..Default::default()
        })
        .unwrap();

        let mut by_onset: std::collections::BTreeMap<Rational, Vec<i16>> = std::collections::BTreeMap::new();
        for n in &ch.notes {
            if n.voice_index >= 5 {
                by_onset.entry(n.onset).or_default().push(n.pitch.semitones());
            }
        }
        let mut multi_hits = 0usize;
        for (on, mut ms) in by_onset {
            ms.sort_unstable();
            ms.dedup();
            if ms.len() >= expected_voices {
                multi_hits += 1;
            }
            for w in ms.windows(2) {
                assert!(
                    w[1] - w[0] >= 3,
                    "muddy < 3 semitone horn rub ({:?}) in {mode:?} at onset {on}",
                    ms
                );
            }
        }
        assert!(
            multi_hits >= 25,
            "{mode:?} must harmonize lead solo with >= {expected_voices} clean Barry horn voices, got {multi_hits} slices"
        );
    }

    // 3. Dual Soloists: Voice 5 solos Bars 1-4, Voice 6 solos Bars 5-8, AND both unite on final 4-bar tag!
    let dual = generate_jam_chorus(&JamRequest {
        song_slug: "autumn-leaves".into(),
        comp_style: CompingStyle::SwingSyncopated,
        solo_mode: SoloMode::BebopSolo,
        solo_stretch: SoloStretch::Develop,
        solo_taste: TasteProfile::Storyteller,
        frontline_mode: FrontlineMode::DualSoloists,
        chorus_index: 2,
        seed: 42,
        ..Default::default()
    })
    .unwrap();
    let v5_b1_4 = dual
        .notes
        .iter()
        .filter(|n| n.voice_index == 5 && n.onset.to_f64() < 16.0)
        .count();
    let v6_b5_8 = dual
        .notes
        .iter()
        .filter(|n| n.voice_index == 6 && n.onset.to_f64() >= 16.0 && n.onset.to_f64() < 32.0)
        .count();
    let final_tag_v5 = dual
        .notes
        .iter()
        .filter(|n| n.voice_index == 5 && n.onset.to_f64() >= 112.0)
        .count();
    let final_tag_v6 = dual
        .notes
        .iter()
        .filter(|n| n.voice_index == 6 && n.onset.to_f64() >= 112.0)
        .count();
    assert!(v5_b1_4 >= 4, "DualSoloists Voice 5 must lead Bars 1–4, got {v5_b1_4}");
    assert!(v6_b5_8 >= 4, "DualSoloists Voice 6 must answer Bars 5–8, got {v6_b5_8}");
    assert!(
        final_tag_v5 >= 3 && final_tag_v6 >= 3,
        "DualSoloists must unite both horns on the final 4-bar tag (v5={final_tag_v5}, v6={final_tag_v6})"
    );
}

#[test]
fn unified_barry_theory_of_theories_rosetta_proof() {
    use barry_core::{
        augmented_three_majors, augmented_three_minors, classical_rosetta_catalog,
        double_diminished_scale, essential_scale_arpeggios, modal_rosetta_catalog,
        pretty_chord_waterfall, rhythm_before_notes_demo, AugmentedParent, DiminishedParent,
        RhythmLabMode, SixthDimKind, WholeToneFamily,
    };

    // 1. DUAL GENESIS THEOREM (12 = 4 × 3 Augmented Parents partition WT0 & WT1):
    //    - Lowering 1 note of A0..A3 yields ALL 12 Major Triads (exact `{x+4, x+8, x-1}` = Major Triad!)
    //    - Raising 1 note of A0..A3 yields ALL 12 Minor Triads (exact `{x+1, x+4, x+8}` = Minor Triad!)
    let mut aug_pcs = std::collections::BTreeSet::new();
    let mut maj_roots = std::collections::BTreeSet::new();
    let mut min_roots = std::collections::BTreeSet::new();
    for ap in AugmentedParent::ALL {
        let wt = ap.whole_tone_parent();
        for pc in ap.pcs() {
            aug_pcs.insert(pc);
            assert_eq!(
                pc % 2 == 0,
                wt == WholeToneFamily::W0,
                "AugmentedParent {ap:?} must live strictly inside its WholeToneFamily"
            );
        }
        let majs = augmented_three_majors(ap, 4);
        assert_eq!(majs.len(), 3);
        for m in &majs {
            maj_roots.insert(m.root.chroma());
            let mut expected = ap.pcs().to_vec();
            let pos = expected.iter().position(|&x| x == m.moved_pc_from).unwrap();
            expected[pos] = m.moved_pc_to;
            expected.sort_unstable();
            let mut got: Vec<u8> = m.pitches.iter().map(|p| p.chroma()).collect();
            got.sort_unstable();
            assert_eq!(got, expected, "Lower-1 Augmented child must equal exact Major Triad pitches!");
        }
        let mins = augmented_three_minors(ap, 4);
        assert_eq!(mins.len(), 3);
        for m in &mins {
            min_roots.insert(m.root.chroma());
            let mut expected = ap.pcs().to_vec();
            let pos = expected.iter().position(|&x| x == m.moved_pc_from).unwrap();
            expected[pos] = m.moved_pc_to;
            expected.sort_unstable();
            let mut got: Vec<u8> = m.pitches.iter().map(|p| p.chroma()).collect();
            got.sort_unstable();
            assert_eq!(got, expected, "Raise-1 Augmented child must equal exact Minor Triad pitches!");
        }
    }
    assert_eq!(aug_pcs.len(), 12, "4 Augmented Parents must partition all 12 chromatic notes");
    assert_eq!(maj_roots.len(), 12, "Lower-1 across A0..A3 must generate all 12 Major Triads");
    assert_eq!(min_roots.len(), 12, "Raise-1 across A0..A3 must generate all 12 Minor Triads");

    // 2. DOUBLE-DIMINISHED THEOREM (D_a ∪ D_b = exact 8-note Octatonic = Chromatic \ D_c):
    for (p1, p2) in [
        (DiminishedParent::D0, DiminishedParent::D1),
        (DiminishedParent::D1, DiminishedParent::D2),
        (DiminishedParent::D0, DiminishedParent::D2),
    ] {
        let dd = double_diminished_scale(p1, p2);
        assert_eq!(dd.pcs.len(), 8, "Double-Diminished must have 8 pitch classes");
        for &ex in &dd.excluded_parent.pcs() {
            assert!(!dd.pcs.contains(&ex), "Excluded parent pc {ex} must not appear in D_a ∪ D_b");
        }
        assert_eq!(dd.major_triad_roots.len(), 4, "Every Double-Diminished holds 4 symmetric Major Triads");
        assert_eq!(dd.minor_triad_roots.len(), 4, "Every Double-Diminished holds 4 symmetric Minor Triads");
    }

    // 3. CLASSICAL AUGMENTED 6TH THEOREM IN ALL 12 KEYS:
    //    - Fr+6 = Lower 2 opposite notes of parent Dim7 (`Dom7b5`)
    //    - Ger+6 = Lower 1 note of parent Dim7 (`bVI7`)
    //    - It+6  = Exact 3-note subset of Ger+6
    for pc in 0..12_u8 {
        let tonic = SpelledPitchClass::from_chroma(pc, amadeus_core::SpellingPreference::Flat);
        let cat = classical_rosetta_catalog(tonic);
        assert_eq!(cat.len(), 7);
        let fr = cat.iter().find(|e| e.id == "fr-aug6").unwrap();
        let ger = cat.iter().find(|e| e.id == "ger-aug6").unwrap();
        let it = cat.iter().find(|e| e.id == "it-aug6").unwrap();
        assert_eq!(fr.signature_pcs.len(), 4);
        assert_eq!(ger.signature_pcs.len(), 4);
        assert_eq!(it.signature_pcs.len(), 3);
        for &x in &it.signature_pcs {
            assert!(ger.signature_pcs.contains(&x), "It+6 must be exact 3-note shell of Ger+6 in key {tonic}");
        }
        // Verify Fr+6 is symmetrically invariant under T6 (Two Tritones = Dom7b5!)
        for &x in &fr.signature_pcs {
            assert!(
                fr.signature_pcs.contains(&((x + 6) % 12)),
                "Fr+6 must be T6-symmetric (Barry Dom7b5) in key {tonic}"
            );
        }
    }

    // 4. ALL 14 BERKLEE MODES -> BARRY ROSETTA STONE + 4 ESSENTIAL ARPEGGIOS + PRETTY CHORDS + RHYTHM LAB:
    let c = "C".parse::<SpelledPitchClass>().unwrap();
    let g = "G".parse::<SpelledPitchClass>().unwrap();
    let modes = modal_rosetta_catalog(c);
    assert_eq!(modes.len(), 14, "Must map all 14 core Berklee/academic modes to Barry Harris");
    for m in &modes {
        assert!(!m.demo_rh.is_empty() && !m.demo_scale_pitches.is_empty());
    }

    let arps_g7 = essential_scale_arpeggios(g, "dominant");
    assert_eq!(arps_g7.len(), 4);
    assert_eq!(arps_g7[1].chord_symbol, "Bm7b5");
    assert_eq!(arps_g7[2].chord_symbol, "Dm7");
    assert_eq!(arps_g7[3].chord_symbol, "Fmaj7");

    let pretty = pretty_chord_waterfall(c);
    assert_eq!(pretty.len(), 8);
    // Verify stationary tonic pedal bass across all 8 Chopin/Bill Evans steps
    for step in &pretty {
        assert_eq!(step.lh_pitches[0].chroma(), 0);
        assert_eq!(step.rh_pitches.len(), 4);
    }

    for rmode in [
        RhythmLabMode::DownbeatEighths,
        RhythmLabMode::UpbeatDisplaced,
        RhythmLabMode::TripletCycle3v8,
        RhythmLabMode::Hemiola3v4,
    ] {
        let tl = rhythm_before_notes_demo(c, SixthDimKind::Major6Dim, rmode);
        assert!(tl.len() >= 15, "Rhythm Lab {rmode:?} must generate complete 2-bar demonstration");
    }
}

#[test]
fn custom_chart_parser_and_full_ensemble_jam_proof() {
    use barry_core::{
        builtin_chart_templates, generate_jam_chorus, parse_custom_chart, CompingStyle,
        FrontlineMode, JamRequest, SoloMode, SoloStretch, TasteProfile,
    };

    // 1. All 6 starter templates parse cleanly & generate full ensemble choruses!
    let templates = builtin_chart_templates();
    assert_eq!(templates.len(), 6);
    for tpl in &templates {
        let parsed = parse_custom_chart(&tpl.chart_text)
            .unwrap_or_else(|e| panic!("template `{}` failed to parse: {e}", tpl.slug));
        assert!(parsed.total_bars >= 12, "template `{}` should be >=12 bars", tpl.slug);
        assert!((parsed.total_beats - parsed.total_bars as f64 * 4.0).abs() < 0.01);
        assert_eq!(parsed.section_by_bar.len(), parsed.total_bars);

        let chorus = generate_jam_chorus(&JamRequest {
            song_slug: "__custom__".into(),
            comp_style: CompingStyle::from_str_loose(&tpl.groove),
            solo_mode: SoloMode::BebopSolo,
            solo_stretch: SoloStretch::Develop,
            solo_taste: TasteProfile::Storyteller,
            frontline_mode: FrontlineMode::CounterpointDuet,
            chorus_index: 1,
            seed: 7,
            custom_chart: Some(tpl.chart_text.clone()),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("jam failed for template `{}`: {e}", tpl.slug));

        assert_eq!(chorus.total_bars, parsed.total_bars);
        assert!(!chorus.notes.is_empty());
        assert!(chorus.notes.iter().any(|n| n.voice_index == 0), "must have bass");
        assert!(chorus.notes.iter().any(|n| (1..=4).contains(&n.voice_index)), "must have comp");
        assert!(chorus.notes.iter().any(|n| n.voice_index == 5), "must have lead horn");
        assert!(chorus.notes.iter().any(|n| n.voice_index == 6), "must have counter horn");
    }

    // 2. Real Book + iReal Pro shorthands, `%` repeats, `/` split repeats, slash chords & Barry X-Ray!
    let ireal_chart = "\
title: iReal Stress Test
key: Bb major
bpm: 152

[A] | Cmi7 | F7b9 | Bb^7 | Eb^7/G |
    | Ah7 | D7alt | G-6 | % |
[B] | Dm7 G7 | Cm7 / | F7b9 | Bb69 |";
    let parsed = parse_custom_chart(ireal_chart).expect("iReal shorthands must parse cleanly");
    assert_eq!(parsed.title, "iReal Stress Test");
    assert_eq!(parsed.total_bars, 12);
    assert_eq!(parsed.total_beats, 48.0);
    assert_eq!(parsed.section_by_bar[0], "A");
    assert_eq!(parsed.section_by_bar[8], "B");
    // Verify II-V detection & Minor II-V detection in Barry X-Ray
    assert!(parsed.bars[0].movement_hint.contains("II–V"), "Cmi7 -> F7b9 must detect II-V");
    assert!(parsed.bars[4].movement_hint.contains("Minor II–V"), "Ah7 -> D7alt must detect Minor II-V");
    assert!(parsed.bars[1].four_brothers.len() == 4, "F7b9 must list all 4 Brothers");

    // 3. GO HARD + 3-Horn Shout over custom chart!
    let go_hard_custom = generate_jam_chorus(&JamRequest {
        song_slug: "__custom__".into(),
        comp_style: CompingStyle::SwingSyncopated,
        solo_mode: SoloMode::BebopSolo,
        solo_stretch: SoloStretch::GoHard,
        solo_taste: TasteProfile::Architect,
        frontline_mode: FrontlineMode::ThreeHornShout,
        chorus_index: 2,
        seed: 13,
        custom_chart: Some(ireal_chart.into()),
        ..Default::default()
    })
    .expect("custom chart GO HARD + 3-Horn Shout must render cleanly");
    assert_eq!(go_hard_custom.song_title, "iReal Stress Test");
    assert!(go_hard_custom.taste_critique.is_some());
    assert!(go_hard_custom.notes.iter().any(|n| n.voice_index == 7), "must have 3rd horn voice");
}

#[test]
fn dual_lens_amadeus_vs_barry_cross_genre_and_score_proof() {
    use barry_core::{
        builtin_dual_lens_benchmarks, compare_chart_dual_lens, compare_notes_dual_lens,
        LensRelation,
    };

    // 1. All 6 curated cross-genre benchmarks run cleanly through BOTH engines!
    let benchmarks = builtin_dual_lens_benchmarks();
    assert_eq!(benchmarks.len(), 6);
    for bm in &benchmarks {
        let rep = compare_chart_dual_lens(&bm.chart_text)
            .unwrap_or_else(|e| panic!("benchmark `{}` failed: {e}", bm.slug));
        assert!(!rep.bars.is_empty(), "benchmark `{}` must produce bars", bm.slug);
        assert!(rep.parsimony.barry_distinct_parents <= 3, "Barry always uses <= 3 diminished parents");
        assert!(!rep.parsimony.barry_wins.is_empty());
        assert!(!rep.parsimony.amadeus_wins.is_empty());
    }

    // 2. Giant Steps proves BOTH lenses shine in complementary ways:
    //    - `amadeus` discovers exact Neo-Riemannian `PR`/`RP` chromatic mediants (`Bmaj7 -> D7`, `Gmaj7 -> Bb7`, `Ebmaj7 -> F#7`)!
    //    - `barry` unifies all 3 key centers inside <= 3 Diminished Parents + II-V collapses!
    let gs = benchmarks.iter().find(|b| b.slug == "giant-steps").unwrap();
    let gs_rep = compare_chart_dual_lens(&gs.chart_text).unwrap();
    assert!(
        gs_rep.bars.iter().any(|b| matches!(b.amadeus_tonnetz_ops.as_deref(), Some("PR" | "RP" | "PL" | "LP"))),
        "Giant Steps must surface Neo-Riemannian chromatic mediants (PR/RP/PL/LP) in amadeus lens"
    );
    assert!(
        gs_rep.parsimony.barry_collapsed_moves >= 4,
        "Giant Steps must collapse its II-V cells in barry lens"
    );

    // 3. Bach Chromatic Chorale proves `F#dim7 -> Ab7 -> G7` share Diminished Parent symmetry!
    let bach = benchmarks.iter().find(|b| b.slug == "bach-chromatic-chorale").unwrap();
    let bach_rep = compare_chart_dual_lens(&bach.chart_text).unwrap();
    assert!(bach_rep.bars.iter().any(|b| b.relation == LensRelation::BarryCollapse));

    // 4. Symbolic score (raw polyphonic notes) -> segmentation -> Dual-Lens + NCT + Barry Parity Audit!
    let mk = |onset: i64, names: &[&str]| -> Vec<amadeus_core::TimedEvent<Pitch>> {
        names
            .iter()
            .map(|s| amadeus_core::TimedEvent::new(Rational::from_int(onset), Rational::from_int(4), s.parse().unwrap()))
            .collect()
    };
    let mut notes = Vec::new();
    notes.extend(mk(0, &["D3", "F3", "A3", "C4", "A4"]));
    notes.extend(mk(4, &["G2", "B3", "D4", "F4", "B4"]));
    notes.extend(mk(8, &["C3", "E3", "G3", "B3", "C5"]));
    let tl = Timeline::from_events(notes);
    let score_rep = compare_notes_dual_lens("Raw Score II-V-I", "MIDI", &tl, Rational::from_int(4), None);
    assert_eq!(score_rep.bars.len(), 3);
    assert!(score_rep.amadeus_report.nct_summary.is_some());
    assert!(score_rep.barry_melody_audit.is_some());
}

#[test]
fn interactive_trading_fours_motif_echo_and_coach_proof() {
    use barry_core::{lookup_standard, respond_to_player_fours, PlayerNote};

    let std = lookup_standard("autumn-leaves").unwrap();
    // Simulate a live user playing a 4-bar melodic phrase over Cm7 -> F7 -> Bbmaj7 -> Ebmaj7!
    let user_take = vec![
        PlayerNote { onset_beat: 0.0, duration_beats: 1.0, midi: 63, velocity: 96 }, // Eb4 (b3 of Cm7)
        PlayerNote { onset_beat: 1.0, duration_beats: 0.5, midi: 67, velocity: 92 }, // G4 (5 of Cm7)
        PlayerNote { onset_beat: 1.5, duration_beats: 1.0, midi: 70, velocity: 98 }, // Bb4 (b7 of Cm7)
        PlayerNote { onset_beat: 4.0, duration_beats: 1.0, midi: 69, velocity: 96 }, // A4 (3 of F7)
        PlayerNote { onset_beat: 5.0, duration_beats: 0.5, midi: 68, velocity: 88 }, // Ab4 (chromatic)
        PlayerNote { onset_beat: 5.5, duration_beats: 0.5, midi: 67, velocity: 90 }, // G4
        PlayerNote { onset_beat: 8.0, duration_beats: 2.0, midi: 62, velocity: 95 }, // D4 (3 of Bbmaj7)
        PlayerNote { onset_beat: 12.0, duration_beats: 2.0, midi: 67, velocity: 92 }, // G4 (3 of Ebmaj7)
    ];

    let resp = respond_to_player_fours(&user_take, &std.progression, 0, 4, 7);
    assert_eq!(resp.answer_start_bar, 4);
    assert_eq!(resp.answer_bar_count, 4);
    assert_eq!(resp.audit.note_count, user_take.len());
    assert!(resp.audit.downbeat_chord_tone_pct >= 80.0, "user landed cleanly on guide tones!");
    assert!(resp.audit.guide_tone_hits >= 4);
    assert_eq!(resp.audit.extracted_motif_intervals.len(), 5);
    assert!(resp.answer_notes.len() >= 8, "Barry reactive answer must generate a full 4-bar phrase");
    assert_eq!(resp.answer_bar_summaries.len(), 4);
    assert!(!resp.audit.coaching_tips.is_empty());
    assert_eq!(resp.weimar_profile.note_count, user_take.len());
    assert!(!resp.weimar_profile.closest_archetypes.is_empty());
}

#[test]
fn ireal_obfusc50_playlist_and_improvisor_ls_interop_proof() {
    use barry_core::{
        builtin_chart_templates, export_improvisor_ls, export_ireal_url, obfusc50,
        parse_custom_chart, parse_improvisor_ls, parse_improvisor_ls_with_melody, parse_ireal_url,
        percent_encode, IREAL_OBFUSC_PREFIX,
    };

    // 1. Exact self-inverse property of `obfusc50` across boundary lengths (<=50 untouched, >50 scrambled)
    for len in [0usize, 1, 49, 50, 51, 99, 100, 101, 157, 250] {
        let s: String = (0..len)
            .map(|i| (b'!' + ((i * 7) % 90) as u8) as char)
            .collect();
        let enc = obfusc50(&s);
        if len <= 50 {
            assert_eq!(enc, s, "strings <= 50 chars must remain untouched by obfusc50");
        } else {
            assert_ne!(enc, s, "strings > 50 chars must be scrambled by obfusc50");
        }
        assert_eq!(obfusc50(&enc), s, "obfusc50 must be an exact involution for len={len}");
    }

    // 2. Round-trip Blue Bossa (16-bar chart) via `export_ireal_url` -> `parse_ireal_url` + auto-dispatch!
    let tpl = builtin_chart_templates()
        .into_iter()
        .find(|t| t.slug == "blue-bossa")
        .unwrap();
    let orig = parse_custom_chart(&tpl.chart_text).unwrap();
    let ireal_url = export_ireal_url(&orig, "Kenny Dorham");
    assert!(ireal_url.starts_with("irealb://"));

    let decoded_vec = parse_ireal_url(&ireal_url).unwrap();
    assert_eq!(decoded_vec.len(), 1);
    let rt = &decoded_vec[0];
    assert_eq!(rt.title, orig.title);
    assert_eq!(rt.bars.len(), orig.bars.len());
    for (a, b) in orig.bars.iter().zip(rt.bars.iter()) {
        assert_eq!(a.chord_symbol, b.chord_symbol, "exact chord symbol round-trip");
    }

    // Auto-dispatch through `parse_custom_chart`!
    let auto_ireal = parse_custom_chart(&ireal_url).unwrap();
    assert_eq!(auto_ireal.bars.len(), orig.bars.len());

    // 3. Multi-song `irealbook://` legacy + `irealb://` obfusc50 playlist parsing (`===` separator)
    let song1_body = "*A[T44D-7 |G7 |C^7 |A7alt Z";
    let song2_body = "*A[T44C-6 |x |F-7 |x |Dh7 |G7alt |C-6 |G7alt Z";
    let song2_obf = format!("{IREAL_OBFUSC_PREFIX}{}", obfusc50(song2_body));
    let playlist_raw = format!(
        "Turnaround=Barry=Medium Swing=C=n={song1_body}===Minor Study=Barry==Bossa Nova=C-=n={song2_obf}==136=3===My Playlist"
    );
    let playlist_url = format!("irealb://{}", percent_encode(&playlist_raw));
    let playlist = parse_ireal_url(&playlist_url).unwrap();
    assert_eq!(playlist.len(), 2, "must parse both songs and ignore trailing playlist title");
    assert_eq!(playlist[0].title, "Turnaround");
    assert_eq!(playlist[0].bars.len(), 4);
    assert_eq!(playlist[1].title, "Minor Study");
    assert_eq!(playlist[1].bars.len(), 8);

    // 4. Impro-Visor `.ls` round-trip on 16-bar Blue Bossa + auto-dispatch + optional melody decode
    let ls_text = export_improvisor_ls(&orig, "Kenny Dorham");
    assert!(ls_text.contains("(title Blue Bossa)"));
    let ls_rt = parse_improvisor_ls(&ls_text).unwrap();
    assert_eq!(ls_rt.bars.len(), orig.bars.len());
    for (a, b) in orig.bars.iter().zip(ls_rt.bars.iter()) {
        assert_eq!(a.chord_symbol, b.chord_symbol, "exact .ls chord round-trip");
    }
    let auto_ls = parse_custom_chart(&ls_text).unwrap();
    assert_eq!(auto_ls.bars.len(), orig.bars.len());

    let ls_with_mel = "\
(title Tiny Melody)
(meter 4 4)
(key 0)
(tempo 132)
(part (type chords))
(section (style swing))
Dm7 | G7 | Cmaj7 | C6 |
(part (type melody))
d+4 f+8 a+8 c++4 r4 b4 g4 e4 c4
";
    let (chart_m, mel_opt) = parse_improvisor_ls_with_melody(ls_with_mel).unwrap();
    assert_eq!(chart_m.bars.len(), 4);
    let mel = mel_opt.expect("must decode optional .ls melody part");
    assert_eq!(mel.len(), 8);
}

#[test]
fn weimar_solo_fingerprint_mlu_and_archetype_proof() {
    use barry_core::{
        analyze_chorus_weimar, analyze_solo_weimar, improvise_barry_solo_with_taste, lookup_standard,
        MidlevelCategory, PlayerNote, SoloStretch, SoloistStyle, TasteProfile,
    };

    // 1. Beat-class histogram sums to 1.0, and offbeat bebop syncopation > on-beat quarters!
    let onbeat_quarters: Vec<PlayerNote> = (0..8)
        .map(|i| PlayerNote {
            onset_beat: i as f64,
            duration_beats: 0.9,
            midi: 60 + (i % 5) as u8 * 2,
            velocity: 90,
        })
        .collect();
    let offbeat_bebop: Vec<PlayerNote> = (0..12)
        .map(|i| PlayerNote {
            onset_beat: 0.5 + i as f64 * 0.5,
            duration_beats: if i % 3 == 0 { 0.85 } else { 0.45 },
            midi: 64 + ((i * 3) % 9) as u8,
            velocity: 100,
        })
        .collect();

    let p_on = analyze_solo_weimar(&onbeat_quarters, 8.0);
    let p_off = analyze_solo_weimar(&offbeat_bebop, 8.0);
    let sum_on: f64 = p_on.beat_class_histogram.iter().sum();
    let sum_off: f64 = p_off.beat_class_histogram.iter().sum();
    assert!((sum_on - 1.0).abs() < 1e-6, "beat-class histogram must sum to 1.0, got {sum_on}");
    assert!((sum_off - 1.0).abs() < 1e-6, "beat-class histogram must sum to 1.0, got {sum_off}");
    assert!(
        p_off.syncopation_index > p_on.syncopation_index + 0.15,
        "offbeat bebop syncopation ({}) must exceed on-beat quarters ({})",
        p_off.syncopation_index,
        p_on.syncopation_index
    );

    // 2. MLU Segmenter separates stepwise Line, triad Arpeggio, >=2b Void rest, and <=3-note Fragment!
    let structured = vec![
        // Beats 0..2.5: 6-note stepwise scalar Line
        PlayerNote { onset_beat: 0.0, duration_beats: 0.45, midi: 60, velocity: 95 },
        PlayerNote { onset_beat: 0.5, duration_beats: 0.45, midi: 62, velocity: 95 },
        PlayerNote { onset_beat: 1.0, duration_beats: 0.45, midi: 64, velocity: 95 },
        PlayerNote { onset_beat: 1.5, duration_beats: 0.45, midi: 65, velocity: 95 },
        PlayerNote { onset_beat: 2.0, duration_beats: 0.45, midi: 67, velocity: 95 },
        PlayerNote { onset_beat: 2.5, duration_beats: 0.45, midi: 69, velocity: 95 },
        // Gap 3.0..6.0 (3.0 beats >= 2.0 -> Void!)
        // Beats 6.0..8.0: 5-note Arpeggio (consecutive 3rd/4th leaps: 60->64->67->71->74)
        PlayerNote { onset_beat: 6.0, duration_beats: 0.45, midi: 60, velocity: 95 },
        PlayerNote { onset_beat: 6.5, duration_beats: 0.45, midi: 64, velocity: 95 },
        PlayerNote { onset_beat: 7.0, duration_beats: 0.45, midi: 67, velocity: 95 },
        PlayerNote { onset_beat: 7.5, duration_beats: 0.45, midi: 71, velocity: 95 },
        PlayerNote { onset_beat: 8.0, duration_beats: 0.45, midi: 74, velocity: 95 },
        // Gap 8.5..11.0 (2.5 beats -> Void!)
        // Beats 11.0..12.5: 2-note Fragment
        PlayerNote { onset_beat: 11.0, duration_beats: 0.5, midi: 72, velocity: 92 },
        PlayerNote { onset_beat: 11.5, duration_beats: 1.0, midi: 71, velocity: 92 },
    ];
    let prof_struct = analyze_solo_weimar(&structured, 16.0);
    let cats: Vec<MidlevelCategory> = prof_struct.midlevel_units.iter().map(|u| u.category).collect();
    assert!(cats.contains(&MidlevelCategory::Line), "must classify stepwise run as Line: {cats:?}");
    assert!(cats.contains(&MidlevelCategory::Arpeggio), "must classify triad skips as Arpeggio: {cats:?}");
    assert!(cats.contains(&MidlevelCategory::Void), "must record >=2-beat gaps as Void: {cats:?}");
    assert!(cats.contains(&MidlevelCategory::Fragment), "must classify 2-note phrase as Fragment: {cats:?}");

    // 3. Sparse Cool input matches Miles/Konitz closer than dense Bebop 8th-note stream!
    let cool_sparse = vec![
        PlayerNote { onset_beat: 0.5, duration_beats: 2.0, midi: 67, velocity: 82 },
        PlayerNote { onset_beat: 3.0, duration_beats: 1.5, midi: 65, velocity: 80 },
        PlayerNote { onset_beat: 7.0, duration_beats: 2.5, midi: 64, velocity: 84 },
        PlayerNote { onset_beat: 12.0, duration_beats: 2.0, midi: 62, velocity: 78 },
    ];
    let p_cool = analyze_solo_weimar(&cool_sparse, 16.0);
    assert!(
        p_cool.closest_archetypes[0].archetype.contains("Cool"),
        "sparse lyrical solo must rank Cool/Miles #1, got {:?}",
        p_cool.closest_archetypes[0]
    );

    // 4. `analyze_chorus_weimar` works seamlessly on generated Barry solos
    let std = lookup_standard("autumn-leaves").unwrap();
    let solo = improvise_barry_solo_with_taste(
        &std.progression,
        std.start_solo_pitch,
        SoloistStyle::Bebop,
        SoloStretch::Develop,
        TasteProfile::Storyteller,
        2,
        11,
    );
    let ch_prof = analyze_chorus_weimar(&solo, std.progression.total_duration().to_f64());
    assert!(ch_prof.note_count >= 40);
    assert!(ch_prof.interval_entropy_bits > 1.0);
}

#[test]
fn improvisor_pcfg_grammar_cell_vault_and_learner_proof() {
    use barry_core::{
        builtin_bebop_cells, builtin_jazz_grammars, generate_pcfg_solo, learn_grammar_from_notes,
        realize_cell_over_chord, PlayerNote,
    };

    let prog = Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::from_int(4), "Dm7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(4), Rational::from_int(4), "G7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "Cmaj7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(12), Rational::from_int(4), "A7alt".parse::<Chord>().unwrap()),
    ]);
    let start: Pitch = "A4".parse().unwrap();

    // 1. All 4 built-in grammars conserve exact bar duration budgets & replay deterministically!
    let grammars = builtin_jazz_grammars();
    assert_eq!(grammars.len(), 4);
    for g in &grammars {
        let s1 = generate_pcfg_solo(g, &prog, start, 77).unwrap();
        let s2 = generate_pcfg_solo(g, &prog, start, 77).unwrap();
        assert_eq!(s1, s2, "PCFG solo must be strictly deterministic for identical seed");
        assert!(!s1.is_empty(), "grammar {} must emit notes", g.name);
        for n in &s1 {
            assert!(
                n.onset + n.duration <= prog.total_duration(),
                "grammar {} exceeded progression duration budget: {:?} + {:?}",
                g.name,
                n.onset,
                n.duration
            );
        }
    }

    // 2. All 12 curated Bebop Cells realize cleanly over all 12 roots!
    let cells = builtin_bebop_cells();
    assert_eq!(cells.len(), 12);
    let roots = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"];
    for cell in &cells {
        for r in roots {
            let ch: Chord = format!("{r}7").parse().unwrap();
            let realized = realize_cell_over_chord(cell, &ch, "B4".parse().unwrap());
            assert!(
                !realized.is_empty(),
                "cell `{}` failed to realize over {ch}",
                cell.id
            );
        }
    }

    // 3. Grammar Learner round-trip preserves sparse vs dense rhythmic density on a brand-new tune!
    let sparse_take = vec![
        PlayerNote { onset_beat: 0.0, duration_beats: 1.5, midi: 65, velocity: 85 },
        PlayerNote { onset_beat: 6.0, duration_beats: 1.5, midi: 67, velocity: 88 },
        PlayerNote { onset_beat: 12.0, duration_beats: 1.5, midi: 64, velocity: 86 },
    ];
    let dense_take: Vec<PlayerNote> = (0..32)
        .map(|i| PlayerNote {
            onset_beat: i as f64 * 0.5,
            duration_beats: 0.5,
            midi: 62 + (i % 7) as u8,
            velocity: 98,
        })
        .collect();

    let g_sparse = learn_grammar_from_notes("UserSparse", &sparse_take, &prog);
    let g_dense = learn_grammar_from_notes("UserDense", &dense_take, &prog);

    let new_tune = Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::from_int(4), "Cm7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(4), Rational::from_int(4), "F7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "Bbmaj7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(12), Rational::from_int(4), "G7alt".parse::<Chord>().unwrap()),
    ]);
    let out_sparse = generate_pcfg_solo(&g_sparse, &new_tune, "G4".parse().unwrap(), 9).unwrap();
    let out_dense = generate_pcfg_solo(&g_dense, &new_tune, "G4".parse().unwrap(), 9).unwrap();
    assert!(
        out_dense.len() > out_sparse.len() * 2,
        "learned dense grammar ({} notes) must preserve much higher density than learned sparse grammar ({} notes)",
        out_dense.len(),
        out_sparse.len()
    );
}

#[test]
fn jazz_voicing_dictionary_rootless_ab_and_five_horn_supersax_proof() {
    use barry_core::{
        generate_jam_chorus, voice_lead_progression_style, CompingStyle, FrontlineMode, JamRequest,
        JazzVoicingStyle, SoloMode, SoloStretch, TasteProfile,
    };

    // 1. RootlessAutoAB alternates A -> B -> A over Dm7 -> G7 -> Cmaj7 with L1 <= 4 per transition!
    let ii_v_i = Timeline::from_events(vec![
        TimedEvent::new(Rational::from_int(0), Rational::from_int(4), "Dm7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(4), Rational::from_int(4), "G7".parse::<Chord>().unwrap()),
        TimedEvent::new(Rational::from_int(8), Rational::from_int(4), "Cmaj7".parse::<Chord>().unwrap()),
    ]);
    let slices = voice_lead_progression_style(&ii_v_i, JazzVoicingStyle::RootlessAutoAB, 48, 72);
    assert_eq!(slices.len(), 3);
    assert_eq!(slices[0].style_used, "Rootless A");
    assert_eq!(slices[1].style_used, "Rootless B");
    assert_eq!(slices[2].style_used, "Rootless A");
    assert!(
        slices[1].vl_l1_from_prev <= 4 && slices[2].vl_l1_from_prev <= 4,
        "RootlessAutoAB ii-V-I must stay ultra-smooth (L1 <= 4), got {} and {}",
        slices[1].vl_l1_from_prev,
        slices[2].vl_l1_from_prev
    );

    // All 9 styles voice cleanly
    for st in [
        JazzVoicingStyle::RootlessA,
        JazzVoicingStyle::RootlessB,
        JazzVoicingStyle::RootlessAutoAB,
        JazzVoicingStyle::BudPowellShell,
        JazzVoicingStyle::SoWhatQuartal,
        JazzVoicingStyle::KennyBarronMin11,
        JazzVoicingStyle::BarrySixthDimDrop2,
        JazzVoicingStyle::BarrySixthDimDrop3,
        JazzVoicingStyle::UpperStructureTriad,
    ] {
        let vs = voice_lead_progression_style(&ii_v_i, st, 45, 78);
        assert_eq!(vs.len(), 3);
        assert!(vs.iter().all(|s| s.pitches.len() >= 3));
    }

    // 2. FiveHornSupersax: 5 simultaneous voices (v5..=v9), v9 == lead - 12, ZERO < 3 st rubs!
    let five = generate_jam_chorus(&JamRequest {
        song_slug: "autumn-leaves".into(),
        comp_style: CompingStyle::SwingSyncopated,
        solo_mode: SoloMode::BebopSolo,
        solo_stretch: SoloStretch::Develop,
        solo_taste: TasteProfile::Storyteller,
        frontline_mode: FrontlineMode::FiveHornSupersax,
        chorus_index: 2,
        seed: 42,
        ..Default::default()
    })
    .unwrap();

    let mut by_onset: std::collections::BTreeMap<Rational, Vec<(usize, i16)>> =
        std::collections::BTreeMap::new();
    for n in &five.notes {
        if n.voice_index >= 5 {
            by_onset
                .entry(n.onset)
                .or_default()
                .push((n.voice_index, n.pitch.semitones()));
        }
    }
    let mut five_voice_hits = 0usize;
    for (on, voices) in by_onset {
        let lead = voices.iter().find(|&&(vi, _)| vi == 5).map(|&(_, m)| m);
        let bari = voices.iter().find(|&&(vi, _)| vi == 9).map(|&(_, m)| m);
        if let (Some(l), Some(b)) = (lead, bari) {
            assert_eq!(b, l - 12, "Baritone Sax (v9) must double Lead (v5) strictly -12 st at {on}");
        }
        let mut ms: Vec<i16> = voices.iter().map(|&(_, m)| m).collect();
        ms.sort_unstable();
        ms.dedup();
        if ms.len() == 5 {
            five_voice_hits += 1;
        }
        for w in ms.windows(2) {
            assert!(
                w[1] - w[0] >= 3,
                "muddy < 3 st rub in FiveHornSupersax ({:?}) at onset {on}",
                ms
            );
        }
    }
    assert!(
        five_voice_hits >= 25,
        "FiveHornSupersax must produce >= 25 full 5-voice block soli slices, got {five_voice_hits}"
    );
}

#[test]
fn barry_movement_mini_dsl_rational_subdivision_proof() {
    use barry_core::{eval_movement_pattern, SixthDimScale, SpreadKind};

    let c6 = SixthDimScale::major6("C".parse().unwrap());
    let start = c6.chord_at(0, SpreadKind::Drop2, 4);
    let tl = eval_movement_pattern(&start, &c6, "+1 +1 c(+1,-1) [-1 -1] v(0,0,+1,+1) b1").unwrap();

    assert_eq!(tl.len(), 7, "6 top-level slots with one 2-step subdivision = 7 voicing events");
    assert_eq!(tl.total_duration(), Rational::from_int(6));
    assert_eq!(tl.events()[3].duration, Rational::new(1, 2).unwrap());
    assert_eq!(tl.events()[4].duration, Rational::new(1, 2).unwrap());
    // Step 2 is contrary expansion `c(+1,-1)` so span must grow relative to Step 1
    assert!(
        tl.events()[2].value.span_semitones() > tl.events()[1].value.span_semitones(),
        "c(+1,-1) must widen voicing span in contrary motion"
    );
}

#[test]
fn cc0_provenance_and_ten_channel_midi_pro_mode_proof() {
    use barry_core::{
        builtin_standards, harmonize_melody, midi_channel_for_voice, HarmonizeConfig, SoloMode,
    };

    // 1. Clean-Room CC0 Contrafact & Provenance Audit across all 10 built-in standards
    let standards = builtin_standards();
    assert_eq!(standards.len(), 10);
    for std in &standards {
        assert!(
            !std.provenance.trim().is_empty(),
            "standard `{}` must carry explicit provenance metadata",
            std.slug
        );
        if let Some(ref mel) = std.melody {
            assert!(
                std.provenance.contains("CC0"),
                "standard `{}` bundles a melody and MUST declare Original CC0 contrafact provenance: {}",
                std.slug,
                std.provenance
            );
            let res = harmonize_melody(mel, &std.progression, &HarmonizeConfig::default()).unwrap();
            assert_eq!(res.timeline.len(), mel.len());
        }
    }

    // 2. 10-Channel Pro Mode MIDI Voice -> Channel Map (`0..=8` + GM Drums on `9`)
    assert_eq!(midi_channel_for_voice(0, SoloMode::BebopSolo), 0); // Ch1 Bass
    for v in 1..=4 {
        assert_eq!(midi_channel_for_voice(v, SoloMode::BebopSolo), 1); // Ch2 Comp
    }
    assert_eq!(midi_channel_for_voice(5, SoloMode::BebopSolo), 2); // Ch3 Lead H1
    assert_eq!(midi_channel_for_voice(6, SoloMode::BebopSolo), 3); // Ch4 Counter/H2
    assert_eq!(midi_channel_for_voice(7, SoloMode::BebopSolo), 4); // Ch5 Horn 3
    assert_eq!(midi_channel_for_voice(8, SoloMode::BebopSolo), 5); // Ch6 Horn 4
    assert_eq!(midi_channel_for_voice(9, SoloMode::BebopSolo), 6); // Ch7 Bari / H5
    assert_eq!(midi_channel_for_voice(10, SoloMode::BebopSolo), 7); // Ch8 Guide-Tone Pad
    assert_eq!(midi_channel_for_voice(11, SoloMode::BebopSolo), 8); // Ch9 Sampler Chops
    assert_eq!(midi_channel_for_voice(2, SoloMode::SamplerChop), 8); // Ch9 Sampler Chops in MPC mode
}

#[test]
fn ireal_custom_chart_trading_fours_and_weimar_proof() {
    use barry_core::{
        builtin_chart_templates, export_ireal_url, parse_custom_chart, respond_to_player_fours,
        PlayerNote,
    };

    // Export Blue Bossa to an `irealb://` URL, auto-parse via `parse_custom_chart`, and Trade 4s!
    let tpl = builtin_chart_templates()
        .into_iter()
        .find(|t| t.slug == "blue-bossa")
        .unwrap();
    let orig = parse_custom_chart(&tpl.chart_text).unwrap();
    let url = export_ireal_url(&orig, "Practice User");
    assert!(url.starts_with("irealb://"));

    let parsed = parse_custom_chart(&url).unwrap();
    assert_eq!(parsed.total_bars, 16);

    // 4-bar player take over Bars 1–4 (`Cm6 | Cm6 | Fm7 | Fm7`)
    let take = vec![
        PlayerNote { onset_beat: 0.0, duration_beats: 1.0, midi: 63, velocity: 96 }, // Eb4 (b3 of Cm6)
        PlayerNote { onset_beat: 1.5, duration_beats: 0.5, midi: 67, velocity: 100 }, // G4
        PlayerNote { onset_beat: 2.0, duration_beats: 1.5, midi: 69, velocity: 98 }, // A4 (6 of Cm6)
        PlayerNote { onset_beat: 8.0, duration_beats: 1.0, midi: 68, velocity: 96 }, // Ab4 (b3 of Fm7)
        PlayerNote { onset_beat: 9.5, duration_beats: 0.5, midi: 65, velocity: 94 }, // F4
        PlayerNote { onset_beat: 10.0, duration_beats: 2.0, midi: 63, velocity: 96 }, // Eb4 (b7 of Fm7)
    ];

    let resp = respond_to_player_fours(&take, &parsed.progression, 0, 4, 23);
    assert_eq!(resp.audit.note_count, take.len());
    assert!(resp.audit.downbeat_chord_tone_pct >= 75.0);
    assert!(resp.answer_notes.len() >= 8);
    assert_eq!(resp.weimar_profile.note_count, take.len());
    assert!(!resp.weimar_profile.closest_archetypes.is_empty());
}

#[test]
fn adversarial_utf8_malformed_interop_and_dsl_never_panic() {
    use barry_core::{
        eval_movement_pattern, parse_custom_chart, parse_improvisor_ls,
        parse_improvisor_ls_with_melody, parse_ireal_url, SixthDimKind, SpreadKind,
    };

    // 1. Non-ASCII leading tokens (smart quotes, bullets, dashes, delta, half-dim) must NEVER panic on char boundaries!
    for weird in [
        "“Cmaj7” | • Dm7 | – G7 | ΔC | ø7 | ♭B7",
        "   ",
        "| | | |",
        "🔥🔥🔥 | ©®™",
    ] {
        let _ = parse_custom_chart(weird);
    }

    // 2. Malformed / truncated iReal URLs must return clean Err without panicking
    for bad_ireal in [
        "",
        "irealb://",
        "irealb://OnlyTitle",
        "irealb://A=B=C=D=E=1r34LbKcu7",
        "irealb://%ZZ%GG=bad=url=C=n=1r34LbKcu7=0=0",
    ] {
        let _ = parse_ireal_url(bad_ireal);
    }

    // 3. Adversarial deeply nested Impro-Visor .ls s-expressions & runaway octave +++ / --- tokens
    let deep_ls = format!("{}section Cmaj7{}", "(".repeat(400), ")".repeat(400));
    let _ = parse_improvisor_ls(&deep_ls);

    let extreme_oct_ls = format!(
        "(title Test)\n(section (style swing)) Cmaj7 | G7 |\n(part (type melody) c{}4 d{}8 r999999)",
        "+".repeat(500),
        "-".repeat(500)
    );
    let _ = parse_improvisor_ls_with_melody(&extreme_oct_ls);

    // 4. Empty / garbage Movement Mini-DSL strings must return Err or clean result without panicking
    let sc = SixthDimScale::new(SpelledPitchClass::C, SixthDimKind::Major6Dim);
    let start_v = sc.chord_at(0, SpreadKind::Drop2, 4);
    for bad_dsl in ["", "   ", "!!! ??? @@@", "[[[[", "]]]]", "step(999999)"] {
        let _ = eval_movement_pattern(&start_v, &sc, bad_dsl);
    }
}

#[test]
fn adversarial_empty_progressions_1bar_extreme_params_and_trade2_proof() {
    use amadeus_core::Timeline;
    use barry_core::{
        analyze_solo_weimar, apply_frontline_arrangement, builtin_jazz_grammars,
        critique_solo_taste, generate_jam_chorus, generate_pcfg_solo,
        harmonize_five_horn_supersax, improvise_barry_solo_with_taste, parse_custom_chart,
        respond_to_player_fours, FrontlineMode, JamRequest, PlayerNote, SoloMode, SoloStretch,
        SoloistStyle, TasteProfile,
    };

    // 1. Empty Timeline<Chord> must NEVER panic in any soloist/taste/ensemble/practice/grammar entrypoint!
    let empty_tl: Timeline<Chord> = Timeline::from_events(Vec::new());
    let g4: Pitch = "G4".parse().unwrap();
    let empty_solo = improvise_barry_solo_with_taste(
        &empty_tl,
        g4,
        SoloistStyle::Bebop,
        SoloStretch::AutoBuild,
        TasteProfile::Storyteller,
        1,
        7,
    );
    assert!(empty_solo.notes.is_empty());
    let empty_crit = critique_solo_taste(&empty_solo, &empty_tl, TasteProfile::Storyteller, "None");
    assert_eq!(empty_crit.overall_score, 0.0);

    let empty_trade = respond_to_player_fours(&[], &empty_tl, 0, 4, 7);
    assert!(empty_trade.answer_notes.is_empty());

    let empty_front = apply_frontline_arrangement(
        FrontlineMode::FiveHornSupersax,
        Vec::new(),
        &[],
        &empty_tl,
        g4,
        SoloistStyle::Bebop,
        SoloStretch::Inside,
        TasteProfile::Storyteller,
        1,
        7,
    );
    assert!(empty_front.notes.is_empty());

    let grammars = builtin_jazz_grammars();
    assert!(generate_pcfg_solo(&grammars[0], &empty_tl, g4, 1).is_err());

    // 2. 1-bar custom chart + extreme transpose/BPM/NaN/Inf params across FiveHornSupersax & SamplerChop
    let req = JamRequest {
        song_slug: "__custom__".into(),
        custom_chart: Some("| Cmaj7 |".into()),
        frontline_mode: FrontlineMode::FiveHornSupersax,
        transpose_semitones: 12,
        bpm_override: Some(f64::NAN),
        swing_override: Some(f64::INFINITY),
        ..JamRequest::default()
    };
    let one_bar = generate_jam_chorus(&req).unwrap();
    assert!(one_bar.bpm.is_finite() && (60.0..=260.0).contains(&one_bar.bpm));
    assert!(one_bar.swing_ratio.is_finite() && (0.50..=0.72).contains(&one_bar.swing_ratio));
    assert!(!one_bar.notes.is_empty());

    let mut req_sampler = req.clone();
    req_sampler.solo_mode = SoloMode::SamplerChop;
    req_sampler.bpm_override = Some(500.0);
    req_sampler.transpose_semitones = -12;
    let chop_one_bar = generate_jam_chorus(&req_sampler).unwrap();
    assert!((60.0..=260.0).contains(&chop_one_bar.bpm));

    // 3. Trading-4s with trade_bars == 2 must emit cleanly ordered non-colliding notes (Phase A -> B -> Enclosure)
    let chart = parse_custom_chart("| Dm7 | G7 | Cmaj7 | A7alt |").unwrap();
    let dirty_take = vec![
        PlayerNote { onset_beat: f64::NAN, duration_beats: 1.0, midi: 65, velocity: 90 },
        PlayerNote { onset_beat: 0.0, duration_beats: f64::INFINITY, midi: 65, velocity: 95 },
        PlayerNote { onset_beat: 1.0, duration_beats: -2.0, midi: 69, velocity: 92 },
        PlayerNote { onset_beat: 2.0, duration_beats: 0.5, midi: 72, velocity: 98 },
    ];
    let trade2 = respond_to_player_fours(&dirty_take, &chart.progression, 0, 2, 19);
    assert_eq!(trade2.answer_bar_count, 2);
    assert!(trade2.answer_notes.len() >= 4);
    for pair in trade2.answer_notes.windows(2) {
        assert!(
            pair[1].onset >= pair[0].onset,
            "trade_bars=2 answer notes must be monotonically ordered: {:?} vs {:?}",
            pair[0].onset,
            pair[1].onset
        );
    }

    // 4. Weimar fingerprint on empty, 1-note, and NaN/Inf inputs must always be finite
    let w_empty = analyze_solo_weimar(&[], f64::NAN);
    assert_eq!(w_empty.note_count, 0);
    assert!(w_empty.total_beats.is_finite());

    let w_dirty = analyze_solo_weimar(&dirty_take, f64::INFINITY);
    assert_eq!(w_dirty.note_count, 3); // NaN onset filtered cleanly!
    assert!(w_dirty.syncopation_index.is_finite());
    assert!(w_dirty.interval_entropy_bits.is_finite());

    // 5. 5-Horn Supersax boundary registers (very low F3, mid C5, very high F6) across chord qualities
    for sym in ["Cmaj7", "Dm7", "G7alt", "Bm7b5"] {
        let ch: Chord = sym.parse().unwrap();
        for lead_s in ["F3", "C5", "F6"] {
            let lead: Pitch = lead_s.parse().unwrap();
            let horns = harmonize_five_horn_supersax(lead, &ch);
            if lead_s == "F3" {
                assert!(
                    (3..=4).contains(&horns.len()),
                    "extreme low F3 must still emit 3–4 clean non-muddy horns on {sym}"
                );
            } else {
                assert_eq!(
                    horns.len(),
                    4,
                    "5-horn must return 4 harmony horns under {lead_s} on {sym}"
                );
            }
            for h in &horns {
                let m = h.midi().unwrap();
                assert!(m <= 127);
            }
        }
    }
}

#[test]
fn melodic_and_harmonic_minor_sixth_dim_symmetry_proof() {
    use barry_core::{all_borrows, SixthDimKind, SixthDimScale, SpreadKind};

    assert_eq!(SixthDimKind::all().len(), 6);
    for kind in SixthDimKind::all() {
        for chroma in 0..12u8 {
            let tonic = SpelledPitchClass::from_chroma(chroma, SpellingPreference::Flat);
            let sc = SixthDimScale::new(tonic, kind);
            let scale_pcs = sc.as_scale().pcset();
            let tonic_pcs = sc.tonic_chord().pcset();
            let dim_pcs = sc.diminished_chord().pcset();

            assert_eq!(scale_pcs.len(), 8, "{sc} must have 8 distinct pitch classes");
            assert_eq!(tonic_pcs.len(), 4, "{sc} tonic must have 4 pitch classes");
            assert_eq!(dim_pcs.len(), 4, "{sc} dim7 must have 4 pitch classes");
            assert!(
                (tonic_pcs & dim_pcs).is_empty(),
                "{sc} tonic and passing °7 must be 100% disjoint"
            );
            assert_eq!(tonic_pcs | dim_pcs, scale_pcs);

            // Verify 9-chord cycle + 1/2/3-note borrowing
            let cyc = sc.harmonized_cycle(SpreadKind::Drop2, 4);
            assert_eq!(cyc.len(), 9);
            assert!(!all_borrows(&cyc[0], &sc, 1).is_empty());
            assert!(!all_borrows(&cyc[0], &sc, 2).is_empty());
            assert!(!all_borrows(&cyc[0], &sc, 3).is_empty());
        }
    }

    // Specific Harmonic Minor 6th-Dim (`1 2 b3 4 5 b6 b7 7`) check on C
    let c_harm = SixthDimScale::harmonic_minor6(SpelledPitchClass::C);
    let pcs = c_harm.as_scale().pcset().to_vec();
    assert_eq!(pcs, vec![0, 2, 3, 5, 7, 8, 10, 11]);
    assert_eq!(c_harm.tonic_chord().quality, amadeus_core::ChordQuality::Minor7);

    // Melodic Minor 6th-Dim spells #5 (`G#` on C)
    let c_mel = SixthDimScale::melodic_minor6(SpelledPitchClass::C);
    let step5 = c_mel.pitch_at_step(5, 4);
    assert_eq!(step5.to_string(), "G#4");
}

#[test]
fn alan_kingstone_guitar_fretboard_solver_proof() {
    use barry_core::{
        solve_barry_guitar_voicings, GuitarDropType, GuitarStringSet, MAX_GUITAR_FRET,
    };

    let cases = [
        ("Cmaj6", GuitarDropType::Drop2, GuitarStringSet::S4321),
        ("Cm6", GuitarDropType::Drop2, GuitarStringSet::S5432),
        ("G7", GuitarDropType::Drop2, GuitarStringSet::S6543),
        ("G7b5", GuitarDropType::Drop3, GuitarStringSet::S5321),
        ("Dm6", GuitarDropType::Drop3, GuitarStringSet::S6432),
        ("Cm(harm)", GuitarDropType::Drop24, GuitarStringSet::S5421),
        ("F#m6", GuitarDropType::Drop24, GuitarStringSet::S6532),
    ];

    for (sym, dt, ss) in cases {
        let study = solve_barry_guitar_voicings(sym, dt, ss).unwrap();
        assert_eq!(study.voicings.len(), 8, "expected 8 inversions for {sym} {dt:?} {ss:?}");
        for (idx, grip) in study.voicings.iter().enumerate() {
            assert_eq!(grip.inversion, idx);
            assert_eq!(grip.is_diminished, idx % 2 == 1);
            assert_eq!(grip.midi_notes.len(), 4);
            assert_eq!(grip.note_names.len(), 4);
            assert_eq!(grip.roles.len(), 4);
            let played_count = grip.frets.iter().filter(|f| f.is_some()).count();
            assert_eq!(played_count, 4);
            for &s_idx in &ss.indices() {
                let f = grip.frets[s_idx].expect("active string must be fretted");
                assert!(f <= MAX_GUITAR_FRET);
            }
            assert!((15.0..=100.0).contains(&grip.playability_score));
        }
    }
}

#[test]
fn spaced_repetition_daily_barry_trainer_sm2_proof() {
    use barry_core::{generate_barry_drill, grade_barry_drill};

    let categories = [
        "sixth_dim_inversion",
        "borrow_chord",
        "half_step_parity",
        "dim_parent_ear",
        "upper_structure",
    ];
    for cat in categories {
        for diff in 1..=3u8 {
            let d1 = generate_barry_drill(cat, diff, 77);
            let d2 = generate_barry_drill(cat, diff, 77);
            assert_eq!(d1.id, d2.id);
            assert_eq!(d1.category, cat);
            assert!(!d1.prompt.is_empty());
            assert!(!d1.choices.is_empty());
            assert!(d1.choices.iter().any(|c| c.value == d1.correct_value));
            assert!(!d1.reference_midi.is_empty());

            // 1. Multiple-choice correct advances SM-2 reps 0 -> 1 (1d) -> 2 (6d) -> 3 (>= 14d)
            let g1 = grade_barry_drill(&d1, &d1.correct_value, &[], 2.5, 0.0, 0).unwrap();
            assert!(g1.correct && g1.quality == 5 && g1.next_reps == 1 && g1.next_interval_days == 1.0);
            let g2 = grade_barry_drill(
                &d1,
                &d1.correct_value,
                &[],
                g1.next_ease,
                g1.next_interval_days,
                g1.next_reps,
            )
            .unwrap();
            assert!(g2.correct && g2.next_reps == 2 && g2.next_interval_days == 6.0);
            let g3 = grade_barry_drill(
                &d1,
                &d1.correct_value,
                &[],
                g2.next_ease,
                g2.next_interval_days,
                g2.next_reps,
            )
            .unwrap();
            assert!(g3.correct && g3.next_reps == 3 && g3.next_interval_days >= 14.0);

            // 2. Wrong answer resets SM-2 reps to 0, interval to 1.0, ease >= 1.3
            let gw = grade_barry_drill(&d1, "__wrong__", &[], 1.4, 15.0, 3).unwrap();
            assert!(!gw.correct && gw.next_reps == 0 && gw.next_interval_days == 1.0 && gw.next_ease >= 1.3);

            // 3. Live MIDI / Mic pitch-class grading matches expected_pcs
            let live_midis: Vec<u8> = d1.expected_pcs.iter().map(|&pc| 60 + pc).collect();
            let gm = grade_barry_drill(&d1, "", &live_midis, 2.5, 0.0, 0).unwrap();
            assert!(gm.correct && gm.quality == 5);
        }
    }
}

#[test]
fn concert_arc_and_ballad_rubato_solo_piano_proof() {
    use barry_core::{
        generate_ballad_rubato, generate_concert_arrangement, CompingStyle, ConcertSectionKind,
        JamRequest, MinorSixthDimFlavor, SoloMode,
    };

    let req = JamRequest {
        song_slug: "autumn-leaves".into(),
        minor_sixth_dim_flavor: MinorSixthDimFlavor::HarmonicMinor6,
        seed: 19,
        ..JamRequest::default()
    };

    let concert = generate_concert_arrangement(&req).unwrap();
    assert_eq!(concert.sections.len(), 6);
    assert_eq!(concert.sections[0].kind, ConcertSectionKind::Intro);
    assert_eq!(concert.sections[1].kind, ConcertSectionKind::Head);
    assert_eq!(concert.sections[2].kind, ConcertSectionKind::SoloBuild);
    assert_eq!(concert.sections[3].kind, ConcertSectionKind::TradingFours);
    assert_eq!(concert.sections[4].kind, ConcertSectionKind::FiveHornShout);
    assert_eq!(concert.sections[5].kind, ConcertSectionKind::TagEnding);
    assert_eq!(concert.sections[4].intensity, 1.0);
    assert!(concert.total_bars >= 100);
    assert!(concert.notes.len() >= 1500);
    for pair in concert.sections.windows(2) {
        assert!((pair[0].end_beat - pair[1].start_beat).abs() < 1e-6);
    }

    let ballad = generate_ballad_rubato(&req).unwrap();
    assert_eq!(ballad.comp_style, CompingStyle::BalladRubato);
    assert_eq!(ballad.solo_mode, SoloMode::LockedHands);
    assert!((60.0..=80.0).contains(&ballad.bpm));
    assert!(!ballad.notes.is_empty());
    assert!(ballad.cues.iter().any(|c| c.scale_name.contains("harmonic_minor_6th_diminished")));
}

#[test]
fn empirical_dual_lens_corpus_benchmark_proof() {
    use barry_core::run_dual_lens_corpus_benchmark;

    let report = run_dual_lens_corpus_benchmark();
    assert_eq!(report.idioms.len(), 5);
    assert!(report.mean_parsimony_ratio > 0.0);
    assert!(report.mean_spiral_tensile_strain > 0.0);
    for row in &report.idioms {
        assert!(row.spiral_tensile_strain.is_finite() && row.spiral_tensile_strain > 0.0);
        assert!(row.spiral_cloud_diameter.is_finite() && row.spiral_cloud_diameter > 0.0);
        assert!(row.weimar_interval_entropy.is_finite());
    }
    // Baroque diatonic cadences must have lower Spiral Array tensile strain than Post-Bop Coltrane major-third portals!
    assert!(
        report.idioms[0].spiral_tensile_strain < report.idioms[3].spiral_tensile_strain,
        "Baroque ({:.3}) should have lower Spiral Array tensile strain than Coltrane ({:.3})",
        report.idioms[0].spiral_tensile_strain,
        report.idioms[3].spiral_tensile_strain
    );
    let md = report.to_markdown();
    assert!(md.contains("Baroque Chorale Cadences"));
    assert!(md.contains("Post-Bop Coltrane"));
    assert!(md.contains("Monk Quartal"));
}

#[test]
fn adaptive_swing_micro_timing_and_reactive_comping_proof() {
    use barry_core::{
        apply_adaptive_swing_to_beat, compute_reactive_comping, empirical_swing_ratio,
        instrument_groove_profile, GrooveRole, EMPIRICAL_SWING_CURVE,
    };

    // Curve footprint check (<50 KB easily; strictly monotonic decreasing from 60 to 320 BPM)
    assert!(std::mem::size_of_val(EMPIRICAL_SWING_CURVE) < 1024);
    let r60 = empirical_swing_ratio(60.0);
    let r120 = empirical_swing_ratio(120.0);
    let r200 = empirical_swing_ratio(200.0);
    let r300 = empirical_swing_ratio(300.0);
    assert!(r60 > r120 && r120 > r200 && r200 > r300);
    assert!((r120 - 0.667).abs() < 0.005);

    // Groove roles: bass slightly ahead, comping laid back, attenuated at burning tempos
    let g120 = instrument_groove_profile(120.0);
    let g280 = instrument_groove_profile(280.0);
    assert!(g120.bass_ms < 0.0);
    assert!(g120.comping_layback_ms > 0.0);
    assert!(g120.comping_layback_ms > g280.comping_layback_ms);

    // Beat warping places offbeat 0.5 near empirical swing ratio
    let warped = apply_adaptive_swing_to_beat(0.5, 120.0, GrooveRole::Ride);
    assert!((warped - 0.667).abs() < 0.02);

    // ReaLJam reactive accompaniment: dense high solo -> Leave Space + lower register shift
    let dense_high = compute_reactive_comping(0.88, 0.40, 80.0, 145.0);
    let sparse_low = compute_reactive_comping(0.15, 0.25, 52.0, 145.0);
    assert_eq!(dense_high.mode_label, "Leave Space");
    assert_eq!(sparse_low.mode_label, "Call & Response");
    assert!(dense_high.comping_sparsity > sparse_low.comping_sparsity);
    assert!(sparse_low.answer_density > dense_high.answer_density);
    assert!(dense_high.register_shift < 0);
    assert!(sparse_low.register_shift > 0);
}

#[test]
fn pluggable_expressive_sidecar_symbolic_guard_proof() {
    use barry_core::{
        validate_sidecar_output, DeterministicFallbackEngine, ExpressiveEngine,
        ExpressiveSidecarRequest, SidecarNoteEvent,
    };

    let req = ExpressiveSidecarRequest {
        protocol_version: "barry-expressive/1.0".into(),
        tempo_bpm: 152.0,
        style: "bebop".into(),
        chord_symbols: vec!["Dm7".into(), "G7".into(), "Cmaj6".into()],
        notes: vec![
            SidecarNoteEvent {
                pitch_midi: 62,
                start_beat: 0.0,
                duration_beats: 0.5,
                velocity: 84,
                micro_offset_ms: 0.0,
            },
            SidecarNoteEvent {
                pitch_midi: 65,
                start_beat: 0.5,
                duration_beats: 0.5,
                velocity: 80,
                micro_offset_ms: 0.0,
            },
            SidecarNoteEvent {
                pitch_midi: 69,
                start_beat: 1.0,
                duration_beats: 0.5,
                velocity: 88,
                micro_offset_ms: 0.0,
            },
        ],
    };

    let fallback = DeterministicFallbackEngine::default().render_expressive(&req);
    let good = validate_sidecar_output(&req, &fallback);
    assert!(good.accepted, "deterministic engine must always pass guard: {:?}", good.violations);
    assert_eq!(good.sanitized_notes.len(), 3);

    // Adversarial sidecar attempting to hallucinate a pitch & drift beat wildly -> MUST be rejected!
    let mut bad_resp = fallback.clone();
    bad_resp.notes[1].pitch_midi = 66;
    bad_resp.notes[2].start_beat = 5.0;
    bad_resp.notes[0].micro_offset_ms = 120.0;
    let verdict = validate_sidecar_output(&req, &bad_resp);
    assert!(!verdict.accepted);
    assert!(verdict.violations.len() >= 3);
    assert_eq!(
        verdict.sanitized_notes[1].pitch_midi, 65,
        "guard must restore exact symbolic pitch via deterministic fallback"
    );
}

#[test]
fn dual_geometry_tonnetz_spiral_and_q4_proof() {
    use barry_core::{dual_geometry_frame, dual_geometry_progression};

    // Single frame: G7 -> Cmaj6 in C major
    let f = dual_geometry_frame("Cmaj6", "C major", Some("G7")).unwrap();
    assert_eq!(f.tonnetz.vertices.len(), 3);
    assert!(f.tonnetz.plr_transform.is_some());
    assert!(f.spiral.tensile_strain.is_finite());
    assert!(f.spiral.cloud_diameter > 0.0);
    assert_eq!(f.q4.vertices.len(), 16, "Q4 hypercube has exactly 16 vertices");
    assert_eq!(f.q4.edges.len(), 32, "Q4 hypercube has exactly 32 Hamming-1 edges");
    assert_eq!(f.q4.vertices.iter().filter(|v| v.is_active).count(), 1);
    assert_eq!(f.q4.scale_degrees_pcs.len(), 8);
    assert_eq!(f.q4.borrow_arrows.len(), 4);

    // Progression: Giant Steps has higher Spiral Array tensile strain than Autumn Leaves
    let autumn = dual_geometry_progression("autumn-leaves").unwrap();
    let giant = dual_geometry_progression("giant-steps").unwrap();
    assert!(!autumn.frames.is_empty());
    assert!(!giant.frames.is_empty());
    assert!(giant.total_plr_steps > 0);
    assert!(giant.parent_switches > 0);
    assert!(
        giant.mean_tensile_strain > autumn.mean_tensile_strain,
        "Giant Steps ({:.3}) should show higher Spiral Tensile Strain than Autumn Leaves ({:.3})",
        giant.mean_tensile_strain,
        autumn.mean_tensile_strain
    );

    // Custom chord text works cleanly too
    let custom = dual_geometry_progression("Dm7 | G7 | Cmaj6 | A7").unwrap();
    assert_eq!(custom.frames.len(), 4);
}

#[test]
fn beat_lookahead_six_bus_bar_slice_streaming_proof() {
    use std::time::Instant;
    use barry_core::{
        generate_jam_bar_slice, BassFeelMode, FrontlineMode, JamRequest, MotifState,
        PianoMasterStyle,
    };

    let req = JamRequest {
        song_slug: "autumn-leaves".into(),
        piano_master_style: Some(PianoMasterStyle::BarryScaleOfChords),
        bass_feel: BassFeelMode::BrokenTimeConversational,
        frontline_mode: FrontlineMode::FiveHornSupersax,
        seed: 7,
        ..JamRequest::default()
    };

    let t0 = Instant::now();
    let mut motif_state = MotifState::default();
    let mut badges_seen = 0usize;
    for bar in 0..32u32 {
        let slice = generate_jam_bar_slice(&req, bar, Some(&motif_state)).unwrap();
        assert_eq!(slice.bar_index, bar % slice.total_bars);
        // Verify ALL 6 amadeus-worklet v2 buses (0..=5) are populated!
        for bus in 0..=5u8 {
            assert!(
                slice.events.iter().any(|e| e.bus == bus),
                "bar {bar} missing events for worklet bus {bus}"
            );
        }
        // Verify all onsets fall inside [0.0, 4.0) and velocities in 1..=127
        for ev in &slice.events {
            assert!((0.0..4.0).contains(&ev.onset_beats));
            assert!(ev.velocity >= 1 && ev.velocity <= 127);
            assert!(ev.hz > 0.0 && ev.hz.is_finite());
        }
        if slice.active_motif_badge.is_some() {
            badges_seen += 1;
        }
        motif_state = slice.motif_state;
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    assert!(badges_seen >= 8, "MotifMemory should fire across landmark/shout bars");
    assert!(motif_state.seed.is_some());
    assert!(
        elapsed_ms / 32.0 < 5.0,
        "bar-slice generation should stay fast (got {:.3} ms/bar in debug)",
        elapsed_ms / 32.0
    );
}

#[test]
fn polyphonic_voicing_xray_coach_proof() {
    use barry_core::xray_polyphonic_voicing;

    // 1. G7b9 via Bm6 / Bdim7
    let g7b9 = xray_polyphonic_voicing(&[59, 62, 65, 68], Some("G7"), Some("Cmaj6"));
    assert_eq!(g7b9.dim_parent, "D2");
    assert!(!g7b9.resolutions.is_empty());
    assert_eq!(g7b9.resolutions[0].target_chord, "C6");

    // 2. Bill Evans Rootless Dm9 (F3 A3 C4 E4)
    let evans = xray_polyphonic_voicing(&[53, 57, 60, 64], Some("Dm7"), Some("G7"));
    assert_eq!(evans.voicing_style, "Bill Evans Rootless A/B");
    assert_eq!(evans.drop_kind, "Rootless");
    assert_eq!(evans.pitch_classes.len(), 4);

    // 3. Red Garland / Barry Locked-Hands Block (C4 E4 G4 A4 C5)
    let block = xray_polyphonic_voicing(&[60, 64, 67, 69, 72], Some("C6"), None);
    assert_eq!(block.drop_kind, "Locked-Hands");

    // 4. Monk Retained-Borrow Semitone Rub Cluster (E4 F4 G4 B4)
    let monk = xray_polyphonic_voicing(&[64, 65, 67, 71], Some("Cmaj7"), None);
    assert!(monk.voicing_style.contains("Monk") || monk.tension_color.contains("Monk"));

    // 5. Alan Kingstone Drop-2 (G3 C4 E4 A4 -> span 14 st)
    let king = xray_polyphonic_voicing(&[55, 60, 64, 69], Some("C6"), None);
    assert_eq!(king.drop_kind, "Drop-2");
}

#[test]
fn piano_masters_and_conversational_bass_feel_proof() {
    use barry_core::{
        generate_bass_master_bar, generate_jam_chorus, generate_piano_master_bar, BassFeelMode,
        JamRequest, PianoMasterStyle,
    };

    let c6: amadeus_core::Chord = "C6".parse().unwrap();
    let g7: amadeus_core::Chord = "G7".parse().unwrap();

    for style in [
        PianoMasterStyle::BudPowellShellLine,
        PianoMasterStyle::BillEvansConversational,
        PianoMasterStyle::RedGarlandBlockLock,
        PianoMasterStyle::BarryScaleOfChords,
    ] {
        let notes = generate_piano_master_bar(&c6, Some(&g7), style, 0, 1, 1);
        assert!(!notes.is_empty(), "{style:?} must produce comping notes");
    }

    for feel in [
        BassFeelMode::FourWalk,
        BassFeelMode::TwoFeelToWalk,
        BassFeelMode::DominantPedalBuild,
        BassFeelMode::BrokenTimeConversational,
    ] {
        let b0 = generate_bass_master_bar(&c6, Some(&g7), feel, 0, 1, 1);
        assert!(!b0.is_empty(), "{feel:?} must produce bass notes");
        if feel == BassFeelMode::TwoFeelToWalk {
            assert_eq!(b0.len(), 2, "TwoFeelToWalk starts in 2-feel on Chorus 1 Bar 0");
            let b_solo = generate_bass_master_bar(&c6, Some(&g7), feel, 0, 2, 1);
            assert_eq!(b_solo.len(), 4, "TwoFeelToWalk opens to 4-feel walk on Chorus 2");
        }
    }

    // End-to-end inside generate_jam_chorus
    let ch = generate_jam_chorus(&JamRequest {
        song_slug: "autumn-leaves".into(),
        piano_master_style: Some(PianoMasterStyle::BudPowellShellLine),
        bass_feel: BassFeelMode::DominantPedalBuild,
        chorus_index: 2,
        ..JamRequest::default()
    })
    .unwrap();
    assert!(!ch.notes.is_empty());
    assert!(ch.active_motif_badge.is_some());
}

#[test]
fn long_range_multi_chorus_motif_memory_proof() {
    use barry_core::motif_memory::{
        develop_motif_over_chord, extract_motif_seed, step_motif_memory, MotifState,
        MotifTransform,
    };

    let cm7: amadeus_core::Chord = "Cm7".parse().unwrap();
    let f7: amadeus_core::Chord = "F7".parse().unwrap();
    let seed = extract_motif_seed(&cm7, 42);
    assert!((4..=6).contains(&seed.degree_offsets.len()));

    for tr in [
        MotifTransform::ExactCallback,
        MotifTransform::SixthDimTranspose,
        MotifTransform::RhythmicDisplacement,
        MotifTransform::MelodicInversion,
        MotifTransform::ShoutDiminutionClimax,
    ] {
        let (notes, badge) = develop_motif_over_chord(&seed, &f7, tr, 8);
        assert_eq!(notes.len(), seed.degree_offsets.len());
        assert_eq!(badge.transform_label, tr.label());
        assert_eq!(badge.origin_bar, 0);
    }

    let mut st = MotifState::default();
    let first = step_motif_memory(&mut st, &cm7, 0, 1, false, 42).unwrap();
    assert_eq!(first.1.transform_label, "Exact Callback");
    assert!(step_motif_memory(&mut st, &f7, 1, 1, false, 42).is_none());
    let shout = step_motif_memory(&mut st, &f7, 4, 4, true, 42).unwrap();
    assert_eq!(shout.1.transform_label, "Shout Diminution Climax");
    assert_eq!(st.development_count, 2);
}

#[test]
fn dual_lens_hierarchical_reduction_and_plug_gui_proof() {
    use barry_core::{
        barry_plug_gui_snapshot, reduce_dual_lens_hierarchy, render_barry_plug_gui_rgba,
        render_barry_plug_gui_svg,
    };

    // Continuous structural zoom: 100% Surface >= 55% Middleground >= 15% Background Ursatz
    let surf = reduce_dual_lens_hierarchy("autumn-leaves", 1.0).unwrap();
    let mid = reduce_dual_lens_hierarchy("autumn-leaves", 0.55).unwrap();
    let bg = reduce_dual_lens_hierarchy("autumn-leaves", 0.15).unwrap();

    assert_eq!(surf.retained_events, surf.total_events);
    assert!(surf.retained_events >= mid.retained_events);
    assert!(mid.retained_events >= bg.retained_events);
    assert!(bg.retained_events >= 1);
    assert!(!bg.urlinie_degrees.is_empty());
    assert!(!bg.reduced_notes.is_empty());
    assert!((0.0..=1.0).contains(&mid.barry_comparison.agreement_rate));
    for node in &mid.tree_nodes {
        assert!(matches!(node.barry_parent_dim.as_str(), "D0" | "D1" | "D2"));
        assert!((0.0..=1.0).contains(&node.salience));
    }

    // Custom chart reduction also works cleanly
    let custom = reduce_dual_lens_hierarchy("Dm7 | G7 | Cmaj6 | A7 | Dm7 | G7 | C6", 0.5).unwrap();
    assert_eq!(custom.total_events, 7);

    // Native DAW plugin GUI snapshot + RGBA + SVG renderers
    let snap = barry_plug_gui_snapshot(0, 0, 3, &[72], None);
    assert_eq!(snap.root_pc, 0);
    assert_eq!(snap.output_midi.len(), 5, "5-Horn Supersax mode on C5 emits 5 voices");
    let rgba = render_barry_plug_gui_rgba(&snap, 340, 170);
    assert_eq!(rgba.len(), 340 * 170);
    let svg = render_barry_plug_gui_svg(&snap);
    assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
    assert!(svg.contains("5-Horn Supersax"));
}

#[test]
fn collaborative_jam_room_director_and_trading_fours_proof() {
    use barry_core::{jam_room_bar_frame, JamRoomPeer};

    let peers = vec![
        JamRoomPeer {
            id: "local-piano".into(),
            name: "Ryan (Rhodes)".into(),
            bus: 0,
            is_ai: false,
        },
        JamRoomPeer {
            id: "peer-guitar".into(),
            name: "Wes (Guitar)".into(),
            bus: 4,
            is_ai: false,
        },
    ];

    // 1. Determinism: identical (seed, chart, bar, bpm, trade_bars, peers) => bit-identical frame
    let f0_a = jam_room_bar_frame(2026, "autumn-leaves", 0, 144.0, 4, &peers).unwrap();
    let f0_b = jam_room_bar_frame(2026, "autumn-leaves", 0, 144.0, 4, &peers).unwrap();
    assert_eq!(f0_a, f0_b);
    assert_eq!(f0_a.active_peer_id, "local-piano");
    assert!(!f0_a.is_barry_turn);
    assert!(f0_a.barry_solo_events.is_empty());
    assert!(!f0_a.backing_events.is_empty());
    assert!(f0_a.backing_events.iter().all(|e| e.bus <= 4));
    assert!(matches!(f0_a.q4_parent_dim.as_str(), "D0" | "D1" | "D2"));
    assert!(f0_a.spiral_strain.is_finite());

    // 2. Round-robin Trading-4s rotates cleanly: Bars 0..3 -> local, 4..7 -> peer-guitar, 8..11 -> barry-ai!
    let f4 = jam_room_bar_frame(2026, "autumn-leaves", 4, 144.0, 4, &peers).unwrap();
    assert_eq!(f4.active_peer_id, "peer-guitar");
    assert!(!f4.is_barry_turn);

    let f8 = jam_room_bar_frame(2026, "autumn-leaves", 8, 144.0, 4, &peers).unwrap();
    assert_eq!(f8.active_peer_id, "barry-ai");
    assert!(f8.is_barry_turn);
    assert!(f8.barry_solo_events.iter().all(|e| e.bus == 5));
}

#[test]
fn four_century_32_work_theory_of_theories_monograph_proof() {
    use barry_core::{
        parse_byo_corpus_works, run_four_century_monograph, run_monograph_with_extra,
    };

    let rep = run_four_century_monograph().unwrap();
    assert_eq!(rep.total_works, 32);
    assert_eq!(rep.builtin_works, 32);
    assert_eq!(rep.extra_byo_works, 0);
    assert_eq!(rep.era_summaries.len(), 4);
    assert_eq!(rep.works.len(), 32);

    for era in &rep.era_summaries {
        assert_eq!(era.work_count, 8);
        assert!(era.mean_tensile_strain.is_finite() && era.mean_tensile_strain > 0.0);
        assert!(era.mean_plr_cost.is_finite() && era.mean_plr_cost > 0.0);
        assert!(era.mean_gttm_50_ratio >= 1.5);
        assert!(era.mean_barry_parents >= 1.0 && era.mean_barry_parents <= 3.0);
        assert!(era.mean_drop2_l1.is_finite() && era.mean_drop2_l1 > 0.0);
        assert!(era.mean_weimar_mlu_entropy.is_finite());
    }

    // Empirical four-century sanity: Post-Bop/Modal Chew tensile strain > Renaissance/Baroque!
    assert!(
        rep.era_summaries[3].mean_tensile_strain > rep.era_summaries[0].mean_tensile_strain,
        "Post-Bop/Modal strain ({}) must exceed Renaissance/Baroque ({})",
        rep.era_summaries[3].mean_tensile_strain,
        rep.era_summaries[0].mean_tensile_strain
    );

    let md = rep.to_markdown();
    assert!(md.contains("4-Era × 5-Lens Empirical Summary Table"));
    assert!(md.contains("Complete 32-Work Multi-Lens Ledger"));
    assert!(md.contains("Three-Tonic Major-Third Matrix"));

    // BYO CSV & JSON ingestion append cleanly on top of the 32 canonical works
    let byo_csv = "title,era,key,chords\nMy Blues,swing-bebop,F major,F7|Bb7|F7|Cm7|F7|Bb7|Bdim7|F7|Gm7|C7|F7|C7\n";
    let extra = parse_byo_corpus_works(byo_csv).unwrap();
    assert_eq!(extra.len(), 1);
    let rep_plus = run_monograph_with_extra(&extra).unwrap();
    assert_eq!(rep_plus.total_works, 33);
    assert_eq!(rep_plus.extra_byo_works, 1);
}
