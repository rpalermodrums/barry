//! `barry-mcp` — Official stdio Model Context Protocol (MCP `2024-11-05`) binary.
//!
//! Reads newline-delimited JSON-RPC 2.0 requests from `stdin` and writes responses to `stdout`.

#![forbid(unsafe_code)]

use std::io::{self, BufRead, Write};

use barry_mcp::handle_barry_mcp_jsonrpc;

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line in stdin.lock().lines() {
        let Ok(raw) = line else { break };
        if raw.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle_barry_mcp_jsonrpc(&raw) {
            if writeln!(out, "{reply}").is_err() || out.flush().is_err() {
                break;
            }
        }
    }
}
