use clap::Parser;
use std::path::PathBuf;

/// Accepts any thinking level and keeps its canonical name (`off` included, so it can override).
fn parse_thinking_level(value: &str) -> Result<String, String> {
    crate::thinking::ThinkingLevel::parse_setting(value).map(|setting| setting.unwrap_or_default())
}

const PATH_LIST_SEPARATOR: char = if cfg!(windows) { ';' } else { ':' };

#[cfg(test)]
mod alignment_tests;
pub mod help;
mod subcommands;
#[cfg(test)]
mod tests;

pub use subcommands::{Commands, McpCommands, WorktreeCommands};

#[derive(Parser, Debug, Clone)]
#[command(
    name = "rho",
    author,
    version = crate::build_info::welcome_version(),
    about = "Minimal agentic coding CLI harness",
    after_help = help::CLI_AFTER_HELP
)]
pub struct Cli {
    /// One-shot prompt to execute
    #[arg(short = 'p', long = "prompt")]
    pub prompt: Option<String>,

    /// Model to use for completions in <provider>/<model> format (e.g. anthropic/claude-3-7-sonnet)
    #[arg(short = 'm', long = "model")]
    pub model: Option<String>,

    /// Use the configured fast/smol model
    #[arg(long = "smol", default_value_t = false)]
    pub smol: bool,

    /// Use the configured deep reasoning/slow model
    #[arg(long = "slow", default_value_t = false)]
    pub slow: bool,

    /// AI provider: API-key, local, or subscription identity (optional/legacy when model includes provider)
    #[arg(long = "provider")]
    pub provider: Option<String>,

    /// Maximum output tokens per model call (provider default when omitted)
    #[arg(long = "max-output-tokens", env = "AI_MAX_OUTPUT_TOKENS")]
    pub max_output_tokens: Option<u64>,

    /// Maximum model calls per agent run
    #[arg(long = "max-turns", env = "AI_MAX_TURNS")]
    pub max_turns: Option<usize>,

    /// Thinking level: off, minimal, low, medium, high, xhigh, max
    #[arg(long = "thinking", env = "AI_THINKING_LEVEL", value_parser = parse_thinking_level)]
    pub thinking: Option<String>,

    /// Set session display name
    #[arg(short = 'n', long = "name")]
    pub name: Option<String>,

    /// Disable automatic session title generation and terminal titlebar updates
    #[arg(long = "no-title", env = "RHO_NO_TITLE", default_value_t = false)]
    pub no_title: bool,

    /// Additional directory to load lifecycle hooks from (repeatable, additive)
    #[arg(long = "hook-dir", env = "RHO_HOOK_DIR", value_delimiter = PATH_LIST_SEPARATOR)]
    pub hook_dir: Vec<PathBuf>,

    /// Export session to HTML or Markdown file and exit
    #[arg(long = "export")]
    pub export: Option<String>,

    /// Resume a version-2 session by ID, including any pending budget checkpoint
    #[arg(long = "resume")]
    pub resume: Option<String>,

    /// Continue the last session in the current working directory
    #[arg(short = 'c', long = "continue", default_value_t = false)]
    pub r#continue: bool,

    /// Browse and select from previous sessions to resume
    #[arg(short = 'r', long = "resume-picker", default_value_t = false)]
    pub resume_picker: bool,

    /// Execution mode: interactive, rpc, json, or acp
    #[arg(long = "mode", default_value = "interactive", value_parser = ["interactive", "rpc", "json", "acp"])]
    pub mode: String,

    /// Trailing prompt messages or files to run
    #[arg(trailing_var_arg = true)]
    pub message: Vec<String>,

    /// Override base system prompt
    #[arg(long = "system-prompt")]
    pub system_prompt: Option<String>,

    /// Additional instructions to append to the system prompt
    #[arg(long = "append-system-prompt")]
    pub append_system_prompt: Option<String>,

    /// Disable discovery of AGENTS.md, CLAUDE.md, .cursorrules, and saved memory notes
    #[arg(long = "no-context-files", visible_alias = "nc", default_value_t = false)]
    pub no_context_files: bool,

    /// Disable tool permission gating
    #[arg(long = "no-permission", default_value_t = false)]
    pub no_permission: bool,

    /// Subcommand to execute
    #[command(subcommand)]
    pub command: Option<Commands>,
}
