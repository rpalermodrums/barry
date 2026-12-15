//! Weimar Jazz Database / Jazzomat (`MeloSpy`) Empirical Solo Fingerprint & Midlevel Analyzer.
//!
//! Brings Pfleiderer & Frieler's computational jazz musicology directly into `barry-core` for
//! BOTH live human MIDI takes (`practice.rs`) and generated choruses (`soloist.rs`):
//! - 8-slot Beat-Class Histogram (`1, 1&, 2, 2&, 3, 3&, 4, 4&`)
//! - Offbeat Ratio & Lerdahl-Jackendoff / Longuet-Higgins Syncopation Index
//! - Signed Chromatic Interval Distribution (`-12..=+12`), Shannon Entropy (bits), Stepwise/Leap Ratios
//! - Parsons Melodic Code (`* U D R`) & Huron Global/Phrase Contour Archetypes
//! - Pfleiderer & Frieler **Midlevel Unit (MLU)** segmentation (`Line`, `Arpeggio`, `Lick`, `Rhythm`,
//!   `Fragment`, `ThemeCallback`, `Void`)
//! - Historical Jazz Era / Archetype Distance Ranking (Bebop, Hard Bop, Cool, Post-Bop)

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::practice::PlayerNote;
use crate::soloist::SoloistChorus;

/// Pfleiderer & Frieler (Weimar Jazzomat) Midlevel Unit categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MidlevelCategory {
    Line,
    Arpeggio,
    Lick,
    Rhythm,
    Fragment,
    ThemeCallback,
    Void,
}

impl MidlevelCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Line => "Line",
            Self::Arpeggio => "Arpeggio",
            Self::Lick => "Lick",
            Self::Rhythm => "Rhythm",
            Self::Fragment => "Fragment",
            Self::ThemeCallback => "ThemeCallback",
            Self::Void => "Void",
        }
    }
}

/// Huron melodic contour archetypes (computed from opening, middle, and closing register centroids).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContourArchetype {
    Ascending,
    Descending,
    Arch,
    InvertedArch,
    Undulating,
    Static,
}

impl ContourArchetype {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ascending => "Ascending",
            Self::Descending => "Descending",
            Self::Arch => "Arch",
            Self::InvertedArch => "Inverted Arch",
            Self::Undulating => "Undulating",
            Self::Static => "Static",
        }
    }
}

/// A single segmented Midlevel Unit (MLU) representing a coherent musical gesture (~1–4 seconds) or pause.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MidlevelUnit {
    pub start_beat: f64,
    pub end_beat: f64,
    pub category: MidlevelCategory,
    pub note_count: usize,
    pub contour: ContourArchetype,
    pub interval_span_st: i32,
    pub label: String,
}

/// Distance-calibrated match against canonical historical jazz solo archetypes (Weimar/Jazzomat benchmarks).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeimarArchetypeMatch {
    pub archetype: String,
    pub era: String,
    pub similarity: f64,
    pub rationale: String,
}

/// Complete empirical computational jazzology fingerprint for any solo or practice take.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeimarSoloProfile {
    pub note_count: usize,
    pub total_beats: f64,
    pub notes_per_beat: f64,
    /// Normalized onset density across the 8 eighth-note beat classes of a 4/4 bar:
    /// `[1, 1&, 2, 2&, 3, 3&, 4, 4&]` (sums to `1.0` when `note_count > 0`).
    pub beat_class_histogram: [f64; 8],
    pub offbeat_ratio: f64,
    /// Metric-weight disruption syncopation score in `0.0..=1.0`.
    pub syncopation_index: f64,
    /// Normalized signed interval probabilities for intervals clamped to `-12..=+12` semitones.
    pub interval_histogram: Vec<(i8, f64)>,
    /// Shannon entropy (bits) of the interval distribution.
    pub interval_entropy_bits: f64,
    pub stepwise_ratio: f64,
    pub leap_ratio: f64,
    pub direction_change_rate: f64,
    /// Standard Parsons contour code (`*` followed by `U`, `D`, `R`).
    pub parsons_code: String,
    pub global_contour: ContourArchetype,
    pub midlevel_units: Vec<MidlevelUnit>,
    pub mlu_category_shares: Vec<(MidlevelCategory, f64)>,
    pub closest_archetypes: Vec<WeimarArchetypeMatch>,
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// Classify Huron contour archetype over a slice of MIDI note numbers.
fn classify_contour(midis: &[i32]) -> ContourArchetype {
    if midis.len() < 2 {
        return ContourArchetype::Static;
    }
    let min_m = *midis.iter().min().unwrap_or(&60);
    let max_m = *midis.iter().max().unwrap_or(&60);
    if max_m - min_m <= 1 {
        return ContourArchetype::Static;
    }
    let n = midis.len();
    if n == 2 {
        return if midis[1] > midis[0] {
            ContourArchetype::Ascending
        } else {
            ContourArchetype::Descending
        };
    }
    let third = (n / 3).max(1);
    let start_avg = midis[..third].iter().sum::<i32>() as f64 / third as f64;
    let end_avg = midis[n - third..].iter().sum::<i32>() as f64 / third as f64;
    let mid_slice = if n > 2 * third {
        &midis[third..n - third]
    } else {
        &midis[1..n - 1]
    };
    let mid_avg = mid_slice.iter().sum::<i32>() as f64 / mid_slice.len().max(1) as f64;

    let d1 = mid_avg - start_avg;
    let d2 = end_avg - mid_avg;
    let thresh = 1.25;

    if d1 > thresh && d2 < -thresh {
        ContourArchetype::Arch
    } else if d1 < -thresh && d2 > thresh {
        ContourArchetype::InvertedArch
    } else if end_avg - start_avg > thresh && d1 >= -0.75 && d2 >= -0.75 {
        ContourArchetype::Ascending
    } else if start_avg - end_avg > thresh && d1 <= 0.75 && d2 <= 0.75 {
        ContourArchetype::Descending
    } else {
        ContourArchetype::Undulating
    }
}

