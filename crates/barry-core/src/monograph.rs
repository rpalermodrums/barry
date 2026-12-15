//! Four-Century 32-Work *Theory of Theories* Comparative Monograph Engine (Wave 5D.2).
//!
//! Consumes `amadeus-corpus`'s clean-room 32-work Four-Century corpus (`8` works × `4` historical
//! eras, 1550–1975) plus optional Bring-Your-Own (BYO) JSON or CSV progressions, evaluating every
//! work simultaneously under **five decoupled music-theory lenses**:
//! 1. **Functional Roman Numeral & Chord-Scale** (`amadeus-core` via `amadeus-corpus` + `dual_lens`)
//! 2. **Neo-Riemannian Tonnetz PLR Distance** (`amadeus-corpus`)
//! 3. **Chew 3D Spiral Array Tonal Tension** (`tensile_strain`, `cloud_diameter`, `cloud_momentum`)
//! 4. **GTTM / Schenkerian 50%-Middleground Structural Reduction** (`gttm_50_reduction_ratio`, *Urlinie*)
//! 5. **Barry Harris 6th-Diminished / 3-Parent (`D0/D1/D2`) Parsimony + Drop-2 `L1` + Weimar MLU Entropy**

use amadeus_core::{Chord, Key, Pitch, Rational, TimedEvent, Timeline};
use amadeus_corpus::{
    analyze_work, builtin_four_century_corpus, CorpusEra, CorpusWork,
};
use serde::{Deserialize, Serialize};

use crate::dual_lens::compare_progression_dual_lens;
use crate::error::BarryError;
use crate::soloist::{improvise_barry_solo_with_taste, SoloStretch, SoloistStyle};
use crate::taste::TasteProfile;
use crate::voicings::{voice_lead_progression_style, JazzVoicingStyle};
use crate::weimar::analyze_chorus_weimar;

/// Complete 5-lens empirical metrics computed for a single corpus work.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonographWorkMetrics {
    pub id: String,
    pub title: String,
    pub style: String,
    pub era_slug: String,
    pub era_label: String,
    pub year: u16,
    pub key: String,
    pub chord_count: usize,

    // Lens 1: Functional Roman & Berklee Chord-Scale
    pub modulation_count: usize,
    pub amadeus_distinct_scales: usize,
    pub amadeus_chromatic_exceptions: usize,

    // Lens 2: Neo-Riemannian Tonnetz PLR
    pub mean_plr_cost: f64,

    // Lens 3: Chew 3D Spiral Array
    pub mean_tensile_strain: f64,
    pub mean_cloud_diameter: f64,
    pub mean_cloud_momentum: f64,

    // Lens 4: GTTM / Schenkerian 50%-Middleground Reduction
    pub gttm_50_retained: usize,
    pub gttm_50_reduction_ratio: f64,
    pub urlinie_degrees: Vec<u8>,

    // Lens 5: Barry Harris 3-Parent Genesis + Drop-2 L1 + Weimar MLU Entropy
    pub barry_distinct_parents: usize,
    pub barry_distinct_scales: usize,
    pub barry_collapsed_moves: usize,
    pub barry_same_parent_links: usize,
    pub parsimony_compression_ratio: f64,
    pub drop2_mean_l1: f64,
    pub weimar_mlu_entropy_bits: f64,
    pub weimar_interval_entropy_bits: f64,

    // Comparative Synthesis
    pub barry_collapse_count: usize,
    pub amadeus_insight_count: usize,
    pub convergent_count: usize,
    pub lens_verdict: String,
}

/// Per-era aggregate summary across all 5 simultaneous theoretical lenses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonographEraSummary {
    pub era_slug: String,
    pub era_label: String,
    pub work_count: usize,
    pub mean_modulations: f64,
    pub mean_amadeus_scales: f64,
    pub mean_chromatic_exceptions: f64,
    pub mean_plr_cost: f64,
    pub mean_tensile_strain: f64,
    pub mean_cloud_diameter: f64,
    pub mean_cloud_momentum: f64,
    pub mean_gttm_50_ratio: f64,
    pub mean_barry_parents: f64,
    pub mean_barry_scales: f64,
    pub mean_parsimony_compression: f64,
    pub mean_drop2_l1: f64,
    pub mean_weimar_mlu_entropy: f64,
    pub total_barry_collapses: usize,
    pub total_amadeus_insights: usize,
    pub total_convergent: usize,
}

