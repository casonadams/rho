use rho_harness_core::thinking::ThinkingLevel;
use serde_json::{Value, json};

/// Normalized thinking effort: off/minimal/low/medium/high/xhigh. rho's max
/// maps to xhigh (the finest level advertised by Antigravity Gemini 4 models).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effort {
    Off,
    Minimal,
    Low,
    Medium,
    High,
    XHigh,
}

impl Effort {
    pub fn from_thinking_level(level: ThinkingLevel) -> Self {
        match level.concrete_or_default() {
            ThinkingLevel::Off => Self::Off,
            ThinkingLevel::Minimal => Self::Minimal,
            ThinkingLevel::Low => Self::Low,
            ThinkingLevel::Medium | ThinkingLevel::Auto => Self::Medium,
            ThinkingLevel::High => Self::High,
            ThinkingLevel::XHigh | ThinkingLevel::Max => Self::XHigh,
        }
    }

    pub fn parse(level: Option<&str>) -> Self {
        Self::from_thinking_level(ThinkingLevel::from_setting(level))
    }
}

/// Public selectable model ids + thinking effort → backend runtime ids.
/// Static table mirroring Antigravity's `groupedModels` routing; unknown ids
/// (including already-runtime ids like `gemini-4-neon-high`) pass through untouched.
pub fn resolve_runtime_model(public_id: &str, effort: Effort) -> String {
    match (public_id, effort) {
        (family @ ("gemini-4-neon" | "gemini-4-hydrogen"), effort) => {
            format!("{family}-{}", xhigh_level_suffix(effort))
        }
        (family @ ("gemini-4-carbon" | "claude-opus-5-5" | "claude-sonnet-5-5"), effort) => {
            format!("{family}-{}", level_suffix(effort))
        }
        ("gemini-3.8-flash", _) => "gemini-3.8-flash-tiered".to_string(),
        ("claude-opus-4-6", _) => "claude-opus-4-6-thinking".to_string(),
        ("gpt-oss-120b", _) => "gpt-oss-120b-medium".to_string(),
        ("gemini-3.5-flash", Effort::High | Effort::XHigh) => "gemini-3-flash-agent".to_string(),
        ("gemini-3.5-flash", Effort::Medium) => "gemini-3.5-flash-low".to_string(),
        ("gemini-3.5-flash", _) => "gemini-3.5-flash-extra-low".to_string(),
        ("gemini-3.1-pro", Effort::High | Effort::XHigh) => "gemini-pro-agent".to_string(),
        ("gemini-3.1-pro", _) => "gemini-3.1-pro-low".to_string(),
        (family @ ("gemini-3.7-flash" | "gemini-3.6-flash"), effort) => {
            format!("{family}-{}", level_suffix(effort))
        }
        (other, _) => other.to_string(),
    }
}

pub(crate) fn level_suffix(effort: Effort) -> &'static str {
    match effort {
        Effort::Medium => "medium",
        Effort::High | Effort::XHigh => "high",
        _ => "low",
    }
}

fn xhigh_level_suffix(effort: Effort) -> &'static str {
    match effort {
        Effort::XHigh => "xhigh",
        other => level_suffix(other),
    }
}

/// Collapse a runtime id into its public family id + advertised thinking
/// level (pi parity: tiered variants and agent aliases fold into one family).
/// Suffix order matters: compound `tiered-*` and `extra-*` must be stripped
/// before plain `low`/`medium`/`high`/`xhigh`/`tiered`.
pub fn collapse_runtime_id(runtime: &str) -> (String, Option<Effort>) {
    match runtime {
        "gemini-3-flash-agent" => return ("gemini-3.5-flash".to_string(), Some(Effort::High)),
        "gemini-pro-agent" => return ("gemini-3.1-pro".to_string(), Some(Effort::High)),
        _ => {}
    }
    for (suffix, level) in [
        ("tiered-xhigh", Some(Effort::XHigh)),
        ("tiered-high", Some(Effort::High)),
        ("tiered-medium", Some(Effort::Medium)),
        ("tiered-low", Some(Effort::Low)),
        ("extra-low", Some(Effort::Low)),
        ("extra-high", Some(Effort::XHigh)),
        ("thinking", Some(Effort::High)),
        ("minimal", Some(Effort::Minimal)),
        ("medium", Some(Effort::Medium)),
        ("xhigh", Some(Effort::XHigh)),
        ("high", Some(Effort::High)),
        ("low", Some(Effort::Low)),
        ("tiered", None),
    ] {
        if let Some(base) = runtime.strip_suffix(suffix)
            && base.ends_with('-')
        {
            return (base.trim_end_matches('-').to_string(), level);
        }
    }
    (runtime.to_string(), None)
}

pub fn is_gemini_4(runtime_model: &str) -> bool {
    runtime_model.starts_with("gemini-4")
}

