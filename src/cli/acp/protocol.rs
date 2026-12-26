use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::path::PathBuf;

pub(super) type ProtocolResult<T = Value> = Result<T, ProtocolError>;

#[derive(Debug)]
pub(super) struct ProtocolError(i32, String);

impl ProtocolError {
    pub(super) fn invalid(message: impl Into<String>) -> Self {
        Self(-32602, message.into())
    }

    pub(super) fn internal(error: impl std::fmt::Display) -> Self {
        Self(-32603, error.to_string())
    }

    pub(super) fn auth_required() -> Self {
        Self(
            -32000,
            "Authentication required. Sign in with rho before using ACP.".into(),
        )
    }

    pub(super) fn method_not_found() -> Self {
        Self(-32601, "Method not found".into())
    }
}

pub(super) fn reply(id: Value, result: ProtocolResult) -> Value {
    match result {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(ProtocolError(code, message)) => json!({
            "jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}
        }),
    }
}

pub(super) struct Request {
    pub(super) id: Option<Value>,
    pub(super) method: String,
    params: Value,
}

impl Request {
    pub(super) fn parse(line: &str) -> ProtocolResult<Self> {
        let mut body: Value = serde_json::from_str(line).map_err(|_| ProtocolError(-32700, "Parse error".into()))?;
        let invalid = || ProtocolError(-32600, "Invalid request".into());
        let fields = body.as_object_mut().ok_or_else(invalid)?;
        if fields.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
            return Err(invalid());
        }
        let method = match fields.remove("method") {
            Some(Value::String(method)) => method,
            _ => return Err(invalid()),
        };
        let id = fields.remove("id");
        if matches!(id, Some(ref id) if !(id.is_string() || id.is_i64() || id.is_u64() || id.is_null())) {
            return Err(invalid());
        }
        Ok(Self {
            id,
            method,
            params: fields.remove("params").unwrap_or_default(),
        })
    }

    pub(super) fn params<T: DeserializeOwned>(self) -> ProtocolResult<T> {
        serde_json::from_value(self.params).map_err(|_| ProtocolError::invalid("Invalid method parameters"))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Initialize {
    pub(super) protocol_version: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct NewSession {
    pub(super) cwd: PathBuf,
    pub(super) mcp_servers: Vec<McpServer>,
    pub(super) system_prompt: Option<Value>,
}

#[derive(Deserialize)]
pub(super) struct McpServer {
    #[serde(rename = "type")]
    pub(super) transport: Option<String>,
    pub(super) name: String,
    pub(super) command: String,
    pub(super) args: Vec<String>,
    pub(super) env: Vec<EnvVariable>,
}

#[derive(Deserialize)]
pub(super) struct EnvVariable {
    pub(super) name: String,
    pub(super) value: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SessionRef {
    pub(super) session_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Prompt {
    pub(super) session_id: String,
    pub(super) prompt: Vec<Content>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum Content {
    Text { text: String },
    ResourceLink { uri: String, name: String },
}

pub(super) fn prompt_text(blocks: Vec<Content>) -> ProtocolResult<String> {
    let text = blocks
        .into_iter()
        .map(|block| match block {
            Content::Text { text } => text,
            Content::ResourceLink { uri, name } => format!("Resource: {name} ({uri})"),
        })
        .collect::<Vec<_>>()
        .join("\n");
    if text.trim().is_empty() {
        return Err(ProtocolError::invalid("Prompt is empty"));
    }
    Ok(text)
}

pub(super) fn update(session_id: &str, update: Value) -> Value {
    json!({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": session_id, "update": update}})
}

pub(super) fn text_content(text: String) -> Value {
    json!({"type": "text", "text": text})
}
