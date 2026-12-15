// Dual-Transport (<2 KB/s) Symbolic WebRTC Collaborative Jam Mesh
// Supports:
//   (a) Zero-server multi-tab BroadcastChannel + Copy/Paste Serverless WebRTC RTCPeerConnection (RTCDataChannel)
//   (b) Opt-in local signaling relay (ws://127.0.0.1:9125) — strictly passive/standby on page load!
//   (c) Built-in Virtual Bandmate Peers (Sax / Guitar / Piano) for solo 2–4 player Trading-4s!
// Uses MIDI 2.0 Pitch 7.25 (32-bit microtonal pitch) + NTP-style 4-timestamp RTT clock offset.

const DEFAULT_RELAY_URL = "ws://127.0.0.1:9125";

export function midiToHz(midi) {
  return 440 * Math.pow(2, (Number(midi) - 69) / 12);
}

/**
 * Encodes Hz into MIDI 2.0 32-bit Pitch 7.25 fixed-point (7-bit semitone + 25-bit fraction).
 */
export function hzToPitch725(hz) {
  const safeHz = Math.max(8.1758, Math.min(12543.85, Number(hz) || 440));
  const midiFloat = Math.max(0, Math.min(127.999999, 69 + 12 * Math.log2(safeHz / 440)));
  const semi = Math.floor(midiFloat);
  const frac = Math.floor((midiFloat - semi) * 33554432); // 2^25
  return (((semi & 0x7f) << 25) | (frac & 0x1ffffff)) >>> 0;
}

export function pitch725ToHz(pitch725) {
  const u = pitch725 >>> 0;
  const semi = (u >>> 25) & 0x7f;
  const frac = (u & 0x1ffffff) / 33554432;
  return 440 * Math.pow(2, (semi + frac - 69) / 12);
}

/**
 * NTP-style 4-timestamp RTT and clock-offset calculation.
 */
export function estimateClockOffset(t0, t1, t2, t3) {
  const rttMs = Math.max(0, (t3 - t0) - (t2 - t1));
  const offsetMs = ((t1 - t0) + (t2 - t3)) / 2;
  return { rttMs, offsetMs };
}

export const VIRTUAL_BANDMATE_PRESETS = Object.freeze({
  sax: Object.freeze({
    id: "sim-sax",
    name: "Sonny (Sim Sax)",
    bus: 5,
    role: "Tenor Sax",
    baseMidi: 65,
    intervals: [0, 2, 4, 5, 7, 8, 9, 11],
  }),
  guitar: Object.freeze({
    id: "sim-guitar",
    name: "Wes (Sim Guitar)",
    bus: 4,
    role: "Hollowbody Guitar",
    baseMidi: 55,
    intervals: [0, 4, 7, 9, 12, 16],
  }),
  piano: Object.freeze({
    id: "sim-piano",
    name: "Bud (Sim Piano)",
    bus: 1,
    role: "Grand Piano",
    baseMidi: 60,
    intervals: [0, 3, 7, 9, 10, 14],
  }),
});

export class WebRtcJamMesh {
  constructor(options = {}) {
    this.peerId = options.peerId || `you-${Math.random().toString(36).slice(2, 7)}`;
    this.name = options.name || "You (Host)";
    this.bus = Number.isFinite(Number(options.bus)) ? Number(options.bus) : 0;
    this.room = String(options.room || "BARRY-404").toUpperCase();
    this.relayUrl = options.relayUrl || DEFAULT_RELAY_URL;

    this.onPeersChange = options.onPeersChange || (() => {});
    this.onRemoteNote = options.onRemoteNote || (() => {});
    this.onChordSync = options.onChordSync || (() => {});
    this.onStatus = options.onStatus || (() => {});
    this.onBandwidth = options.onBandwidth || (() => {});

    this._peers = new Map(); // peerId -> { peerId, name, bus, kind, rttMs, offsetMs, lastNote, lastSeenMs }
    this._bc = null;
    this._ws = null;
    this._relayState = "standby"; // standby | connecting | connected | offline
    this._pcs = new Map(); // remoteId -> RTCPeerConnection
    this._dcs = new Map(); // remoteId -> RTCDataChannel
    this._manualPc = null;
    this._manualDc = null;
    this._pingTimer = null;
    this._bwTimer = null;
    this._bytesWindow = 0;
    this._disposed = false;

    this._joinBroadcastChannel(this.room);
    this._startTelemetryTimers();
  }

