//! Musical Taste, Motivic Construction & Quantitative Solo Critique (`TasteCritic`).
//!
//! Translates Sonny Rollins's thematic improvisation (Gunther Schuller's *Blue 7* framework)
//! and Hal Crook's solo architecture (*How to Improvise* — Fix-and-Vary, intentional silence,
//! density pacing, and Golden-Ratio climax placement at ~61.8%–75% of the form) into
//! composable Rust structures and a real-time generate-and-audition `TasteCritic`.

use amadeus_core::{Chord, ChordQuality, Timeline};
use serde::{Deserialize, Serialize};

use crate::soloist::SoloistChorus;

/// High-level artistic personality governing silence, pacing, motivic rigor & register restraint.
/// Orthogonal to `SoloStretch` (harmonic/rhythmic risk): you can play Miles Minimalist *Inside*
/// OR Miles Minimalist *GO HARD*!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TasteProfile {
    /// Sonny Rollins / Hank Mobley: memorable 3–5 note motif developed across A1→A2→Bridge→Final A,
    /// ~30% breathing space, clear Golden-Ratio climax at 62%–76%, warm callback & release.
    #[default]
    Storyteller,
    /// Miles Davis / Ahmad Jamal / Dexter Gordon: dramatic 1–2 bar silences (~44% space), singing
    /// held long tones, verbatim harmonic recontextualization, surgical single-note climax.
    Minimalist,
    /// Joe Henderson / Chick Corea / Barry Harris: rigorous motivic transformation lab
    /// (Statement → Sequence → Displacement → Melodic Inversion → Truncate & Spin-Out).
    Architect,
    /// Bird / Coltrane / Bud Powell: sweeping multi-bar forward-motion arcs with tight breaths (~18% space),
    /// still disciplined by a real Low → Medium → Golden-Ratio Peak → Release density ramp!
    Virtuoso,
}

impl TasteProfile {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().replace(['_', ' '], "-").as_str() {
            "minimalist" | "miles" | "space" | "sparse" | "cool" | "dexter" => Self::Minimalist,
            "architect" | "motif" | "motivic" | "henderson" | "joe" | "composer" => Self::Architect,
            "virtuoso" | "bird" | "trane" | "burner" | "dense" | "fire" => Self::Virtuoso,
            _ => Self::Storyteller,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Storyteller => "📖 Storyteller (Rollins/Mobley)",
            Self::Minimalist => "🌬️ Minimalist (Miles/Space)",
            Self::Architect => "🏛️ Architect (Motif Transform)",
            Self::Virtuoso => "⚡ Virtuoso (Narrative Fire)",
        }
    }

    pub fn short_id(self) -> &'static str {
        match self {
            Self::Storyteller => "storyteller",
            Self::Minimalist => "minimalist",
            Self::Architect => "architect",
            Self::Virtuoso => "virtuoso",
        }
    }

    /// Ideal fraction of silence (`0.0..1.0`) across the chorus for this artistic personality.
    pub fn target_silence_ratio(self) -> f64 {
        match self {
            Self::Storyteller => 0.34,
            Self::Minimalist => 0.50,
            Self::Architect => 0.30,
            Self::Virtuoso => 0.22,
        }
    }

    /// Base breathing rest between phrases in eighth-note units.
    pub fn base_breath_eighths(self) -> i64 {
        match self {
            Self::Storyteller => 6,  // 3 beats of breathing space
            Self::Minimalist => 10,  // 5 beats — real Miles Davis room!
            Self::Architect => 5,    // 2.5 beats crisp compositional commas
            Self::Virtuoso => 3,     // 1.5 beats tight Bird/Trane catch-breath!
        }
    }
}

/// True pitch-contour + rhythmic DNA kernel introduced in A1 and genuinely transformed across the form.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotifKernel {
    pub name: &'static str,
    /// Signed semitone contour relative to the kernel's anchor note (note 0 = `0`).
    /// Snapped cleanly onto the active chord's Barry 6th-diminished / extension pool at realization time!
    pub contour_st: Vec<i32>,
    /// Exact rhythmic fingerprint in eighth-note units (negative = internal speech-comma rest).
    pub dur_eighths: Vec<i64>,
    /// Upbeat forward-motion pickup offset from bar start (1..7 eighths).
    pub pickup_eighths: i64,
}

