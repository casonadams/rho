use std::sync::LazyLock;

use crate::model::{AssistantContent, ChatMessage, ReasoningContent, ToolResultContent, UserContent};

pub mod cut_point;
pub mod memo;

#[cfg(test)]
mod tests;

pub use cut_point::{
    find_node_token_cut_point, find_token_cut_point, is_tool_result_message, is_user_turn_start, message_position_at,
};
pub use memo::{DEFAULT_CACHE_CAPACITY, MessageTokenCache, hash_message};

pub const ESTIMATED_IMAGE_TOKENS: usize = 1200;
pub const DEFAULT_TOKEN_OVERHEAD_PER_MESSAGE: usize = 4;
pub const DEFAULT_RESERVE_TOKENS: usize = 16_384;
pub const DEFAULT_KEEP_RECENT_TOKENS: usize = 20_000;

const MODEL_CONTEXT_WINDOWS: &[(&[&str], usize)] = &[
    (&["gemini-1.5-pro", "gemini-2.5-pro"], 2_000_000),
    (&["gemini"], 1_000_000),
    (&["astra"], 1_050_000),
    (
        &["sonnet", "opus", "fable", "mythos", "haiku-5", "haiku 5", "haiku.5"],
        1_000_000,
    ),
    (
        &[
            "gpt-5.6",
            "gpt-6.1-sol",
            "gpt-6-sol",
            "gpt-6-terra",
            "gpt-6-luna",
            "luna",
            "terra",
            "sol",
        ],
        372_000,
    ),
    (&["gpt-5.4", "gpt-5.5"], 272_000),
    (&["claude", "haiku", "o1", "o3", "o4-mini"], 200_000),
    (
        &["gpt-4", "gpt-4o", "chatgpt-4o", "deepseek", "qwen", "mistral", "llama"],
        128_000,
    ),
];

pub fn context_window_size_for_provider(model: &str, provider: &str) -> usize {
    let lower = model.to_ascii_lowercase();
    if lower.starts_with("gpt-6") {
        if provider.eq_ignore_ascii_case("openai") {
            return 1_050_000;
        }
        if provider.eq_ignore_ascii_case("chatgpt") {
            return chatgpt_gpt_6_window(&lower);
        }
    }
    if lower.contains("astra") {
        return 128_000;
    }
    context_window_size(model)
}

fn chatgpt_gpt_6_window(lower: &str) -> usize {
    match lower {
        "gpt-6.2-sol" | "gpt-6.1-sol" | "gpt-6.1-terra" => 500_000,
        _ => 272_000,
    }
}

pub fn context_window_size(model: &str) -> usize {
    let lower = model.to_lowercase();
    let tokens = model_tokens(&lower);
    MODEL_CONTEXT_WINDOWS
        .iter()
        .find(|(patterns, _)| patterns.iter().any(|pattern| contains_token_sequence(&tokens, pattern)))
        .map_or(128_000, |&(_, window)| window)
}

fn model_tokens(lower: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    for word in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
        let bytes = word.as_bytes();
        let mut start = 0;
        for i in 1..bytes.len() {
            if bytes[i].is_ascii_digit() != bytes[i - 1].is_ascii_digit() {
                tokens.push(&word[start..i]);
                start = i;
            }
        }
        if start < word.len() {
            tokens.push(&word[start..]);
        }
    }
    tokens
}