  _startTelemetryTimers() {
    this._pingTimer = setInterval(() => {
      if (this._disposed) return;
      this._sendPacket({ kind: "ClockPing", from: this.peerId, t0: performance.now() });
      // Update simulated peer jitter gently
      let changed = false;
      for (const p of this._peers.values()) {
        if (p.kind === "virtual") {
          p.rttMs = Math.round(12 + (Math.sin(performance.now() * 0.001 + p.bus) + 1) * 4);
          changed = true;
        }
      }
      if (changed) this._emitPeers();
    }, 2200);

    this._bwTimer = setInterval(() => {
      if (this._disposed) return;
      const kbps = this._bytesWindow / 1024;
      this._bytesWindow = 0;
      this.onBandwidth({ kbps, bytesPerSec: Math.round(kbps * 1024) });
    }, 1000);
  }

  _countWireBytes(obj) {
    const str = typeof obj === "string" ? obj : JSON.stringify(obj);
    this._bytesWindow += str.length;
    return str;
  }

  getPeers() {
    const selfSeat = {
      peerId: this.peerId,
      name: this.name,
      bus: this.bus,
      kind: "local",
      rttMs: 0,
      offsetMs: 0,
      lastNote: null,
    };
    return [selfSeat, ...this._peers.values()];
  }

  setLocalProfile({ name, bus } = {}) {
    if (name) this.name = String(name).slice(0, 28);
    if (Number.isFinite(Number(bus))) this.bus = Math.max(0, Math.min(5, Math.trunc(Number(bus))));
    this._sendPacket({ kind: "PeerHello", peerId: this.peerId, name: this.name, bus: this.bus });
    this._emitPeers();
  }

  joinRoom(roomCode) {
    const clean = String(roomCode || "BARRY-404").trim().toUpperCase().slice(0, 28) || "BARRY-404";
    this.room = clean;
    // Remove non-virtual remote peers from old room
    for (const [id, p] of this._peers.entries()) {
      if (p.kind !== "virtual") this._peers.delete(id);
    }
    this._joinBroadcastChannel(clean);
    if (this._ws && this._ws.readyState === 1) {
      this._ws.send(JSON.stringify({ type: "join", room: clean, peerId: this.peerId, name: this.name, bus: this.bus }));
    }
    this._emitPeers();
    this._emitStatus();
  }

  _joinBroadcastChannel(room) {
    if (this._bc) {
      try { this._bc.close(); } catch {}
      this._bc = null;
    }
    if (typeof BroadcastChannel === "undefined") return;
    try {
      this._bc = new BroadcastChannel(`barry-jam-room-${room}`);
      this._bc.onmessage = (ev) => {
        if (!ev || !ev.data || ev.data.from === this.peerId) return;
        this._handleIncomingPacket(ev.data.packet, ev.data.from, "broadcast");
      };
      this._bc.postMessage({
        from: this.peerId,
        packet: { kind: "PeerHello", peerId: this.peerId, name: this.name, bus: this.bus },
      });
    } catch {
      this._bc = null;
    }
  }

  // Opt-in local signaling relay (ws://127.0.0.1:9125) — NEVER auto-connects!
  connectRelay(customUrl) {
    if (this._disposed) return false;
    if (customUrl) this.relayUrl = customUrl;
    if (this._ws && (this._ws.readyState === 0 || this._ws.readyState === 1)) return true;
    if (typeof WebSocket === "undefined") {
      this._relayState = "offline";
      this._emitStatus("WebSocket unavailable");
      return false;
    }

    this._relayState = "connecting";
    this._emitStatus(`Connecting to ${this.relayUrl}…`);
    let ws;
    try {
      ws = new WebSocket(this.relayUrl);
    } catch {
      this._relayState = "offline";
      this._emitStatus("Relay offline — start with: node tools/jam-signaling-relay.mjs");
      return false;
    }

    this._ws = ws;
    let opened = false;

    ws.onopen = () => {
      if (this._ws !== ws) return;
      opened = true;
      this._relayState = "connected";
      this._emitStatus(`Relay live (${this.relayUrl})`);
      ws.send(JSON.stringify({ type: "join", room: this.room, peerId: this.peerId, name: this.name, bus: this.bus }));
    };

    ws.onmessage = (ev) => {
      if (this._ws !== ws) return;
      let msg;
      try { msg = JSON.parse(String(ev.data || "{}")); } catch { return; }

      if (msg.type === "room_state" && Array.isArray(msg.peers)) {
        for (const p of msg.peers) {
          this._upsertPeer(p.peerId, { name: p.name, bus: p.bus, kind: "relay" });
        }
      } else if (msg.type === "peer_joined" && msg.peer) {
        this._upsertPeer(msg.peer.peerId, { name: msg.peer.name, bus: msg.peer.bus, kind: "relay" });
      } else if (msg.type === "peer_left" && msg.peerId) {
        this._peers.delete(msg.peerId);
        this._emitPeers();
      } else if (msg.type === "jam_packet" && msg.packet && msg.from !== this.peerId) {
        this._handleIncomingPacket(msg.packet, msg.from, "relay");
      }
    };

    ws.onerror = () => {};
    ws.onclose = () => {
      if (this._ws !== ws) return;
      this._ws = null;
      if (this._disposed) return;
      this._relayState = opened ? "standby" : "offline";
      this._emitStatus(
        opened
          ? "Relay disconnected (BroadcastChannel + WebRTC active)"
          : "Relay not running — run: node tools/jam-signaling-relay.mjs"
      );
    };
    return true;
  }