/// Next-generation fallback when a runtime id 404s.
pub fn fallback_runtime_model(runtime: &str) -> Option<String> {
    if let Some(base) = runtime.strip_suffix("-xhigh") {
        return Some(format!("{base}-high"));
    }
    if is_gemini_4(runtime) {
        return Some("gemini-3.8-flash-tiered".to_string());
    }
    if runtime.starts_with("gemini-3.8-flash-") && runtime != "gemini-3.8-flash-tiered" {
        return Some("gemini-3.8-flash-tiered".to_string());
    }
    if runtime == "gemini-3.8-flash" {
        return Some("gemini-3.8-flash-tiered".to_string());
    }
    if let Some(rest) = runtime.strip_prefix("gemini-3.7-flash-") {
        return Some(format!("gemini-3.6-flash-{rest}"));
    }
    if runtime == "gemini-3.7-flash" {
        return Some("gemini-3.6-flash-low".to_string());
    }
    None
}

pub fn max_output_tokens_cap(runtime: &str) -> u64 {
    if runtime.starts_with("claude-") {
        64000
    } else if runtime.starts_with("gpt-oss-") {
        32768
    } else if runtime.starts_with("gemini-") {
        65535
    } else {
        8192
    }
}

/// Verified backend caps per runtime id; requesting more returns 400.
pub fn cap_max_tokens(runtime: &str, requested: Option<u64>) -> u64 {
    let cap = max_output_tokens_cap(runtime);
    requested.map(|t| t.min(cap)).unwrap_or(cap)
}

pub fn gemini_requires_thought_signature(runtime: &str) -> bool {
    let Some(rest) = runtime.strip_prefix("gemini-") else {
        return false;
    };
    let major: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    major.parse::<u32>().map(|v| v >= 3).unwrap_or(true)
}

pub fn needs_function_call_id(runtime: &str) -> bool {
    runtime.starts_with("claude-") || runtime.starts_with("gpt-oss-")
}

pub fn sanitize_tool_call_id(id: &str) -> String {
    let cleaned: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    cleaned.chars().take(64).collect()
}

