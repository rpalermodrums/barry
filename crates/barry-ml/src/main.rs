//! `barry-ml-sidecar` — Zero-Dependency Local HTTP JSON Server (ADR-010).
//!
//! Listens on `127.0.0.1:9124` (override via `--bind HOST:PORT`) with CORS
//! (`Access-Control-Allow-Origin: *`) serving:
//! - `GET  /health`        — sidecar liveness, version, and ADR-010 symbolic guard status
//! - `POST /v1/expressive` — `ExpressiveSidecarRequest` → hard-guarded `ExpressiveSidecarResponse`
//! - `POST /v1/propose`    — `{ chord, nextChord?, bpm?, temperature?, seed? }` → constrained bebop phrase

#![forbid(unsafe_code)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use barry_core::{ExpressiveEngine, ExpressiveSidecarRequest};
use barry_mcp::handle_barry_mcp_jsonrpc;
use barry_ml::{propose_constrained_sidecar_phrase, ConstrainedMarkovSidecar};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default)]
struct ProposeReq {
    #[serde(alias = "chordSymbol")]
    chord: Option<String>,
    #[serde(alias = "nextChord")]
    next_chord: Option<String>,
    #[serde(alias = "tempoBpm")]
    bpm: Option<f64>,
    temperature: Option<f64>,
    seed: Option<u32>,
}

fn write_http_response(stream: &mut TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n\
         {body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn handle_client(mut stream: TcpStream) {
    let mut buf = vec![0u8; 65536];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req_str = String::from_utf8_lossy(&buf[..n]);
    let mut lines = req_str.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");

    if method == "OPTIONS" {
        write_http_response(&mut stream, "204 No Content", "");
        return;
    }

    let body = req_str
        .split_once("\r\n\r\n")
        .or_else(|| req_str.split_once("\n\n"))
        .map(|(_, b)| b.trim())
        .unwrap_or("");

    match (method, path) {
        ("GET", "/health") => {
            let payload = serde_json::json!({
                "status": "ok",
                "engine": "barry-ml-sidecar",
                "version": env!("CARGO_PKG_VERSION"),
                "guard": "barry-core::validate_sidecar_output",
                "endpoints": ["GET /health", "POST /v1/expressive", "POST /v1/propose", "POST /v1/mcp"]
            });
            write_http_response(&mut stream, "200 OK", &payload.to_string());
        }
        ("POST", "/v1/mcp") => match handle_barry_mcp_jsonrpc(body) {
            Some(reply) => write_http_response(&mut stream, "200 OK", &reply),
            None => write_http_response(&mut stream, "204 No Content", ""),
        },
        ("POST", "/v1/expressive") => match serde_json::from_str::<ExpressiveSidecarRequest>(body) {
            Ok(req) => {
                let sidecar = ConstrainedMarkovSidecar::default();
                let resp = sidecar.render_expressive(&req);
                let out = serde_json::to_string(&resp).unwrap_or_else(|_| "{}".to_string());
                write_http_response(&mut stream, "200 OK", &out);
            }
            Err(err) => {
                let out = serde_json::json!({ "error": format!("invalid ExpressiveSidecarRequest: {err}") });
                write_http_response(&mut stream, "400 Bad Request", &out.to_string());
            }
        },
        ("POST", "/v1/propose") => match serde_json::from_str::<ProposeReq>(body) {
            Ok(p) => {
                let chord = p.chord.unwrap_or_else(|| "G7".to_string());
                match propose_constrained_sidecar_phrase(
                    &chord,
                    p.next_chord.as_deref(),
                    p.bpm.unwrap_or(152.0),
                    p.temperature.unwrap_or(0.85),
                    p.seed.unwrap_or(1),
                ) {
                    Ok(report) => {
                        let out =
                            serde_json::to_string(&report).unwrap_or_else(|_| "{}".to_string());
                        write_http_response(&mut stream, "200 OK", &out);
                    }
                    Err(err) => {
                        let out = serde_json::json!({ "error": err.to_string() });
                        write_http_response(&mut stream, "400 Bad Request", &out.to_string());
                    }
                }
            }
            Err(err) => {
                let out = serde_json::json!({ "error": format!("invalid JSON body: {err}") });
                write_http_response(&mut stream, "400 Bad Request", &out.to_string());
            }
        },
        _ => {
            let out = serde_json::json!({ "error": "not found", "path": path });
            write_http_response(&mut stream, "404 Not Found", &out.to_string());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut bind_addr = "127.0.0.1:9124".to_string();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--bind" && i + 1 < args.len() {
            bind_addr = args[i + 1].clone();
            i += 2;
        } else {
            i += 1;
        }
    }

    let listener = match TcpListener::bind(&bind_addr) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("barry-ml-sidecar failed to bind {bind_addr}: {err}");
            std::process::exit(1);
        }
    };
    eprintln!(
        "barry-ml-sidecar v{} listening on http://{bind_addr} (CORS enabled, ADR-010 hard symbolic guard active)",
        env!("CARGO_PKG_VERSION")
    );
    for stream in listener.incoming().flatten() {
        handle_client(stream);
    }
}