/// Authentic jazz motivic transformation operators applied to the chorus's `MotifKernel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MotifTransform {
    /// Original statement in A1 (plants the recognizable melodic & rhythmic hook).
    Statement,
    /// Sequence the exact contour shifted up/down (`delta_st`) onto the next chord's guide tones (`A → A'`).
    Sequence(i32),
    /// Exact mirror-image melodic inversion (rising hook becomes a singing falling answer!).
    Invert,
    /// Rhythmic displacement across the barline (`+shift_8` eighth-notes) keeping the exact contour!
    Displace(i64),
    /// Miles Davis / Wayne Shorter harmonic recontextualization: hold the *exact pitch-classes* while harmony shifts!
    HarmonicRecontext,
    /// Lyrical rhythmic augmentation: stretch the peak and tail notes for singing space!
    AugmentTail,
    /// Sonny Rollins "Truncate & Spin-Out": fire the 3-note head of the kernel, then launch a long bebop/outside line!
    TruncateSpinOut,
}

impl MotifTransform {
    pub fn label(self) -> &'static str {
        match self {
            Self::Statement => "🌱 Motif Statement",
            Self::Sequence(d) if d >= 0 => "📈 Motif Sequenced Up (A→A')",
            Self::Sequence(_) => "📉 Motif Sequenced Down (A→A')",
            Self::Invert => "🪞 Motif Inverted (Mirror Contour)",
            Self::Displace(_) => "🔀 Motif Displaced Across Barline",
            Self::HarmonicRecontext => "💎 Same Pitch-Classes · New Chord",
            Self::AugmentTail => "🌬️ Motif Augmented (Singing Space)",
            Self::TruncateSpinOut => "🚀 Motif Head → Spin-Out Cascade",
        }
    }
}

/// Curated library of memorable, singable jazz motivic kernels (Rollins, Miles, Mobley, Henderson, Barry).
pub fn motif_kernel_library() -> Vec<MotifKernel> {
    vec![
        // 1. Sonny Rollins "St. Thomas / Blue 7" buoyant bounce: upbeat leap -> step -> warm hold -> tag!
        MotifKernel {
            name: "Rollins Bounce",
            contour_st: vec![0, 3, 5, 3, 0],
            dur_eighths: vec![1, 2, 1, 3, -2, 1, 4],
            pickup_eighths: 5,
        },
        // 2. Miles Davis "So What / Milestones" spare horizon call: rising 4th -> singing 2nd -> space!
        MotifKernel {
            name: "Miles Horizon",
            contour_st: vec![0, 5, 7, 5],
            dur_eighths: vec![1, 2, 5, -2, 2, 4],
            pickup_eighths: 5,
        },
        // 3. Hank Mobley "Soul Station" lyrical arch: step down -> leap up 5th -> step down home!
        MotifKernel {
            name: "Mobley Cry",
            contour_st: vec![0, -2, 5, 3, 2, 0],
            dur_eighths: vec![1, 1, 2, 3, -1, 1, 2, 4],
            pickup_eighths: 3,
        },
        // 4. Joe Henderson / Wayne Shorter angular wedge: up 4th -> drop half-step -> climb 3rd!
        MotifKernel {
            name: "Henderson Wedge",
            contour_st: vec![0, 5, 4, 7, 3, 0],
            dur_eighths: vec![1, 2, 1, 2, -2, 1, 1, 4],
            pickup_eighths: 5,
        },
        // 5. Barry Harris "5-4-3-2" bebop vocal hook: crisp 1-2-3-5 climb -> singing turn down!
        MotifKernel {
            name: "Barry Vocal Hook",
            contour_st: vec![0, 2, 4, 7, 5, 4],
            dur_eighths: vec![1, 1, 2, 2, -1, 1, 1, 4],
            pickup_eighths: 3,
        },
        // 6. Dexter Gordon behind-the-beat cry: long singing anchor -> playful double-step answer!
        MotifKernel {
            name: "Dexter Cry",
            contour_st: vec![0, 2, 0, -3, 0],
            dur_eighths: vec![2, 4, -2, 1, 1, 4],
            pickup_eighths: 4,
        },
    ]
}

