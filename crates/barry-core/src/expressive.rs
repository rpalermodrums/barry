//! Adaptive Empirical Swing Micro-Timing (`<50 KB`), ReaLJam-style Reactive Accompaniment,
//! and the Pluggable Out-of-Core Expressive Sidecar Protocol (ADR-010).
//!
//! All timing curves and validation guards are pure-Rust, zero-dependency, deterministic,
//! and WASM-safe. Out-of-core ML or external expressive renderers can participate via
//! [`ExpressiveSidecarRequest`] / [`ExpressiveSidecarResponse`], while
//! [`validate_sidecar_output`] enforces strict symbolic pitch/bounds invariants so
//! `barry-core` remains the hard deterministic verifier.

use serde::{Deserialize, Serialize};

/// Compact empirical tempo-vs-swing-ratio lookup curve (`60..=320 BPM`).
///
/// Each pair is `(tempo_bpm, offbeat_fraction)` where `offbeat_fraction` is the fractional
/// position of the swung upbeat 8th note within a quarter-note beat:
/// - `0.500` = straight `1.00:1`
/// - `0.667` = classic triplet `2.00:1`
/// - `0.700` = deep relaxed ballad/blues swing `2.33:1`
///
/// Reflects classic jazz micro-timing corpora (Friberg & Sundström 2002; Honing & De Haas 2008;
/// Butterfield 2011): wider swing ratios at slow/medium tempos smoothly compressing toward
/// straight-ish `~1.18:1` at burning bebop tempos (`>= 290 BPM`).
pub const EMPIRICAL_SWING_CURVE: &[(f64, f64)] = &[
    (60.0, 0.700),  // ~2.33:1 deep relaxed swing
    (80.0, 0.690),  // ~2.23:1 laid-back medium-slow
    (100.0, 0.678), // ~2.11:1 walking swing
    (120.0, 0.667), // ~2.00:1 canonical triplet swing
    (145.0, 0.654), // ~1.89:1 bright medium swing
    (175.0, 0.635), // ~1.74:1 medium-up pocket
    (210.0, 0.608), // ~1.55:1 up-tempo bebop
    (250.0, 0.576), // ~1.36:1 fast bebop
    (290.0, 0.548), // ~1.21:1 burning
    (320.0, 0.535), // ~1.15:1 extreme burn
];

/// Instrument role for micro-groove placement relative to the ensemble pulse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrooveRole {
    /// Ride cymbal: authoritative center-of-beat anchor (slight forward lift at medium-up).
    Ride,
    /// Walking bass: subtle on-top/ahead placement driving forward momentum.
    Bass,
    /// Piano/guitar comping: relaxed behind-the-beat layback for pocket warmth.
    Comping,
    /// Frontline soloist: expressive behind-the-beat layback scaled by tempo.
    Soloist,
}

/// Complete instrument-role micro-groove timing profile at a given tempo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstrumentGrooveProfile {
    /// Target tempo in beats per minute (clamped to `[40.0, 340.0]`).
    pub tempo_bpm: f64,
    /// Swung upbeat 8th-note fraction in `[0.50, 0.72]`.
    pub swing_ratio: f64,
    /// Human-readable swing ratio label, e.g. `"2.00:1 (66.7%)"`.
    pub swing_ratio_label: String,
    /// Ride cymbal micro-offset in milliseconds.
    pub ride_ms: f64,
    /// Walking bass micro-offset in milliseconds (negative = subtly ahead of beat).
    pub bass_ms: f64,
    /// Piano/guitar comping micro-offset in milliseconds (positive = laid back).
    pub comping_layback_ms: f64,
    /// Frontline soloist micro-offset in milliseconds (positive = laid back).
    pub soloist_layback_ms: f64,
}

/// Compute the empirical swung upbeat fraction (`[0.50, 0.72]`) for any tempo (`60..=320 BPM`).
///
/// Uses piecewise-linear interpolation over [`EMPIRICAL_SWING_CURVE`] with safe clamping
/// outside the curve endpoints.
pub fn empirical_swing_ratio(tempo_bpm: f64) -> f64 {
    let bpm = if tempo_bpm.is_finite() {
        tempo_bpm.clamp(60.0, 320.0)
    } else {
        140.0
    };

    for pair in EMPIRICAL_SWING_CURVE.windows(2) {
        let (t0, r0) = pair[0];
        let (t1, r1) = pair[1];
        if bpm >= t0 && bpm <= t1 {
            let alpha = (bpm - t0) / (t1 - t0);
            return ((r0 + alpha * (r1 - r0)) * 1000.0).round() / 1000.0;
        }
    }
    EMPIRICAL_SWING_CURVE[EMPIRICAL_SWING_CURVE.len() - 1].1
}

