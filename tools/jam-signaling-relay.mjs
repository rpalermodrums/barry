#!/usr/bin/env node
// Zero-Dependency Node.js RFC 6455 WebSocket Signaling & Symbolic Jam Room Relay
// Supports WebRTC SDP/ICE peer signaling + ultra-low-bandwidth (<2 KB/s) symbolic jam packet relay.
//
// Usage:
//   node tools/jam-signaling-relay.mjs [--port 9125] [--host 127.0.0.1]

import crypto from "node:crypto";
import http from "node:http";
import { pathToFileURL } from "node:url";

const WS_MAGIC_GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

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

function sendWsJson(socket, obj) {
  if (!socket || socket.destroyed || !socket.writable) return;
  try {
    socket.write(encodeWsFrame(Buffer.from(JSON.stringify(obj), "utf8"), 0x1));
  } catch {
    // ignore closing socket write errors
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
    const start = offset + headerLen + maskLen;
    if (masked) {
      const mask = buffer.subarray(offset + headerLen, offset + headerLen + 4);
      for (let i = 0; i < payloadLen; i++) {
        payload[i] = buffer[start + i] ^ mask[i & 3];
      }
    } else {
      buffer.copy(payload, 0, start, start + payloadLen);
    }

    frames.push({ opcode, payload });
    offset += totalLen;
  }
  return { frames, remaining: buffer.subarray(offset) };
}

export function startSignalingRelay(options = {}) {
  const host = options.host || "127.0.0.1";
  const port = Number(options.port ?? 9125);
  const quiet = Boolean(options.quiet ?? false);

  // roomCode -> Map<peerId, { socket, peerId, name, bus }>
  const rooms = new Map();
  // socket -> { room, peerId }
  const socketMeta = new Map();

  function log(msg) {
    if (!quiet) console.log(`[barry-jam-relay] ${msg}`);
  }

  function leaveCurrentRoom(socket) {
    const meta = socketMeta.get(socket);
    if (!meta) return;
    socketMeta.delete(socket);
    const members = rooms.get(meta.room);
    if (!members) return;
    members.delete(meta.peerId);
    for (const peer of members.values()) {
      sendWsJson(peer.socket, {
        type: "peer_left",
        room: meta.room,
        peerId: meta.peerId,
      });
    }
    if (members.size === 0) rooms.delete(meta.room);
  }

  function handleMessage(socket, msg) {
    if (!msg || typeof msg !== "object") return;

    if (msg.type === "join") {
      const room = String(msg.room || "BARRY-JAM").trim().toUpperCase().slice(0, 32);
      const peerId = String(msg.peerId || `p-${Math.random().toString(36).slice(2, 8)}`);
      const name = String(msg.name || "Player").slice(0, 32);
      const bus = Number.isFinite(Number(msg.bus)) ? Math.max(0, Math.min(5, Math.trunc(Number(msg.bus)))) : 0;

      leaveCurrentRoom(socket);
      if (!rooms.has(room)) rooms.set(room, new Map());
      const members = rooms.get(room);

      const existingPeers = [...members.values()].map((p) => ({
        peerId: p.peerId,
        name: p.name,
        bus: p.bus,
      }));

      members.set(peerId, { socket, peerId, name, bus });
      socketMeta.set(socket, { room, peerId });

      sendWsJson(socket, {
        type: "room_state",
        room,
        peerId,
        peers: existingPeers,
      });

      for (const peer of members.values()) {
        if (peer.socket === socket) continue;
        sendWsJson(peer.socket, {
          type: "peer_joined",
          room,
          peer: { peerId, name, bus },
        });
      }
      return;
    }

    const meta = socketMeta.get(socket);
    if (!meta) return;
    const members = rooms.get(meta.room);
    if (!members) return;

    if (msg.type === "signal") {
      const targetId = msg.to ? String(msg.to) : null;
      const forward = {
        type: "signal",
        room: meta.room,
        from: meta.peerId,
        to: targetId,
        sdp: msg.sdp ?? null,
        candidate: msg.candidate ?? null,
      };
      if (targetId && members.has(targetId)) {
        sendWsJson(members.get(targetId).socket, forward);
      } else {
        for (const peer of members.values()) {
          if (peer.socket !== socket) sendWsJson(peer.socket, forward);
        }
      }
      return;
    }

    if (msg.type === "jam_packet") {
      const forward = {
        type: "jam_packet",
        room: meta.room,
        from: meta.peerId,
        packet: msg.packet,
      };
      const targetId = msg.to ? String(msg.to) : null;
      if (targetId && members.has(targetId)) {
        sendWsJson(members.get(targetId).socket, forward);
      } else {
        for (const peer of members.values()) {
          if (peer.socket !== socket) sendWsJson(peer.socket, forward);
        }
      }
    }
  }

  const server = http.createServer((req, res) => {
    res.setHeader("Access-Control-Allow-Origin", "*");
    if (req.url === "/health") {
      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(
        JSON.stringify({
          ok: true,
          service: "barry-jam-signaling-relay",
          version: "1.0.0",
          port,
          rooms: rooms.size,
          clients: socketMeta.size,
        })
      );
      return;
    }
    res.writeHead(200, { "Content-Type": "text/plain; charset=utf-8" });
    res.end("barry WebRTC Jam Signaling Relay active. Connect via WebSocket or GET /health.\n");
  });

  server.on("upgrade", (req, socket) => {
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

    let rxBuf = Buffer.alloc(0);
    socket.on("data", (chunk) => {
      rxBuf = Buffer.concat([rxBuf, chunk]);
      const { frames, remaining } = parseWsFrames(rxBuf);
      rxBuf = remaining;
      for (const frame of frames) {
        if (frame.opcode === 0x8) {
          try { socket.write(encodeWsFrame(Buffer.alloc(0), 0x8)); } catch {}
          socket.end();
        } else if (frame.opcode === 0x9) {
          try { socket.write(encodeWsFrame(frame.payload, 0xa)); } catch {}
        } else if (frame.opcode === 0x1) {
          try {
            handleMessage(socket, JSON.parse(frame.payload.toString("utf8")));
          } catch {
            // ignore malformed JSON frames
          }
        }
      }
    });

    const cleanup = () => leaveCurrentRoom(socket);
    socket.on("close", cleanup);
    socket.on("error", cleanup);
  });

  server.listen(port, host, () => {
    log(`Signaling relay listening on ws://${host}:${port} (health: http://${host}:${port}/health)`);
  });

  function close() {
    for (const sock of [...socketMeta.keys()]) {
      try { sock.destroy(); } catch {}
    }
    socketMeta.clear();
    rooms.clear();
    try { server.close(); } catch {}
  }

  return { server, rooms, close };
}

function parseArgs(argv) {
  const opts = {};
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === "--port" && argv[i + 1]) { opts.port = Number(argv[i + 1]); i++; }
    else if (argv[i] === "--host" && argv[i + 1]) { opts.host = argv[i + 1]; i++; }
  }
  return opts;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const relay = startSignalingRelay(parseArgs(process.argv.slice(2)));
  const shutdown = () => {
    relay.close();
    process.exit(0);
  };
  process.on("SIGINT", shutdown);
  process.on("SIGTERM", shutdown);
}
