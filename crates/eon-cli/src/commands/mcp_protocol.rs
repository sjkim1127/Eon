//! JSON-RPC 2.0 and MCP message handling: one input line in, at most one reply out. No I/O.
//!
//! The server speaks both protocol eras, chosen request by request. The `initialize`
//! revisions keep one piece of state, the negotiated revision. A request that carries the
//! 2026-07-28 `_meta` envelope (or is `server/discover`) is served statelessly.

use serde::Serialize;
use serde_json::{json, Map, Value};
use std::fmt::Display;

use super::mcp::{call_tool, structured_content, tools_for};
use super::mcp_tools::ToolOutput;

const SERVER_NAME: &str = "eon-destiny-engine";

/// The stateless revisions `server/discover` and error -32022 advertise.
const MODERN_VERSIONS: [&str; 1] = [Revision::V2026_07_28.as_str()];
const META_PROTOCOL_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_CLIENT_CAPABILITIES: &str = "io.modelcontextprotocol/clientCapabilities";
const META_SERVER_INFO: &str = "io.modelcontextprotocol/serverInfo";
/// How long a client may cache discovery and the tool list: they change with the binary.
const CACHE_TTL_MS: u32 = 3_600_000;

const PARSE_ERROR: i32 = -32700;
const INVALID_REQUEST: i32 = -32600;
const METHOD_NOT_FOUND: i32 = -32601;
const INVALID_PARAMS: i32 = -32602;
const UNSUPPORTED_PROTOCOL_VERSION: i32 = -32022;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Revision {
    V2024_11_05,
    V2025_03_26,
    V2025_06_18,
    V2025_11_25,
    V2026_07_28,
}

impl Revision {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::V2024_11_05 => "2024-11-05",
            Self::V2025_03_26 => "2025-03-26",
            Self::V2025_06_18 => "2025-06-18",
            Self::V2025_11_25 => "2025-11-25",
            Self::V2026_07_28 => "2026-07-28",
        }
    }

    /// One of the four `initialize` revisions.
    pub(super) fn legacy(s: &str) -> Option<Self> {
        [
            Self::V2024_11_05,
            Self::V2025_03_26,
            Self::V2025_06_18,
            Self::V2025_11_25,
        ]
        .into_iter()
        .find(|revision| revision.as_str() == s)
    }

    pub(super) fn has_annotations(self) -> bool {
        self >= Self::V2025_03_26
    }

    /// Tool `title`, `outputSchema` and `structuredContent`.
    pub(super) fn has_structured_output(self) -> bool {
        self >= Self::V2025_06_18
    }
}

#[derive(Serialize)]
pub(super) struct JsonRpcResponse {
    jsonrpc: &'static str,
    /// `Some(Value::Null)` serializes as null; `None` omits the member (modern bad id only).
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}

impl JsonRpcResponse {
    fn result(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0",
            id: Some(id),
            result: Some(result),
            error: None,
        }
    }

    fn error(id: Option<Value>, code: i32, message: impl Into<String>) -> Self {
        Self {
            jsonrpc: "2.0",
            id,
            result: None,
            error: Some(json!({ "code": code, "message": message.into() })),
        }
    }

    fn method_not_found(id: Value, method: &str) -> Self {
        Self::error(
            Some(id),
            METHOD_NOT_FOUND,
            format!("Method not found: {method}"),
        )
    }
}

/// What one input line is answered with.
#[derive(Serialize)]
#[serde(untagged)]
pub(super) enum Reply {
    One(JsonRpcResponse),
    Batch(Vec<JsonRpcResponse>),
}

/// The reply to a line that cannot be read.
pub(super) fn parse_error(detail: impl Display) -> Reply {
    Reply::One(JsonRpcResponse::error(
        Some(Value::Null),
        PARSE_ERROR,
        format!("Parse error: {detail}"),
    ))
}

/// Connection state: only the revision chosen by `initialize`.
pub(super) struct Session {
    negotiated: Revision,
}

impl Session {
    pub(super) fn new() -> Self {
        Self {
            negotiated: Revision::V2024_11_05,
        }
    }

