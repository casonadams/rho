use super::protocol::{text_content, update};
use rho_harness_core::locking::lock;
use rho_harness_core::presentation::Presenter;
use rho_harness_core::presentation::activity::ActivityToken;
use rho_harness_core::presentation::stream::ToolStreamPort;
use rho_harness_core::presentation::types::{SessionStatus, ToolLine, WelcomeDisplay};
use serde_json::{Value, json};
use std::sync::Mutex;
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

pub(super) struct AcpPresenter {
    session_id: String,
    updates: UnboundedSender<Value>,
    tools: Mutex<Vec<ActiveTool>>,
}

struct ActiveTool {
    id: Uuid,
    name: String,
    arguments: Value,
}

impl AcpPresenter {
    pub(super) fn new(session_id: String, updates: UnboundedSender<Value>) -> Self {
        Self {
            session_id,
            updates,
            tools: Mutex::default(),
        }
    }

    fn emit(&self, event: Value) {
        let _ = self.updates.send(update(&self.session_id, event));
    }

    fn tool_started(&self, name: &str, arguments: &Value) -> Uuid {
        let id = Uuid::new_v4();
        self.emit(json!({
            "sessionUpdate": "tool_call", "toolCallId": id, "title": name, "name": name,
            "status": "in_progress", "rawInput": arguments
        }));
        id
    }

    pub(super) fn finish_pending_tools(&self, message: &str) {
        for tool in lock(&self.tools).drain(..) {
            self.tool_finished(tool.id, "failed", message.to_owned());
        }
    }

    fn tool_finished(&self, id: Uuid, status: &str, output: String) {
        self.emit(json!({
            "sessionUpdate": "tool_call_update", "toolCallId": id, "status": status,
            "content": [{"type": "content", "content": text_content(output)}]
        }));
    }
}

impl Presenter for AcpPresenter {
    fn write_output(&self, text: &str) {
        if !text.trim().is_empty() {
            self.print_token(text);
        }
    }

    fn print_welcome(&self, _: &WelcomeDisplay) {}
    fn print_session_status(&self, _: &SessionStatus) {}
    fn print_user_block(&self, _: &str) {}
    fn print_thinking_token(&self, _: &str) {}
    fn flush(&self) {}

    fn print_notice(&self, text: &str) {
        self.write_output(text);
    }

    fn print_token(&self, token: &str) {
        self.emit(json!({"sessionUpdate": "agent_message_chunk", "content": text_content(token.to_owned())}));
    }

    fn finish_tool_line(&self, line: ToolLine) {
        let mut tools = lock(&self.tools);
        let id = tools
            .iter()
            .position(|tool| tool.name == line.name && tool.arguments == line.arguments)
            .map(|index| tools.remove(index).id)
            .unwrap_or_else(|| self.tool_started(&line.name, &line.arguments));
        let status = if line.is_error { "failed" } else { "completed" };
        self.tool_finished(id, status, line.output);
    }

    fn has_interactive_ui(&self) -> bool {
        false
    }

    fn start_spinner(&self, _: &str) -> ActivityToken {
        ActivityToken::default()
    }

    fn start_tool_spinner(&self, _: &str, _: &Value) -> ActivityToken {
        ActivityToken::default()
    }

    fn start_tool_run(&self, name: &str, arguments: &Value) {
        let mut tools = lock(&self.tools);
        tools.push(ActiveTool {
            id: self.tool_started(name, arguments),
            name: name.to_owned(),
            arguments: arguments.clone(),
        });
    }

    fn stream_port(&self) -> ToolStreamPort {
        ToolStreamPort::default()
    }
}
