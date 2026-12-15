//! Lock-free 60 FPS Native DAW Plugin `Editor` for `barry-plug` (Wave 4D).
//!
//! Uses ONLY `std::sync::atomic` + `nih_plug::editor::Editor` + `barry-core::plug_gui`
//! (zero external uncached GUI crates, zero audio-thread heap allocations).

use std::any::Any;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

pub use barry_core::plug_gui::{
    barry_plug_gui_snapshot, render_barry_plug_gui_rgba, render_barry_plug_gui_svg,
    BarryGuiSnapshot,
};
use nih_plug::prelude::*;

use crate::BarryPlugParams;

/// Default logical pixel dimensions of the `barry-plug` native DAW window.
pub const BARRY_GUI_WIDTH: u32 = 680;
/// Default logical pixel height of the `barry-plug` native DAW window.
pub const BARRY_GUI_HEIGHT: u32 = 340;

/// Lock-free atomic bridge between the real-time MIDI audio thread and the 60 FPS GUI thread.
///
/// Every update uses `Relaxed` atomic stores with zero allocations and zero locks.
#[derive(Debug, Default)]
pub struct BarryGuiState {
    incoming_lo: AtomicU64,
    incoming_hi: AtomicU64,
    output_lo: AtomicU64,
    output_hi: AtomicU64,
    root_pc: AtomicU8,
    scale_idx: AtomicU8,
    mode_idx: AtomicU8,
    dirty_epoch: AtomicU64,
    scale_factor_bits: AtomicU32,
}

impl BarryGuiState {
    /// Create a freshly initialized lock-free GUI state (`1.0×` DPI scale).
    pub fn new() -> Self {
        Self {
            scale_factor_bits: AtomicU32::new(1.0_f32.to_bits()),
            ..Default::default()
        }
    }

    /// Record parameter state from the audio thread (zero allocations).
    pub fn set_params(&self, root_pc: u8, scale_idx: u8, mode_idx: u8) {
        self.root_pc.store(root_pc % 12, Ordering::Relaxed);
        self.scale_idx.store(scale_idx % 6, Ordering::Relaxed);
        self.mode_idx.store(mode_idx % 5, Ordering::Relaxed);
        self.dirty_epoch.fetch_add(1, Ordering::Relaxed);
    }

    /// Set or clear an incoming MIDI note bit (`0..128`) on the audio thread.
    pub fn set_incoming_note(&self, midi: u8, pressed: bool) {
        let idx = midi.min(127);
        let (target, bit) = if idx < 64 {
            (&self.incoming_lo, 1u64 << idx)
        } else {
            (&self.incoming_hi, 1u64 << (idx - 64))
        };
        if pressed {
            target.fetch_or(bit, Ordering::Relaxed);
        } else {
            target.fetch_and(!bit, Ordering::Relaxed);
        }
        self.dirty_epoch.fetch_add(1, Ordering::Relaxed);
    }

    /// Set or clear a harmonized output MIDI note bit (`0..128`) on the audio thread.
    pub fn set_output_note(&self, midi: u8, active: bool) {
        let idx = midi.min(127);
        let (target, bit) = if idx < 64 {
            (&self.output_lo, 1u64 << idx)
        } else {
            (&self.output_hi, 1u64 << (idx - 64))
        };
        if active {
            target.fetch_or(bit, Ordering::Relaxed);
        } else {
            target.fetch_and(!bit, Ordering::Relaxed);
        }
        self.dirty_epoch.fetch_add(1, Ordering::Relaxed);
    }

    /// Clear all active note bitmasks (e.g. on `reset()` or CC123 All Notes Off).
    pub fn clear_all_notes(&self) {
        self.incoming_lo.store(0, Ordering::Relaxed);
        self.incoming_hi.store(0, Ordering::Relaxed);
        self.output_lo.store(0, Ordering::Relaxed);
        self.output_hi.store(0, Ordering::Relaxed);
        self.dirty_epoch.fetch_add(1, Ordering::Relaxed);
    }

    /// Bump the redraw epoch when a host parameter changes.
    pub fn mark_dirty(&self) {
        self.dirty_epoch.fetch_add(1, Ordering::Relaxed);
    }

    /// Current redraw epoch counter.
    pub fn dirty_epoch(&self) -> u64 {
        self.dirty_epoch.load(Ordering::Relaxed)
    }

