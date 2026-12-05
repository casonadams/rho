//! rho agent runtime: turn orchestration, provider assembly, built-in tools,
//! permission gating, MCP integration, and lifecycle hooks.
//!
//! The central type is [`engine::AgentEngine`], which owns the agent loop
//! (prepare → provider stream → tool dispatch → completion), usage/quota
//! tracking, and auto-compaction. Everything here consumes the deterministic
//! domain types from `rho-harness-core`.
//!
//! Module map:
//! - `engine`: turn loop, runner sinks, compactor, context assembly, metrics.
//! - `provider`: per-provider model handle construction and model catalogs.
//! - `claude`, `antigravity`, `chatgpt`, `ollama`: provider wire protocols,
//!   SSE streaming, quota parsing, and OAuth flows (`auth`).
//! - `tools`: built-in tools (bash, read, edit, write, fd, rg, web) and
//!   shared plumbing (truncation, atomic writes, HTTP singletons).
//! - `permission`: bash analysis, policy evaluation, approval prompts.
//! - `mcp`: MCP client processes, transports, and tool discovery.
//! - `hook`: lifecycle hooks for turn and tool interception.
//! - `process`: process-group child management with cancellation safety.
//!
//! See `ARCHITECTURE.md` at the repository root for the execution loops.

pub mod antigravity;
pub mod auth;
pub mod chatgpt;
pub mod claude;
pub(crate) mod clock;
pub mod decision;
pub(crate) mod digest;
pub mod engine;
pub mod gemini;
pub mod hook;
pub(crate) mod http;
pub(crate) mod id;
pub(crate) mod locking;
pub mod lsp;
pub mod mailbox;
pub mod mcp;
pub mod ollama;
pub(crate) mod paths;
pub mod permission;
pub mod process;
pub mod provider;
pub(crate) mod quota;
pub mod repeat;
pub mod review;
#[cfg(test)]
pub(crate) mod test_support;
pub mod tools;
pub mod wake;
pub mod worktree;

pub fn install_crypto_provider() {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
}