  disconnectRelay() {
    const ws = this._ws;
    this._ws = null;
    if (ws) {
      ws.onopen = null; ws.onmessage = null; ws.onerror = null; ws.onclose = null;
      try { if (ws.readyState <= 1) ws.close(1000, "disconnect"); } catch {}
    }
    this._relayState = "standby";
    this._emitStatus("Standby (Multi-Tab BroadcastChannel + Serverless WebRTC Ready)");
  }

  toggleRelay() {
    if (this._relayState === "connected" || this._relayState === "connecting") {
      this.disconnectRelay();
      return false;
    }
    return this.connectRelay();
  }

  // Copy/Paste Serverless WebRTC DataChannel (zero signaling server needed!)
  async createServerlessOffer() {
    if (typeof RTCPeerConnection === "undefined") {
      throw new Error("RTCPeerConnection unavailable in this browser.");
    }
    this._closeManualWebRtc();
    const pc = new RTCPeerConnection({ iceServers: [] });
    this._manualPc = pc;
    const dc = pc.createDataChannel("barry-symbolic-jam", { ordered: false, maxRetransmits: 0 });
    this._bindDataChannel(dc, "webrtc-peer");
    const offer = await pc.createOffer();
    await pc.setLocalDescription(offer);
    await this._waitIceGather(pc, 450);
    return btoa(JSON.stringify({ sdp: pc.localDescription, peer: { peerId: this.peerId, name: this.name, bus: this.bus } }));
  }

  async acceptServerlessOffer(offerToken) {
    if (typeof RTCPeerConnection === "undefined") {
      throw new Error("RTCPeerConnection unavailable in this browser.");
    }
    const decoded = JSON.parse(atob(String(offerToken || "").trim()));
    this._closeManualWebRtc();
    const pc = new RTCPeerConnection({ iceServers: [] });
    this._manualPc = pc;
    const remoteId = (decoded.peer && decoded.peer.peerId) || "webrtc-peer";
    if (decoded.peer) {
      this._upsertPeer(remoteId, { name: decoded.peer.name, bus: decoded.peer.bus, kind: "webrtc" });
    }
    pc.ondatachannel = (ev) => this._bindDataChannel(ev.channel, remoteId);
    await pc.setRemoteDescription(decoded.sdp);
    const answer = await pc.createAnswer();
    await pc.setLocalDescription(answer);
    await this._waitIceGather(pc, 450);
    return btoa(JSON.stringify({ sdp: pc.localDescription, peer: { peerId: this.peerId, name: this.name, bus: this.bus } }));
  }

  async acceptServerlessAnswer(answerToken) {
    if (!this._manualPc) throw new Error("Create an Offer first before pasting an Answer.");
    const decoded = JSON.parse(atob(String(answerToken || "").trim()));
    if (decoded.peer) {
      this._upsertPeer(decoded.peer.peerId, { name: decoded.peer.name, bus: decoded.peer.bus, kind: "webrtc" });
    }
    await this._manualPc.setRemoteDescription(decoded.sdp);
    return true;
  }

  _waitIceGather(pc, timeoutMs = 450) {
    if (pc.iceGatheringState === "complete") return Promise.resolve();
    return new Promise((resolve) => {
      const t = setTimeout(resolve, timeoutMs);
      pc.onicegatheringstatechange = () => {
        if (pc.iceGatheringState === "complete") {
          clearTimeout(t);
          resolve();
        }
      };
    });
  }

  _bindDataChannel(dc, remoteId) {
    this._manualDc = dc;
    this._dcs.set(remoteId, dc);
    dc.onopen = () => {
      this._emitStatus("WebRTC RTCDataChannel open (P2P UDP symbolic mesh)");
      this._sendPacket({ kind: "PeerHello", peerId: this.peerId, name: this.name, bus: this.bus });
    };
    dc.onmessage = (ev) => {
      try {
        const msg = JSON.parse(String(ev.data || "{}"));
        this._handleIncomingPacket(msg.packet || msg, msg.from || remoteId, "webrtc");
      } catch {}
    };
    dc.onclose = () => {
      this._dcs.delete(remoteId);
    };
  }