/// Apply a `MotifTransform` to a `MotifKernel`, returning `(transformed_contour_st, transformed_durs_8, pickup_shift_8)`.
pub fn transform_motif_kernel(
    kernel: &MotifKernel,
    transform: MotifTransform,
    extra_spin_eighths: &[i64],
) -> (Vec<i32>, Vec<i64>, i64) {
    match transform {
        MotifTransform::Statement => (kernel.contour_st.clone(), kernel.dur_eighths.clone(), 0),
        MotifTransform::Sequence(shift_st) => (
            kernel.contour_st.iter().map(|&s| s + shift_st).collect(),
            kernel.dur_eighths.clone(),
            0,
        ),
        MotifTransform::Invert => (
            kernel.contour_st.iter().map(|&s| -s).collect(),
            kernel.dur_eighths.clone(),
            0,
        ),
        MotifTransform::Displace(shift_8) => (
            kernel.contour_st.clone(),
            kernel.dur_eighths.clone(),
            shift_8,
        ),
        MotifTransform::HarmonicRecontext => {
            // Exact same pitch contour & slightly more spacious landing so the ear hears the new chord color!
            let mut d = kernel.dur_eighths.clone();
            if let Some(last) = d.last_mut() {
                if *last > 0 {
                    *last = (*last + 2).min(7);
                }
            }
            (kernel.contour_st.clone(), d, 0)
        }
        MotifTransform::AugmentTail => {
            // Stretch note durations for Miles/Dexter singing space!
            let mut d = Vec::with_capacity(kernel.dur_eighths.len());
            for (idx, &v) in kernel.dur_eighths.iter().enumerate() {
                if v < 0 {
                    d.push((v - 1).max(-4));
                } else if idx + 1 == kernel.dur_eighths.len() {
                    d.push((v + 2).min(8));
                } else if v >= 2 {
                    d.push((v + 1).min(6));
                } else {
                    d.push(v);
                }
            }
            (kernel.contour_st.clone(), d, 0)
        }
        MotifTransform::TruncateSpinOut => {
            // Take the recognizable 3-note head of the motif, then spin straight out into `extra_spin_eighths`!
            let head_c: Vec<i32> = kernel.contour_st.iter().copied().take(3).collect();
            let mut d: Vec<i64> = Vec::new();
            let mut note_cnt = 0usize;
            for &v in &kernel.dur_eighths {
                if v > 0 {
                    d.push(v.min(2));
                    note_cnt += 1;
                    if note_cnt >= 3 {
                        break;
                    }
                }
            }
            d.extend_from_slice(extra_spin_eighths);
            (head_c, d, 0)
        }
    }
}

/// Per-section dramatic pacing directive following Hal Crook's solo architecture.
#[derive(Debug, Clone, Copy)]
pub struct SectionPacing {
    /// Register ceiling offset relative to the period's base ceiling (negative = restrained, positive = climax!).
    pub reg_hi_delta: i32,
    /// Dynamic energy offset in MIDI velocity (`-8` restrained A1, `+7` Golden-Ratio Bridge peak, `-3` release).
    pub vel_delta: i32,
    /// Whether to skip the middle sub-phrase to create intentional Miles/Rollins breathing space!
    pub leave_mid_space: bool,
    /// Extra breathing rest (in eighth-notes) added before launching phrases in this section.
    pub extra_breath_8: i64,
    /// Motivic transformation to apply to Sub-phrase 1 of this period.
    pub primary_transform: MotifTransform,
}

