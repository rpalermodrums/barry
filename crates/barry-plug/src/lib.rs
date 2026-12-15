//! `barry-plug` — Native CLAP & VST3 Barry Harris 6th-Diminished MIDI-FX Plugin (ADR-007).
//!
//! Receives live MIDI input in any DAW (Ableton Live, Logic Pro, Reaper, Bitwig Studio) and
//! outputs real-time harmonized Barry Harris voicings, borrowings, 5-Horn Supersax blocks,
//! or 6th-diminished scale-snapped lines powered directly by `barry-core`, with deterministic
//! per-channel NoteOff tracking (guaranteed zero stuck notes even across live parameter changes).

use std::num::NonZeroU32;
use std::sync::Arc;

use barry_core::amadeus::{Pitch, SpelledPitchClass, SpellingPreference};
use barry_core::{
    all_borrows, harmonize_five_horn_supersax, SixthDimKind, SixthDimScale, SpreadKind,
};
use nih_plug::prelude::*;

pub mod gui;
pub use gui::{
    barry_plug_gui_snapshot, render_barry_plug_gui_rgba, render_barry_plug_gui_svg,
    BarryGuiSnapshot, BarryGuiState, BarryPlugEditor, BARRY_GUI_HEIGHT, BARRY_GUI_WIDTH,
};

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TonicParam {
    #[id = "c"]
    #[name = "C"]
    C,
    #[id = "db"]
    #[name = "Db"]
    Db,
    #[id = "d"]
    #[name = "D"]
    D,
    #[id = "eb"]
    #[name = "Eb"]
    Eb,
    #[id = "e"]
    #[name = "E"]
    E,
    #[id = "f"]
    #[name = "F"]
    F,
    #[id = "gb"]
    #[name = "Gb"]
    Gb,
    #[id = "g"]
    #[name = "G"]
    G,
    #[id = "ab"]
    #[name = "Ab"]
    Ab,
    #[id = "a"]
    #[name = "A"]
    A,
    #[id = "bb"]
    #[name = "Bb"]
    Bb,
    #[id = "b"]
    #[name = "B"]
    B,
}