/// Model enum labels the backend expects for runtime ids.
pub fn model_enum_label(runtime: &str) -> Option<&'static str> {
    match runtime {
        // Gemini 4 Neon
        "gemini-4-neon" | "gemini-4-neon-high" => Some("MODEL_PLACEHOLDER_M532"),
        "gemini-4-neon-medium" => Some("MODEL_PLACEHOLDER_M533"),
        "gemini-4-neon-low" => Some("MODEL_PLACEHOLDER_M534"),
        "gemini-4-neon-xhigh" => Some("MODEL_PLACEHOLDER_M535"),
        // Gemini 4 Carbon
        "gemini-4-carbon" | "gemini-4-carbon-high" => Some("MODEL_PLACEHOLDER_M427"),
        "gemini-4-carbon-medium" => Some("MODEL_PLACEHOLDER_M437"),
        "gemini-4-carbon-low" => Some("MODEL_PLACEHOLDER_M438"),
        // Gemini 4 Hydrogen
        "gemini-4-hydrogen" | "gemini-4-hydrogen-high" => Some("MODEL_PLACEHOLDER_M525"),
        "gemini-4-hydrogen-medium" => Some("MODEL_PLACEHOLDER_M526"),
        "gemini-4-hydrogen-low" => Some("MODEL_PLACEHOLDER_M527"),
        "gemini-4-hydrogen-xhigh" => Some("MODEL_PLACEHOLDER_M528"),
        "gemini-4-hydrogen-tiered-high" => Some("MODEL_PLACEHOLDER_M530"),
        "gemini-4-hydrogen-tiered-xhigh" => Some("MODEL_PLACEHOLDER_M531"),
        "gemini-4-hydrogen-sonar" => Some("MODEL_PLACEHOLDER_M578"),
        // Gemini 3.8 Flash
        "gemini-3.8-flash-high" => Some("MODEL_PLACEHOLDER_M318"),
        "gemini-3.8-flash-medium" => Some("MODEL_PLACEHOLDER_M319"),
        "gemini-3.8-flash-low" => Some("MODEL_PLACEHOLDER_M320"),
        "gemini-3.8-flash" | "gemini-3.8-flash-tiered" => Some("MODEL_PLACEHOLDER_M322"),
        // Gemini 3.7 Flash
        "gemini-3.7-flash" | "gemini-3.7-flash-high" => Some("MODEL_PLACEHOLDER_M298"),
        "gemini-3.7-flash-medium" => Some("MODEL_PLACEHOLDER_M299"),
        "gemini-3.7-flash-low" => Some("MODEL_PLACEHOLDER_M300"),
        "gemini-3.7-flash-tiered" => Some("MODEL_PLACEHOLDER_M301"),
        // Gemini 3.6 Flash
        "gemini-3.6-flash" | "gemini-3.6-flash-high" => Some("MODEL_PLACEHOLDER_M71"),
        "gemini-3.6-flash-medium" => Some("MODEL_PLACEHOLDER_M72"),
        "gemini-3.6-flash-low" => Some("MODEL_PLACEHOLDER_M73"),
        "gemini-3.6-flash-tiered" => Some("MODEL_PLACEHOLDER_M196"),
        // Gemini 3.5 / 3.1 / 3 / 2.5 Flash
        "gemini-3.5-flash" | "gemini-3.5-flash-low" => Some("MODEL_PLACEHOLDER_M20"),
        "gemini-3.5-flash-extra-low" => Some("MODEL_PLACEHOLDER_M187"),
        "gemini-3.5-flash-lite" => Some("MODEL_PLACEHOLDER_M198"),
        "gemini-3-flash" => Some("MODEL_PLACEHOLDER_M18"),
        "gemini-3-flash-agent" => Some("MODEL_PLACEHOLDER_M84"),
        "gemini-3.1-flash-lite" => Some("MODEL_PLACEHOLDER_M50"),
        "gemini-2.5-flash" => Some("MODEL_GOOGLE_GEMINI_2_5_FLASH"),
        "gemini-2.5-flash-lite" => Some("MODEL_GOOGLE_GEMINI_2_5_FLASH_LITE"),
        "gemini-2.5-flash-thinking" => Some("MODEL_GOOGLE_GEMINI_2_5_FLASH_THINKING"),
        // Gemini 3.1 Pro
        "gemini-3.1-pro" | "gemini-3.1-pro-low" => Some("MODEL_PLACEHOLDER_M36"),
        "gemini-3.1-pro-high" => Some("MODEL_PLACEHOLDER_M37"),
        "gemini-pro-agent" => Some("MODEL_PLACEHOLDER_M16"),
        // Claude 5.5
        "claude-opus-5-5-low" => Some("MODEL_PLACEHOLDER_M400"),
        "claude-opus-5-5-medium" => Some("MODEL_PLACEHOLDER_M401"),
        "claude-opus-5-5" | "claude-opus-5-5-high" => Some("MODEL_PLACEHOLDER_M402"),
        "claude-sonnet-5-5-low" => Some("MODEL_PLACEHOLDER_M403"),
        "claude-sonnet-5-5-medium" => Some("MODEL_PLACEHOLDER_M404"),
        "claude-sonnet-5-5" | "claude-sonnet-5-5-high" => Some("MODEL_PLACEHOLDER_M405"),
        // Claude 4.6
        "claude-sonnet-4-6" => Some("MODEL_PLACEHOLDER_M35"),
        "claude-opus-4-6" | "claude-opus-4-6-thinking" => Some("MODEL_PLACEHOLDER_M26"),
        // GPT-OSS
        "gpt-oss-120b" | "gpt-oss-120b-medium" => Some("MODEL_OPENAI_GPT_OSS_120B_MEDIUM"),
        _ => None,
    }
}

/// True when the runtime family wants the Claude interleaved-thinking beta
/// header enabled for the effort.
pub fn wants_claude_thinking_header(runtime_model: &str, effort: Effort) -> bool {
    effort != Effort::Off && runtime_model.starts_with("claude-")
}

/// Gemini/Claude/GPT-OSS thinkingConfig for the effort (pi-antigravity parity).
/// All supported models send integer `thinkingBudget` matching Cloud Code Assist's
/// official wire protocol.
fn gemini_thinking_budget(model: &str, effort: Effort) -> i64 {
    if model.starts_with("gemini-3.5-flash") || model == "gemini-3-flash-agent" {
        match effort {
            Effort::High | Effort::XHigh => 10_000,
            Effort::Medium => 4_000,
            _ => 1_000,
        }
    } else if model.starts_with("gemini-3.1-pro") || model == "gemini-pro-agent" {
        match effort {
            Effort::High | Effort::XHigh => 10_001,
            _ => 1_001,
        }
    } else {
        match effort {
            Effort::High | Effort::XHigh => -1,
            Effort::Medium => 4_000,
            _ => 1_000,
        }
    }
}

pub fn thinking_config(runtime_model: &str, effort: Effort) -> Value {
    if !runtime_model.starts_with("gemini-") {
        return Value::Null;
    }
    if is_gemini_4(runtime_model) {
        let level = match effort {
            Effort::High | Effort::XHigh => "HIGH",
            Effort::Low | Effort::Minimal | Effort::Off => "LOW",
            _ if runtime_model.contains("cyber") => "HIGH",
            _ => "MEDIUM",
        };
        return json!({ "thinkingLevel": level });
    }
    if effort == Effort::Off {
        return json!({ "includeThoughts": false, "thinkingBudget": 0 });
    }
    let thinking_budget = gemini_thinking_budget(runtime_model, effort);
    json!({ "includeThoughts": true, "thinkingBudget": thinking_budget })
}