/// Compute Hal Crook's 4-stage macro solo pacing (`Exposition → Development → Golden-Ratio Climax → Denouement`)
/// tailored to `TasteProfile`, `period_idx`, `num_periods`, and `blueprint_variant` (for candidate exploration!).
pub fn section_pacing_for(
    taste: TasteProfile,
    p_idx: usize,
    num_periods: usize,
    blueprint_variant: usize,
) -> SectionPacing {
    // Normalize section role across 2-, 3- (12-bar blues), or 4-period (32-bar AABA/AABC) forms
    let stage = if num_periods <= 1 {
        2
    } else if num_periods == 2 {
        if p_idx == 0 { 0 } else { 2 }
    } else if num_periods == 3 {
        match p_idx {
            0 => 0, // Blues I: Exposition
            1 => 1, // Blues IV: Development
            _ => 2, // Blues Turnaround: Climax & Callback
        }
    } else {
        match p_idx {
            0 => 0, // A1: Exposition & Hook
            1 => 1, // A2: Development (Fix & Vary)
            2 => 2, // B Bridge: Golden-Ratio Climax (~62%–75%!)
            _ => 3, // Final A/C: Thematic Callback & Cool-Down Release
        }
    };

    match (taste, stage) {
        // ---- MINIMALIST (Miles Davis / Ahmad Jamal) ----
        (TasteProfile::Minimalist, 0) => SectionPacing {
            reg_hi_delta: -5,
            vel_delta: -8,
            leave_mid_space: true, // Wide cool silence after stating the hook!
            extra_breath_8: 4,
            primary_transform: MotifTransform::AugmentTail,
        },
        (TasteProfile::Minimalist, 1) => SectionPacing {
            reg_hi_delta: -2,
            vel_delta: -3,
            leave_mid_space: blueprint_variant.is_multiple_of(2),
            extra_breath_8: 3,
            primary_transform: if blueprint_variant.is_multiple_of(2) {
                MotifTransform::HarmonicRecontext
            } else {
                MotifTransform::Sequence(2)
            },
        },
        (TasteProfile::Minimalist, 2) => SectionPacing {
            reg_hi_delta: 4, // Single dramatic upper-register cry at the Golden Ratio!
            vel_delta: 6,
            leave_mid_space: false,
            extra_breath_8: 1,
            primary_transform: MotifTransform::TruncateSpinOut,
        },
        (TasteProfile::Minimalist, _) => SectionPacing {
            reg_hi_delta: -4,
            vel_delta: -6,
            leave_mid_space: true, // Cool Miles denouement — leave the listener wanting more!
            extra_breath_8: 4,
            primary_transform: MotifTransform::HarmonicRecontext,
        },

        // ---- ARCHITECT (Joe Henderson / Chick Corea / Barry Harris) ----
        (TasteProfile::Architect, 0) => SectionPacing {
            reg_hi_delta: -3,
            vel_delta: -5,
            leave_mid_space: blueprint_variant.is_multiple_of(3),
            extra_breath_8: 2,
            primary_transform: MotifTransform::Statement,
        },
        (TasteProfile::Architect, 1) => SectionPacing {
            reg_hi_delta: 0,
            vel_delta: 0,
            leave_mid_space: false,
            extra_breath_8: 1,
            primary_transform: match blueprint_variant % 3 {
                0 => MotifTransform::Invert,
                1 => MotifTransform::Displace(3),
                _ => MotifTransform::Sequence(4),
            },
        },
        (TasteProfile::Architect, 2) => SectionPacing {
            reg_hi_delta: 5,
            vel_delta: 6,
            leave_mid_space: false,
            extra_breath_8: 0,
            primary_transform: MotifTransform::TruncateSpinOut,
        },
        (TasteProfile::Architect, _) => SectionPacing {
            reg_hi_delta: -2,
            vel_delta: -2,
            leave_mid_space: blueprint_variant % 2 == 1,
            extra_breath_8: 2,
            primary_transform: if blueprint_variant.is_multiple_of(2) {
                MotifTransform::Invert
            } else {
                MotifTransform::Displace(2)
            },
        },

        // ---- VIRTUOSO (Bird / Coltrane / Bud Powell — still disciplined by Golden Ratio!) ----
        (TasteProfile::Virtuoso, 0) => SectionPacing {
            reg_hi_delta: -3,
            vel_delta: -4,
            leave_mid_space: false,
            extra_breath_8: 1,
            primary_transform: MotifTransform::Statement,
        },
        (TasteProfile::Virtuoso, 1) => SectionPacing {
            reg_hi_delta: 1,
            vel_delta: 2,
            leave_mid_space: false,
            extra_breath_8: 0,
            primary_transform: MotifTransform::Displace(3),
        },
        (TasteProfile::Virtuoso, 2) => SectionPacing {
            reg_hi_delta: 6,
            vel_delta: 8,
            leave_mid_space: false,
            extra_breath_8: 0,
            primary_transform: MotifTransform::TruncateSpinOut,
        },
        (TasteProfile::Virtuoso, _) => SectionPacing {
            reg_hi_delta: 0,
            vel_delta: -1,
            leave_mid_space: false,
            extra_breath_8: 1,
            primary_transform: MotifTransform::Sequence(2),
        },

        // ---- STORYTELLER (Default — Sonny Rollins / Hank Mobley) ----
        (TasteProfile::Storyteller, 0) => SectionPacing {
            reg_hi_delta: -4,
            vel_delta: -6,
            leave_mid_space: blueprint_variant.is_multiple_of(2), // Half the blueprints open with extra Rollins space!
            extra_breath_8: 2,
            primary_transform: MotifTransform::Statement,
        },
        (TasteProfile::Storyteller, 1) => SectionPacing {
            reg_hi_delta: 0,
            vel_delta: 0,
            leave_mid_space: false,
            extra_breath_8: 1,
            primary_transform: match blueprint_variant % 3 {
                0 => MotifTransform::Sequence(3),
                1 => MotifTransform::Displace(3),
                _ => MotifTransform::Invert,
            },
        },
        (TasteProfile::Storyteller, 2) => SectionPacing {
            reg_hi_delta: 5, // Golden-Ratio Climax in the Bridge!
            vel_delta: 7,
            leave_mid_space: false,
            extra_breath_8: 0,
            primary_transform: MotifTransform::TruncateSpinOut,
        },
        (TasteProfile::Storyteller, _) => SectionPacing {
            reg_hi_delta: -3, // Warm release & thematic callback home!
            vel_delta: -4,
            leave_mid_space: blueprint_variant % 3 == 2,
            extra_breath_8: 2,
            primary_transform: if blueprint_variant.is_multiple_of(2) {
                MotifTransform::HarmonicRecontext
            } else {
                MotifTransform::AugmentTail
            },
        },
    }
}

