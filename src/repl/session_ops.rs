//! Frontend-neutral session operations. Each function performs one operation and
//! returns its outcome as text or a domain result; line mode, live mode and RPC only render it.

use std::path::Path;

use crate::engine::AgentEngine;
use crate::error::Result;
use crate::repl::ReplSession;
use crate::repl::commands::ForkTarget;
use crate::repl::fork_launch::fork_status_message;
use crate::session_restore::{WorkspaceRestore, restore_workspace};
use rho_harness_core::session::SessionManager;
use rho_harness_core::session::tree::SessionTree;

pub(crate) const COMPACTING: &str = "Compacting conversation context...";
pub(crate) const NOTHING_TO_RECAP: &str = "Nothing to recap yet.";

pub(crate) async fn fork(
    sessions_dir: &Path,
    engine: &AgentEngine,
    target: Option<ForkTarget>,
    node_id: Option<&str>,
) -> Result<String> {
    let session_id = engine
        .session_manager
        .fork_session(sessions_dir, node_id)
        .await?
        .session_id;
    Ok(fork_status_message(&session_id, target, &engine.base_dir))
}

pub(crate) async fn rebuild_after_auth(session: &mut ReplSession, engine: &mut AgentEngine) -> Result<()> {
    *engine = engine
        .rebuild(session.config.clone(), session.auth_store.clone())
        .await?;
    session.refresh_model_catalog();
    crate::repl::report_mcp_diagnostics(session, engine);
    Ok(())
}

pub(crate) async fn clone(sessions_dir: &Path, engine: &AgentEngine) -> Result<String> {
    let cloned = engine.session_manager.clone_session(sessions_dir).await?;
    Ok(format!("Cloned session: {}", cloned.session_id))
}

pub(crate) async fn switch_branch(
    engine: &mut AgentEngine,
    leaf_id: &str,
    summary: Option<&str>,
    old_leaf: &str,
) -> Result<Option<String>> {
    engine.switch_branch(Some(leaf_id.to_string())).await?;
    let Some(summary) = summary else {
        return Ok(None);
    };
    let saved = engine.session_manager.append_branch_summary(summary, old_leaf).await;
    Ok(saved.err().map(|err| format!("branch summary was not saved: {err}")))
}

pub(crate) struct Resumed {
    pub session_id: String,
    pub workspace: WorkspaceRestore,
    pub tree: SessionTree,
}

pub(crate) async fn resume(session: &mut ReplSession, engine: &mut AgentEngine, session_id: &str) -> Result<Resumed> {
    let saved = SessionManager::cwd_for_session_async(&session.config.sessions_dir, session_id).await?;
    let workspace = restore_workspace(saved, |dir| std::env::set_current_dir(dir));
    let next = session.new_engine(Some(session_id)).await?;
    let tree = next.session_manager.load_tree().await?;
    engine.switch_to(next);
    session.config = engine.config.clone();
    session.resume_id = Some(session_id.to_string());
    Ok(Resumed {
        session_id: session_id.to_string(),
        workspace,
        tree,
    })
}

pub(crate) fn resumed_message(resumed: &Resumed) -> String {
    let id = &resumed.session_id;
    match resumed.workspace.note() {
        Some(note) => format!("Resumed session {id} ({note})"),
        None => format!("Resumed session {id}"),
    }
}

pub(crate) fn resume_failed_message(session_id: &str, err: &impl std::fmt::Display) -> String {
    format!("Failed to resume session {session_id}: {err}")
}

pub(crate) async fn name_session(engine: &AgentEngine, name: &str) -> Result<String> {
    engine.session_manager.set_session_name(name).await?;
    Ok(format!("Session name: \"{name}\""))
}

/// A failed rewind is reported as text so the session keeps running.
pub(crate) async fn rewind(engine: &AgentEngine, turn: usize) -> String {
    rewind_message(turn, engine.rewind_to_turn(turn).await)
}

pub(crate) fn rewind_message(turn: usize, outcome: Result<usize>) -> String {
    match outcome {
        Ok(retained) => format!("Rewound context to Turn {turn} ({retained} messages retained)"),
        Err(err) => format!("Rewind failed: {err}"),
    }
}

/// A failed compaction is reported as text so the session keeps running.
pub(crate) async fn compact(engine: &AgentEngine, instructions: Option<&str>) -> String {
    match engine.compact_session(instructions).await {
        Ok(stats) => compaction_message(&stats),
        Err(err) => format!("Compaction failed: {err}"),
    }
}

fn compaction_message(stats: &rho_engine::engine::CompactionStats) -> String {
    use crate::ui::interactive::footer::format_tokens;
    let before = format_tokens(stats.tokens_before as u64);
    let after = format_tokens(stats.tokens_after as u64);
    let saved = format_tokens(stats.saved_tokens as u64);
    format!("Compacted context: {before} -> {after} tokens (saved {saved})")
}

pub(crate) enum RecapOutcome {
    Text(String),
    Status(String),
}

pub(crate) async fn recap(engine: &AgentEngine) -> RecapOutcome {
    let cancel = crate::engine::runner::CancellationSignal::default();
    match engine.generate_recap(cancel).await {
        Ok(Some(text)) => RecapOutcome::Text(text),
        Ok(None) => RecapOutcome::Status(NOTHING_TO_RECAP.to_string()),
        Err(err) => RecapOutcome::Status(recap_failed_message(&err)),
    }
}

pub(crate) fn recap_failed_message(err: &impl std::fmt::Display) -> String {
    format!("Recap failed: {err}")
}

pub(crate) async fn enter_worktree(engine: &mut AgentEngine, branch: Option<&str>) -> String {
    match engine.enter_session_worktree(branch).await {
        Ok(created) => created.summary(),
        Err(err) => format!("Worktree failed: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use test_case::test_case;

    #[test]
    fn rewind_failure_is_reported_as_text() {
        let message = rewind_message(3, Err(crate::error::AppError::Session("boom".to_string())));
        assert_eq!(message, "Rewind failed: Session error: boom");
    }

    #[test_case(WorkspaceRestore::Unchanged, "Resumed session s1"; "unchanged")]
    #[test_case(WorkspaceRestore::Restored, "Resumed session s1"; "restored")]
    #[test_case(
        WorkspaceRestore::Missing(PathBuf::from("/w")),
        "Resumed session s1 (previous workspace /w no longer exists)";
        "missing"
    )]
    #[test_case(
        WorkspaceRestore::Failed { path: PathBuf::from("/w"), error: "denied".to_string() },
        "Resumed session s1 (could not restore workspace /w: denied)";
        "failed"
    )]
    fn resumed_message_reports_each_workspace_outcome(workspace: WorkspaceRestore, expected: &str) {
        let resumed = Resumed {
            session_id: "s1".to_string(),
            workspace,
            tree: SessionTree::default(),
        };
        assert_eq!(resumed_message(&resumed), expected);
    }
}
