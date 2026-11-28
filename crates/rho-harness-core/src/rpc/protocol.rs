use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RpcCommand {
    Prompt {
        message: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        images: Option<Vec<Value>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        streaming_behavior: Option<String>,
    },
    Steer {
        message: String,
    },
    Abort,
    ToolResponse {
        approval_id: String,
        decision: String,
    },
    Compact {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        instructions: Option<String>,
    },
    SetModel {
        model: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provider: Option<String>,
    },
    SetThinking {
        level: String,
    },
    GetTree,
    SwitchBranch {
        node_id: String,
    },
    SetNodeLabel {
        node_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
    },
    ListSessions,
    ResumeSession {
        session_id: String,
    },
    ForkSession {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        node_id: Option<String>,
    },
    GetState,
    GetNodeInfo,
    CreateSession {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workspace: Option<String>,
    },
    AuthLogin {
        provider: String,
    },
    AuthInput {
        interaction_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        secret_value: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected_option: Option<String>,
    },
    SetApiKey {
        provider: String,
        api_key: String,
    },
    Exit,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RpcRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(flatten)]
    pub command: RpcCommand,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RpcResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub r#type: String,
    pub command: String,
    pub success: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl RpcResponse {
    pub fn success(id: Option<String>, command: &str, data: Option<Value>) -> Self {
        Self {
            id,
            r#type: "response".to_string(),
            command: command.to_string(),
            success: true,
            data,
            error: None,
        }
    }

    pub fn failure(id: Option<String>, command: &str, error: &str) -> Self {
        Self {
            id,
            r#type: "response".to_string(),
            command: command.to_string(),
            success: false,
            data: None,
            error: Some(error.to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RpcEvent {
    SessionStart {
        session_id: String,
        model: String,
        provider: String,
    },
    TurnStart {
        turn_number: usize,
        prompt: String,
    },
    TextChunk {
        content: String,
    },
    ReasoningChunk {
        content: String,
    },
    /// The client read too slowly, so this many bytes of the oldest unsent text were dropped here.
    OutputTruncated {
        dropped_bytes: usize,
    },
    ToolCallStart {
        call_id: String,
        tool: String,
        arguments: Value,
    },
    #[serde(alias = "approval_required")]
    ToolApprovalRequest {
        approval_id: String,
        tool: String,
        arguments: Value,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
    #[serde(alias = "approval_resolved")]
    ToolApprovalResolved {
        approval_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        decision: Option<String>,
    },
    ToolCallResult {
        call_id: String,
        tool: String,
        output: String,
        is_error: bool,
        duration_ms: u64,
    },
    UsageUpdate {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        input_tokens: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        output_tokens: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cache_read_tokens: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cache_write_tokens: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total_cost: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        context_percent: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        context_window: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tokens_per_second: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quota: Option<String>,
    },
    TurnEnd {
        stop_reason: String,
    },
    StatusChanged {
        status: String,
    },
    NodeInfo {
        hostname: String,
        os: String,
        arch: String,
        version: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        active_workspace: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        active_branch: Option<String>,
        status: String,
    },
    AuthRequest {
        interaction_id: String,
        provider: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        auth_url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        instructions: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        user_code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prompt: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_secret: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        options: Option<Vec<crate::auth::SelectOption>>,
    },
    AuthComplete {
        provider: String,
        success: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
    Error {
        code: String,
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test]
    fn test_rpc_request_parsing() {
        let json = r#"{"id":"req-1","type":"prompt","message":"hello"}"#;
        let req: RpcRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.id, Some("req-1".to_string()));
        assert!(matches!(req.command, RpcCommand::Prompt { message, .. } if message == "hello"));
    }

    #[test]
    fn test_rpc_response_serialization() {
        let res = RpcResponse::success(Some("req-1".to_string()), "prompt", None);
        let res_json = serde_json::to_string(&res).unwrap();
        assert!(res_json.contains("\"success\":true"));
        assert!(res_json.contains("\"id\":\"req-1\""));
    }

    #[test_case(
        RpcEvent::TextChunk { content: "Hello world".to_string() },
        r#"{"type":"text_chunk","content":"Hello world"}"#;
        "text chunk"
    )]
    #[test_case(
        RpcEvent::StatusChanged { status: "waiting_approval".to_string() },
        r#"{"type":"status_changed","status":"waiting_approval"}"#;
        "status changed"
    )]
    fn test_rpc_event_serialization(event: RpcEvent, expected: &str) {
        assert_eq!(serde_json::to_string(&event).unwrap(), expected);
    }

    #[test]
    fn output_truncated_serializes_with_its_dropped_byte_count() {
        let json = r#"{"type":"output_truncated","dropped_bytes":4096}"#;
        let event = RpcEvent::OutputTruncated { dropped_bytes: 4096 };

        assert_eq!(serde_json::to_string(&event).unwrap(), json);
        assert_eq!(serde_json::from_str::<RpcEvent>(json).unwrap(), event);
    }

    #[test_case(r#"{"type":"set_thinking","level":"high"}"#, RpcCommand::SetThinking { level: "high".to_string() }; "set thinking")]
    #[test_case(r#"{"type":"get_tree"}"#, RpcCommand::GetTree; "get tree")]
    #[test_case(
        r#"{"type":"switch_branch","node_id":"node-123"}"#,
        RpcCommand::SwitchBranch { node_id: "node-123".to_string() };
        "switch branch"
    )]
    #[test_case(
        r#"{"type":"set_node_label","node_id":"node-1","label":"v1.0"}"#,
        RpcCommand::SetNodeLabel { node_id: "node-1".to_string(), label: Some("v1.0".to_string()) };
        "set node label"
    )]
    #[test_case(r#"{"type":"list_sessions"}"#, RpcCommand::ListSessions; "list sessions")]
    #[test_case(
        r#"{"type":"resume_session","session_id":"sess-abc"}"#,
        RpcCommand::ResumeSession { session_id: "sess-abc".to_string() };
        "resume session"
    )]
    #[test_case(r#"{"type":"fork_session"}"#, RpcCommand::ForkSession { node_id: None }; "fork session")]
    #[test_case(r#"{"type":"get_node_info"}"#, RpcCommand::GetNodeInfo; "get node info")]
    #[test_case(
        r#"{"type":"create_session","workspace":"/tmp/repo"}"#,
        RpcCommand::CreateSession { workspace: Some("/tmp/repo".to_string()) };
        "create session"
    )]
    #[test_case(
        r#"{"type":"auth_login","provider":"antigravity"}"#,
        RpcCommand::AuthLogin { provider: "antigravity".to_string() };
        "auth login"
    )]
    #[test_case(
        r#"{"type":"auth_input","interaction_id":"int-1","secret_value":"tok-123"}"#,
        RpcCommand::AuthInput {
            interaction_id: "int-1".to_string(),
            secret_value: Some("tok-123".to_string()),
            selected_option: None,
        };
        "auth input"
    )]
    #[test_case(
        r#"{"type":"set_api_key","provider":"anthropic","api_key":"sk-ant-test"}"#,
        RpcCommand::SetApiKey { provider: "anthropic".to_string(), api_key: "sk-ant-test".to_string() };
        "set api key"
    )]
    fn test_rpc_extended_commands_parsing(json: &str, expected: RpcCommand) {
        let request: RpcRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.command, expected);
    }

    #[test]
    fn test_rpc_node_info_and_auth_events() {
        let node_info = RpcEvent::NodeInfo {
            hostname: "mbp".to_string(),
            os: "macos".to_string(),
            arch: "aarch64".to_string(),
            version: "0.7.1".to_string(),
            active_workspace: Some("/Users/test/repo".to_string()),
            active_branch: Some("main".to_string()),
            status: "idle".to_string(),
        };
        let node_json = serde_json::to_string(&node_info).unwrap();
        assert!(node_json.contains("\"type\":\"node_info\""));
        assert!(node_json.contains("\"hostname\":\"mbp\""));

        let auth_req = RpcEvent::AuthRequest {
            interaction_id: "req-1".to_string(),
            provider: "claude".to_string(),
            auth_url: Some("https://claude.ai/oauth".to_string()),
            instructions: None,
            user_code: None,
            prompt: None,
            is_secret: None,
            options: None,
        };
        let auth_json = serde_json::to_string(&auth_req).unwrap();
        assert!(auth_json.contains("\"type\":\"auth_request\""));
        assert!(auth_json.contains("\"provider\":\"claude\""));

        let auth_comp = RpcEvent::AuthComplete {
            provider: "claude".to_string(),
            success: true,
            error: None,
        };
        let comp_json = serde_json::to_string(&auth_comp).unwrap();
        assert_eq!(
            comp_json,
            r#"{"type":"auth_complete","provider":"claude","success":true}"#
        );
    }

    #[test]
    fn test_rpc_usage_update_event() {
        let event = RpcEvent::UsageUpdate {
            input_tokens: Some(1200),
            output_tokens: Some(300),
            cache_read_tokens: Some(500),
            cache_write_tokens: None,
            total_cost: Some(0.015),
            context_percent: Some(6.0),
            context_window: Some(200_000),
            tokens_per_second: Some(42.5),
            quota: Some("85% (3h20m)".to_string()),
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("\"type\":\"usage_update\""));
        assert!(json.contains("\"input_tokens\":1200"));
        assert!(json.contains("\"tokens_per_second\":42.5"));
        assert!(json.contains("\"quota\":\"85% (3h20m)\""));

        let deserialized: RpcEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, event);
    }

    #[test]
    fn test_rpc_tool_approval_aliases() {
        let json = r#"{"type":"approval_required","approval_id":"appr-1","tool":"bash","arguments":{"cmd":"ls"}}"#;
        let event: RpcEvent = serde_json::from_str(json).unwrap();
        assert!(
            matches!(event, RpcEvent::ToolApprovalRequest { approval_id, tool, .. } if approval_id == "appr-1" && tool == "bash")
        );

        let resolved_json = r#"{"type":"approval_resolved","approval_id":"appr-1","decision":"allow"}"#;
        let resolved_event: RpcEvent = serde_json::from_str(resolved_json).unwrap();
        assert!(
            matches!(resolved_event, RpcEvent::ToolApprovalResolved { approval_id, decision } if approval_id == "appr-1" && decision.as_deref() == Some("allow"))
        );
    }
}