/// Format an upbeat fraction (e.g. `0.667`) as a musician-friendly `a:1 (pct%)` string.
pub fn format_swing_ratio(offbeat_fraction: f64) -> String {
    let f = offbeat_fraction.clamp(0.5, 0.75);
    let burst = f / (1.0 - f);
    format!("{burst:.2}:1 ({:.1}%)", f * 100.0)
}

/// Compute tempo-scaled micro-groove offsets for Ride, Bass, Comping, and Soloist.
pub fn instrument_groove_profile(tempo_bpm: f64) -> InstrumentGrooveProfile {
    let bpm = if tempo_bpm.is_finite() {
        tempo_bpm.clamp(40.0, 340.0)
    } else {
        140.0
    };
    let swing_ratio = empirical_swing_ratio(bpm);
    // Smoothly attenuate millisecond laybacks at burning tempos so fast 8th notes never smear.
    let tempo_scale = ((320.0 - bpm.clamp(60.0, 300.0)) / 220.0).clamp(0.22, 1.15);

    let round1 = |v: f64| (v * 10.0).round() / 10.0;
    let ride_ms = round1(if bpm > 190.0 { -1.2 } else { 0.4 } * tempo_scale);
    let bass_ms = round1(-3.6 * tempo_scale);
    let comping_layback_ms = round1(9.5 * tempo_scale);
    let soloist_layback_ms = round1(7.8 * tempo_scale);

    InstrumentGrooveProfile {
        tempo_bpm: round1(bpm),
        swing_ratio,
        swing_ratio_label: format_swing_ratio(swing_ratio),
        ride_ms,
        bass_ms,
        comping_layback_ms,
        soloist_layback_ms,
    }
}

/// Apply adaptive empirical swing and role micro-groove to a straight metrical beat position.
///
/// Quarter-note downbeats (`frac == 0.0`) remain anchored (plus tiny role micro-offset);
/// straight 8th-note offbeats (`frac == 0.5`) warp smoothly to `empirical_swing_ratio(tempo_bpm)`.
pub fn apply_adaptive_swing_to_beat(beat: f64, tempo_bpm: f64, role: GrooveRole) -> f64 {
    if !beat.is_finite() {
        return 0.0;
    }
    let profile = instrument_groove_profile(tempo_bpm);
    let base = beat.floor();
    let frac = (beat - base).clamp(0.0, 0.999_999);

    let swung_frac = if frac <= 0.5 {
        (frac / 0.5) * profile.swing_ratio
    } else {
        profile.swing_ratio + ((frac - 0.5) / 0.5) * (1.0 - profile.swing_ratio)
    };

    let offset_ms = match role {
        GrooveRole::Ride => profile.ride_ms,
        GrooveRole::Bass => profile.bass_ms,
        GrooveRole::Comping => profile.comping_layback_ms,
        GrooveRole::Soloist => profile.soloist_layback_ms,
    };
    let beat_ms = 60_000.0 / profile.tempo_bpm.max(40.0);
    let offset_beats = (offset_ms / beat_ms).clamp(-0.08, 0.08);
    (base + swung_frac + offset_beats).max(0.0)
}

/// ReaLJam-style real-time reactive accompaniment directive for the rhythm section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReactiveBandAdvice {
    /// Target comping sparsity in `[0.0, 1.0]` (`1.0` = maximally open/sparse, leaving room).
    pub comping_sparsity: f64,
    /// Target rhythmic answer density in `[0.0, 1.0]` (`1.0` = active call-and-response replies).
    pub answer_density: f64,
    /// Semitone register shift for piano/guitar comping (`-12..=+12`) to stay out of the player's range.
    pub register_shift: i8,
    /// Active pocket swing ratio (upbeat 8th fraction in `[0.50, 0.72]`).
    pub pocket_swing_ratio: f64,
    /// Human-readable swing ratio string, e.g. `"1.89:1 (65.4%)"`.
    pub swing_ratio_display: String,
    /// Concise live mode label for studio HUDs (e.g. `"Leave Space"`, `"Call & Response"`).
    pub mode_label: String,
    /// Actionable musician-readable accompaniment rationale.
    pub advice_text: String,
    /// Underlying tempo-adaptive instrument micro-groove profile.
    pub groove: InstrumentGrooveProfile,
}