  _closeManualWebRtc() {
    if (this._manualDc) { try { this._manualDc.close(); } catch {} this._manualDc = null; }
    if (this._manualPc) { try { this._manualPc.close(); } catch {} this._manualPc = null; }
  }

  // Built-in Virtual Bandmate Peers for solo Trading-4s testing!
  addVirtualPeer(presetKey = "sax") {
    const preset = VIRTUAL_BANDMATE_PRESETS[presetKey] || VIRTUAL_BANDMATE_PRESETS.sax;
    if (this._peers.size >= 3) return null;
    const id = this._peers.has(preset.id) ? `${preset.id}-${this._peers.size + 1}` : preset.id;
    const peer = this._upsertPeer(id, {
      name: preset.name,
      bus: preset.bus,
      kind: "virtual",
      rttMs: 14,
      offsetMs: 0,
      presetKey,
    });
    return peer;
  }

  removeVirtualPeer(peerId) {
    if (this._peers.delete(peerId)) {
      this._emitPeers();
      return true;
    }
    return false;
  }

  /**
   * Generates an authentic rhythmic phrase from a virtual peer during its active bar!
   */
  triggerVirtualPeerBar(peerId, chordRootPc, bpm, barIndex) {
    const peer = this._peers.get(peerId);
    if (!peer || peer.kind !== "virtual") return [];
    const preset = VIRTUAL_BANDMATE_PRESETS[peer.presetKey] || VIRTUAL_BANDMATE_PRESETS.sax;
    const msPerBeat = 60000 / Math.max(60, bpm || 132);
    const notes = [];

    if (peer.bus === 4) {
      // Hollowbody Guitar: Alan Kingstone syncopated 2-hit Drop-2 comping + melody note
      const base = 52 + (chordRootPc % 12);
      const hits = [
        { onset: 0.0, dur: 1.2, midis: [base, base + 7, base + 9, base + 16] },
        { onset: 2.5, dur: 1.1, midis: [base + 2, base + 5, base + 11, base + 14] },
      ];
      for (const h of hits) {
        for (const m of h.midis) {
          notes.push({
            peerId,
            peerName: peer.name,
            bus: peer.bus,
            midi: m,
            hz: midiToHz(m),
            pitch725: hzToPitch725(midiToHz(m)),
            velocity: 84,
            onsetBeats: h.onset,
            durationBeats: h.dur,
            delayMs: Math.round(h.onset * msPerBeat),
            durationMs: Math.round(h.dur * msPerBeat),
          });
        }
      }
    } else {
      // Tenor Sax / Grand Piano: 5-note Barry Harris 6th-Dim bebop line
      const scale = [0, 2, 4, 5, 7, 8, 9, 11];
      const stepPattern = [0, 2, 4, 6, 5, 4];
      const onsets = [0.0, 0.62, 1.0, 1.62, 2.0, 3.0];
      stepPattern.forEach((deg, idx) => {
        const semi = scale[(deg + barIndex) % scale.length];
        const m = preset.baseMidi + ((chordRootPc + semi) % 12);
        const hz = midiToHz(m);
        notes.push({
          peerId,
          peerName: peer.name,
          bus: peer.bus,
          midi: m,
          hz,
          pitch725: hzToPitch725(hz),
          velocity: idx % 2 === 0 ? 96 : 82,
          onsetBeats: onsets[idx],
          durationBeats: idx === stepPattern.length - 1 ? 0.85 : 0.45,
          delayMs: Math.round(onsets[idx] * msPerBeat),
          durationMs: Math.round((idx === stepPattern.length - 1 ? 0.85 : 0.45) * msPerBeat),
        });
      });
    }

    // Count symbolic wire footprint (<64 bytes per note packet!)
    this._bytesWindow += notes.length * 48;
    return notes;
  }

  sendNoteOn(midi, velocity = 96, bus = this.bus, beat = 0) {
    const hz = midiToHz(midi);
    const pkt = {
      kind: "NoteUmp",
      on: true,
      from: this.peerId,
      name: this.name,
      bus,
      midi: midi | 0,
      pitch725: hzToPitch725(hz),
      velocity: velocity | 0,
      beat: Number(beat) || 0,
      tsMs: Date.now(),
    };
    this._sendPacket(pkt);
    return pkt;
  }