fn contains_token_sequence(tokens: &[&str], pattern: &str) -> bool {
    let needle = model_tokens(pattern);
    !needle.is_empty() && tokens.windows(needle.len()).any(|window| window == needle.as_slice())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ContextTokenStats {
    pub total_tokens: usize,
    pub usage_anchor_tokens: usize,
    pub trailing_estimated_tokens: usize,
}

pub fn calculate_context_tokens(
    messages: &[ChatMessage],
    last_usage_anchor: Option<(usize, usize)>,
    model: &str,
) -> ContextTokenStats {
    context_tokens_with(messages, last_usage_anchor, |tail| {
        estimate_messages_tokens(tail, model)
    })
}

fn context_tokens_with(
    messages: &[ChatMessage],
    last_usage_anchor: Option<(usize, usize)>,
    estimate: impl FnOnce(&[ChatMessage]) -> usize,
) -> ContextTokenStats {
    if let Some((anchor_idx, anchor_tokens)) = last_usage_anchor
        && anchor_idx < messages.len()
    {
        let trailing_estimated = estimate(&messages[anchor_idx + 1..]);
        ContextTokenStats {
            total_tokens: anchor_tokens.saturating_add(trailing_estimated),
            usage_anchor_tokens: anchor_tokens,
            trailing_estimated_tokens: trailing_estimated,
        }
    } else {
        let estimated = estimate(messages);
        ContextTokenStats {
            total_tokens: estimated,
            usage_anchor_tokens: 0,
            trailing_estimated_tokens: estimated,
        }
    }
}

static CL100K_BPE: LazyLock<Option<tiktoken_rs::CoreBPE>> = LazyLock::new(|| tiktoken_rs::cl100k_base().ok());
static O200K_BPE: LazyLock<Option<tiktoken_rs::CoreBPE>> = LazyLock::new(|| tiktoken_rs::o200k_base().ok());

const O200K_PATTERNS: &[&str] = &["gpt-4o", "gpt-5", "gpt-6", "luna", "terra", "sol"];

fn is_o200k_model(lower: &str) -> bool {
    let tokens = model_tokens(lower);
    if O200K_PATTERNS
        .iter()
        .any(|pattern| contains_token_sequence(&tokens, pattern))
    {
        return true;
    }
    lower
        .split(['/', ':', '_'])
        .any(|segment| segment.starts_with("o1") || segment.starts_with("o3"))
}

fn bpe_for_lower_model(lower: &str) -> Option<&'static tiktoken_rs::CoreBPE> {
    if is_o200k_model(lower) {
        O200K_BPE.as_ref().or(CL100K_BPE.as_ref())
    } else {
        CL100K_BPE.as_ref().or(O200K_BPE.as_ref())
    }
}

fn is_claude_model(lower: &str) -> bool {
    lower.contains("claude") || lower.contains("sonnet") || lower.contains("opus") || lower.contains("haiku")
}