/// Compute ReaLJam-style reactive accompaniment adjustments from live player telemetry.
///
/// - `player_density`: notes-per-beat or normalized activity in `[0.0, 1.0]` (values `> 1.0` are safely clamped).
/// - `player_syncopation`: fraction of off-beat attacks in `[0.0, 1.0]`.
/// - `player_avg_midi`: player's rolling average MIDI note (`24.0..=108.0`).
/// - `tempo_bpm`: current session tempo in BPM (`40.0..=340.0`).
pub fn compute_reactive_comping(
    player_density: f64,
    player_syncopation: f64,
    player_avg_midi: f64,
    tempo_bpm: f64,
) -> ReactiveBandAdvice {
    let density = if player_density.is_finite() {
        player_density.clamp(0.0, 1.0)
    } else {
        0.4
    };
    let sync = if player_syncopation.is_finite() {
        player_syncopation.clamp(0.0, 1.0)
    } else {
        0.35
    };
    let avg_midi = if player_avg_midi.is_finite() {
        player_avg_midi.clamp(24.0, 108.0)
    } else {
        66.0
    };
    let groove = instrument_groove_profile(tempo_bpm);

    // Subtle pocket modulation: highly syncopated playing nudges the pocket slightly crisper.
    let pocket_swing_ratio =
        ((groove.swing_ratio - (sync - 0.5) * 0.025).clamp(0.51, 0.71) * 1000.0).round() / 1000.0;
    let swing_ratio_display = format_swing_ratio(pocket_swing_ratio);

    // Inverse-density comping sparsity (ReaLJam "breathe with the soloist" rule).
    let comping_sparsity = ((0.22 + density * 0.68 + sync * 0.06).clamp(0.15, 0.95) * 100.0).round() / 100.0;
    let answer_density = ((0.88 - density * 0.62 + sync * 0.14).clamp(0.12, 0.95) * 100.0).round() / 100.0;

    // Register dodge so comping voicings never collide with the soloist's active tessitura.
    let register_shift: i8 = if avg_midi >= 78.0 {
        -7
    } else if avg_midi >= 72.0 {
        -5
    } else if avg_midi <= 54.0 {
        12
    } else if avg_midi <= 60.0 {
        7
    } else {
        0
    };

    let (mode_label, advice_text) = if density >= 0.72 {
        (
            "Leave Space".to_string(),
            format!(
                "High solo density ({:.0}%) — thinning piano to sparse guide-tone shells ({:.0}% open) and locking {} pocket.",
                density * 100.0,
                comping_sparsity * 100.0,
                swing_ratio_display
            ),
        )
    } else if density <= 0.28 {
        (
            "Call & Response".to_string(),
            format!(
                "Spacious phrasing ({:.0}% density) — stepping up rhythmic 6th-Dim answers ({:.0}% activity) to converse in the gaps.",
                density * 100.0,
                answer_density * 100.0
            ),
        )
    } else if sync >= 0.62 {
        (
            "Syncopated Counter-Hits".to_string(),
            format!(
                "Strong off-beat syncopation ({:.0}%) — crisp Charleston/Red Garland stabs with {:+} st register clearance.",
                sync * 100.0,
                register_shift
            ),
        )
    } else if groove.tempo_bpm >= 220.0 {
        (
            "Burn Pocket".to_string(),
            format!(
                "Up-tempo {:.0} BPM — tightening swing to {} with streamlined Bud Powell shell voicings.",
                groove.tempo_bpm, swing_ratio_display
            ),
        )
    } else {
        (
            "Ride the Pocket".to_string(),
            format!(
                "Balanced conversational groove ({} swing, comp layback +{:.1} ms, register {:+} st).",
                swing_ratio_display, groove.comping_layback_ms, register_shift
            ),
        )
    };

    ReactiveBandAdvice {
        comping_sparsity,
        answer_density,
        register_shift,
        pocket_swing_ratio,
        swing_ratio_display,
        mode_label,
        advice_text,
        groove,
    }
}