impl TonicParam {
    const fn to_spc(self) -> SpelledPitchClass {
        match self {
            Self::C => SpelledPitchClass::C,
            Self::Db => SpelledPitchClass::DB,
            Self::D => SpelledPitchClass::D,
            Self::Eb => SpelledPitchClass::EB,
            Self::E => SpelledPitchClass::E,
            Self::F => SpelledPitchClass::F,
            Self::Gb => SpelledPitchClass::GB,
            Self::G => SpelledPitchClass::G,
            Self::Ab => SpelledPitchClass::AB,
            Self::A => SpelledPitchClass::A,
            Self::Bb => SpelledPitchClass::BB,
            Self::B => SpelledPitchClass::B,
        }
    }
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleKindParam {
    #[id = "maj6"]
    #[name = "Major 6th-Dim"]
    Major6Dim,
    #[id = "min6"]
    #[name = "Minor 6th-Dim"]
    Minor6Dim,
    #[id = "melmin6"]
    #[name = "Melodic Minor 6th-Dim"]
    MelodicMinor6Dim,
    #[id = "harmmin6"]
    #[name = "Harmonic Minor 6th-Dim"]
    HarmonicMinor6Dim,
    #[id = "dom7"]
    #[name = "Dom 7th-Dim"]
    Dom7Dim,
    #[id = "dom7b5"]
    #[name = "Dom 7b5-Dim"]
    Dom7b5Dim,
}

impl ScaleKindParam {
    fn to_kind(self) -> SixthDimKind {
        match self {
            Self::Major6Dim => SixthDimKind::Major6Dim,
            Self::Minor6Dim => SixthDimKind::Minor6Dim,
            Self::MelodicMinor6Dim => SixthDimKind::MelodicMinor6Dim,
            Self::HarmonicMinor6Dim => SixthDimKind::HarmonicMinor6Dim,
            Self::Dom7Dim => SixthDimKind::Dom7Dim,
            Self::Dom7b5Dim => SixthDimKind::Dom7b5Dim,
        }
    }
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarmonizeModeParam {
    #[id = "drop2-harmonizer"]
    #[name = "Drop-2 6th-Dim Harmonizer"]
    Drop2SixthDim,
    #[id = "borrow-1"]
    #[name = "1-Note Borrow"]
    OneNoteBorrow,
    #[id = "borrow-2"]
    #[name = "2-Note Borrow"]
    TwoNoteBorrow,
    #[id = "supersax-5"]
    #[name = "5-Horn Supersax Block"]
    FiveHornSupersax,
    #[id = "halfstep-snap"]
    #[name = "Half-Step Scale Snap"]
    HalfStepSnap,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpreadParam {
    #[id = "close"]
    #[name = "Close"]
    Close,
    #[id = "drop2"]
    #[name = "Drop-2"]
    Drop2,
    #[id = "drop3"]
    #[name = "Drop-3"]
    Drop3,
    #[id = "drop24"]
    #[name = "Drop-2&4"]
    Drop24,
}

impl SpreadParam {
    fn to_spread(self) -> SpreadKind {
        match self {
            Self::Close => SpreadKind::Close,
            Self::Drop2 => SpreadKind::Drop2,
            Self::Drop3 => SpreadKind::Drop3,
            Self::Drop24 => SpreadKind::Drop24,
        }
    }
}

#[derive(Params)]
pub struct BarryPlugParams {
    #[id = "tonic"]
    pub tonic: EnumParam<TonicParam>,
    #[id = "scale_kind"]
    pub scale_kind: EnumParam<ScaleKindParam>,
    #[id = "mode"]
    pub mode: EnumParam<HarmonizeModeParam>,
    #[id = "spread"]
    pub spread: EnumParam<SpreadParam>,
}

impl Default for BarryPlugParams {
    fn default() -> Self {
        Self {
            tonic: EnumParam::new("Tonic", TonicParam::C),
            scale_kind: EnumParam::new("Scale Kind", ScaleKindParam::Major6Dim),
            mode: EnumParam::new("Barry Mode", HarmonizeModeParam::Drop2SixthDim),
            spread: EnumParam::new("Spread", SpreadParam::Drop2),
        }
    }
}

/// Fixed-capacity per-note sounding tracker (max 8 output pitches per held input key, zero audio-thread allocs).
#[derive(Clone, Copy, Default)]
struct ActiveSlot {
    notes: [u8; 8],
    len: usize,
}

pub struct BarryPlug {
    params: Arc<BarryPlugParams>,
    /// Lock-free atomic GUI state bridge (zero audio-thread allocations).
    gui_state: Arc<BarryGuiState>,
    /// Tracks exact output MIDI notes emitted per `(channel 0..16, input_note 0..128)` for clean NoteOff release.
    active: Box<[[ActiveSlot; 128]; 16]>,
    /// Per-channel sounding refcounts per output MIDI pitch so overlapping chords sharing a voice
    /// never cut off a still-held tone early!
    refcounts: Box<[[u16; 128]; 16]>,
}

impl Default for BarryPlug {
    fn default() -> Self {
        Self {
            params: Arc::new(BarryPlugParams::default()),
            gui_state: Arc::new(BarryGuiState::new()),
            active: Box::new([[ActiveSlot::default(); 128]; 16]),
            refcounts: Box::new([[0u16; 128]; 16]),
        }
    }
}

/// Pure deterministic harmonization helper computing up to 8 output MIDI notes for an incoming key.
pub fn harmonize_midi_input(
    input_midi: u8,
    tonic: TonicParam,
    scale_kind: ScaleKindParam,
    mode: HarmonizeModeParam,
    spread: SpreadParam,
) -> ([u8; 8], usize) {
    let mut out = [0u8; 8];
    let mut len = 0usize;
    {
        let mut push_unique = |m: i32| {
            if (0..=127).contains(&m) && len < 8 {
                let b = m as u8;
                if !out[..len].contains(&b) {
                    out[len] = b;
                    len += 1;
                }
            }
        };

        let sd = SixthDimScale::new(tonic.to_spc(), scale_kind.to_kind());
        let Ok(in_pitch) = Pitch::from_midi(input_midi, SpellingPreference::Flat) else {
            push_unique(input_midi as i32);
            return (out, len);
        };

        let base_oct = in_pitch.octave().saturating_sub(2);
        let tonic_pcs = sd.tonic_chord().pcset();
        let dim_pcs = sd.diminished_chord().pcset();

        match mode {
            HarmonizeModeParam::HalfStepSnap => {
                let in_pc = input_midi % 12;
                if tonic_pcs.contains(in_pc) || dim_pcs.contains(in_pc) {
                    push_unique(input_midi as i32);
                } else {
                    // Snap chromatically downward by 1 semitone (classic Barry half-step resolution!)
                    let down = (input_midi as i32 - 1).max(0);
                    let up = (input_midi as i32 + 1).min(127);
                    if tonic_pcs.contains((down % 12) as u8) || dim_pcs.contains((down % 12) as u8)
                    {
                        push_unique(down);
                    } else {
                        push_unique(up);
                    }
                }
            }
            HarmonizeModeParam::FiveHornSupersax => {
                push_unique(input_midi as i32);
                let chord = sd.tonic_chord();
                for hp in harmonize_five_horn_supersax(in_pitch, &chord) {
                    if let Some(m) = hp.midi() {
                        push_unique(m as i32);
                    }
                }
            }
            HarmonizeModeParam::Drop2SixthDim
            | HarmonizeModeParam::OneNoteBorrow
            | HarmonizeModeParam::TwoNoteBorrow => {
                let eff_spread = spread.to_spread();
                if let Some(step) = sd.step_of_pitch(in_pitch, base_oct) {
                    let base_v = sd.chord_at(step - 6, eff_spread, base_oct);
                    let shift =
                        input_midi as i32 - base_v.top().midi().unwrap_or(input_midi) as i32;
                    let voicing = match mode {
                        HarmonizeModeParam::OneNoteBorrow => all_borrows(&base_v, &sd, 1)
                            .into_iter()
                            .next()
                            .map(|b| b.voicing)
                            .unwrap_or(base_v),
                        HarmonizeModeParam::TwoNoteBorrow => all_borrows(&base_v, &sd, 2)
                            .into_iter()
                            .next()
                            .map(|b| b.voicing)
                            .unwrap_or(base_v),
                        _ => base_v,
                    };
                    for p in voicing.pitches() {
                        if let Some(m) = p.midi() {
                            push_unique(m as i32 + shift);
                        }
                    }
                } else {
                    // Non-scale chromatic tone -> Barry passing diminished 7th under melody!
                    push_unique(input_midi as i32);
                    push_unique(input_midi as i32 - 3);
                    push_unique(input_midi as i32 - 6);
                    push_unique(input_midi as i32 - 9);
                }
            }
        }
    }

    if len == 0 {
        out[0] = input_midi;
        len = 1;
    }
    (out, len)
}

impl Plugin for BarryPlug {
    const NAME: &'static str = "Barry Harris MIDI-FX";
    const VENDOR: &'static str = "Barry Theory";
    const URL: &'static str = "https://github.com/rpalermodrums/barry";
    const EMAIL: &'static str = "ryan@ryanpalermo.dev";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        Some(Box::new(BarryPlugEditor::new(
            self.gui_state.clone(),
            self.params.clone(),
        )))
    }

    fn reset(&mut self) {
        for ch in self.active.iter_mut() {
            for slot in ch.iter_mut() {
                slot.len = 0;
            }
        }
        for ch in self.refcounts.iter_mut() {
            ch.fill(0);
        }
        self.gui_state.clear_all_notes();
    }

    fn process(
        &mut self,
        _buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let tonic = self.params.tonic.value();
        let scale_kind = self.params.scale_kind.value();
        let mode = self.params.mode.value();
        let spread = self.params.spread.value();

        while let Some(event) = context.next_event() {
            self.handle_event(event, tonic, scale_kind, mode, spread, |ev| {
                context.send_event(ev);
            });
        }

        ProcessStatus::Normal
    }
}

