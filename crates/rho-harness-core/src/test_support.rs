use crate::model::{AssistantContent, ChatMessage, ToolCall, ToolFunction};
pub(crate) use rho_test_support::TestDir;

pub(crate) fn temp_dir() -> TestDir {
    TestDir::with_prefix("rho_test_")
}

pub(crate) fn write_file(path: &std::path::Path, contents: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

pub(crate) fn tool_call(id: impl Into<String>, name: &str, args: serde_json::Value) -> AssistantContent {
    AssistantContent::ToolCall(ToolCall::new(id, ToolFunction::new(name, args)))
}

pub(crate) fn assistant_with(content: Vec<AssistantContent>) -> ChatMessage {
    ChatMessage::Assistant { id: None, content }
}