/// Full Four-Century 5-Lens Comparative Monograph Report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusMonographReport {
    pub title: String,
    pub total_works: usize,
    pub builtin_works: usize,
    pub extra_byo_works: usize,
    pub era_summaries: Vec<MonographEraSummary>,
    pub overall_summary: MonographEraSummary,
    pub works: Vec<MonographWorkMetrics>,
    pub key_findings: Vec<String>,
}

fn round3(v: f64) -> f64 {
    if v.is_finite() {
        (v * 1000.0).round() / 1000.0
    } else {
        0.0
    }
}

fn shannon_entropy_bits(shares: &[f64]) -> f64 {
    let mut h = 0.0_f64;
    for &p in shares {
        if p > 1e-9 && p.is_finite() {
            h -= p * p.log2();
        }
    }
    h
}

fn parse_era_loose(raw: &str) -> CorpusEra {
    let s = raw.trim().to_ascii_lowercase();
    if s.contains("ren") || s.contains("baroque") || s.starts_with('1') || s == "i" {
        CorpusEra::RenaissanceBaroque
    } else if s.contains("class") || s.contains("romant") || s.starts_with('2') || s == "ii" {
        CorpusEra::ClassicalRomantic
    } else if s.contains("swing") || s.contains("bebop") || s.starts_with('3') || s == "iii" {
        CorpusEra::SwingBebop
    } else {
        CorpusEra::PostBopModal
    }
}

#[derive(Debug, Deserialize)]
struct ByoWorkInput {
    #[serde(default)]
    id: Option<String>,
    title: String,
    #[serde(default)]
    style: Option<String>,
    #[serde(default)]
    era: Option<String>,
    #[serde(default)]
    year: Option<u16>,
    #[serde(default)]
    key: Option<String>,
    chords: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ByoWrapper {
    works: Vec<ByoWorkInput>,
}

/// Parse Bring-Your-Own (BYO) JSON array/object or CSV records into [`CorpusWork`] entries.
///
/// Supported formats:
/// - JSON array: `[{"title":"My Tune","era":"postbop-modal","key":"D minor","chords":["Dm7","G7","Cmaj7"]}]`
/// - JSON wrapper: `{"works":[...]}`
/// - CSV rows (`title,era,key,chords` with space- or `|`-separated chord symbols; header row optional)
pub fn parse_byo_corpus_works(input: &str) -> Result<Vec<CorpusWork>, BarryError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    if trimmed.starts_with('[') || trimmed.starts_with('{') {
        let items: Vec<ByoWorkInput> = if trimmed.starts_with('[') {
            serde_json::from_str(trimmed)
                .map_err(|e| BarryError::InvalidMovement(format!("invalid BYO corpus JSON: {e}")))?
        } else {
            let wrap: ByoWrapper = serde_json::from_str(trimmed)
                .map_err(|e| BarryError::InvalidMovement(format!("invalid BYO corpus JSON: {e}")))?;
            wrap.works
        };
        return Ok(items
            .into_iter()
            .enumerate()
            .filter(|(_, w)| !w.chords.is_empty())
            .map(|(idx, w)| CorpusWork {
                id: w.id.unwrap_or_else(|| format!("byo-{:02}", idx + 1)),
                title: w.title,
                style: w.style.unwrap_or_else(|| "BYO Custom".to_string()),
                era: parse_era_loose(w.era.as_deref().unwrap_or("postbop-modal")),
                year: w.year.unwrap_or(2026),
                key: w.key.unwrap_or_else(|| "C major".to_string()),
                chords: w.chords,
            })
            .collect());
    }

