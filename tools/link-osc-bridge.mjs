#!/usr/bin/env node
// Local Ableton Link-Style Tempo/Phase + OSC 1.0 UDP <-> WebSocket Bridge
// Zero external dependencies (Node.js built-ins only: http, dgram, crypto).
//
// Usage:
//   node tools/link-osc-bridge.mjs [--ws-port 9123] [--osc-in-port 9000] [--osc-out-port 9001] [--osc-host 127.0.0.1] [--bpm 132]
//
// OSC 1.0 Addresses:
//   /barry/beat        (f: beat, f: phase, i: bar, i: beatInBar)
//   /barry/chord       (s: chordSymbol, s: scaleName)
//   /barry/tempo       (f: bpm)
//   /amadeus/tension   (f: tensionValue)

import crypto from "node:crypto";
import dgram from "node:dgram";
import http from "node:http";
import { pathToFileURL } from "node:url";

const WS_MAGIC_GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

// ---------------------------------------------------------------------------
// OSC 1.0 Binary Codec (4-byte null-padded strings, int32, float32)
// ---------------------------------------------------------------------------
function padOscString(str) {
  const raw = Buffer.from(String(str), "utf8");
  const nullTermLen = raw.length + 1;
  const paddedLen = Math.ceil(nullTermLen / 4) * 4;
  const out = Buffer.alloc(paddedLen, 0);
  raw.copy(out, 0);
  return out;
}

function readOscString(buf, offset) {
  let end = offset;
  while (end < buf.length && buf[end] !== 0) end++;
  const value = buf.subarray(offset, end).toString("utf8");
  const next = Math.ceil((end + 1) / 4) * 4;
  return { value, next };
}

export function encodeOscMessage(address, args = []) {
  const addrBuf = padOscString(address.startsWith("/") ? address : `/${address}`);
  let tags = ",";
  const argBuffers = [];

  for (const arg of args) {
    if (arg && typeof arg === "object" && "type" in arg && "value" in arg) {
      if (arg.type === "i") {
        tags += "i";
        const b = Buffer.alloc(4);
        b.writeInt32BE(Math.trunc(Number(arg.value) || 0), 0);
        argBuffers.push(b);
      } else if (arg.type === "f") {
        tags += "f";
        const b = Buffer.alloc(4);
        b.writeFloatBE(Number(arg.value) || 0, 0);
        argBuffers.push(b);
      } else {
        tags += "s";
        argBuffers.push(padOscString(String(arg.value ?? "")));
      }
    } else if (typeof arg === "number") {
      if (Number.isInteger(arg) && Math.abs(arg) <= 0x7fffffff) {
        tags += "i";
        const b = Buffer.alloc(4);
        b.writeInt32BE(arg, 0);
        argBuffers.push(b);
      } else {
        tags += "f";
        const b = Buffer.alloc(4);
        b.writeFloatBE(arg, 0);
        argBuffers.push(b);
      }
    } else {
      tags += "s";
      argBuffers.push(padOscString(String(arg ?? "")));
    }
  }

  return Buffer.concat([addrBuf, padOscString(tags), ...argBuffers]);
}

export function decodeOscMessage(buf) {
  if (!Buffer.isBuffer(buf) || buf.length < 4 || buf[0] !== 0x2f) {
    return null;
  }
  const addrRes = readOscString(buf, 0);
  if (addrRes.next >= buf.length) {
    return { address: addrRes.value, args: [] };
  }
  const tagRes = readOscString(buf, addrRes.next);
  const tagStr = tagRes.value.startsWith(",") ? tagRes.value.slice(1) : "";
  let pos = tagRes.next;
  const args = [];

  for (const tag of tagStr) {
    if (tag === "i") {
      if (pos + 4 > buf.length) break;
      args.push(buf.readInt32BE(pos));
      pos += 4;
    } else if (tag === "f") {
      if (pos + 4 > buf.length) break;
      args.push(buf.readFloatBE(pos));
      pos += 4;
    } else if (tag === "s") {
      if (pos >= buf.length) break;
      const s = readOscString(buf, pos);
      args.push(s.value);
      pos = s.next;
    } else if (tag === "T") {
      args.push(true);
    } else if (tag === "F") {
      args.push(false);
    }
  }
  return { address: addrRes.value, args };
}

// ---------------------------------------------------------------------------
// Minimal RFC 6455 WebSocket Frame Helpers
// ---------------------------------------------------------------------------
function encodeWsFrame(payloadBuf, opcode = 0x1) {
  const len = payloadBuf.length;
  let header;
  if (len < 126) {
    header = Buffer.alloc(2);
    header[0] = 0x80 | opcode;
    header[1] = len;
  } else if (len < 65536) {
    header = Buffer.alloc(4);
    header[0] = 0x80 | opcode;
    header[1] = 126;
    header.writeUInt16BE(len, 2);
  } else {
    header = Buffer.alloc(10);
    header[0] = 0x80 | opcode;
    header[1] = 127;
    header.writeBigUInt64BE(BigInt(len), 2);
  }
  return Buffer.concat([header, payloadBuf]);
}