/// Single symbolic note event exchanged across the pluggable expressive sidecar protocol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SidecarNoteEvent {
    /// Exact MIDI pitch (`0..=127`) — strictly invariant across expressive rendering.
    pub pitch_midi: u8,
    /// Metrical beat onset (`>= 0.0`).
    pub start_beat: f64,
    /// Duration in beats (`> 0.0`).
    pub duration_beats: f64,
    /// MIDI velocity (`1..=127`).
    pub velocity: u8,
    /// Fine micro-timing offset in milliseconds (bounded to `[-45.0, +45.0]`).
    pub micro_offset_ms: f64,
}

/// JSON/HTTP request payload sent to an optional out-of-core expressive sidecar (ADR-010).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExpressiveSidecarRequest {
    /// Protocol schema version (currently `"barry-expressive/1.0"`).
    pub protocol_version: String,
    /// Tempo in BPM.
    pub tempo_bpm: f64,
    /// Stylistic hint (e.g. `"bebop"`, `"ballad-rubato"`, `"monk"`, `"supersax"`).
    pub style: String,
    /// Harmonic context chord symbols aligned with the phrase.
    pub chord_symbols: Vec<String>,
    /// Symbolic notes to humanize (pitch-immutable).
    pub notes: Vec<SidecarNoteEvent>,
}

/// JSON/HTTP response payload returned by an external sidecar or deterministic fallback engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExpressiveSidecarResponse {
    /// Engine identifier (e.g. `"barry-deterministic-empirical-v0.3"` or external model ID).
    pub engine: String,
    /// Rendered expressive notes.
    pub notes: Vec<SidecarNoteEvent>,
    /// Applied swing ratio (`[0.50, 0.72]`).
    pub swing_ratio: f64,
    /// Self-reported engine confidence in `[0.0, 1.0]`.
    pub confidence: f64,
}

/// Validation verdict produced by [`validate_sidecar_output`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SidecarGuardReport {
    /// `true` iff every hard symbolic invariant passed without modification.
    pub accepted: bool,
    /// List of invariant violations detected (empty when `accepted == true`).
    pub violations: Vec<String>,
    /// Safe notes guaranteed to satisfy all invariants (either validated sidecar output or deterministic fallback).
    pub sanitized_notes: Vec<SidecarNoteEvent>,
}

/// Pluggable trait for expressive micro-timing and velocity renderers.
pub trait ExpressiveEngine {
    /// Render expressive micro-timing and dynamics for the requested symbolic note stream.
    fn render_expressive(&self, req: &ExpressiveSidecarRequest) -> ExpressiveSidecarResponse;
}

/// Built-in zero-dependency deterministic expressive engine (`<50 KB` footprint, WASM-safe).
#[derive(Debug, Clone, Copy, Default)]
pub struct DeterministicFallbackEngine {
    /// Instrument groove role applied when shaping micro-offsets.
    pub role: Option<GrooveRole>,
}

impl ExpressiveEngine for DeterministicFallbackEngine {
    fn render_expressive(&self, req: &ExpressiveSidecarRequest) -> ExpressiveSidecarResponse {
        let profile = instrument_groove_profile(req.tempo_bpm);
        let role = self.role.unwrap_or_else(|| {
            let s = req.style.to_ascii_lowercase();
            if s.contains("bass") {
                GrooveRole::Bass
            } else if s.contains("ride") || s.contains("drum") {
                GrooveRole::Ride
            } else if s.contains("comp") {
                GrooveRole::Comping
            } else {
                GrooveRole::Soloist
            }
        });

        let role_ms = match role {
            GrooveRole::Ride => profile.ride_ms,
            GrooveRole::Bass => profile.bass_ms,
            GrooveRole::Comping => profile.comping_layback_ms,
            GrooveRole::Soloist => profile.soloist_layback_ms,
        };

        let notes = req
            .notes
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let swung_start = apply_adaptive_swing_to_beat(n.start_beat, req.tempo_bpm, role);
                let frac = (n.start_beat - n.start_beat.floor()).abs();
                let is_offbeat = (frac - 0.5).abs() < 0.12;
                // Classic bebop offbeat accent (+5 vel) and gentle phrase arch
                let vel_delta: i16 = if is_offbeat { 5 } else { 0 } + if i % 4 == 2 { 2 } else { 0 };
                let velocity = (i16::from(n.velocity) + vel_delta).clamp(24, 124) as u8;
                SidecarNoteEvent {
                    pitch_midi: n.pitch_midi,
                    start_beat: (swung_start * 1000.0).round() / 1000.0,
                    duration_beats: n.duration_beats.max(0.05),
                    velocity,
                    micro_offset_ms: (role_ms * 10.0).round() / 10.0,
                }
            })
            .collect();

        ExpressiveSidecarResponse {
            engine: "barry-deterministic-empirical-v0.3".to_string(),
            notes,
            swing_ratio: profile.swing_ratio,
            confidence: 1.0,
        }
    }
}