    /// One input line in, at most one output line out.
    pub(super) fn handle_line(&mut self, line: &str) -> Option<Reply> {
        let line = line.trim();
        if line.is_empty() {
            return None;
        }
        match serde_json::from_str(line) {
            Ok(Value::Array(batch)) => self.handle_batch(&batch),
            Ok(message) => self.handle(&message, false).map(Reply::One),
            Err(e) => Some(parse_error(e)),
        }
    }

    /// Only 2025-03-26 has JSON-RPC batches. One made of notifications gets no reply.
    fn handle_batch(&mut self, batch: &[Value]) -> Option<Reply> {
        let refused = |reason: &str| {
            Some(Reply::One(JsonRpcResponse::error(
                Some(Value::Null),
                INVALID_REQUEST,
                format!("Invalid Request: {reason}"),
            )))
        };
        if self.negotiated != Revision::V2025_03_26 {
            return refused("batches are not supported by this protocol version");
        }
        if batch.is_empty() {
            return refused("empty batch");
        }
        let replies: Vec<_> = batch
            .iter()
            .filter_map(|message| self.handle(message, true))
            .collect();
        (!replies.is_empty()).then_some(Reply::Batch(replies))
    }

    /// `None` for notifications and for responses (the server sends no requests).
    fn handle(&mut self, message: &Value, in_batch: bool) -> Option<JsonRpcResponse> {
        let invalid = |id: Value, reason: &str| {
            Some(JsonRpcResponse::error(Some(id), INVALID_REQUEST, reason))
        };
        let Some(message) = message.as_object() else {
            return invalid(Value::Null, "Invalid Request");
        };
        let Some(method) = message.get("method") else {
            if message.contains_key("result") || message.contains_key("error") {
                return None;
            }
            return invalid(scalar_id(message), "Invalid Request: missing method");
        };
        let Some(method) = method.as_str() else {
            return invalid(
                scalar_id(message),
                "Invalid Request: method must be a string",
            );
        };
        let id = message.get("id")?.clone();
        let params = message.get("params").unwrap_or(&Value::Null);

        if is_modern(method, params) {
            Some(handle_modern(id, method, params))
        } else if in_batch && method == "initialize" {
            invalid(
                id,
                "Invalid Request: initialize must not be part of a batch",
            )
        } else {
            Some(self.handle_legacy(id, method, params))
        }
    }

    /// The `initialize` revisions.
    fn handle_legacy(&mut self, id: Value, method: &str, params: &Value) -> JsonRpcResponse {
        let result = match method {
            "initialize" => {
                self.negotiated = match params.get("protocolVersion").and_then(Value::as_str) {
                    Some(requested) => Revision::legacy(requested).unwrap_or(Revision::V2025_11_25),
                    None => Revision::V2024_11_05,
                };
                json!({
                    "protocolVersion": self.negotiated.as_str(),
                    "capabilities": { "tools": {} },
                    "serverInfo": server_info()
                })
            }
            "ping" => json!({}),
            "tools/list" => json!({ "tools": tools_for(self.negotiated) }),
            "tools/call" => return tool_call(id, params, self.negotiated),
            _ => return JsonRpcResponse::method_not_found(id, method),
        };
        JsonRpcResponse::result(id, result)
    }
}

/// The id to echo on a message that is not a valid request.
fn scalar_id(message: &Map<String, Value>) -> Value {
    message
        .get("id")
        .filter(|id| id.is_string() || id.is_number())
        .cloned()
        .unwrap_or(Value::Null)
}

/// Either required `_meta` key selects 2026-07-28, so that a request carrying only one of them
/// is rejected as malformed rather than served as legacy.
fn is_modern(method: &str, params: &Value) -> bool {
    method != "initialize"
        && (method == "server/discover"
            || params
                .get("_meta")
                .and_then(Value::as_object)
                .is_some_and(|meta| {
                    meta.contains_key(META_PROTOCOL_VERSION)
                        || meta.contains_key(META_CLIENT_CAPABILITIES)
                }))
}