function sendWsText(socket, obj) {
  if (!socket || socket.destroyed || !socket.writable) return;
  const payload = Buffer.from(typeof obj === "string" ? obj : JSON.stringify(obj), "utf8");
  try {
    socket.write(encodeWsFrame(payload, 0x1));
  } catch {
    // ignore broken pipe on closing client
  }
}

function parseWsFrames(buffer) {
  const frames = [];
  let offset = 0;

  while (offset + 2 <= buffer.length) {
    const first = buffer[offset];
    const second = buffer[offset + 1];
    const opcode = first & 0x0f;
    const masked = (second & 0x80) !== 0;
    let payloadLen = second & 0x7f;
    let headerLen = 2;

    if (payloadLen === 126) {
      if (offset + 4 > buffer.length) break;
      payloadLen = buffer.readUInt16BE(offset + 2);
      headerLen = 4;
    } else if (payloadLen === 127) {
      if (offset + 10 > buffer.length) break;
      payloadLen = Number(buffer.readBigUInt64BE(offset + 2));
      headerLen = 10;
    }

    const maskLen = masked ? 4 : 0;
    const totalLen = headerLen + maskLen + payloadLen;
    if (offset + totalLen > buffer.length) break;

    const payload = Buffer.allocUnsafe(payloadLen);
    const dataStart = offset + headerLen + maskLen;
    if (masked) {
      const mask = buffer.subarray(offset + headerLen, offset + headerLen + 4);
      for (let i = 0; i < payloadLen; i++) {
        payload[i] = buffer[dataStart + i] ^ mask[i & 3];
      }
    } else {
      buffer.copy(payload, 0, dataStart, dataStart + payloadLen);
    }

    frames.push({ opcode, payload });
    offset += totalLen;
  }

  return { frames, remaining: buffer.subarray(offset) };
}