/// Strictly validate an out-of-core sidecar response against the symbolic request (ADR-010).
///
/// Hard invariants enforced:
/// 1. Exact note-count preservation (no dropped or hallucinated notes).
/// 2. Exact MIDI pitch invariance on every event (sidecars may shape timing/velocity only).
/// 3. Finite, non-negative start beats within `±0.35` beats of the request onset.
/// 4. Finite durations `>= 0.02` beats and `<= 32.0` beats.
/// 5. Velocity within `1..=127` and micro-timing offset within `[-45.0, +45.0]` ms.
/// 6. Finite swing ratio within `[0.50, 0.75]`.
///
/// If any invariant fails, `accepted` is `false` and `sanitized_notes` falls back to
/// [`DeterministicFallbackEngine`].
pub fn validate_sidecar_output(
    req: &ExpressiveSidecarRequest,
    resp: &ExpressiveSidecarResponse,
) -> SidecarGuardReport {
    let mut violations = Vec::new();

    if !resp.swing_ratio.is_finite() || !(0.50..=0.75).contains(&resp.swing_ratio) {
        violations.push(format!(
            "swing_ratio {} out of valid bounds [0.50, 0.75]",
            resp.swing_ratio
        ));
    }

    if resp.notes.len() != req.notes.len() {
        violations.push(format!(
            "note count mismatch: requested {}, sidecar returned {}",
            req.notes.len(),
            resp.notes.len()
        ));
    } else {
        for (idx, (src, out)) in req.notes.iter().zip(resp.notes.iter()).enumerate() {
            if src.pitch_midi != out.pitch_midi {
                violations.push(format!(
                    "note #{idx} pitch mutated from {} to {} (forbidden)",
                    src.pitch_midi, out.pitch_midi
                ));
            }
            if !out.start_beat.is_finite() || out.start_beat < 0.0 {
                violations.push(format!(
                    "note #{idx} invalid start_beat {}",
                    out.start_beat
                ));
            } else if (out.start_beat - src.start_beat).abs() > 0.35 {
                violations.push(format!(
                    "note #{idx} start_beat drift {:.3} exceeds ±0.35 beats",
                    out.start_beat - src.start_beat
                ));
            }
            if !out.duration_beats.is_finite() || !(0.02..=32.0).contains(&out.duration_beats) {
                violations.push(format!(
                    "note #{idx} duration_beats {} out of [0.02, 32.0]",
                    out.duration_beats
                ));
            }
            if out.velocity == 0 || out.velocity > 127 {
                violations.push(format!(
                    "note #{idx} velocity {} out of [1, 127]",
                    out.velocity
                ));
            }
            if !out.micro_offset_ms.is_finite() || !(-45.0..=45.0).contains(&out.micro_offset_ms) {
                violations.push(format!(
                    "note #{idx} micro_offset_ms {} out of [-45.0, 45.0]",
                    out.micro_offset_ms
                ));
            }
        }
    }

    if violations.is_empty() {
        SidecarGuardReport {
            accepted: true,
            violations,
            sanitized_notes: resp.notes.clone(),
        }
    } else {
        let fallback = DeterministicFallbackEngine::default().render_expressive(req);
        SidecarGuardReport {
            accepted: false,
            violations,
            sanitized_notes: fallback.notes,
        }
    }
}