impl BarryPlug {
    fn release_slot(
        &mut self,
        timing: u32,
        channel: u8,
        note: u8,
        velocity: f32,
        pass_through_if_empty: bool,
        emit: &mut impl FnMut(NoteEvent<()>),
    ) {
        let ch_idx = (channel as usize).min(15);
        let note_idx = (note as usize).min(127);
        let prev = self.active[ch_idx][note_idx];
        self.active[ch_idx][note_idx].len = 0;

        if prev.len == 0 {
            if pass_through_if_empty {
                emit(NoteEvent::NoteOff {
                    timing,
                    voice_id: None,
                    channel,
                    note,
                    velocity,
                });
            }
            return;
        }

        for &old_n in &prev.notes[..prev.len] {
            let idx = (old_n as usize).min(127);
            let rc = &mut self.refcounts[ch_idx][idx];
            if *rc > 0 {
                *rc -= 1;
            }
            if *rc == 0 {
                self.gui_state.set_output_note(old_n, false);
                emit(NoteEvent::NoteOff {
                    timing,
                    voice_id: None,
                    channel,
                    note: old_n,
                    velocity,
                });
            }
        }
        self.gui_state.set_incoming_note(note, false);
    }

    /// Capture the current lock-free GUI snapshot.
    pub fn gui_snapshot(&self) -> BarryGuiSnapshot {
        self.gui_state.snapshot()
    }

