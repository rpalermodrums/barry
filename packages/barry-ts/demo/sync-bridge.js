// Optional Local Ableton Link + OSC WebSocket Sync Bridge Client
// Strictly passive on page load: NEVER opens a WebSocket or fails network requests
// until the user explicitly calls connect() / toggle().

const DEFAULT_URL = "ws://127.0.0.1:9123";

export class SyncBridgeClient {
  constructor(options = {}) {
    this.url = options.url || DEFAULT_URL;
    this.onStatus = options.onStatus || (() => {});
    this.onBeat = options.onBeat || (() => {});
    this.onTempo = options.onTempo || (() => {});
    this.onChord = options.onChord || (() => {});
    this.onTension = options.onTension || (() => {});
    this.onMessage = options.onMessage || (() => {});

    this._ws = null;
    this._state = "standby"; // standby | connecting | connected | offline
    this._lastInfo = "Standby (optional local Link/OSC bridge)";
    this._lastBeat = null;
    this._lastBpm = null;
    this._disposed = false;
  }

  getState() {
    return {
      state: this._state,
      connected: this._state === "connected",
      url: this.url,
      info: this._lastInfo,
      bpm: this._lastBpm,
      beat: this._lastBeat,
    };
  }

  isConnected() {
    return this._state === "connected" && this._ws !== null && this._ws.readyState === 1;
  }

  _setStatus(state, info) {
    this._state = state;
    this._lastInfo = info;
    try {
      this.onStatus(this.getState());
    } catch {
      // keep listener errors isolated
    }
  }

  connect(customUrl) {
    if (this._disposed) return false;
    if (customUrl) this.url = customUrl;
    if (this._ws && (this._ws.readyState === 0 || this._ws.readyState === 1)) {
      return true;
    }

    if (typeof WebSocket === "undefined") {
      this._setStatus("offline", "WebSocket unsupported in this environment");
      return false;
    }

    this._setStatus("connecting", `Connecting to ${this.url}…`);
    let ws;
    try {
      ws = new WebSocket(this.url);
    } catch {
      this._setStatus("offline", "Bridge offline — run: node tools/link-osc-bridge.mjs");
      return false;
    }

    this._ws = ws;
    let opened = false;

    ws.onopen = () => {
      if (this._ws !== ws) return;
      opened = true;
      this._setStatus("connected", `Link/OSC Bridge live (${this.url})`);
      this._sendRaw({ type: "hello", client: "barry-browser-studio", ts: Date.now() });
    };

    ws.onmessage = (ev) => {
      if (this._ws !== ws) return;
      let msg;
      try {
        msg = JSON.parse(String(ev.data || "{}"));
      } catch {
        return;
      }
      this.onMessage(msg);
      if (msg.type === "beat") {
        this._lastBeat = msg;
        if (Number.isFinite(msg.bpm)) this._lastBpm = msg.bpm;
        this.onBeat(msg);
      } else if (msg.type === "tempo" && Number.isFinite(msg.bpm)) {
        this._lastBpm = msg.bpm;
        this.onTempo(msg);
      } else if (msg.type === "chord") {
        this.onChord(msg);
      } else if (msg.type === "tension") {
        this.onTension(msg);
      }
    };

    ws.onerror = () => {
      // Handled cleanly in onclose without re-throwing console errors
    };

    ws.onclose = () => {
      if (this._ws !== ws) return;
      this._ws = null;
      if (this._disposed) return;
      if (opened) {
        this._setStatus("standby", "Link/OSC bridge disconnected");
      } else {
        this._setStatus(
          "offline",
          "Bridge not running — start with: node tools/link-osc-bridge.mjs"
        );
      }
    };

    return true;
  }

  disconnect() {
    const ws = this._ws;
    this._ws = null;
    if (ws) {
      ws.onopen = null;
      ws.onmessage = null;
      ws.onerror = null;
      ws.onclose = null;
      try {
        if (ws.readyState === 0 || ws.readyState === 1) ws.close(1000, "client disconnect");
      } catch {
        // ignore close errors
      }
    }
    if (!this._disposed) {
      this._setStatus("standby", "Standby (optional local Link/OSC bridge)");
    }
  }

  toggle() {
    if (this._state === "connected" || this._state === "connecting") {
      this.disconnect();
      return false;
    }
    return this.connect();
  }

  _sendRaw(payload) {
    if (!this.isConnected()) return false;
    try {
      this._ws.send(JSON.stringify(payload));
      return true;
    } catch {
      return false;
    }
  }

  sendTempo(bpm) {
    if (!Number.isFinite(bpm) || bpm <= 0) return false;
    this._lastBpm = bpm;
    return this._sendRaw({ type: "tempo", bpm: Number(bpm) });
  }

  sendBeat(beat, phase = 0, bar = 0, beatInBar = 0, bpm = this._lastBpm || 120) {
    return this._sendRaw({
      type: "beat",
      beat: Number(beat) || 0,
      phase: Number(phase) || 0,
      bar: Math.trunc(bar) || 0,
      beatInBar: Math.trunc(beatInBar) || 0,
      bpm: Number(bpm) || 120,
    });
  }

  sendChord(chord, scale = "") {
    return this._sendRaw({
      type: "chord",
      chord: String(chord || ""),
      scale: String(scale || ""),
    });
  }

  sendTension(value) {
    if (!Number.isFinite(value)) return false;
    return this._sendRaw({ type: "tension", value: Number(value) });
  }

  sendTransport(playing, bpm = null) {
    const msg = { type: "transport", playing: Boolean(playing) };
    if (Number.isFinite(bpm) && bpm > 0) msg.bpm = Number(bpm);
    return this._sendRaw(msg);
  }

  dispose() {
    this._disposed = true;
    this.disconnect();
  }
}

export function createSyncBridge(options) {
  return new SyncBridgeClient(options);
}

export default SyncBridgeClient;