#[derive(Copy, Clone)]
enum ModelTokenizer {
    Claude(&'static tiktoken_rs::CoreBPE),
    ClaudeChars,
    Bpe(&'static tiktoken_rs::CoreBPE),
    Chars,
}

impl ModelTokenizer {
    fn for_model(model: &str) -> Self {
        let lower = model.to_lowercase();
        if is_claude_model(&lower) {
            CL100K_BPE.as_ref().map_or(Self::ClaudeChars, Self::Claude)
        } else if let Some(bpe) = bpe_for_lower_model(&lower) {
            Self::Bpe(bpe)
        } else {
            Self::Chars
        }
    }

    fn count(self, text: &str) -> usize {
        if text.is_empty() {
            return 0;
        }
        match self {
            Self::Claude(bpe) => {
                let base = bpe.encode_with_special_tokens(text).len();
                base.saturating_mul(115).div_ceil(100)
            }
            Self::ClaudeChars => {
                let chars = text.chars().count();
                chars.saturating_mul(10).div_ceil(35)
            }
            Self::Bpe(bpe) => bpe.encode_with_special_tokens(text).len(),
            Self::Chars => estimate_char_tokens(text),
        }
    }
}

pub fn estimate_text_tokens(text: &str, model: &str) -> usize {
    ModelTokenizer::for_model(model).count(text)
}

pub fn estimate_char_tokens(text: &str) -> usize {
    let chars = text.chars().count();
    chars.div_ceil(4)
}

fn estimate_tool_result_content_tokens(c: &ToolResultContent, tokenizer: ModelTokenizer) -> usize {
    match c {
        ToolResultContent::Text(text) => tokenizer.count(&text.text),
        ToolResultContent::Image(_) => ESTIMATED_IMAGE_TOKENS,
        ToolResultContent::Json { value } => tokenizer.count(&value.to_string()),
    }
}

fn estimate_user_content_tokens(item: &UserContent, tokenizer: ModelTokenizer) -> usize {
    match item {
        UserContent::Text(text) => tokenizer.count(&text.text),
        UserContent::Image(_) => ESTIMATED_IMAGE_TOKENS,
        UserContent::ToolResult(result) => result
            .content
            .iter()
            .map(|c| estimate_tool_result_content_tokens(c, tokenizer))
            .sum(),
    }
}

fn estimate_assistant_content_tokens_with(item: &AssistantContent, tokenizer: ModelTokenizer) -> usize {
    match item {
        AssistantContent::Text(text) => tokenizer.count(&text.text),
        AssistantContent::ToolCall(call) => {
            let name_tokens = tokenizer.count(&call.function.name);
            let args_str: std::borrow::Cow<'_, str> = match &call.function.arguments {
                serde_json::Value::String(s) if !s.contains('\n') => std::borrow::Cow::Borrowed(s.as_str()),
                serde_json::Value::String(s) => serde_json::from_str::<serde_json::Value>(s)
                    .ok()
                    .and_then(|val| serde_json::to_string(&val).ok())
                    .map_or_else(|| std::borrow::Cow::Borrowed(s.as_str()), std::borrow::Cow::Owned),
                other => std::borrow::Cow::Owned(serde_json::to_string(other).unwrap_or_default()),
            };
            let arg_tokens = tokenizer.count(&args_str);
            name_tokens.saturating_add(arg_tokens)
        }
        AssistantContent::Reasoning(r) => {
            let mut total = 0usize;
            for c in &r.content {
                match c {
                    ReasoningContent::Text { text, .. } => {
                        total = total.saturating_add(tokenizer.count(text));
                    }
                    ReasoningContent::Summary(s) => {
                        total = total.saturating_add(tokenizer.count(s));
                    }
                    ReasoningContent::Redacted { data } => {
                        total = total.saturating_add(tokenizer.count(data));
                    }
                    ReasoningContent::Encrypted(e) => {
                        total = total.saturating_add(tokenizer.count(e));
                    }
                }
            }
            total
        }
        AssistantContent::Image(_) => ESTIMATED_IMAGE_TOKENS,
    }
}

pub fn estimate_message_tokens(message: &ChatMessage, model: &str) -> usize {
    estimate_message_tokens_with(message, ModelTokenizer::for_model(model))
}

fn estimate_message_tokens_with(message: &ChatMessage, tokenizer: ModelTokenizer) -> usize {
    let mut tokens = DEFAULT_TOKEN_OVERHEAD_PER_MESSAGE;
    match message {
        ChatMessage::System { content } => {
            tokens = tokens.saturating_add(tokenizer.count(content));
        }
        ChatMessage::User { content } => {
            for item in content {
                tokens = tokens.saturating_add(estimate_user_content_tokens(item, tokenizer));
            }
        }
        ChatMessage::Assistant { content, .. } => {
            for item in content {
                tokens = tokens.saturating_add(estimate_assistant_content_tokens_with(item, tokenizer));
            }
        }
    }
    tokens
}

pub fn estimate_messages_tokens(messages: &[ChatMessage], model: &str) -> usize {
    let tokenizer = ModelTokenizer::for_model(model);
    messages
        .iter()
        .map(|msg| estimate_message_tokens_with(msg, tokenizer))
        .sum()
}

pub fn estimate_each_message_tokens(messages: &[ChatMessage], model: &str) -> Vec<usize> {
    let tokenizer = ModelTokenizer::for_model(model);
    messages
        .iter()
        .map(|msg| estimate_message_tokens_with(msg, tokenizer))
        .collect()
}