/// Compute 3-interval signed chromatic signature for authentic motif/callback detection across MLUs.
fn unit_interval_sig(notes: &[PlayerNote]) -> Option<[i8; 3]> {
    if notes.len() < 4 {
        return None;
    }
    Some([
        (notes[1].midi as i32 - notes[0].midi as i32).clamp(-12, 12) as i8,
        (notes[2].midi as i32 - notes[1].midi as i32).clamp(-12, 12) as i8,
        (notes[3].midi as i32 - notes[2].midi as i32).clamp(-12, 12) as i8,
    ])
}

fn sig_matches(a: [i8; 3], b: [i8; 3]) -> bool {
    let direct = (0..3).all(|k| (a[k] - b[k]).abs() <= 1 && a[k].signum() == b[k].signum());
    let inverted = (0..3).all(|k| (a[k] + b[k]).abs() <= 1 && a[k].signum() == -b[k].signum());
    direct || inverted
}

/// Analyze any sequence of [`PlayerNote`]s over `total_beats` into a complete [`WeimarSoloProfile`].
pub fn analyze_solo_weimar(notes: &[PlayerNote], total_beats: f64) -> WeimarSoloProfile {
    let eff_beats = if total_beats.is_finite() {
        total_beats.max(1.0)
    } else {
        1.0
    };
    let mut sorted: Vec<PlayerNote> = notes
        .iter()
        .filter(|n| n.onset_beat.is_finite())
        .map(|n| PlayerNote {
            onset_beat: n.onset_beat.max(0.0),
            duration_beats: if n.duration_beats.is_finite() {
                n.duration_beats.max(0.0)
            } else {
                0.5
            },
            midi: n.midi,
            velocity: n.velocity,
        })
        .collect();
    sorted.sort_by(|a, b| a.onset_beat.total_cmp(&b.onset_beat));

    if sorted.is_empty() {
        let mut units = Vec::new();
        if eff_beats >= 2.0 {
            units.push(MidlevelUnit {
                start_beat: 0.0,
                end_beat: eff_beats,
                category: MidlevelCategory::Void,
                note_count: 0,
                contour: ContourArchetype::Static,
                interval_span_st: 0,
                label: format!("Rest ({:.1} beats)", eff_beats),
            });
        }
        return WeimarSoloProfile {
            note_count: 0,
            total_beats: eff_beats,
            notes_per_beat: 0.0,
            beat_class_histogram: [0.0; 8],
            offbeat_ratio: 0.0,
            syncopation_index: 0.0,
            interval_histogram: Vec::new(),
            interval_entropy_bits: 0.0,
            stepwise_ratio: 0.0,
            leap_ratio: 0.0,
            direction_change_rate: 0.0,
            parsons_code: String::new(),
            global_contour: ContourArchetype::Static,
            midlevel_units: units,
            mlu_category_shares: vec![(MidlevelCategory::Void, 1.0)],
            closest_archetypes: vec![WeimarArchetypeMatch {
                archetype: "Cool / Miles Davis–Lee Konitz".into(),
                era: "Cool Jazz (1950s)".into(),
                similarity: 50.0,
                rationale: "No notes played yet — jump in to capture your Weimar solo fingerprint!"
                    .into(),
            }],
        };
    }

    let n = sorted.len();
    let notes_per_beat = n as f64 / eff_beats;

    // 1. Beat-Class Histogram across 8 eighth-note slots in 4/4 (`0=1, 1=1&, 2=2, ..., 7=4&`)
    let mut slot_counts = [0usize; 8];
    // Metric salience weights (Longuet-Higgins / Lerdahl-Jackendoff hierarchy)
    const METRIC_WEIGHT: [f64; 8] = [1.0, 0.20, 0.55, 0.20, 0.80, 0.20, 0.55, 0.20];
    let mut sync_accum = 0.0_f64;

    for (idx, note) in sorted.iter().enumerate() {
        let in_bar = note.onset_beat.rem_euclid(4.0);
        let slot = ((in_bar * 2.0).round() as usize) % 8;
        slot_counts[slot] += 1;

        // Syncopation contribution: weak-slot attack especially when sustained across a stronger metric boundary
        let w_cur = METRIC_WEIGHT[slot];
        let next_slot = (slot + 1) % 8;
        let w_next = METRIC_WEIGHT[next_slot];
        let ioi_next = sorted
            .get(idx + 1)
            .map(|nxt| nxt.onset_beat - note.onset_beat)
            .unwrap_or(note.duration_beats);
        if slot % 2 == 1 {
            // Upbeat 8th onset: stronger syncopation if it sustains across the following downbeat!
            let ties_over_beat = note.duration_beats > 0.60 && ioi_next >= 0.70;
            let base = 0.68 + (w_next - w_cur).max(0.0) * 0.40;
            sync_accum += if ties_over_beat { base.min(1.0) } else { 0.58 };
        } else if (slot == 2 || slot == 6) && note.duration_beats > 1.15 && ioi_next >= 1.25 {
            // Backbeat (2 or 4) genuinely tied across beat 3 or beat 1
            sync_accum += 0.45;
        }
    }

    let mut beat_class_histogram = [0.0_f64; 8];
    for s in 0..8 {
        beat_class_histogram[s] = slot_counts[s] as f64 / n as f64;
    }
    let offbeat_ratio =
        beat_class_histogram[1] + beat_class_histogram[3] + beat_class_histogram[5] + beat_class_histogram[7];
    let syncopation_index = (sync_accum / n as f64).clamp(0.0, 1.0);

    // 2. Interval Histogram (-12..=+12), Entropy, Stepwise/Leap Ratios, Direction Changes, Parsons Code
    let mut iv_counts: BTreeMap<i8, usize> = BTreeMap::new();
    let mut stepwise_cnt = 0usize;
    let mut leap_cnt = 0usize;
    let mut non_zero_dirs: Vec<i8> = Vec::new();
    let mut parsons = String::with_capacity(n);
    parsons.push('*');

    for w in sorted.windows(2) {
        let diff = w[1].midi as i32 - w[0].midi as i32;
        let clamped = diff.clamp(-12, 12) as i8;
        *iv_counts.entry(clamped).or_insert(0) += 1;
        let ad = diff.abs();
        if ad == 1 || ad == 2 {
            stepwise_cnt += 1;
        } else if ad >= 3 {
            leap_cnt += 1;
        }
        if diff > 0 {
            parsons.push('U');
            non_zero_dirs.push(1);
        } else if diff < 0 {
            parsons.push('D');
            non_zero_dirs.push(-1);
        } else {
            parsons.push('R');
        }
    }

    let total_ivs = sorted.len().saturating_sub(1);
    let mut interval_histogram = Vec::with_capacity(iv_counts.len());
    let mut entropy_bits = 0.0_f64;
    if total_ivs > 0 {
        for (iv, cnt) in iv_counts {
            let p = cnt as f64 / total_ivs as f64;
            interval_histogram.push((iv, round3(p)));
            if p > 0.0 {
                entropy_bits -= p * p.log2();
            }
        }
    }
    let stepwise_ratio = if total_ivs > 0 {
        stepwise_cnt as f64 / total_ivs as f64
    } else {
        0.0
    };
    let leap_ratio = if total_ivs > 0 {
        leap_cnt as f64 / total_ivs as f64
    } else {
        0.0
    };
    let dir_changes = non_zero_dirs
        .windows(2)
        .filter(|w| w[0] != w[1])
        .count();
    let direction_change_rate = if non_zero_dirs.len() >= 2 {
        dir_changes as f64 / (non_zero_dirs.len() - 1) as f64
    } else {
        0.0
    };

    let all_midis: Vec<i32> = sorted.iter().map(|x| x.midi as i32).collect();
    let global_contour = classify_contour(&all_midis);

    // 3. Midlevel Unit (MLU) Segmentation (split by IOI/rest gap >= 1.0 beat, record Void gaps >= 2.0 beats)
    let mut phrases: Vec<Vec<PlayerNote>> = Vec::new();
    let mut cur_phrase: Vec<PlayerNote> = vec![sorted[0]];

    for note in sorted.iter().skip(1) {
        let prev = cur_phrase.last().unwrap();
        let prev_end = prev.onset_beat + prev.duration_beats.max(0.25);
        let rest_gap = note.onset_beat - prev_end;
        let ioi = note.onset_beat - prev.onset_beat;
        if rest_gap >= 0.95 || ioi >= 1.75 {
            phrases.push(std::mem::take(&mut cur_phrase));
        }
        cur_phrase.push(*note);
    }
    if !cur_phrase.is_empty() {
        phrases.push(cur_phrase);
    }

    let mut midlevel_units: Vec<MidlevelUnit> = Vec::new();
    let mut seen_sigs: Vec<[i8; 3]> = Vec::new();
    let mut prev_unit_end = 0.0_f64;

    for phrase in &phrases {
        let p_start = phrase.first().unwrap().onset_beat;
        let p_end = phrase
            .last()
            .map(|x| x.onset_beat + x.duration_beats.max(0.25))
            .unwrap_or(p_start);

        if p_start - prev_unit_end >= 2.0 {
            midlevel_units.push(MidlevelUnit {
                start_beat: round3(prev_unit_end),
                end_beat: round3(p_start),
                category: MidlevelCategory::Void,
                note_count: 0,
                contour: ContourArchetype::Static,
                interval_span_st: 0,
                label: format!("Breathing Void ({:.1} beats)", p_start - prev_unit_end),
            });
        }

        let p_midis: Vec<i32> = phrase.iter().map(|x| x.midi as i32).collect();
        let min_m = *p_midis.iter().min().unwrap_or(&60);
        let max_m = *p_midis.iter().max().unwrap_or(&60);
        let span = max_m - min_m;
        let contour = classify_contour(&p_midis);

        let p_ivs: Vec<i32> = p_midis.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        let p_iv_n = p_ivs.len().max(1) as f64;
        let p_step_ratio = p_ivs.iter().filter(|&&d| d == 1 || d == 2).count() as f64 / p_iv_n;
        let p_arp_ratio = p_ivs.iter().filter(|&&d| (3..=5).contains(&d)).count() as f64 / p_iv_n;
        let p_rep_ratio = p_ivs.iter().filter(|&&d| d == 0).count() as f64 / p_iv_n;
        let sig = unit_interval_sig(phrase);
        let is_callback = sig.is_some_and(|s| seen_sigs.iter().any(|&prev| sig_matches(prev, s)));

        let category = if phrase.len() <= 3 {
            if p_rep_ratio >= 0.65 && phrase.len() >= 3 {
                MidlevelCategory::Rhythm
            } else {
                MidlevelCategory::Fragment
            }
        } else if is_callback {
            MidlevelCategory::ThemeCallback
        } else if p_rep_ratio >= 0.55 || span <= 2 {
            MidlevelCategory::Rhythm
        } else if p_arp_ratio >= 0.60 {
            MidlevelCategory::Arpeggio
        } else if p_step_ratio >= 0.62 {
            MidlevelCategory::Line
        } else {
            MidlevelCategory::Lick
        };

        if let Some(s) = sig {
            seen_sigs.push(s);
        }

        midlevel_units.push(MidlevelUnit {
            start_beat: round3(p_start),
            end_beat: round3(p_end),
            category,
            note_count: phrase.len(),
            contour,
            interval_span_st: span,
            label: format!(
                "{} · {} ({} notes, {}st span)",
                category.label(),
                contour.label(),
                phrase.len(),
                span
            ),
        });
        prev_unit_end = p_end;
    }

    if eff_beats - prev_unit_end >= 2.0 {
        midlevel_units.push(MidlevelUnit {
            start_beat: round3(prev_unit_end),
            end_beat: round3(eff_beats),
            category: MidlevelCategory::Void,
            note_count: 0,
            contour: ContourArchetype::Static,
            interval_span_st: 0,
            label: format!("Closing Void ({:.1} beats)", eff_beats - prev_unit_end),
        });
    }

    // MLU category shares
    let mut mlu_counts: BTreeMap<MidlevelCategory, usize> = BTreeMap::new();
    for u in &midlevel_units {
        *mlu_counts.entry(u.category).or_insert(0) += 1;
    }
    let mlu_total = midlevel_units.len().max(1) as f64;
    let mlu_category_shares: Vec<(MidlevelCategory, f64)> = mlu_counts
        .into_iter()
        .map(|(cat, cnt)| (cat, round3(cnt as f64 / mlu_total)))
        .collect();

    // 4. Historical Weimar / Jazzomat Archetype Similarity Ranking
    type WeimarArchetypeSpec = (&'static str, &'static str, f64, f64, f64, f64, f64, &'static str);
    let archetypes: [WeimarArchetypeSpec; 4] = [
        (
            "Bebop / Charlie Parker",
            "Bebop (1940s–1950s)",
            1.75, // notes/beat
            0.66, // stepwise
            0.48, // offbeat
            0.46, // syncopation
            2.70, // entropy
            "Dense 8th-note scalar lines, crisp upbeat accents & Barry half-step continuity.",
        ),
        (
            "Hard Bop / Sonny Rollins–Hank Mobley",
            "Hard Bop (1950s–1960s)",
            1.25,
            0.55,
            0.42,
            0.40,
            2.65,
            "Balanced thematic storytelling, blues-inflected licks & conversational breathing.",
        ),
        (
            "Cool / Miles Davis–Lee Konitz",
            "Cool Jazz (1950s)",
            0.62,
            0.58,
            0.34,
            0.28,
            2.05,
            "Spacious phrasing, lyrical held tones, generous Voids & economical intervals.",
        ),
        (
            "Post-Bop / John Coltrane–Wayne Shorter",
            "Post-Bop (1960s)",
            1.95,
            0.44,
            0.46,
            0.48,
            3.15,
            "High-velocity digital/arpeggio cells, wide leaps & elevated interval entropy.",
        ),
    ];

    let mut closest_archetypes: Vec<WeimarArchetypeMatch> = archetypes
        .iter()
        .map(|&(name, era, t_npb, t_step, t_off, t_sync, t_ent, rat)| {
            let d_npb = ((notes_per_beat - t_npb) / 0.85).powi(2) * 1.4;
            let d_step = ((stepwise_ratio - t_step) / 0.25).powi(2) * 1.0;
            let d_off = ((offbeat_ratio - t_off) / 0.22).powi(2) * 0.8;
            let d_sync = ((syncopation_index - t_sync) / 0.22).powi(2) * 0.8;
            let d_ent = ((entropy_bits - t_ent) / 0.90).powi(2) * 0.9;
            let dist = (d_npb + d_step + d_off + d_sync + d_ent).sqrt();
            let sim = (100.0 * (-0.52 * dist).exp()).clamp(5.0, 99.5);
            WeimarArchetypeMatch {
                archetype: name.into(),
                era: era.into(),
                similarity: (sim * 10.0).round() / 10.0,
                rationale: rat.into(),
            }
        })
        .collect();
    closest_archetypes.sort_by(|a, b| b.similarity.total_cmp(&a.similarity));

    WeimarSoloProfile {
        note_count: n,
        total_beats: eff_beats,
        notes_per_beat: round3(notes_per_beat),
        beat_class_histogram,
        offbeat_ratio: round3(offbeat_ratio),
        syncopation_index: round3(syncopation_index),
        interval_histogram,
        interval_entropy_bits: round3(entropy_bits),
        stepwise_ratio: round3(stepwise_ratio),
        leap_ratio: round3(leap_ratio),
        direction_change_rate: round3(direction_change_rate),
        parsons_code: parsons,
        global_contour,
        midlevel_units,
        mlu_category_shares,
        closest_archetypes,
    }
}

/// Analyze a generated [`SoloistChorus`] directly into a [`WeimarSoloProfile`].
pub fn analyze_chorus_weimar(chorus: &SoloistChorus, total_beats: f64) -> WeimarSoloProfile {
    let notes: Vec<PlayerNote> = chorus
        .notes
        .iter()
        .map(|n| PlayerNote {
            onset_beat: n.onset.to_f64(),
            duration_beats: n.duration.to_f64(),
            midi: (n.pitch.semitones() as i32 + 12).clamp(21, 108) as u8,
            velocity: n.velocity,
        })
        .collect();
    analyze_solo_weimar(&notes, total_beats)
}