/// MCP 2026-07-28.
fn handle_modern(id: Value, method: &str, params: &Value) -> JsonRpcResponse {
    if !(id.is_string() || id.is_number()) {
        return JsonRpcResponse::error(
            None,
            INVALID_REQUEST,
            "Invalid Request: id must be a string or a number",
        );
    }
    if let Some(error) = envelope_error(params) {
        return JsonRpcResponse {
            jsonrpc: "2.0",
            id: Some(id),
            result: None,
            error: Some(error),
        };
    }
    match method {
        "server/discover" => complete(
            id,
            cacheable(json!({
                "supportedVersions": MODERN_VERSIONS,
                "capabilities": { "tools": {} }
            })),
        ),
        "tools/list" if params.get("cursor").is_some() => {
            JsonRpcResponse::error(Some(id), INVALID_PARAMS, "Invalid params: unknown cursor")
        }
        "tools/list" => complete(
            id,
            cacheable(json!({ "tools": tools_for(Revision::V2026_07_28) })),
        ),
        "tools/call" => tool_call(id, params, Revision::V2026_07_28),
        _ => JsonRpcResponse::method_not_found(id, method),
    }
}

/// The error object for a request whose `_meta` envelope cannot be accepted.
fn envelope_error(params: &Value) -> Option<Value> {
    let invalid = |message: String| Some(json!({ "code": INVALID_PARAMS, "message": message }));
    let Some(meta) = params.get("_meta").and_then(Value::as_object) else {
        return invalid("Invalid params: '_meta' must be an object".to_string());
    };
    let (Some(version), Some(capabilities)) = (
        meta.get(META_PROTOCOL_VERSION),
        meta.get(META_CLIENT_CAPABILITIES),
    ) else {
        let missing: Vec<&str> = [META_PROTOCOL_VERSION, META_CLIENT_CAPABILITIES]
            .into_iter()
            .filter(|key| !meta.contains_key(*key))
            .collect();
        return invalid(format!(
            "Invalid params: missing _meta key {}",
            missing.join(" and ")
        ));
    };
    let Some(requested) = version.as_str() else {
        return invalid(format!(
            "Invalid params: _meta {META_PROTOCOL_VERSION} must be a string"
        ));
    };
    if !capabilities.is_object() {
        return invalid(format!(
            "Invalid params: _meta {META_CLIENT_CAPABILITIES} must be an object"
        ));
    }
    if !MODERN_VERSIONS.contains(&requested) {
        return Some(json!({
            "code": UNSUPPORTED_PROTOCOL_VERSION,
            "message": "Unsupported protocol version",
            "data": { "supported": MODERN_VERSIONS, "requested": requested }
        }));
    }
    None
}

/// `tools/call`, answered as `revision` shows it.
fn tool_call(id: Value, params: &Value, revision: Revision) -> JsonRpcResponse {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let Some(outcome) = call_tool(name, &arguments) else {
        return JsonRpcResponse::error(Some(id), INVALID_PARAMS, format!("Unknown tool: {name}"));
    };
    let result = outcome
        .and_then(|output| tool_result(output, revision))
        // A tool-execution failure goes into the result, so the model can read the message
        // and correct its call.
        .unwrap_or_else(
            |message| json!({ "content": [{ "type": "text", "text": message }], "isError": true }),
        );
    if revision == Revision::V2026_07_28 {
        complete(id, result)
    } else {
        JsonRpcResponse::result(id, result)
    }
}

fn tool_result(output: ToolOutput, revision: Revision) -> Result<Value, String> {
    let structured = revision
        .has_structured_output()
        .then(|| structured_content(&output))
        .transpose()
        .map_err(|e| format!("Analysis failed: {e}"))?;
    let mut result = json!({ "content": [{ "type": "text", "text": output.text }] });
    if let Some(structured) = structured {
        result["structuredContent"] = structured;
    }
    Ok(result)
}

fn server_info() -> Value {
    json!({ "name": SERVER_NAME, "version": env!("CARGO_PKG_VERSION") })
}

/// A 2026-07-28 result: complete, and stamped with the server that produced it.
fn complete(id: Value, mut result: Value) -> JsonRpcResponse {
    result["resultType"] = json!("complete");
    result["_meta"] = json!({ META_SERVER_INFO: server_info() });
    JsonRpcResponse::result(id, result)
}

/// Adds the caching hints of discovery and list results. Nothing in them is user data.
fn cacheable(mut result: Value) -> Value {
    result["ttlMs"] = json!(CACHE_TTL_MS);
    result["cacheScope"] = json!("public");
    result
}
