//! Antigravity's fallback catalog (it has no public model-list API) and context descriptions.

use super::DiscoveredModel;

pub(crate) fn format_context_desc(model_id: &str) -> String {
    format_context_tokens(rho_harness_core::tokens::context_window_size(model_id))
}

pub fn format_context_tokens(ctx: usize) -> String {
    if ctx.is_power_of_two() {
        if ctx >= 1024 * 1024 {
            format!("{}M ctx", ctx / (1024 * 1024))
        } else {
            format!("{}k ctx", ctx / 1024)
        }
    } else if ctx >= 1_000_000 {
        format!("{}M ctx", ctx / 1_000_000)
    } else {
        format!("{}k ctx", ctx / 1000)
    }
}

fn build_presets(table: &[(&str, &str, &str)]) -> Vec<DiscoveredModel> {
    table
        .iter()
        .map(|&(id, name, desc)| DiscoveredModel::new(id, name, desc))
        .collect()
}

const ANTIGRAVITY_PRESETS: &[(&str, &str, &str)] = &[
    ("claude-opus-5-5", "Claude Opus 5.5", "1M ctx · deep reasoning"),
    ("claude-sonnet-5-5", "Claude Sonnet 5.5", "1M ctx · reasoning"),
    ("gemini-4-neon", "Gemini 4 Neon", "1M ctx · frontier coding"),
    ("gemini-4-carbon", "Gemini 4 Carbon", "1M ctx · deepest reasoning"),
    ("gemini-4-hydrogen", "Gemini 4 Hydrogen", "1M ctx · fast"),
    ("gemini-3.8-flash", "Gemini 3.8 Flash", "1M ctx · fast"),
    ("gemini-3.5-flash-lite", "Gemini 3.5 Flash Lite", "1M ctx · fast"),
    ("gemini-3-flash", "Gemini 3 Flash", "1M ctx · fast"),
];

pub fn antigravity_preset_models() -> Vec<DiscoveredModel> {
    super::antigravity::sort_models_newest_first(build_presets(ANTIGRAVITY_PRESETS))
}