    /// Process one MIDI event through the deterministic refcounted Barry harmonizer state machine.
    pub fn handle_event(
        &mut self,
        event: NoteEvent<()>,
        tonic: TonicParam,
        scale_kind: ScaleKindParam,
        mode: HarmonizeModeParam,
        spread: SpreadParam,
        mut emit: impl FnMut(NoteEvent<()>),
    ) {
        self.gui_state
            .set_params(tonic as u8, scale_kind as u8, mode as u8);
        match event {
            NoteEvent::NoteOn {
                timing,
                channel,
                note,
                velocity,
                ..
            } => {
                // MIDI running-status convention: NoteOn with velocity <= 0.0 is a NoteOff!
                if !velocity.is_finite() || velocity <= 0.0 {
                    self.release_slot(timing, channel, note, 0.0, true, &mut emit);
                    return;
                }

                let ch_idx = (channel as usize).min(15);
                let note_idx = (note as usize).min(127);

                // Release any previously active harmonized notes for this input key (zero stuck notes!)
                self.release_slot(timing, channel, note, 0.0, false, &mut emit);

                let (harm_notes, harm_len) =
                    harmonize_midi_input(note, tonic, scale_kind, mode, spread);
                self.active[ch_idx][note_idx] = ActiveSlot {
                    notes: harm_notes,
                    len: harm_len,
                };

                self.gui_state.set_incoming_note(note, true);
                for (idx, &out_n) in harm_notes[..harm_len].iter().enumerate() {
                    let out_idx = (out_n as usize).min(127);
                    self.refcounts[ch_idx][out_idx] =
                        self.refcounts[ch_idx][out_idx].saturating_add(1);
                    self.gui_state.set_output_note(out_n, true);
                    let out_vel = if idx == 0 {
                        velocity.clamp(0.01, 1.0)
                    } else {
                        (velocity * 0.88).clamp(0.05, 1.0)
                    };
                    emit(NoteEvent::NoteOn {
                        timing,
                        voice_id: None,
                        channel,
                        note: out_n,
                        velocity: out_vel,
                    });
                }
            }
            NoteEvent::NoteOff {
                timing,
                channel,
                note,
                velocity,
                ..
            } => {
                self.release_slot(timing, channel, note, velocity, true, &mut emit);
            }
            NoteEvent::MidiCC {
                timing,
                channel,
                cc,
                value,
            } if cc == 120 || cc == 123 => {
                // CC120 (All Sound Off) / CC123 (All Notes Off): cleanly silence all sounding voices
                let ch_idx = (channel as usize).min(15);
                for slot in self.active[ch_idx].iter_mut() {
                    slot.len = 0;
                }
                for (n, rc) in self.refcounts[ch_idx].iter_mut().enumerate() {
                    if *rc > 0 {
                        *rc = 0;
                        emit(NoteEvent::NoteOff {
                            timing,
                            voice_id: None,
                            channel,
                            note: n as u8,
                            velocity: 0.0,
                        });
                    }
                }
                self.gui_state.clear_all_notes();
                emit(NoteEvent::MidiCC {
                    timing,
                    channel,
                    cc,
                    value,
                });
            }
            other => emit(other),
        }
    }
}

impl ClapPlugin for BarryPlug {
    const CLAP_ID: &'static str = "dev.ryanpalermo.barry-plug";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Real-time Barry Harris 6th-Diminished, Borrowing & 5-Horn Supersax MIDI-FX");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::NoteEffect, ClapFeature::Utility];
}

impl Vst3Plugin for BarryPlug {
    const VST3_CLASS_ID: [u8; 16] = *b"BarryHarrisMfx01";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Tools];
}