/// Transparent quantitative critique of a solo's taste, architecture, motivic unity & singability.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TasteCritique {
    pub profile: TasteProfile,
    pub motif_name: String,
    /// Weighted musical taste & solo construction score (`0.0..=100.0`).
    pub overall_score: f64,
    /// Silence / breathing balance vs. the profile's artistic sweet spot (`0..100`).
    pub space_balance: f64,
    /// Golden-Ratio climax placement (`55%–82%` peak pitch & energy + restrained A1 + release, `0..100`).
    pub climax_architecture: f64,
    /// Verifiable pitch-contour & interval-direction recurrence of A1's motif in later periods (`0..100`).
    pub motivic_cohesion: f64,
    /// Rhythmic variety entropy across long tones, quarters, swinging 8ths, triplets/16ths & commas (`0..100`).
    pub rhythmic_variety: f64,
    /// Anti-noodle singability: barline guide-tone resolution + smooth arches - ping-pong penalties (`0..100`).
    pub melodic_singability: f64,
    /// Fraction of tension / outside tones that resolve cleanly within 1–2 notes onto chord/guide tones (`0..100`).
    pub tension_release: f64,
    /// Measured silence fraction (`0.0..1.0`) across the chorus.
    pub silence_ratio: f64,
    /// Normalized time position (`0.0..1.0`) of the solo's highest melodic peak.
    pub climax_position: f64,
    /// 1-based bar number where the solo's melodic climax lands.
    pub climax_bar: usize,
    /// Number of verified contour recalls (exact, transposed, or inverted) of A1's opening motif.
    pub motif_recall_count: usize,
    /// Concise human-readable musical verdict for UI & inspection.
    pub verdict: String,
}

fn is_dom_q(q: ChordQuality) -> bool {
    matches!(
        q,
        ChordQuality::Dominant7
            | ChordQuality::Dominant7Alt
            | ChordQuality::Augmented7
            | ChordQuality::Dominant7Sus4
            | ChordQuality::Dominant7Sus2
    )
}

fn build_chord_masks(progression: &Timeline<Chord>) -> Vec<(f64, f64, u16)> {
    progression
        .events()
        .iter()
        .map(|ev| {
            let mut mask: u16 = 0;
            for pc in ev.value.pcset().to_vec() {
                mask |= 1u16 << pc;
            }
            if !is_dom_q(ev.value.quality) {
                mask |= 1u16 << ((ev.value.root.chroma() + 9) % 12);
            }
            (ev.onset.to_f64(), ev.end().to_f64(), mask)
        })
        .collect()
}

