//! Collaborative Multi-Peer Symbolic Jam Room Director (Wave 5C.2).
//!
//! Coordinates deterministic shared-seed backing tracks (`amadeus-worklet` v2 buses `0..=4`),
//! round-robin Trading-4s / Trading-8s turn spotlights across live WebRTC peers and virtual
//! Barry AI bandmates (`bus 5`), synchronized Tonnetz + Chew Spiral Array + Barry `Q4` HUD
//! metadata, and multi-track session export structures.

use serde::{Deserialize, Serialize};

use crate::error::BarryError;
use crate::geometry::dual_geometry_frame;
use crate::jam::{generate_jam_bar_slice, BarSliceEvent, CompingStyle, JamRequest, SoloMode};
use crate::piano_masters::{BassFeelMode, PianoMasterStyle};
use crate::standards::lookup_standard;

/// Connected live human or AI bandmate seated in a collaborative Jam Room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JamRoomPeer {
    /// Stable peer identifier (e.g. `"local"`, `"peer-sax-1"`, `"barry-ai"`).
    #[serde(default = "default_peer_id")]
    pub id: String,
    /// Musician display name shown on the 4-seat bandstand roster.
    #[serde(default = "default_peer_name")]
    pub name: String,
    /// Target `amadeus-worklet` v2 instrument bus (`0..=5`).
    #[serde(default = "default_peer_bus")]
    pub bus: u8,
    /// `true` if this seat is played by Barry's deterministic AI soloist.
    #[serde(default)]
    pub is_ai: bool,
}

fn default_peer_id() -> String {
    "peer-1".to_string()
}

fn default_peer_name() -> String {
    "Guest Soloist".to_string()
}

fn default_peer_bus() -> u8 {
    0
}

/// Recorded symbolic note from any peer in the room, ready for multi-part MusicXML 4.0 export.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecordedRoomNote {
    /// Peer ID that played this note.
    #[serde(default = "default_peer_id", alias = "peerId")]
    pub peer_id: String,
    /// Display name used as the MusicXML part name.
    #[serde(default = "default_peer_name", alias = "peerName")]
    pub peer_name: String,
    /// Instrument bus (`0..=5`).
    #[serde(default)]
    pub bus: u8,
    /// MIDI note number (`0..=127`).
    pub midi: u8,
    /// Onset in quarter-note beats from the start of the session.
    #[serde(alias = "onsetBeats")]
    pub onset_beats: f64,
    /// Duration in quarter-note beats.
    #[serde(default = "default_dur", alias = "durationBeats")]
    pub duration_beats: f64,
    /// MIDI velocity (`1..=127`).
    #[serde(default = "default_vel")]
    pub velocity: u8,
}

fn default_dur() -> f64 {
    0.5
}

fn default_vel() -> u8 {
    88
}

/// Per-bar collaborative Jam Room frame returned by `jamRoomBarFrame` matching `#118` verbatim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JamRoomBarFrame {
    /// Zero-based bar index within the current chorus.
    pub bar_index: u32,
    /// Total bar count of the active chart or standard.
    pub total_bars: u32,
    /// Active chord symbol for this bar.
    pub chord_symbol: String,
    /// Peer ID holding the current Trading-4s / Trading-8s solo spotlight.
    pub active_peer_id: String,
    /// Display name of the spotlighted soloist.
    pub active_peer_name: String,
    /// `true` when Barry's AI horn/soloist holds the active solo spotlight in this bar.
    pub is_barry_turn: bool,
    /// Shared-seed rhythm section events (Rhodes/Piano/Upright Bass/Drums/Guitar on buses `0..=4`).
    pub backing_events: Vec<BarSliceEvent>,
    /// Barry AI soloist / 5-Horn Supersax events (bus `5`) — populated during Barry's turn.
    pub barry_solo_events: Vec<BarSliceEvent>,
    /// Active Barry Diminished Parent (`"D0"`, `"D1"`, or `"D2"`).
    pub q4_parent_dim: String,
    /// Underlying Neo-Riemannian Tonnetz triad label (e.g. `"Cm"`, `"Bb"`).
    pub tonnetz_triad: String,
    /// Chew 3D Spiral Array tensile strain for the active bar chord.
    pub spiral_strain: f64,
}