nih_export_clap!(BarryPlug);
nih_export_vst3!(BarryPlug);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barry_plug_harmonizes_drop2_and_five_horn_cleanly() {
        let (notes, len) = harmonize_midi_input(
            72, // C5
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::Drop2SixthDim,
            SpreadParam::Drop2,
        );
        assert_eq!(len, 4);
        assert!(notes[..len].contains(&72));

        let (horns, hlen) = harmonize_midi_input(
            72,
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::FiveHornSupersax,
            SpreadParam::Drop2,
        );
        assert_eq!(hlen, 5);
        assert!(horns[..hlen].contains(&72));
        assert!(horns[..hlen].contains(&60)); // Baritone -8va double!
    }

    #[test]
    fn barry_plug_velocity_zero_note_on_releases_cleanly_with_zero_stuck_notes() {
        let mut plug = BarryPlug::default();
        let mut out = Vec::new();
        plug.handle_event(
            NoteEvent::NoteOn {
                timing: 0,
                voice_id: None,
                channel: 0,
                note: 72,
                velocity: 0.8,
            },
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::Drop2SixthDim,
            SpreadParam::Drop2,
            |ev| out.push(ev),
        );
        let on_notes: Vec<u8> = out
            .iter()
            .filter_map(|e| match e {
                NoteEvent::NoteOn { note, .. } => Some(*note),
                _ => None,
            })
            .collect();
        assert_eq!(on_notes.len(), 4);

        // MIDI running-status NoteOff: NoteOn with velocity 0.0 MUST release all 4 voices and emit ZERO NoteOn!
        out.clear();
        plug.handle_event(
            NoteEvent::NoteOn {
                timing: 64,
                voice_id: None,
                channel: 0,
                note: 72,
                velocity: 0.0,
            },
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::Drop2SixthDim,
            SpreadParam::Drop2,
            |ev| out.push(ev),
        );
        assert!(out.iter().all(|e| matches!(e, NoteEvent::NoteOff { .. })));
        let off_notes: Vec<u8> = out
            .iter()
            .filter_map(|e| match e {
                NoteEvent::NoteOff { note, .. } => Some(*note),
                _ => None,
            })
            .collect();
        assert_eq!(off_notes, on_notes);
        assert!(plug.refcounts[0].iter().all(|&rc| rc == 0));
    }

    #[test]
    fn barry_plug_mode_switch_mid_hold_and_shared_tone_refcounting() {
        let mut plug = BarryPlug::default();
        let mut out = Vec::new();

        // Hold C5 (72) in FiveHornSupersax, then hold E5 (76) in Drop2SixthDim (shares tones!)
        plug.handle_event(
            NoteEvent::NoteOn {
                timing: 0,
                voice_id: None,
                channel: 0,
                note: 72,
                velocity: 0.8,
            },
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::FiveHornSupersax,
            SpreadParam::Drop2,
            |ev| out.push(ev),
        );
        plug.handle_event(
            NoteEvent::NoteOn {
                timing: 10,
                voice_id: None,
                channel: 0,
                note: 76,
                velocity: 0.8,
            },
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::Drop2SixthDim,
            SpreadParam::Drop2,
            |ev| out.push(ev),
        );

        // Switch mode to HalfStepSnap BEFORE releasing C5 — must still release exact original 5-horn slot!
        out.clear();
        plug.handle_event(
            NoteEvent::NoteOff {
                timing: 20,
                voice_id: None,
                channel: 0,
                note: 72,
                velocity: 0.0,
            },
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::HalfStepSnap,
            SpreadParam::Close,
            |ev| out.push(ev),
        );
        // Shared notes still held by E5 must NOT be cut off while refcount > 0!
        for ev in &out {
            if let NoteEvent::NoteOff { note, .. } = ev {
                assert_eq!(plug.refcounts[0][*note as usize], 0);
            }
        }

        // Release E5 -> all refcounts must return to 0!
        plug.handle_event(
            NoteEvent::NoteOff {
                timing: 30,
                voice_id: None,
                channel: 0,
                note: 76,
                velocity: 0.0,
            },
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::HalfStepSnap,
            SpreadParam::Close,
            |ev| out.push(ev),
        );
        assert!(plug.refcounts[0].iter().all(|&rc| rc == 0));
    }

    #[test]
    fn barry_plug_all_notes_off_cc123_and_multichannel_isolation() {
        let mut plug = BarryPlug::default();
        let mut out = Vec::new();

        // Trigger ch 0 and ch 1 simultaneously
        for ch in [0u8, 1u8] {
            plug.handle_event(
                NoteEvent::NoteOn {
                    timing: 0,
                    voice_id: None,
                    channel: ch,
                    note: 69,
                    velocity: 0.75,
                },
                TonicParam::F,
                ScaleKindParam::Minor6Dim,
                HarmonizeModeParam::OneNoteBorrow,
                SpreadParam::Drop2,
                |ev| out.push(ev),
            );
        }

        // Send CC123 (All Notes Off) on ch 0 ONLY
        out.clear();
        plug.handle_event(
            NoteEvent::MidiCC {
                timing: 16,
                channel: 0,
                cc: 123,
                value: 0.0,
            },
            TonicParam::F,
            ScaleKindParam::Minor6Dim,
            HarmonizeModeParam::OneNoteBorrow,
            SpreadParam::Drop2,
            |ev| out.push(ev),
        );
        assert!(plug.refcounts[0].iter().all(|&rc| rc == 0));
        assert!(plug.refcounts[1].iter().any(|&rc| rc > 0));
        assert!(out
            .iter()
            .any(|e| matches!(e, NoteEvent::NoteOff { channel: 0, .. })));
    }

    #[test]
    fn barry_plug_stress_all_modes_scales_and_piano_range() {
        let modes = [
            HarmonizeModeParam::Drop2SixthDim,
            HarmonizeModeParam::OneNoteBorrow,
            HarmonizeModeParam::TwoNoteBorrow,
            HarmonizeModeParam::FiveHornSupersax,
            HarmonizeModeParam::HalfStepSnap,
        ];
        let scales = [
            ScaleKindParam::Major6Dim,
            ScaleKindParam::Minor6Dim,
            ScaleKindParam::MelodicMinor6Dim,
            ScaleKindParam::HarmonicMinor6Dim,
            ScaleKindParam::Dom7Dim,
            ScaleKindParam::Dom7b5Dim,
        ];
        for mode in modes {
            for scale in scales {
                for midi in 21u8..=108u8 {
                    let (notes, len) =
                        harmonize_midi_input(midi, TonicParam::Bb, scale, mode, SpreadParam::Drop2);
                    assert!((1..=8).contains(&len));
                    for &n in &notes[..len] {
                        assert!(n <= 127);
                    }
                }
            }
        }
    }

    #[test]
    fn barry_plug_lock_free_gui_state_tracks_live_midi_and_renders_rgba_and_svg() {
        let mut plug = BarryPlug::default();
        let mut emitted = Vec::new();
        plug.handle_event(
            NoteEvent::NoteOn {
                timing: 0,
                voice_id: None,
                channel: 0,
                note: 64, // E4
                velocity: 0.85,
            },
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::FiveHornSupersax,
            SpreadParam::Drop2,
            |ev| emitted.push(ev),
        );

        let snap = plug.gui_snapshot();
        assert_eq!(snap.root_pc, 0);
        assert_eq!(snap.mode_idx, HarmonizeModeParam::FiveHornSupersax as u8);
        assert!(snap.incoming_midi.contains(&64));
        assert!(snap.output_midi.len() >= 4);

        let rgba = render_barry_plug_gui_rgba(&snap, 320, 180);
        assert_eq!(rgba.len(), 320 * 180);
        assert!(
            rgba.contains(&0xFFF5_9E0B),
            "RGBA framebuffer must render gold accent/harmonized pixels"
        );

        let svg = render_barry_plug_gui_svg(&snap);
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
        assert!(svg.contains("BARRY-PLUG"));
        assert!(svg.contains("Q4 HYPERCUBE"));

        // Release note -> atomic bitmasks return cleanly to empty
        emitted.clear();
        plug.handle_event(
            NoteEvent::NoteOff {
                timing: 32,
                voice_id: None,
                channel: 0,
                note: 64,
                velocity: 0.0,
            },
            TonicParam::C,
            ScaleKindParam::Major6Dim,
            HarmonizeModeParam::FiveHornSupersax,
            SpreadParam::Drop2,
            |ev| emitted.push(ev),
        );
        let after = plug.gui_snapshot();
        assert!(after.incoming_midi.is_empty());
    }

    #[test]
    fn barry_plug_editor_reports_size_and_scale_factor_cleanly() {
        let plug = BarryPlug::default();
        let ed = BarryPlugEditor::new(plug.gui_state.clone(), plug.params.clone());
        assert_eq!(ed.size(), (BARRY_GUI_WIDTH, BARRY_GUI_HEIGHT));
        assert!(ed.set_scale_factor(2.0));
        assert!((plug.gui_state.scale_factor() - 2.0).abs() < 1e-6);
        let prev_epoch = plug.gui_state.dirty_epoch();
        ed.param_value_changed("tonic", 0.5);
        assert!(plug.gui_state.dirty_epoch() > prev_epoch);
        let svg = ed.render_svg();
        assert!(svg.contains("<svg "));
    }
}