#[inline]
fn mask_at_beat(spans: &[(f64, f64, u16)], total: f64, beat: f64) -> u16 {
    if spans.is_empty() {
        return 0x0FFF;
    }
    let wrapped = if beat.is_finite() {
        beat.rem_euclid(total)
    } else {
        0.0
    };
    let idx = spans.partition_point(|&(s, _, _)| s <= wrapped + 1e-4);
    if idx > 0 && wrapped < spans[idx - 1].1 - 1e-4 {
        return spans[idx - 1].2;
    }
    spans[0].2
}

/// Evaluate a generated solo using the 6-pillar `TasteCritic` (Space, Golden-Ratio Climax,
/// Verified Motivic Contour Cohesion, Rhythmic Variety, Anti-Noodle Singability & Tension-Release).
pub fn critique_solo_taste(
    chorus: &SoloistChorus,
    progression: &Timeline<Chord>,
    profile: TasteProfile,
    motif_name: &str,
) -> TasteCritique {
    let total_beats = progression.total_duration().to_f64().max(4.0);
    let notes = &chorus.notes;
    if notes.len() < 4 || progression.events().is_empty() {
        return TasteCritique {
            profile,
            motif_name: motif_name.into(),
            overall_score: 0.0,
            space_balance: 0.0,
            climax_architecture: 0.0,
            motivic_cohesion: 0.0,
            rhythmic_variety: 0.0,
            melodic_singability: 0.0,
            tension_release: 0.0,
            silence_ratio: 1.0,
            climax_position: 0.0,
            climax_bar: 1,
            motif_recall_count: 0,
            verdict: "Insufficient notes to critique.".into(),
        };
    }

    // 1. SPACE BALANCE ("Miles Space"): measure sounding coverage across 1/4-beat grid slots
    let grid_len = (total_beats * 4.0).ceil() as usize;
    let mut active_slots = vec![false; grid_len];
    for n in notes {
        let s = (n.onset.to_f64() * 4.0).floor().max(0.0) as usize;
        let e = ((n.onset + n.duration).to_f64() * 4.0).ceil().max(s as f64 + 1.0) as usize;
        for slot in active_slots.iter_mut().take(e.min(grid_len)).skip(s.min(grid_len)) {
            *slot = true;
        }
    }
    let sounding = active_slots.iter().filter(|&&b| b).count();
    let silence_ratio = 1.0 - (sounding as f64 / grid_len.max(1) as f64);
    let target_sil = profile.target_silence_ratio();
    let sil_err = (silence_ratio - target_sil).abs();
    // Has at least one meaningful >= 2-beat structural pause between phrases?
    let has_big_breath = chorus
        .phrase_windows
        .windows(2)
        .any(|w| (w[1].start_beat - w[0].end_beat) >= 2.0);
    let space_balance = (100.0 - sil_err * 240.0 + if has_big_breath { 8.0 } else { -12.0 }).clamp(0.0, 100.0);

    // 2. GOLDEN-RATIO CLIMAX ARCHITECTURE (Peak pitch & energy around 56%–82%, restrained A1, cooled release!)
    let mut peak_midi = i32::MIN;
    let mut peak_beat = 0.0_f64;
    let mut a1_max = i32::MIN;
    let mut climax_zone_max = i32::MIN;
    let mut a1_notes = 0usize;
    let mut climax_notes = 0usize;
    let mut end_notes = 0usize;
    let mut a1_vel_sum = 0.0_f64;
    let mut climax_vel_sum = 0.0_f64;

    for n in notes {
        let b = n.onset.to_f64();
        let norm = (b / total_beats).clamp(0.0, 1.0);
        let m = n.pitch.semitones() as i32 + 12;
        // Prefer the LATEST occurrence of the highest pitch when tied so climax isn't falsely credited early
        if m > peak_midi || (m == peak_midi && (0.50..=0.84).contains(&norm)) {
            peak_midi = m;
            peak_beat = b;
        }
        if norm < 0.28 {
            a1_max = a1_max.max(m);
            a1_notes += 1;
            a1_vel_sum += n.velocity as f64;
        } else if (0.50..=0.84).contains(&norm) {
            climax_zone_max = climax_zone_max.max(m);
            climax_notes += 1;
            climax_vel_sum += n.velocity as f64;
        } else if norm > 0.84 {
            end_notes += 1;
        }
    }
    let climax_position = (peak_beat / total_beats).clamp(0.0, 1.0);
    let climax_bar = (peak_beat / 4.0).floor() as usize + 1;
    // Ideal golden ratio = ~0.66 (range 0.54..=0.80 gets top score!)
    let gr_dist = if (0.54..=0.80).contains(&climax_position) {
        0.0
    } else {
        (climax_position - 0.67).abs() - 0.13
    };
    let pitch_lift_bonus = if climax_zone_max >= a1_max + 3 {
        16.0
    } else if climax_zone_max > a1_max {
        9.0
    } else {
        -12.0
    };
    let a1_avg_vel = if a1_notes > 0 { a1_vel_sum / a1_notes as f64 } else { 85.0 };
    let cl_avg_vel = if climax_notes > 0 { climax_vel_sum / climax_notes as f64 } else { 85.0 };
    let dyn_arc_bonus = if cl_avg_vel >= a1_avg_vel + 3.0 {
        10.0
    } else if cl_avg_vel >= a1_avg_vel {
        4.0
    } else {
        -6.0
    };
    let density_arc_bonus = if climax_notes as f64 >= a1_notes as f64 * 1.10 {
        8.0
    } else {
        0.0
    };
    let release_bonus = if end_notes <= climax_notes { 4.0 } else { -4.0 };
    let climax_architecture = (70.0 - gr_dist * 120.0 + pitch_lift_bonus + dyn_arc_bonus + density_arc_bonus + release_bonus).clamp(0.0, 100.0);

    // 3. MOTIVIC COHESION: Verify real pitch-contour recurrence (exact/transposed OR inverted direction signature!)
    // Extract the opening 3-to-4-interval direction signature (`-1, 0, +1`) from A1's first phrase!
    let midis: Vec<(f64, i32)> = notes
        .iter()
        .map(|n| (n.onset.to_f64(), n.pitch.semitones() as i32 + 12))
        .collect();
    let mut a1_dirs: Vec<i8> = Vec::new();
    for w in midis.windows(2).take(6) {
        if w[1].0 - w[0].0 <= 2.5 {
            let d = (w[1].1 - w[0].1).signum() as i8;
            a1_dirs.push(d);
            if a1_dirs.len() >= 3 {
                break;
            }
        }
    }
    let mut motif_recall_count = 0usize;
    if a1_dirs.len() >= 3 {
        let mut last_match_beat = -10.0_f64;
        for idx in 4..midis.len().saturating_sub(3) {
            let b = midis[idx].0;
            if b < total_beats * 0.22 || b - last_match_beat < 4.0 {
                continue;
            }
            let d0 = (midis[idx + 1].1 - midis[idx].1).signum() as i8;
            let d1 = (midis[idx + 2].1 - midis[idx + 1].1).signum() as i8;
            let d2 = (midis[idx + 3].1 - midis[idx + 2].1).signum() as i8;
            let exact = d0 == a1_dirs[0] && d1 == a1_dirs[1] && d2 == a1_dirs[2];
            let inverted = d0 == -a1_dirs[0] && d1 == -a1_dirs[1] && d2 == -a1_dirs[2];
            if exact || inverted {
                motif_recall_count += 1;
                last_match_beat = b;
            }
        }
    }
    let motivic_cohesion = match motif_recall_count {
        0 => 42.0,
        1 => 68.0,
        2 => 84.0,
        3 => 93.0,
        _ => 98.0,
    };

    // 4. RHYTHMIC VARIETY ENTROPY: Mix of 16ths/triplets, 8ths, quarters, and singing long tones (>= 1.5b)!
    let mut buckets = [0usize; 5]; // [fast <=0.35b, eighth ~0.5b, quarter ~1.0b, long >=1.5b, syncopated upbeat]
    for n in notes {
        let d = n.duration.to_f64();
        if d <= 0.36 {
            buckets[0] += 1;
        } else if d <= 0.65 {
            buckets[1] += 1;
        } else if d <= 1.25 {
            buckets[2] += 1;
        } else {
            buckets[3] += 1;
        }
        let frac = n.onset.to_f64().fract();
        if (frac - 0.5).abs() < 0.08 {
            buckets[4] += 1;
        }
    }
    let n_f = notes.len() as f64;
    let mut entropy = 0.0_f64;
    for &c in &buckets[0..4] {
        if c > 0 {
            let p = c as f64 / n_f;
            entropy -= p * p.ln();
        }
    }
    let norm_ent = (entropy / 4.0_f64.ln()).clamp(0.0, 1.0);
    let has_singing_hold = buckets[3] >= 3;
    let upbeat_ratio = buckets[4] as f64 / n_f;
    let rhythmic_variety = (55.0 + norm_ent * 35.0
        + if has_singing_hold { 10.0 } else { -8.0 }
        + if (0.22..=0.55).contains(&upbeat_ratio) { 6.0 } else { -4.0 })
    .clamp(0.0, 100.0);

    // 5. MELODIC SINGABILITY & ANTI-NOODLE SCORE
    let mut ping_pongs = 0usize;
    let mut stagnant_runs = 0usize;
    let mut huge_leaps = 0usize;
    for w in midis.windows(4) {
        if w[0].1 == w[2].1 && w[1].1 == w[3].1 && w[0].1 != w[1].1 {
            ping_pongs += 1;
        }
        if w[0].1 == w[1].1 && w[1].1 == w[2].1 && w[2].1 == w[3].1 {
            stagnant_runs += 1;
        }
    }
    for w in midis.windows(2) {
        if (w[1].1 - w[0].1).abs() > 11 {
            huge_leaps += 1;
        }
    }
    let barline_score = chorus.barline_resolution_rate * 100.0;
    let melodic_singability = (barline_score * 0.65 + 35.0
        - (ping_pongs as f64) * 5.0
        - (stagnant_runs as f64) * 6.0
        - (huge_leaps as f64) * 4.0)
        .clamp(0.0, 100.0);

    // 6. TENSION-RELEASE ECONOMY: Every non-chord / outside note should resolve within 1–2 notes!
    let chord_masks = build_chord_masks(progression);
    let prog_total = progression.total_duration().to_f64().max(1.0);
    let mut tension_total = 0usize;
    let mut tension_resolved = 0usize;
    for i in 0..notes.len() {
        let m = mask_at_beat(&chord_masks, prog_total, midis[i].0);
        if ((m >> notes[i].pitch.chroma()) & 1) == 0 {
            tension_total += 1;
            let resolved = (1..=2).any(|off| {
                if let Some(nxt) = notes.get(i + off) {
                    let nm = mask_at_beat(&chord_masks, prog_total, midis[i + off].0);
                    ((nm >> nxt.pitch.chroma()) & 1) != 0
                } else {
                    false
                }
            });
            if resolved {
                tension_resolved += 1;
            }
        }
    }
    let tension_release = if tension_total == 0 {
        84.0 // Purely inside — clean, slightly less dramatic tension-release contrast
    } else {
        ((tension_resolved as f64 / tension_total as f64) * 100.0).clamp(0.0, 100.0)
    };

    // Weighted overall score (tailored slightly to emphasize each profile's signature virtue!)
    let (w_sp, w_cl, w_mo, w_rh, w_si, w_tr) = match profile {
        TasteProfile::Minimalist => (0.28, 0.22, 0.18, 0.12, 0.12, 0.08),
        TasteProfile::Architect => (0.14, 0.20, 0.28, 0.14, 0.14, 0.10),
        TasteProfile::Virtuoso => (0.12, 0.24, 0.16, 0.18, 0.16, 0.14),
        TasteProfile::Storyteller => (0.20, 0.22, 0.22, 0.14, 0.12, 0.10),
    };
    let overall_score = (space_balance * w_sp
        + climax_architecture * w_cl
        + motivic_cohesion * w_mo
        + rhythmic_variety * w_rh
        + melodic_singability * w_si
        + tension_release * w_tr)
        .clamp(0.0, 100.0);

    let verdict = format!(
        "★ {:.0}/100 · Motif \"{}\" ({}× recalls) · Peak Bar {} ({:.0}%) · Space {:.0}%",
        overall_score,
        motif_name,
        motif_recall_count,
        climax_bar,
        climax_position * 100.0,
        silence_ratio * 100.0,
    );

    TasteCritique {
        profile,
        motif_name: motif_name.into(),
        overall_score,
        space_balance,
        climax_architecture,
        motivic_cohesion,
        rhythmic_variety,
        melodic_singability,
        tension_release,
        silence_ratio,
        climax_position,
        climax_bar,
        motif_recall_count,
        verdict,
    }
}
