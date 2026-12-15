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
    fn to_spc(self) -> SpelledPitchClass {
        let name = match self {
            Self::C => "C",
            Self::Db => "Db",
            Self::D => "D",
            Self::Eb => "Eb",
            Self::E => "E",
            Self::F => "F",
            Self::Gb => "Gb",
            Self::G => "G",
            Self::Ab => "Ab",
            Self::A => "A",
            Self::Bb => "Bb",
            Self::B => "B",
        };
        name.parse().expect("valid tonic spelling")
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
#[derive(Clone, Copy)]
struct ActiveSlot {
    notes: [u8; 8],
    len: usize,
}

impl Default for ActiveSlot {
    fn default() -> Self {
        Self {
            notes: [0; 8],
            len: 0,
        }
    }
}

pub struct BarryPlug {
    params: Arc<BarryPlugParams>,
    /// Tracks exact output MIDI notes emitted per `(channel 0..16, input_note 0..128)` for clean NoteOff release.
    active: Box<[[ActiveSlot; 128]; 16]>,
}

impl Default for BarryPlug {
    fn default() -> Self {
        Self {
            params: Arc::new(BarryPlugParams::default()),
            active: Box::new([[ActiveSlot::default(); 128]; 16]),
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
                if tonic_pcs.contains((down % 12) as u8) || dim_pcs.contains((down % 12) as u8) {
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
                let shift = input_midi as i32 - base_v.top().midi().unwrap_or(input_midi) as i32;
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

    drop(push_unique);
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

    fn reset(&mut self) {
        for ch in self.active.iter_mut() {
            for slot in ch.iter_mut() {
                slot.len = 0;
            }
        }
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
            match event {
                NoteEvent::NoteOn {
                    timing,
                    channel,
                    note,
                    velocity,
                    ..
                } => {
                    let ch_idx = (channel as usize).min(15);
                    let note_idx = (note as usize).min(127);

                    // Release any previously active harmonized notes for this input key (zero stuck notes!)
                    let prev = self.active[ch_idx][note_idx];
                    for &old_n in &prev.notes[..prev.len] {
                        context.send_event(NoteEvent::NoteOff {
                            timing,
                            voice_id: None,
                            channel,
                            note: old_n,
                            velocity: 0.0,
                        });
                    }

                    let (harm_notes, harm_len) =
                        harmonize_midi_input(note, tonic, scale_kind, mode, spread);
                    self.active[ch_idx][note_idx] = ActiveSlot {
                        notes: harm_notes,
                        len: harm_len,
                    };

                    for (idx, &out_n) in harm_notes[..harm_len].iter().enumerate() {
                        let out_vel = if idx == 0 {
                            velocity
                        } else {
                            (velocity * 0.88).clamp(0.05, 1.0)
                        };
                        context.send_event(NoteEvent::NoteOn {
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
                    let ch_idx = (channel as usize).min(15);
                    let note_idx = (note as usize).min(127);
                    let prev = self.active[ch_idx][note_idx];
                    self.active[ch_idx][note_idx].len = 0;

                    if prev.len == 0 {
                        context.send_event(NoteEvent::NoteOff {
                            timing,
                            voice_id: None,
                            channel,
                            note,
                            velocity,
                        });
                    } else {
                        for &old_n in &prev.notes[..prev.len] {
                            context.send_event(NoteEvent::NoteOff {
                                timing,
                                voice_id: None,
                                channel,
                                note: old_n,
                                velocity,
                            });
                        }
                    }
                }
                other => context.send_event(other),
            }
        }

        ProcessStatus::Normal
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
}