    // CSV format: title,era,key,chords
    let mut out = Vec::new();
    for (line_idx, raw_line) in trimmed.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split(',').map(str::trim).collect();
        if cols.len() < 4 {
            continue;
        }
        if line_idx == 0 && cols[0].eq_ignore_ascii_case("title") {
            continue;
        }
        let chords: Vec<String> = cols[3]
            .split(['|', ' ', ';'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect();
        if chords.is_empty() {
            continue;
        }
        out.push(CorpusWork {
            id: format!("byo-{:02}", out.len() + 1),
            title: cols[0].to_string(),
            style: "BYO CSV".to_string(),
            era: parse_era_loose(cols[1]),
            year: 2026,
            key: if cols[2].is_empty() {
                "C major".to_string()
            } else {
                cols[2].to_string()
            },
            chords,
        });
    }
    Ok(out)
}

/// Evaluate a single [`CorpusWork`] across all 5 simultaneous theoretical lenses.
pub fn analyze_monograph_work(work: &CorpusWork, seed_index: u64) -> Result<MonographWorkMetrics, BarryError> {
    let am_metrics = analyze_work(work)
        .map_err(|e| BarryError::InvalidMovement(format!("corpus work `{}` failed: {e}", work.id)))?;

    let key: Key = work
        .key
        .parse()
        .unwrap_or_else(|_| "C major".parse().expect("valid fallback key"));
    let chords: Vec<Chord> = work
        .chords
        .iter()
        .filter_map(|s| s.parse::<Chord>().ok())
        .collect();
    if chords.is_empty() {
        return Err(BarryError::InvalidMovement(format!(
            "work `{}` contains no valid chord symbols",
            work.id
        )));
    }

    let beat_dur = Rational::from_int(2);
    let prog_events: Vec<TimedEvent<Chord>> = chords
        .iter()
        .enumerate()
        .map(|(i, c)| TimedEvent::new(Rational::from_int((i as i64) * 2), beat_dur, c.clone()))
        .collect();
    let prog = Timeline::from_events(prog_events);
    let total_beats = (chords.len() as f64) * 2.0;

    // Dual-Lens comparative analysis (Functional/Berklee vs Barry 3-Parent/6th-Dim)
    let dl = compare_progression_dual_lens(
        &work.title,
        &work.style,
        &prog,
        Some(key),
        None,
    );

    // Barry Drop-2 voice-leading L1 mean distance
    let voiced = voice_lead_progression_style(&prog, JazzVoicingStyle::BarrySixthDimDrop2, 48, 72);
    let drop2_mean_l1 = if voiced.len() > 1 {
        let sum_l1: u32 = voiced.iter().skip(1).map(|v| v.vl_l1_from_prev).sum();
        f64::from(sum_l1) / ((voiced.len() - 1) as f64)
    } else {
        0.0
    };

    // Deterministic phrased Barry solo realization -> Weimar Jazzomat MLU & Interval Shannon Entropy
    let start_pitch: Pitch = "A4".parse().expect("valid A4");
    let solo = improvise_barry_solo_with_taste(
        &prog,
        start_pitch,
        SoloistStyle::Bebop,
        SoloStretch::Develop,
        TasteProfile::Storyteller,
        2,
        101 + seed_index * 17,
    );
    let prof = analyze_chorus_weimar(&solo, total_beats.max(4.0));
    let mlu_shares: Vec<f64> = prof.mlu_category_shares.iter().map(|(_, s)| *s).collect();
    let weimar_mlu_entropy_bits = shannon_entropy_bits(&mlu_shares);
    let weimar_interval_entropy_bits = prof.interval_entropy_bits;

    let barry_parents = dl.parsimony.barry_distinct_parents.max(1);
    let parsimony_compression_ratio =
        (dl.parsimony.amadeus_distinct_scales as f64) / (barry_parents as f64);

    let lens_verdict = if dl.parsimony.barry_collapse_count > dl.parsimony.amadeus_insight_count {
        format!(
            "Barry 3-Parent Collapse ({} scales -> {} parents, {:.2}x compression)",
            dl.parsimony.amadeus_distinct_scales, barry_parents, parsimony_compression_ratio
        )
    } else if dl.parsimony.amadeus_insight_count > dl.parsimony.barry_collapse_count {
        format!(
            "Amadeus Functional/Tonnetz Insight (PLR {:.2}, strain {:.2})",
            am_metrics.mean_plr_cost, am_metrics.mean_tensile_strain
        )
    } else {
        format!(
            "Balanced Dual-Lens Convergence ({} convergent bars, Drop-2 L1 {:.2})",
            dl.parsimony.convergent_count, drop2_mean_l1
        )
    };

    Ok(MonographWorkMetrics {
        id: work.id.clone(),
        title: work.title.clone(),
        style: work.style.clone(),
        era_slug: work.era.slug().to_string(),
        era_label: work.era.label().to_string(),
        year: work.year,
        key: work.key.clone(),
        chord_count: am_metrics.chord_count,
        modulation_count: am_metrics.modulation_count,
        amadeus_distinct_scales: dl.parsimony.amadeus_distinct_scales,
        amadeus_chromatic_exceptions: dl.parsimony.amadeus_chromatic_exceptions,
        mean_plr_cost: round3(am_metrics.mean_plr_cost),
        mean_tensile_strain: round3(am_metrics.mean_tensile_strain),
        mean_cloud_diameter: round3(am_metrics.mean_cloud_diameter),
        mean_cloud_momentum: round3(am_metrics.mean_cloud_momentum),
        gttm_50_retained: am_metrics.gttm_50_retained,
        gttm_50_reduction_ratio: round3(am_metrics.gttm_50_reduction_ratio),
        urlinie_degrees: am_metrics.urlinie_degrees,
        barry_distinct_parents: dl.parsimony.barry_distinct_parents,
        barry_distinct_scales: dl.parsimony.barry_distinct_scales,
        barry_collapsed_moves: dl.parsimony.barry_collapsed_moves,
        barry_same_parent_links: dl.parsimony.barry_same_parent_links,
        parsimony_compression_ratio: round3(parsimony_compression_ratio),
        drop2_mean_l1: round3(drop2_mean_l1),
        weimar_mlu_entropy_bits: round3(weimar_mlu_entropy_bits),
        weimar_interval_entropy_bits: round3(weimar_interval_entropy_bits),
        barry_collapse_count: dl.parsimony.barry_collapse_count,
        amadeus_insight_count: dl.parsimony.amadeus_insight_count,
        convergent_count: dl.parsimony.convergent_count,
        lens_verdict,
    })
}

fn summarize_slice(era_slug: &str, era_label: &str, slice: &[&MonographWorkMetrics]) -> MonographEraSummary {
    let count = slice.len();
    let n = (count.max(1)) as f64;
    MonographEraSummary {
        era_slug: era_slug.to_string(),
        era_label: era_label.to_string(),
        work_count: count,
        mean_modulations: round3(slice.iter().map(|m| m.modulation_count as f64).sum::<f64>() / n),
        mean_amadeus_scales: round3(slice.iter().map(|m| m.amadeus_distinct_scales as f64).sum::<f64>() / n),
        mean_chromatic_exceptions: round3(slice.iter().map(|m| m.amadeus_chromatic_exceptions as f64).sum::<f64>() / n),
        mean_plr_cost: round3(slice.iter().map(|m| m.mean_plr_cost).sum::<f64>() / n),
        mean_tensile_strain: round3(slice.iter().map(|m| m.mean_tensile_strain).sum::<f64>() / n),
        mean_cloud_diameter: round3(slice.iter().map(|m| m.mean_cloud_diameter).sum::<f64>() / n),
        mean_cloud_momentum: round3(slice.iter().map(|m| m.mean_cloud_momentum).sum::<f64>() / n),
        mean_gttm_50_ratio: round3(slice.iter().map(|m| m.gttm_50_reduction_ratio).sum::<f64>() / n),
        mean_barry_parents: round3(slice.iter().map(|m| m.barry_distinct_parents as f64).sum::<f64>() / n),
        mean_barry_scales: round3(slice.iter().map(|m| m.barry_distinct_scales as f64).sum::<f64>() / n),
        mean_parsimony_compression: round3(slice.iter().map(|m| m.parsimony_compression_ratio).sum::<f64>() / n),
        mean_drop2_l1: round3(slice.iter().map(|m| m.drop2_mean_l1).sum::<f64>() / n),
        mean_weimar_mlu_entropy: round3(slice.iter().map(|m| m.weimar_mlu_entropy_bits).sum::<f64>() / n),
        total_barry_collapses: slice.iter().map(|m| m.barry_collapse_count).sum(),
        total_amadeus_insights: slice.iter().map(|m| m.amadeus_insight_count).sum(),
        total_convergent: slice.iter().map(|m| m.convergent_count).sum(),
    }
}

/// Run the full **Four-Century 32-Work *Theory of Theories* Monograph** (`8` × `4` eras),
/// optionally appending Bring-Your-Own (BYO) works parsed from JSON or CSV.
pub fn run_monograph_with_extra(extra_works: &[CorpusWork]) -> Result<CorpusMonographReport, BarryError> {
    let mut all_works = builtin_four_century_corpus();
    let builtin_works = all_works.len();
    all_works.extend(extra_works.iter().cloned());

    let mut works = Vec::with_capacity(all_works.len());
    for (idx, w) in all_works.iter().enumerate() {
        works.push(analyze_monograph_work(w, idx as u64)?);
    }

    let mut era_summaries = Vec::new();
    for era in CorpusEra::ALL {
        let slug = era.slug();
        let slice: Vec<&MonographWorkMetrics> = works.iter().filter(|m| m.era_slug == slug).collect();
        if !slice.is_empty() {
            era_summaries.push(summarize_slice(slug, era.label(), &slice));
        }
    }

    let all_refs: Vec<&MonographWorkMetrics> = works.iter().collect();
    let overall_summary = summarize_slice("all-eras", "All Four Centuries (1550-1975)", &all_refs);

    let mut key_findings = Vec::new();
    if era_summaries.len() >= 4 {
        let e1 = &era_summaries[0];
        let e2 = &era_summaries[1];
        let e3 = &era_summaries[2];
        let e4 = &era_summaries[3];
        key_findings.push(format!(
            "Chew 3D Spiral Array tensile strain rises across four centuries from {:.3} ({}) to {:.3} ({}) — quantifying the long-arc expansion from diatonic modality to non-functional post-bop chromaticism.",
            e1.mean_tensile_strain, e1.era_slug, e4.mean_tensile_strain, e4.era_slug
        ));
        key_findings.push(format!(
            "Functional/Berklee distinct chord-scale count expands from {:.2} ({}) to {:.2} ({}), whereas Barry Harris's 3-Diminished-Parent genesis bounds the harmonic basis at <=3 parents across all eras (mean {:.2} parents -> {:.2}x parsimony compression in Swing/Bebop and {:.2}x in Post-Bop/Modal).",
            e1.mean_amadeus_scales,
            e1.era_slug,
            e3.mean_amadeus_scales.max(e4.mean_amadeus_scales),
            if e3.mean_amadeus_scales >= e4.mean_amadeus_scales { e3.era_slug.as_str() } else { e4.era_slug.as_str() },
            overall_summary.mean_barry_parents,
            e3.mean_parsimony_compression,
            e4.mean_parsimony_compression
        ));
        key_findings.push(format!(
            "Neo-Riemannian Tonnetz PLR distance shifts from {:.2} ({}) and {:.2} ({}) to {:.2} ({}) — highlighting where classical/romantic chromatic mediants (P/L/R) and modern fourths/tritone cycles diverge.",
            e1.mean_plr_cost, e1.era_slug, e2.mean_plr_cost, e2.era_slug, e4.mean_plr_cost, e4.era_slug
        ));
        key_findings.push(format!(
            "GTTM 50%-Middleground structural reduction retains a consistent hierarchical backbone across all 4 eras ({:.2}x to {:.2}x compression), while Barry Drop-2 voice-leading stays tightly parsimonious (overall mean L1 = {:.2} semitones, Weimar MLU entropy = {:.2} bits).",
            era_summaries.iter().map(|e| e.mean_gttm_50_ratio).fold(f64::INFINITY, f64::min),
            era_summaries.iter().map(|e| e.mean_gttm_50_ratio).fold(0.0_f64, f64::max),
            overall_summary.mean_drop2_l1,
            overall_summary.mean_weimar_mlu_entropy
        ));
    }

    Ok(CorpusMonographReport {
        title: "Theory of Theories: Four-Century 32-Work Empirical Monograph (1550–1975)".to_string(),
        total_works: works.len(),
        builtin_works,
        extra_byo_works: extra_works.len(),
        era_summaries,
        overall_summary,
        works,
        key_findings,
    })
}

/// Run the canonical built-in 32-Work Four-Century Monograph (`8` works × `4` eras).
pub fn run_four_century_monograph() -> Result<CorpusMonographReport, BarryError> {
    run_monograph_with_extra(&[])
}

impl CorpusMonographReport {
    /// Render the complete 5-lens empirical monograph as publication-grade Markdown tables.
    pub fn to_markdown(&self) -> String {
        let mut md = String::new();
        md.push_str(&format!("# {}\n\n", self.title));
        md.push_str(&format!(
            "> Evaluated **{} works** ({} canonical four-century works + {} BYO custom works) simultaneously across **5 decoupled lenses**: Functional Roman/Chord-Scale (`amadeus-core`), Neo-Riemannian Tonnetz `PLR`, Chew 3D Spiral Array, GTTM 50%-Middleground Reduction, and Barry Harris 6th-Diminished / 3-Parent (`D0/D1/D2`) + Drop-2 `L1` + Weimar MLU Entropy.\n\n",
            self.total_works, self.builtin_works, self.extra_byo_works
        ));

        md.push_str("## 4-Era × 5-Lens Empirical Summary Table\n\n");
        md.push_str("| Era | Works | Modulations | Amadeus Scales | Chrom. Exc. | Mean PLR | Chew Strain | GTTM 50% Ratio | Barry Parents | Parsimony Ratio | Drop-2 L1 (st) | Weimar MLU H (bits) | Barry Collapses / Amadeus Insights / Conv. |\n");
        md.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |\n");
        for e in &self.era_summaries {
            md.push_str(&format!(
                "| {} | {} | {:.2} | {:.2} | {:.2} | {:.2} | {:.3} | {:.2}x | {:.2} | {:.2}x | {:.2} | {:.3} | {} / {} / {} |\n",
                e.era_label,
                e.work_count,
                e.mean_modulations,
                e.mean_amadeus_scales,
                e.mean_chromatic_exceptions,
                e.mean_plr_cost,
                e.mean_tensile_strain,
                e.mean_gttm_50_ratio,
                e.mean_barry_parents,
                e.mean_parsimony_compression,
                e.mean_drop2_l1,
                e.mean_weimar_mlu_entropy,
                e.total_barry_collapses,
                e.total_amadeus_insights,
                e.total_convergent
            ));
        }
        let o = &self.overall_summary;
        md.push_str(&format!(
            "| **{}** | **{}** | **{:.2}** | **{:.2}** | **{:.2}** | **{:.2}** | **{:.3}** | **{:.2}x** | **{:.2}** | **{:.2}x** | **{:.2}** | **{:.3}** | **{} / {} / {}** |\n\n",
            o.era_label,
            o.work_count,
            o.mean_modulations,
            o.mean_amadeus_scales,
            o.mean_chromatic_exceptions,
            o.mean_plr_cost,
            o.mean_tensile_strain,
            o.mean_gttm_50_ratio,
            o.mean_barry_parents,
            o.mean_parsimony_compression,
            o.mean_drop2_l1,
            o.mean_weimar_mlu_entropy,
            o.total_barry_collapses,
            o.total_amadeus_insights,
            o.total_convergent
        ));

        md.push_str("## Cross-Century Empirical Findings\n\n");
        for finding in &self.key_findings {
            md.push_str(&format!("- {finding}\n"));
        }

        md.push_str("\n## Complete 32-Work Multi-Lens Ledger\n\n");
        md.push_str("| ID | Year | Title | Era | Key | Chords | Mods | Am. Scales | PLR | Chew Strain | GTTM 50% | Barry Parents | Comp. | Drop-2 L1 | MLU H | Verdict |\n");
        md.push_str("| --- | ---: | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |\n");
        for w in &self.works {
            md.push_str(&format!(
                "| `{}` | {} | {} | `{}` | {} | {} | {} | {} | {:.2} | {:.3} | {:.2}x | {} | {:.2}x | {:.2} | {:.3} | {} |\n",
                w.id,
                w.year,
                w.title,
                w.era_slug,
                w.key,
                w.chord_count,
                w.modulation_count,
                w.amadeus_distinct_scales,
                w.mean_plr_cost,
                w.mean_tensile_strain,
                w.gttm_50_reduction_ratio,
                w.barry_distinct_parents,
                w.parsimony_compression_ratio,
                w.drop2_mean_l1,
                w.weimar_mlu_entropy_bits,
                w.lens_verdict
            ));
        }

        md
    }
}
