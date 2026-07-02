/// memory-unified: Rust MCP server for AI agent memory.
///
/// Replaces server-memory + core-memory-mcp with a single binary.
/// Provides: load_memory_context (one-step session start), dedup, conflict detection,
/// skill storage, auto-consolidation.
mod protocol;
mod storage;

use protocol::{tools, MCPRequest, MCPResponse};
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::sync::Mutex;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let project = if let Some(pos) = args.iter().position(|a| a == "--project") {
        args.get(pos + 1).cloned()
    } else {
        None
    };

    let db_path = if let Some(ref proj) = project {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        format!("{}/.config/opencode/memory-{}.db", home, proj)
    } else {
        std::env::var("MEMORY_DB_PATH")
            .unwrap_or_else(|_| {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
                format!("{}/.config/opencode/memory.db", home)
            })
    };

    let storage = match storage::Storage::open(Path::new(&db_path)) {
        Ok(s) => Mutex::new(s),
        Err(e) => {
            eprintln!("Failed to open storage: {}", e);
            std::process::exit(1);
        }
    };

    let storage_ref = &storage;

    // Read JSON-RPC 2.0 messages from stdin
    let stdin = io::stdin();
    let mut initialized = false;

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };

        if line.trim().is_empty() {
            continue;
        }

        let request: MCPRequest = match serde_json::from_str(&line) {
            Ok(r) => r,
            Err(e) => {
                // Malformed JSON — skip
                let err_resp = MCPResponse::error(None, -32700, &format!("Parse error: {}", e));
                write_response(&err_resp);
                continue;
            }
        };

        let response = handle_request(storage_ref, &request, &mut initialized);
        write_response(&response);
    }
}

fn handle_request(
    storage: &Mutex<storage::Storage>,
    request: &MCPRequest,
    initialized: &mut bool,
) -> MCPResponse {
    match request.method.as_str() {
        "initialize" => {
            *initialized = true;
            MCPResponse::success(request.id.clone(), serde_json::json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": "memory-unified",
                    "version": "0.3.0"
                }
            }))
        }

        "notifications/initialized" => {
            // No response needed for notifications
            MCPResponse {
                jsonrpc: "2.0".to_string(),
                id: None,
                result: None,
                error: None,
            }
        }

        "tools/list" => {
            let tool_defs = tools::get_definitions();
            MCPResponse::success(request.id.clone(), serde_json::json!({
                "tools": tool_defs
            }))
        }

        "tools/call" => {
            let default_params = serde_json::json!({});
            let params = request.params.as_ref().unwrap_or(&default_params);
            let tool_name = params["name"].as_str().unwrap_or("");
            let default_args = serde_json::json!({});
            let args = params.get("arguments").unwrap_or(&default_args);

            match tools::handle_call(storage, tool_name, args) {
                Ok(result) => MCPResponse::success(request.id.clone(), serde_json::json!({
                    "content": [{
                        "type": "text",
                        "text": serde_json::to_string_pretty(&result).unwrap_or_default()
                    }]
                })),
                Err(err) => MCPResponse::error(request.id.clone(), -32603, &err),
            }
        }

        _ => MCPResponse::error(
            request.id.clone(),
            -32601,
            &format!("Method not found: {}", request.method),
        ),
    }
}

fn write_response(response: &MCPResponse) {
    let json = serde_json::to_string(response).unwrap_or_default();
    let mut stdout = io::stdout();
    let _ = writeln!(stdout, "{}", json);
    let _ = stdout.flush();
}