  sendNoteOff(midi, bus = this.bus) {
    const pkt = {
      kind: "NoteUmp",
      on: false,
      from: this.peerId,
      bus,
      midi: midi | 0,
      tsMs: Date.now(),
    };
    this._sendPacket(pkt);
    return pkt;
  }

  sendChordSync(chord, barIndex, bpm) {
    this._sendPacket({ kind: "ChordSync", from: this.peerId, chord, barIndex, bpm, tsMs: Date.now() });
  }

  _sendPacket(packet) {
    const envelope = { from: this.peerId, packet };
    const serialized = this._countWireBytes(envelope);

    if (this._bc) {
      try { this._bc.postMessage(envelope); } catch {}
    }
    if (this._ws && this._ws.readyState === 1) {
      try {
        this._ws.send(JSON.stringify({ type: "jam_packet", room: this.room, from: this.peerId, packet }));
      } catch {}
    }
    for (const dc of this._dcs.values()) {
      if (dc.readyState === "open") {
        try { dc.send(serialized); } catch {}
      }
    }
  }

  _upsertPeer(peerId, fields = {}) {
    if (!peerId || peerId === this.peerId) return null;
    const prev = this._peers.get(peerId) || {
      peerId,
      name: "Remote Peer",
      bus: 4,
      kind: "remote",
      rttMs: 12,
      offsetMs: 0,
      lastNote: null,
      lastSeenMs: Date.now(),
    };
    const next = { ...prev, ...fields, lastSeenMs: Date.now() };
    this._peers.set(peerId, next);
    this._emitPeers();
    return next;
  }

  _handleIncomingPacket(packet, fromId, transport) {
    if (!packet || typeof packet !== "object") return;
    const srcId = packet.from || packet.peerId || fromId;
    if (!srcId || srcId === this.peerId) return;

    if (packet.kind === "PeerHello") {
      const existed = this._peers.has(srcId);
      this._upsertPeer(srcId, { name: packet.name || "Peer", bus: packet.bus ?? 4, kind: transport });
      if (!existed) {
        this._sendPacket({ kind: "PeerHello", peerId: this.peerId, name: this.name, bus: this.bus });
      }
    } else if (packet.kind === "ClockPing") {
      const t1 = performance.now();
      this._sendPacket({ kind: "ClockPong", to: srcId, from: this.peerId, t0: packet.t0, t1, t2: performance.now() });
    } else if (packet.kind === "ClockPong" && packet.to === this.peerId) {
      const { rttMs, offsetMs } = estimateClockOffset(packet.t0, packet.t1, packet.t2, performance.now());
      this._upsertPeer(srcId, { rttMs: Math.round(rttMs), offsetMs: Number(offsetMs.toFixed(1)) });
    } else if (packet.kind === "NoteUmp") {
      const hz = packet.pitch725 ? pitch725ToHz(packet.pitch725) : midiToHz(packet.midi ?? 60);
      this._upsertPeer(srcId, {
        name: packet.name || (this._peers.get(srcId)?.name ?? "Remote Peer"),
        bus: packet.bus ?? 4,
        lastNote: packet.on ? packet.midi : null,
      });
      this.onRemoteNote({
        peerId: srcId,
        peerName: packet.name || (this._peers.get(srcId)?.name ?? "Remote Peer"),
        on: Boolean(packet.on),
        bus: packet.bus ?? 4,
        midi: packet.midi ?? 60,
        hz,
        velocity: packet.velocity ?? 92,
        beat: packet.beat ?? 0,
      });
    } else if (packet.kind === "ChordSync") {
      this.onChordSync(packet);
    }
  }

  _emitPeers() {
    try { this.onPeersChange(this.getPeers()); } catch {}
  }

  _emitStatus(detail = "") {
    try {
      this.onStatus({
        relayState: this._relayState,
        room: this.room,
        peerCount: this._peers.size + 1,
        detail: detail || (this._relayState === "connected" ? `Relay live (${this.relayUrl})` : "Multi-Tab + WebRTC Ready"),
      });
    } catch {}
  }

  dispose() {
    this._disposed = true;
    if (this._pingTimer) { clearInterval(this._pingTimer); this._pingTimer = null; }
    if (this._bwTimer) { clearInterval(this._bwTimer); this._bwTimer = null; }
    if (this._bc) { try { this._bc.close(); } catch {} this._bc = null; }
    this.disconnectRelay();
    this._closeManualWebRtc();
    for (const dc of this._dcs.values()) { try { dc.close(); } catch {} }
    for (const pc of this._pcs.values()) { try { pc.close(); } catch {} }
    this._dcs.clear();
    this._pcs.clear();
    this._peers.clear();
  }
}

export function createWebRtcJamMesh(options) {
  return new WebRtcJamMesh(options);
}
