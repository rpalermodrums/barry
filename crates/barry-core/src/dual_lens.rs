//! Dual-Lens Comparative Analyzer (`amadeus` Conventional/Transformational Theory vs.
//! `barry` Barry Harris "Theory of Theories") + Symbolic Score X-Ray v2.
//!
//! Runs BOTH decoupled theory engines independently on the exact same piece (MIDI, MusicXML,
//! custom chord chart, or any of 6 cross-genre benchmarks) and surfaces:
//! - Per-bar side-by-side annotations (Roman numeral, Berklee chord-scale, Neo-Riemannian `PLR`,
//!   Tymoczko `L1` voice-leading distance vs. Barry 6th-Dim scale, Diminished Parent `D0/D1/D2`,
//!   Four Brothers, `ii -> V` collapse, and Rosetta formula).
//! - Quantitative explanatory parsimony & honest "Where Each Lens Wins" divergence highlights.

use std::collections::BTreeSet;

use amadeus_core::{
    analyze_notes_full, analyze_progression_full, Chord, ChordQuality, Key, Meter, Pitch, Rational,
    ScoreHarmonyReport, Timeline,
};
use serde::{Deserialize, Serialize};

use crate::analysis::{audit_melody, MelodyAuditReport};
use crate::chart::parse_custom_chart;
use crate::error::BarryError;
use crate::genesis::{are_brothers, diminished_parent_of, four_brothers, DiminishedParent};
use crate::rosetta::explain_chord_via_rosetta;
use crate::sixth_dim::map_chord_to_scales;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LensRelation {
    /// Both theories agree cleanly on core diatonic/cadential motion.
    Convergent,
    /// `amadeus` needs chromatic exceptions / chord-scale switches that `barry` collapses into 1 parent or move!
    BarryCollapse,
    /// `amadeus` captures global tonal gravity, Neo-Riemannian Tonnetz symmetry, or voice-leading geometry beyond local 6th-dim!
    AmadeusInsight,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DualLensBar {
    pub index: usize,
    pub bar_index: usize,
    pub start_beat: f64,
    pub duration_beats: f64,
    pub chord_symbol: String,

    // --- AMADEUS LENS (Functional + Berklee Chord-Scale + Neo-Riemannian Tonnetz) ---
    pub amadeus_roman: String,
    pub amadeus_function: String,
    pub amadeus_diatonic: bool,
    pub amadeus_chord_scale: String,
    pub amadeus_cadence: Option<String>,
    pub amadeus_tonnetz_ops: Option<String>,
    pub amadeus_tonnetz_name: Option<String>,
    pub amadeus_triad_root_pc: Option<u8>,
    pub amadeus_triad_major: Option<bool>,
    pub amadeus_vl_l1: u8,

    // --- BARRY LENS (3 Diminished Parents + 6th-Dim + 4 Brothers + Rosetta) ---
    pub barry_scale_name: String,
    pub barry_scale_role: String,
    pub barry_parent_dim: String,
    pub barry_parent_index: u8,
    pub barry_parent_hop: String,
    pub barry_four_brothers: Vec<String>,
    pub barry_ii_v_collapsed: bool,
    pub barry_rosetta_formula: String,
    pub barry_move_summary: String,

    // --- COMPARATIVE SYNTHESIS ---
    pub relation: LensRelation,
    pub divergence_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DualLensParsimony {
    pub total_chords: usize,
    pub amadeus_distinct_scales: usize,
    pub amadeus_chromatic_exceptions: usize,
    pub amadeus_modal_interchange: usize,
    pub amadeus_secondary_dominants: usize,
    pub amadeus_avg_vl_l1: f64,
    pub barry_distinct_parents: usize,
    pub barry_distinct_scales: usize,
    pub barry_collapsed_moves: usize,
    pub barry_same_parent_links: usize,
    pub barry_collapse_count: usize,
    pub amadeus_insight_count: usize,
    pub convergent_count: usize,
    pub barry_wins: Vec<String>,
    pub amadeus_wins: Vec<String>,
    pub overall_verdict: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DualLensReport {
    pub title: String,
    pub source_kind: String,
    pub key_label: String,
    pub key_correlation: f64,
    pub total_bars: usize,
    pub total_beats: f64,
    pub bars: Vec<DualLensBar>,
    pub parsimony: DualLensParsimony,
    pub amadeus_report: ScoreHarmonyReport,
    pub barry_melody_audit: Option<MelodyAuditReport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DualLensBenchmark {
    pub slug: String,
    pub title: String,
    pub composer: String,
    pub genre: String,
    pub bpm: f64,
    pub key_hint: String,
    pub summary: String,
    pub chart_text: String,
}

/// 6 curated cross-genre benchmark pieces specifically chosen to highlight BOTH
/// Barry Harris's explanatory collapses AND `amadeus`'s functional/Tonnetz strengths!
pub fn builtin_dual_lens_benchmarks() -> Vec<DualLensBenchmark> {
    vec![
        DualLensBenchmark {
            slug: "giant-steps".into(),
            title: "Giant Steps (16-Bar Coltrane Cycle)".into(),
            composer: "John Coltrane".into(),
            genre: "Post-Bop / Symmetric Modulation".into(),
            bpm: 186.0,
            key_hint: "B major".into(),
            summary: "3 tonal centers a Major 3rd apart (B–G–Eb): Roman numerals fracture into chromatic modulations, while BOTH Neo-Riemannian `PL/LP` Tonnetz AND Barry's 3 Diminished Parents (`D0 ↔ D1 ↔ D2`) reveal pure symmetry!".into(),
            chart_text: "\
title: Giant Steps (16-Bar Cycle)
key: B major
bpm: 186

[A] | Bmaj7 D7 | Gmaj7 Bb7 | Ebmaj7 | Am7 D7 |
    | Gmaj7 Bb7 | Ebmaj7 F#7 | Bmaj7 | Fm7 Bb7 |
[B] | Ebmaj7 | Am7 D7 | Gmaj7 | C#m7 F#7 |
    | Bmaj7 | Fm7 Bb7 | Ebmaj7 | C#m7 F#7 |"
                .into(),
        },
        DualLensBenchmark {
            slug: "chopin-em-prelude".into(),
            title: "Prelude in E Minor, Op. 28 No. 4 (Opening 12 Bars)".into(),
            composer: "Frédéric Chopin".into(),
            genre: "Romantic Classical".into(),
            bpm: 72.0,
            key_hint: "E minor".into(),
            summary: "Chopin's famous weeping chromatic bass descent: conventional theory labels dense chromatic chords, while Tymoczko L1 = 1–2 st voice-leading AND Barry's single-note diminished-drop 'Pretty Chords' explain the exact mechanism!".into(),
            chart_text: "\
title: Chopin Prelude in E minor (Op. 28 No. 4)
key: E minor
bpm: 72

[A] | Em | Em7 | Am6 | B7b9 |
    | Am7 | D7 | Gmaj7 | F#m7b5 B7alt |
[B] | Em6 | C7 | F#m7b5 | B7alt |"
                .into(),
        },
        DualLensBenchmark {
            slug: "bach-chromatic-chorale".into(),
            title: "Chromatic Minor Chorale Study (BWV Cadence)".into(),
            composer: "J.S. Bach (Style)".into(),
            genre: "Baroque Counterpoint & Functional Harmony".into(),
            bpm: 84.0,
            key_hint: "C minor".into(),
            summary: "Baroque functional clarity (`i → V7/iv → iv → vii°7/V → Ger+6 → V7 → i`): `amadeus` nails tonal gravity & cadential hierarchy, while `barry` proves `vii°7/V`, `Ab7` (Ger+6), and `G7` all come from the EXACT same Diminished Parent!".into(),
            chart_text: "\
title: Bach Chromatic Minor Chorale Study
key: C minor
bpm: 84

[A] | Cm | C7 | Fm | F#dim7 |
    | Ab7 | G7 | Cm6 | G7 Cm |"
                .into(),
        },
        DualLensBenchmark {
            slug: "all-the-things-16".into(),
            title: "All The Things You Are (Opening 16 Bars)".into(),
            composer: "Jerome Kern".into(),
            genre: "Great American Songbook / Bebop".into(),
            bpm: 152.0,
            key_hint: "Ab major".into(),
            summary: "Modulates cleanly across Ab → C → Eb → G: academic chord-scale theory rotates through 5+ modes, while Barry collapses every `ii–V` into its Dominant and maps `Fm7` directly to `Ab Major 6th-Dim`!".into(),
            chart_text: "\
title: All The Things You Are (Bars 1-16)
key: Ab major
bpm: 152

[A1] | Fm7 | Bbm7 | Eb7 | Abmaj7 |
     | Dbmaj7 | G7 | Cmaj7 | % |
[A2] | Cm7 | Fm7 | Bb7 | Ebmaj7 |
     | Abmaj7 | D7 | Gmaj7 | % |"
                .into(),
        },
        DualLensBenchmark {
            slug: "round-midnight".into(),
            title: "'Round Midnight (Opening 8-Bar Minor Descent)".into(),
            composer: "Thelonious Monk".into(),
            genre: "Modern Jazz / Bebop Ballad".into(),
            bpm: 74.0,
            key_hint: "Eb minor".into(),
            summary: "Monk's iconic dark chromatic minor line: conventional theory tags modal interchange + altered exceptions, while Barry hears Eb Minor 6th-Dim, Tritone's Minor (`Em6-Dim` on `Bb7alt`), and Diminished Parent chains!".into(),
            chart_text: "\
title: 'Round Midnight (A Section)
key: Eb minor
bpm: 74

[A] | Ebm6 | Cm7b5 F7alt | Bbm7 Eb7 | Abm7 Db7 |
    | Ebm7 Ab7 | Bm7 E7 | Fm7b5 Bb7alt | Ebm6 |"
                .into(),
        },
        DualLensBenchmark {
            slug: "gospel-backdoor".into(),
            title: "Neo-Soul / Gospel Backdoor & Tritone Cadence".into(),
            composer: "Stevie Wonder / Gospel Tradition".into(),
            genre: "Soul / R&B / Gospel Jazz".into(),
            bpm: 96.0,
            key_hint: "C major".into(),
            summary: "Lush `IV → iv7 → bVII7 → I → #ivø7 → bII7 → I` gospel movement: conventional theory cites 4 separate modal-interchange rules, while Barry unifies `Fm7 → Bb7 → C` as ONE scale (`C Minor 6th-Dim`) and `Db7` as G7's Four-Brother twin!".into(),
            chart_text: "\
title: Gospel Backdoor & Tritone Cadence
key: C major
bpm: 96

[A] | Cmaj7 | Fmaj7 | Fm7 Bb7 | Cmaj7 |
    | F#m7b5 | Fm6 | Em7 A7alt | Dm7 Db7 |"
                .into(),
        },
    ]
}

fn dim_parent_for_chord(chord: &Chord) -> DiminishedParent {
    if let Some(p) = diminished_parent_of(chord) {
        return p;
    }
    if let Some(m) = map_chord_to_scales(chord).first() {
        let dim_root = m.scale.diminished_chord().root.chroma();
        return DiminishedParent::from_pc(dim_root);
    }
    DiminishedParent::from_pc(chord.root.chroma())
}

fn dim_parent_idx(p: DiminishedParent) -> u8 {
    match p {
        DiminishedParent::D0 => 0,
        DiminishedParent::D1 => 1,
        DiminishedParent::D2 => 2,
    }
}

/// Run BOTH `amadeus` and `barry` independently on the exact same chord progression (and optional raw notes)
/// to produce a full head-to-head Dual-Lens comparison report!
pub fn compare_progression_dual_lens(
    title: &str,
    source_kind: &str,
    progression: &Timeline<Chord>,
    key_override: Option<Key>,
    raw_notes: Option<&Timeline<Pitch>>,
) -> DualLensReport {
    let amadeus_report = analyze_progression_full(progression, key_override, raw_notes);
    let evs = progression.events();

    let mut bars = Vec::with_capacity(evs.len());
    let mut barry_parents_used = BTreeSet::new();
    let mut barry_scales_used = BTreeSet::new();
    let mut barry_collapsed_moves = 0usize;
    let mut barry_same_parent_links = 0usize;
    let mut barry_collapse_count = 0usize;
    let mut amadeus_insight_count = 0usize;
    let mut convergent_count = 0usize;

    let mut barry_wins: Vec<String> = Vec::new();
    let mut amadeus_wins: Vec<String> = Vec::new();
    let mut prev_parent: Option<DiminishedParent> = None;

    for (idx, (ev, ama)) in evs.iter().zip(amadeus_report.spans.iter()).enumerate() {
        let chord = &ev.value;
        let mappings = map_chord_to_scales(chord);
        let (barry_scale_name, barry_scale_role) = mappings
            .first()
            .map(|m| (format!("{} {}", m.scale.tonic, m.scale.kind.name()), format!("{:?}", m.role)))
            .unwrap_or_else(|| (format!("{} Major 6th Dim", chord.root), "Primary".into()));
        barry_scales_used.insert(barry_scale_name.clone());

        let parent = dim_parent_for_chord(chord);
        let p_idx = dim_parent_idx(parent);
        barry_parents_used.insert(p_idx);

        let bros: Vec<String> = four_brothers(chord)
            .map(|arr| arr.iter().map(|c| c.to_string()).collect())
            .unwrap_or_default();

        let is_bro = idx > 0 && are_brothers(&evs[idx - 1].value, chord);
        let parent_hop = match prev_parent {
            None => format!("Anchor {}", parent),
            Some(_pp) if is_bro => {
                barry_same_parent_links += 1;
                barry_collapsed_moves += 1;
                format!("Four Brothers ({parent} — same parent!)")
            }
            Some(pp) if pp == parent => {
                barry_same_parent_links += 1;
                format!("Same Parent ({parent})")
            }
            Some(pp) => format!("Parent Shift D{} → D{}", dim_parent_idx(pp), p_idx),
        };
        prev_parent = Some(parent);

        // Check Barry's `ii -> V` dominant collapse rule
        let ii_v_collapsed = if idx + 1 < evs.len() {
            let nx = &evs[idx + 1].value;
            let up4 = (nx.root.chroma() as i32 - chord.root.chroma() as i32).rem_euclid(12) == 5;
            let is_ii = matches!(chord.quality, ChordQuality::Minor7 | ChordQuality::HalfDiminished7);
            let is_v = matches!(
                nx.quality,
                ChordQuality::Dominant7 | ChordQuality::Dominant7Alt | ChordQuality::Dominant7Sus4
            );
            up4 && is_ii && is_v
        } else {
            false
        };
        if ii_v_collapsed {
            barry_collapsed_moves += 1;
        }

        let rosetta = explain_chord_via_rosetta(chord);
        let is_half_dim = chord.quality == ChordQuality::HalfDiminished7;
        let is_tritone_or_alt = ama.is_tritone_sub || chord.quality == ChordQuality::Dominant7Alt;
        let is_backdoor = ama.roman_numeral.starts_with("bVII") || ama.cadence_from_prev.map(|c| format!("{c:?}") == "Backdoor").unwrap_or(false);

        let barry_move_summary = if ii_v_collapsed {
            format!("Collapse ii→V: think {} Dominant", evs[idx + 1].value.root)
        } else if is_bro {
            "Four-Brother Symmetric Twin (0 parent hops)".into()
        } else if is_half_dim {
            format!("m7b5 shortcut = {barry_scale_name} (Minor 6th on b3)")
        } else if is_tritone_or_alt {
            format!("Tritone's Minor ({barry_scale_name}) — same Dim Parent as V7")
        } else if is_backdoor {
            "Backdoor = Tonic's Minor 6th-Dim scale!".into()
        } else {
            format!("6th↔Dim7 alternation in {barry_scale_name}")
        };

        // Classify head-to-head relation honestly!
        let ton_ops = ama.tonnetz_from_prev.as_ref().map(|p| p.ops.clone());
        let ton_name = ama.tonnetz_from_prev.as_ref().and_then(|p| p.named_compound.clone());
        let is_chromatic_mediant = ton_ops
            .as_deref()
            .is_some_and(|op| matches!(op, "LP" | "PL" | "PR" | "RP" | "LPL" | "PLP" | "LPR" | "RPL"));

        let (relation, divergence_note) = if (!ama.is_diatonic && (is_bro || is_tritone_or_alt || is_half_dim || is_backdoor || ama.is_modal_interchange))
            || ii_v_collapsed
        {
            barry_collapse_count += 1;
            let note = if is_bro {
                format!(
                    "BARRY COLLAPSE: `amadeus` switches to chromatic `{}` ({}), while `barry` proves it's a Four-Brother twin inside the exact same {parent}!",
                    ama.roman_numeral, ama.berklee_chord_scale
                )
            } else if ii_v_collapsed {
                format!(
                    "BARRY COLLAPSE: `amadeus` tracks two chord-scales (`{}` → next V7), while `barry` collapses both bars into ONE Dominant scale!",
                    ama.berklee_chord_scale
                )
            } else if is_half_dim {
                format!(
                    "BARRY COLLAPSE: `amadeus` invokes `{}` ({}), while `barry` plays plain `{barry_scale_name}` (Minor 6th on the b3)!",
                    ama.roman_numeral, ama.berklee_chord_scale
                )
            } else if ama.is_tritone_sub || chord.quality == ChordQuality::Dominant7Alt {
                format!(
                    "BARRY COLLAPSE: `amadeus` labels `{}` ({}), while `barry` derives it directly as Tritone's Minor (`{barry_scale_name}`)!",
                    ama.roman_numeral, ama.berklee_chord_scale
                )
            } else {
                format!(
                    "BARRY COLLAPSE: `amadeus` flags modal interchange `{}` ({}), while `barry` folds it directly into `{barry_scale_name}`.",
                    ama.roman_numeral, ama.berklee_chord_scale
                )
            };
            if barry_wins.len() < 4 {
                barry_wins.push(format!("Bar {} ({}): {}", ama.bar_index + 1, ama.chord_symbol, barry_move_summary));
            }
            (LensRelation::BarryCollapse, note)
        } else if is_chromatic_mediant || (idx > 0 && ama.voice_leading_l1 <= 2 && ama.cadence_from_prev.is_some()) || ama.cadence_from_prev.is_some() {
            amadeus_insight_count += 1;
            let note = if is_chromatic_mediant {
                format!(
                    "AMADEUS TONNETZ INSIGHT: Exact Neo-Riemannian `{}` ({}) chromatic mediant with L1 = {} st voice-leading — geometric triadic symmetry `barry`'s local scale doesn't name!",
                    ton_ops.as_deref().unwrap_or("—"),
                    ton_name.as_deref().unwrap_or("Tonnetz"),
                    ama.voice_leading_l1
                )
            } else {
                let cad_s = ama.cadence_from_prev.map(|c| format!("{c:?}")).unwrap_or_default();
                format!(
                    "AMADEUS STRUCTURAL INSIGHT: Explicit `{cad_s}` cadence in {} (`{}` · {:?}, L1 = {} st) capturing long-range tonal gravity.",
                    amadeus_report.key_label, ama.roman_numeral, ama.function, ama.voice_leading_l1
                )
            };
            if amadeus_wins.len() < 4 {
                amadeus_wins.push(format!("Bar {} ({}): {}", ama.bar_index + 1, ama.chord_symbol, note.replace("AMADEUS TONNETZ INSIGHT: ", "").replace("AMADEUS STRUCTURAL INSIGHT: ", "")));
            }
            (LensRelation::AmadeusInsight, note)
        } else {
            convergent_count += 1;
            (
                LensRelation::Convergent,
                format!(
                    "CONVERGENT: `amadeus` hears `{}` ({:?}) and `barry` moves inside `{barry_scale_name}` ({parent}).",
                    ama.roman_numeral, ama.function
                ),
            )
        };

        bars.push(DualLensBar {
            index: idx,
            bar_index: ama.bar_index,
            start_beat: ama.start_beat,
            duration_beats: ama.duration_beats,
            chord_symbol: ama.chord_symbol.clone(),
            amadeus_roman: ama.roman_numeral.clone(),
            amadeus_function: format!("{:?}", ama.function),
            amadeus_diatonic: ama.is_diatonic,
            amadeus_chord_scale: ama.berklee_chord_scale.clone(),
            amadeus_cadence: ama.cadence_from_prev.map(|c| format!("{c:?}")),
            amadeus_tonnetz_ops: ton_ops,
            amadeus_tonnetz_name: ton_name,
            amadeus_triad_root_pc: ama.triad_core.map(|t| t.root_pc),
            amadeus_triad_major: ama.triad_core.map(|t| t.is_major),
            amadeus_vl_l1: ama.voice_leading_l1,
            barry_scale_name,
            barry_scale_role,
            barry_parent_dim: parent.to_string(),
            barry_parent_index: p_idx,
            barry_parent_hop: parent_hop,
            barry_four_brothers: bros,
            barry_ii_v_collapsed: ii_v_collapsed,
            barry_rosetta_formula: rosetta.barry_formula,
            barry_move_summary,
            relation,
            divergence_note,
        });
    }

    if barry_wins.is_empty() {
        barry_wins.push(format!(
            "All {} chords organize cleanly inside {} Diminished Parent(s) with zero mode-memorization overhead.",
            evs.len(),
            barry_parents_used.len()
        ));
    }
    if amadeus_wins.is_empty() {
        amadeus_wins.push(format!(
            "Establishes global tonal center `{}` (r = {:.2}) with Tymoczko L1 avg {:.1} st voice-leading distance.",
            amadeus_report.key_label, amadeus_report.key_correlation, amadeus_report.parsimony.avg_voice_leading_l1
        ));
    }

    let overall_verdict = format!(
        "`amadeus` invokes {} Berklee chord-scale(s) & flags {} chromatic exception(s) in {} (avg L1 = {:.1} st), while `barry` unifies the entire piece under {} Diminished Parent(s) with {} collapsed move(s) (ii→V / 4-Brothers / m6 shortcuts).",
        amadeus_report.parsimony.distinct_chord_scales.len(),
        amadeus_report.parsimony.chromatic_exception_count,
        amadeus_report.key_label,
        amadeus_report.parsimony.avg_voice_leading_l1,
        barry_parents_used.len(),
        barry_collapsed_moves
    );

    let barry_melody_audit = raw_notes.map(|notes| {
        // Extract skyline melody for rhythmic parity audit
        let mut skyline: Vec<amadeus_core::TimedEvent<Pitch>> = Vec::new();
        for ev in notes.events() {
            if let Some(last) = skyline.last_mut() {
                if last.onset == ev.onset {
                    if ev.value.semitones() > last.value.semitones() {
                        last.value = ev.value;
                    }
                    continue;
                }
            }
            skyline.push(ev.clone());
        }
        audit_melody(&Timeline::from_events(skyline), progression, Meter::COMMON)
    });

    let parsimony = DualLensParsimony {
        total_chords: evs.len(),
        amadeus_distinct_scales: amadeus_report.parsimony.distinct_chord_scales.len(),
        amadeus_chromatic_exceptions: amadeus_report.parsimony.chromatic_exception_count,
        amadeus_modal_interchange: amadeus_report.parsimony.modal_interchange_count,
        amadeus_secondary_dominants: amadeus_report.parsimony.secondary_dominant_count,
        amadeus_avg_vl_l1: amadeus_report.parsimony.avg_voice_leading_l1,
        barry_distinct_parents: barry_parents_used.len(),
        barry_distinct_scales: barry_scales_used.len(),
        barry_collapsed_moves,
        barry_same_parent_links,
        barry_collapse_count,
        amadeus_insight_count,
        convergent_count,
        barry_wins,
        amadeus_wins,
        overall_verdict,
    };

    DualLensReport {
        title: title.to_string(),
        source_kind: source_kind.to_string(),
        key_label: amadeus_report.key_label.clone(),
        key_correlation: amadeus_report.key_correlation,
        total_bars: amadeus_report.total_bars,
        total_beats: amadeus_report.total_beats,
        bars,
        parsimony,
        amadeus_report,
        barry_melody_audit,
    }
}

/// Parse any custom chord chart (or benchmark) and run the full Dual-Lens comparison!
pub fn compare_chart_dual_lens(chart_text: &str) -> Result<DualLensReport, BarryError> {
    let parsed = parse_custom_chart(chart_text)?;
    let key_override = parsed.key_label.parse::<Key>().ok();
    Ok(compare_progression_dual_lens(
        &parsed.title,
        "Chord Chart",
        &parsed.progression,
        key_override,
        None,
    ))
}

/// Segment any raw symbolic score (`Timeline<Pitch>` from MIDI or MusicXML) and run the full Dual-Lens comparison!
pub fn compare_notes_dual_lens(
    title: &str,
    source_kind: &str,
    notes: &Timeline<Pitch>,
    window_beats: Rational,
    key_override: Option<Key>,
) -> DualLensReport {
    let (prog, _) = analyze_notes_full(notes, window_beats, key_override);
    compare_progression_dual_lens(title, source_kind, &prog, key_override, Some(notes))
}