// ---------------------------------------------------------------------------
// Bridge Server (WebSocket + OSC UDP + Ableton Link-Style Tempo/Phase Clock)
// ---------------------------------------------------------------------------
export function startBridge(options = {}) {
  const host = options.host || "127.0.0.1";
  const wsPort = Number(options.wsPort ?? 9123);
  const oscInPort = Number(options.oscInPort ?? 9000);
  const oscOutPort = Number(options.oscOutPort ?? 9001);
  const oscHost = options.oscHost || "127.0.0.1";
  const quantum = Number(options.quantum ?? 4);
  const quiet = Boolean(options.quiet ?? false);

  const state = {
    bpm: Number(options.bpm ?? 132),
    playing: Boolean(options.autoPlay ?? false),
    beat: 0,
    phase: 0,
    bar: 0,
    beatInBar: 0,
    chord: "Cmaj6",
    scale: "C Major 6th-Dim",
    tension: 0,
    lastTickHrMs: performance.now(),
    lastEmittedWholeBeat: -1,
  };

  const clients = new Set();

  function log(msg) {
    if (!quiet) console.log(`[barry-link-osc] ${msg}`);
  }

  function broadcastWs(payload, excludeSocket = null) {
    const serialized = JSON.stringify(payload);
    for (const sock of clients) {
      if (sock === excludeSocket) continue;
      sendWsText(sock, serialized);
    }
  }

  // UDP socket for OSC 1.0 in & out
  const oscSocket = dgram.createSocket({ type: "udp4", reuseAddr: true });

  function sendOsc(address, args) {
    try {
      const packet = encodeOscMessage(address, args);
      oscSocket.send(packet, oscOutPort, oscHost);
    } catch {
      // ignore transient UDP send errors
    }
  }

  oscSocket.on("message", (msg) => {
    const osc = decodeOscMessage(msg);
    if (!osc) return;

    if (osc.address === "/barry/tempo" && Number.isFinite(Number(osc.args[0]))) {
      const bpm = Math.max(30, Math.min(320, Number(osc.args[0])));
      state.bpm = bpm;
      broadcastWs({ type: "tempo", bpm, source: "osc" });
    } else if (osc.address === "/barry/beat") {
      const beat = Number(osc.args[0]) || 0;
      const phase = Number.isFinite(Number(osc.args[1]))
        ? Number(osc.args[1])
        : ((beat % quantum) + quantum) % quantum;
      const bar = Number.isFinite(Number(osc.args[2]))
        ? Math.trunc(Number(osc.args[2]))
        : Math.floor(beat / quantum);
      const beatInBar = Number.isFinite(Number(osc.args[3]))
        ? Math.trunc(Number(osc.args[3]))
        : Math.floor(phase);
      state.beat = beat;
      state.phase = phase;
      state.bar = bar;
      state.beatInBar = beatInBar;
      broadcastWs({
        type: "beat",
        bpm: state.bpm,
        beat,
        phase,
        quantum,
        bar,
        beatInBar,
        source: "osc",
        timestampMs: Date.now(),
      });
    } else if (osc.address === "/barry/chord") {
      state.chord = String(osc.args[0] || "");
      state.scale = String(osc.args[1] || "");
      broadcastWs({
        type: "chord",
        chord: state.chord,
        scale: state.scale,
        source: "osc",
      });
    } else if (osc.address === "/amadeus/tension") {
      state.tension = Number(osc.args[0]) || 0;
      broadcastWs({
        type: "tension",
        value: state.tension,
        source: "osc",
      });
    }
  });

  oscSocket.on("error", (err) => {
    log(`OSC UDP socket note: ${err.message}`);
  });

  oscSocket.bind(oscInPort, host, () => {
    log(`OSC 1.0 UDP listening on udp://${host}:${oscInPort} -> forwarding to udp://${oscHost}:${oscOutPort}`);
  });

  // HTTP server with /health + RFC 6455 WebSocket upgrade
  const httpServer = http.createServer((req, res) => {
    res.setHeader("Access-Control-Allow-Origin", "*");
    if (req.url === "/health") {
      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(
        JSON.stringify({
          ok: true,
          bpm: state.bpm,
          playing: state.playing,
          beat: Number(state.beat.toFixed(3)),
          phase: Number(state.phase.toFixed(3)),
          quantum,
          chord: state.chord,
          clients: clients.size,
          wsPort,
          oscInPort,
          oscOutPort,
        })
      );
      return;
    }
    res.writeHead(200, { "Content-Type": "text/plain; charset=utf-8" });
    res.end("barry Link/OSC WebSocket bridge active. Connect via WebSocket or GET /health.\n");
  });

  function handleClientJson(socket, msg) {
    if (!msg || typeof msg !== "object") return;
    if (msg.type === "tempo" && Number.isFinite(Number(msg.bpm))) {
      state.bpm = Math.max(30, Math.min(320, Number(msg.bpm)));
      sendOsc("/barry/tempo", [{ type: "f", value: state.bpm }]);
      broadcastWs({ type: "tempo", bpm: state.bpm, source: "ws" }, socket);
    } else if (msg.type === "chord") {
      state.chord = String(msg.chord || "");
      state.scale = String(msg.scale || "");
      sendOsc("/barry/chord", [
        { type: "s", value: state.chord },
        { type: "s", value: state.scale },
      ]);
      broadcastWs({ type: "chord", chord: state.chord, scale: state.scale, source: "ws" }, socket);
    } else if (msg.type === "tension" && Number.isFinite(Number(msg.value))) {
      state.tension = Number(msg.value);
      sendOsc("/amadeus/tension", [{ type: "f", value: state.tension }]);
      broadcastWs({ type: "tension", value: state.tension, source: "ws" }, socket);
    } else if (msg.type === "beat") {
      const beat = Number(msg.beat) || 0;
      const phase = Number.isFinite(Number(msg.phase))
        ? Number(msg.phase)
        : ((beat % quantum) + quantum) % quantum;
      const bar = Number.isFinite(Number(msg.bar)) ? Math.trunc(Number(msg.bar)) : Math.floor(beat / quantum);
      const beatInBar = Number.isFinite(Number(msg.beatInBar))
        ? Math.trunc(Number(msg.beatInBar))
        : Math.floor(phase);
      if (Number.isFinite(Number(msg.bpm)) && Number(msg.bpm) > 0) {
        state.bpm = Number(msg.bpm);
      }
      state.beat = beat;
      state.phase = phase;
      state.bar = bar;
      state.beatInBar = beatInBar;
      sendOsc("/barry/beat", [
        { type: "f", value: beat },
        { type: "f", value: phase },
        { type: "i", value: bar },
        { type: "i", value: beatInBar },
      ]);
      broadcastWs(
        { type: "beat", bpm: state.bpm, beat, phase, quantum, bar, beatInBar, source: "ws", timestampMs: Date.now() },
        socket
      );
    } else if (msg.type === "transport") {
      state.playing = Boolean(msg.playing);
      if (Number.isFinite(Number(msg.bpm)) && Number(msg.bpm) > 0) {
        state.bpm = Math.max(30, Math.min(320, Number(msg.bpm)));
      }
      state.lastTickHrMs = performance.now();
      if (!state.playing) {
        state.lastEmittedWholeBeat = -1;
      }
      broadcastWs({ type: "transport", playing: state.playing, bpm: state.bpm }, socket);
    } else if (msg.type === "hello") {
      sendWsText(socket, {
        type: "welcome",
        bpm: state.bpm,
        playing: state.playing,
        beat: state.beat,
        phase: state.phase,
        quantum,
        chord: state.chord,
        scale: state.scale,
      });
    }
  }

  httpServer.on("upgrade", (req, socket) => {
    const key = req.headers["sec-websocket-key"];
    if (!key) {
      socket.write("HTTP/1.1 400 Bad Request\r\n\r\n");
      socket.destroy();
      return;
    }
    const accept = crypto
      .createHash("sha1")
      .update(key + WS_MAGIC_GUID)
      .digest("base64");

    socket.write(
      [
        "HTTP/1.1 101 Switching Protocols",
        "Upgrade: websocket",
        "Connection: Upgrade",
        `Sec-WebSocket-Accept: ${accept}`,
        "\r\n",
      ].join("\r\n")
    );

    clients.add(socket);
    let rxBuf = Buffer.alloc(0);

    socket.on("data", (chunk) => {
      rxBuf = Buffer.concat([rxBuf, chunk]);
      const { frames, remaining } = parseWsFrames(rxBuf);
      rxBuf = remaining;
      for (const frame of frames) {
        if (frame.opcode === 0x8) {
          // Close
          try {
            socket.write(encodeWsFrame(Buffer.alloc(0), 0x8));
          } catch {
            // ignore
          }
          socket.end();
        } else if (frame.opcode === 0x9) {
          // Ping -> Pong
          try {
            socket.write(encodeWsFrame(frame.payload, 0xa));
          } catch {
            // ignore
          }
        } else if (frame.opcode === 0x1) {
          try {
            const parsed = JSON.parse(frame.payload.toString("utf8"));
            handleClientJson(socket, parsed);
          } catch {
            // ignore malformed JSON frames
          }
        }
      }
    });

    const cleanup = () => {
      clients.delete(socket);
    };
    socket.on("close", cleanup);
    socket.on("error", cleanup);
  });

  // Ableton Link-style monotonic phase/beat tick scheduler (20ms resolution)
  const clockTimer = setInterval(() => {
    const now = performance.now();
    const dtSec = Math.max(0, (now - state.lastTickHrMs) / 1000);
    state.lastTickHrMs = now;
    if (!state.playing) return;

    state.beat += (dtSec * state.bpm) / 60;
    state.phase = ((state.beat % quantum) + quantum) % quantum;
    state.bar = Math.floor(state.beat / quantum);
    state.beatInBar = Math.floor(state.phase);

    const wholeBeat = Math.floor(state.beat);
    if (wholeBeat !== state.lastEmittedWholeBeat) {
      state.lastEmittedWholeBeat = wholeBeat;
      sendOsc("/barry/beat", [
        { type: "f", value: state.beat },
        { type: "f", value: state.phase },
        { type: "i", value: state.bar },
        { type: "i", value: state.beatInBar },
      ]);
      broadcastWs({
        type: "beat",
        bpm: state.bpm,
        beat: Number(state.beat.toFixed(3)),
        phase: Number(state.phase.toFixed(3)),
        quantum,
        bar: state.bar,
        beatInBar: state.beatInBar,
        source: "clock",
        timestampMs: Date.now(),
      });
    }
  }, 20);

  httpServer.listen(wsPort, host, () => {
    log(`WebSocket bridge listening on ws://${host}:${wsPort} (health: http://${host}:${wsPort}/health)`);
  });

  function close() {
    clearInterval(clockTimer);
    for (const sock of clients) {
      try {
        sock.destroy();
      } catch {
        // ignore
      }
    }
    clients.clear();
    try {
      oscSocket.close();
    } catch {
      // ignore
    }
    try {
      httpServer.close();
    } catch {
      // ignore
    }
  }

  return { httpServer, oscSocket, state, close };
}

function parseCliArgs(argv) {
  const opts = {};
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    const next = argv[i + 1];
    if (arg === "--ws-port" && next) { opts.wsPort = Number(next); i++; }
    else if (arg === "--osc-in-port" && next) { opts.oscInPort = Number(next); i++; }
    else if (arg === "--osc-out-port" && next) { opts.oscOutPort = Number(next); i++; }
    else if (arg === "--osc-host" && next) { opts.oscHost = next; i++; }
    else if (arg === "--host" && next) { opts.host = next; i++; }
    else if (arg === "--bpm" && next) { opts.bpm = Number(next); i++; }
    else if (arg === "--play") { opts.autoPlay = true; }
  }
  return opts;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const bridge = startBridge(parseCliArgs(process.argv.slice(2)));
  const shutdown = () => {
    bridge.close();
    process.exit(0);
  };
  process.on("SIGINT", shutdown);
  process.on("SIGTERM", shutdown);
}
