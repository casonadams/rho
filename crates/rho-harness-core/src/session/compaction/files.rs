use std::collections::BTreeSet;

use crate::model::{AssistantContent, ChatMessage, ToolCall};
use serde_json::Value;

use super::types::CompactionDetails;

pub fn normalize_path(path: &str) -> String {
    let trimmed = path.trim();
    let stripped = trimmed.strip_prefix("./").unwrap_or(trimmed);
    stripped.to_string()
}

pub(super) fn tool_call_arg(arguments: &Value, pick: fn(&Value) -> Option<&str>) -> Option<String> {
    match arguments {
        Value::Object(_) => pick(arguments).map(str::to_string),
        Value::String(s) => serde_json::from_str::<Value>(s)
            .ok()
            .and_then(|val| tool_call_arg(&val, pick)),
        _ => None,
    }
}

pub(super) fn extract_path(arguments: &Value) -> Option<String> {
    tool_call_arg(arguments, |args| {
        crate::args::target_path(args).or_else(|| args.get("file")?.as_str())
    })
}

fn is_read_tool(name: &str) -> bool {
    name == "read" || name.ends_with(":read")
}

pub(super) fn is_write_or_edit_tool(name: &str) -> bool {
    name == "write" || name.ends_with(":write") || name == "edit" || name.ends_with(":edit")
}

fn populate_prior_files(
    prior: Option<&CompactionDetails>,
    read_set: &mut BTreeSet<String>,
    modified_set: &mut BTreeSet<String>,
) {
    let Some(prior) = prior else {
        return;
    };
    for file in &prior.read_files {
        let norm = normalize_path(file);
        if !norm.is_empty() {
            read_set.insert(norm);
        }
    }
    for file in &prior.modified_files {
        let norm = normalize_path(file);
        if !norm.is_empty() {
            modified_set.insert(norm);
        }
    }
}

fn process_tool_call_file_op(call: &ToolCall, read_set: &mut BTreeSet<String>, modified_set: &mut BTreeSet<String>) {
    let name = call.function.name.as_str();
    let Some(raw_path) = extract_path(&call.function.arguments) else {
        return;
    };
    let norm = normalize_path(&raw_path);
    if norm.is_empty() {
        return;
    }
    if is_write_or_edit_tool(name) {
        modified_set.insert(norm);
    } else if is_read_tool(name) {
        read_set.insert(norm);
    }
}

fn process_message_file_ops(msg: &ChatMessage, read_set: &mut BTreeSet<String>, modified_set: &mut BTreeSet<String>) {
    let ChatMessage::Assistant { content, .. } = msg else {
        return;
    };
    for item in content {
        if let AssistantContent::ToolCall(call) = item {
            process_tool_call_file_op(call, read_set, modified_set);
        }
    }
}

pub fn extract_file_ops(messages: &[ChatMessage], prior: Option<&CompactionDetails>) -> CompactionDetails {
    let mut read_set = BTreeSet::new();
    let mut modified_set = BTreeSet::new();

    populate_prior_files(prior, &mut read_set, &mut modified_set);
    for msg in messages {
        process_message_file_ops(msg, &mut read_set, &mut modified_set);
    }
    for file in &modified_set {
        read_set.remove(file);
    }

    CompactionDetails {
        read_files: read_set.into_iter().collect(),
        modified_files: modified_set.into_iter().collect(),
    }
}

pub fn render_file_lists_xml(details: &CompactionDetails) -> String {
    let mut blocks = Vec::new();

    if !details.read_files.is_empty() {
        let mut block = String::from("<read-files>\n");
        for file in &details.read_files {
            block.push_str(file);
            block.push('\n');
        }
        block.push_str("</read-files>");
        blocks.push(block);
    }

    if !details.modified_files.is_empty() {
        let mut block = String::from("<modified-files>\n");
        for file in &details.modified_files {
            block.push_str(file);
            block.push('\n');
        }
        block.push_str("</modified-files>");
        blocks.push(block);
    }

    blocks.join("\n\n")
}