    /// Update HiDPI scaling factor (`> 0.0`).
    pub fn set_scale_factor(&self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.scale_factor_bits
                .store(factor.clamp(0.5, 4.0).to_bits(), Ordering::Relaxed);
        }
    }

    /// Read current HiDPI scaling factor.
    pub fn scale_factor(&self) -> f32 {
        f32::from_bits(self.scale_factor_bits.load(Ordering::Relaxed))
    }

    /// Capture an immutable [`BarryGuiSnapshot`] on the GUI thread without blocking audio.
    pub fn snapshot(&self) -> BarryGuiSnapshot {
        let in_lo = self.incoming_lo.load(Ordering::Relaxed);
        let in_hi = self.incoming_hi.load(Ordering::Relaxed);
        let out_lo = self.output_lo.load(Ordering::Relaxed);
        let out_hi = self.output_hi.load(Ordering::Relaxed);

        let mut incoming = Vec::new();
        let mut output = Vec::new();
        for note in 0..128u8 {
            let (in_w, out_w, shift) = if note < 64 {
                (in_lo, out_lo, note)
            } else {
                (in_hi, out_hi, note - 64)
            };
            if ((in_w >> shift) & 1) != 0 {
                incoming.push(note);
            }
            if ((out_w >> shift) & 1) != 0 {
                output.push(note);
            }
        }

        let explicit_out = if output.is_empty() {
            None
        } else {
            Some(output.as_slice())
        };
        barry_plug_gui_snapshot(
            self.root_pc.load(Ordering::Relaxed),
            self.scale_idx.load(Ordering::Relaxed),
            self.mode_idx.load(Ordering::Relaxed),
            &incoming,
            explicit_out,
        )
    }
}

/// Drop handle returned by [`BarryPlugEditor::spawn`] cleanly signaling shutdown when closed.
pub struct BarryEditorHandle {
    open: Arc<AtomicBool>,
    framebuffer: Vec<u32>,
}

impl BarryEditorHandle {
    /// Latest software-rendered RGBA framebuffer captured on editor open.
    pub fn framebuffer(&self) -> &[u32] {
        &self.framebuffer
    }
}

impl Drop for BarryEditorHandle {
    fn drop(&mut self) {
        self.open.store(false, Ordering::Relaxed);
    }
}

/// Native `nih_plug::editor::Editor` implementation for `barry-plug` (60 FPS lock-free snapshot).
pub struct BarryPlugEditor {
    gui_state: Arc<BarryGuiState>,
    params: Arc<BarryPlugParams>,
    open: Arc<AtomicBool>,
}

impl BarryPlugEditor {
    /// Construct a new editor bound to the plugin's lock-free [`BarryGuiState`] and parameters.
    pub fn new(gui_state: Arc<BarryGuiState>, params: Arc<BarryPlugParams>) -> Self {
        Self {
            gui_state,
            params,
            open: Arc::new(AtomicBool::new(false)),
        }
    }

    fn sync_params_to_gui(&self) {
        let root_pc = self.params.tonic.value() as u8;
        let scale_idx = self.params.scale_kind.value() as u8;
        let mode_idx = self.params.mode.value() as u8;
        self.gui_state.set_params(root_pc, scale_idx, mode_idx);
    }

    /// Render the current GUI state as a software RGBA framebuffer (`w × h`).
    pub fn render_rgba(&self, width: usize, height: usize) -> Vec<u32> {
        self.sync_params_to_gui();
        let snap = self.gui_state.snapshot();
        render_barry_plug_gui_rgba(&snap, width, height)
    }

    /// Render the current GUI state as crisp vector SVG.
    pub fn render_svg(&self) -> String {
        self.sync_params_to_gui();
        let snap = self.gui_state.snapshot();
        render_barry_plug_gui_svg(&snap)
    }
}

impl Editor for BarryPlugEditor {
    fn spawn(
        &self,
        _parent: ParentWindowHandle,
        _context: Arc<dyn GuiContext>,
    ) -> Box<dyn Any + Send> {
        self.open.store(true, Ordering::Relaxed);
        let fb = self.render_rgba(BARRY_GUI_WIDTH as usize, BARRY_GUI_HEIGHT as usize);
        Box::new(BarryEditorHandle {
            open: self.open.clone(),
            framebuffer: fb,
        })
    }

    fn size(&self) -> (u32, u32) {
        (BARRY_GUI_WIDTH, BARRY_GUI_HEIGHT)
    }

    fn set_scale_factor(&self, factor: f32) -> bool {
        self.gui_state.set_scale_factor(factor);
        true
    }

    fn param_value_changed(&self, _id: &str, _normalized_value: f32) {
        self.sync_params_to_gui();
    }

    fn param_modulation_changed(&self, _id: &str, _modulation_offset: f32) {
        self.gui_state.mark_dirty();
    }

    fn param_values_changed(&self) {
        self.sync_params_to_gui();
    }
}