/// Compute a deterministic, shared-seed collaborative Jam Room bar frame for any `bar_index`.
///
/// Every peer in the room running the same `(room_seed, chart_text, bar_index, tempo_bpm, trade_bars, peers)`
/// computes bit-identical backing events, Trading-4s spotlight rotation, and Tonnetz/`Q4` metadata
/// while exchanging `<2 KB/s` symbolic note packets over WebRTC / BroadcastChannel!
pub fn jam_room_bar_frame(
    room_seed: u32,
    chart_text: &str,
    bar_index: u32,
    tempo_bpm: f64,
    trade_bars: u32,
    peers: &[JamRoomPeer],
) -> Result<JamRoomBarFrame, BarryError> {
    let trimmed = chart_text.trim();
    let norm = trimmed.to_ascii_lowercase().replace([' ', '_'], "-");
    let (song_slug, custom_chart, key_hint) = if let Some(std_chart) = lookup_standard(&norm) {
        (std_chart.slug, None, std_chart.key_name)
    } else if trimmed.is_empty() {
        (
            "autumn-leaves".to_string(),
            None,
            "G minor".to_string(),
        )
    } else {
        (
            "autumn-leaves".to_string(),
            Some(trimmed.to_string()),
            "C major".to_string(),
        )
    };

    // Build deterministic turn roster (appending Barry AI seat if not explicitly listed)
    let mut roster: Vec<JamRoomPeer> = peers.to_vec();
    if roster.is_empty() {
        roster.push(JamRoomPeer {
            id: "local".into(),
            name: "You (Local Seat)".into(),
            bus: 0,
            is_ai: false,
        });
    }
    if !roster.iter().any(|p| p.is_ai) {
        roster.push(JamRoomPeer {
            id: "barry-ai".into(),
            name: "Barry AI Bandmate".into(),
            bus: 5,
            is_ai: true,
        });
    }

    let trade_span = trade_bars.clamp(1, 32);
    let turn_idx = ((bar_index / trade_span) as usize) % roster.len();
    let active_peer = &roster[turn_idx];
    let is_barry_turn = active_peer.is_ai;

    let eff_bpm = if tempo_bpm.is_finite() {
        tempo_bpm.clamp(55.0, 300.0)
    } else {
        144.0
    };

    let req = JamRequest {
        song_slug,
        comp_style: CompingStyle::SwingSyncopated,
        solo_mode: if is_barry_turn {
            SoloMode::BebopSolo
        } else {
            SoloMode::CompOnly
        },
        seed: u64::from(room_seed),
        bpm_override: Some(eff_bpm),
        custom_chart,
        piano_master_style: Some(PianoMasterStyle::BillEvansConversational),
        bass_feel: BassFeelMode::FourWalk,
        solo_enabled: is_barry_turn,
        ..JamRequest::default()
    };

    let slice = generate_jam_bar_slice(&req, bar_index, None)?;
    let mut backing_events = Vec::with_capacity(slice.events.len());
    let mut barry_solo_events = Vec::new();
    for ev in slice.events {
        if ev.bus == 5 {
            if is_barry_turn {
                barry_solo_events.push(ev);
            }
        } else {
            backing_events.push(ev);
        }
    }

    // Compute synchronized Dual-Geometry mini HUD metadata for the bar's chord
    let (q4_parent_dim, tonnetz_triad, spiral_strain) =
        match dual_geometry_frame(&slice.chord_symbol, &key_hint, None) {
            Ok(frame) => (
                frame.q4.parent_dim,
                frame.tonnetz.triad_symbol,
                frame.spiral.tensile_strain,
            ),
            Err(_) => ("D0".to_string(), slice.chord_symbol.clone(), 0.5),
        };

    Ok(JamRoomBarFrame {
        bar_index: slice.bar_index,
        total_bars: slice.total_bars,
        chord_symbol: slice.chord_symbol,
        active_peer_id: active_peer.id.clone(),
        active_peer_name: active_peer.name.clone(),
        is_barry_turn,
        backing_events,
        barry_solo_events,
        q4_parent_dim,
        tonnetz_triad,
        spiral_strain,
    })
}
