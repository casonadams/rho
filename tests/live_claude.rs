#![cfg(unix)]

use crate::temp_dir;
use rho::auth::AuthStore;
use rho::config::Config;
use rho::engine::AgentEngine;
use rho::engine::metrics::TerminalStatus;
use rho::engine::runner::TurnRequest;
use rho::presentation::{RecordingSink, StructuredPresenter};
use rho_harness_core::auth::StoredCredential;
use rho_harness_core::presentation::Presenter;
use std::sync::Arc;

#[tokio::test]
async fn live_claude_multi_turn_session_recalls_planted_fact() {
    if std::env::var("RHO_LIVE_CLAUDE").ok().as_deref() != Some("1") {
        eprintln!("skipping: set RHO_LIVE_CLAUDE=1 to run the live Claude check");
        return;
    }

    let workspace = temp_dir("rho_live_claude");
    let config = Config {
        provider: "claude".into(),
        model: std::env::var("RHO_LIVE_CLAUDE_MODEL").unwrap_or_else(|_| "claude-sonnet-4-6".into()),
        auth_file: workspace.join("auth.json"),
        sessions_dir: workspace.join("sessions"),
        max_turns: 4,
        thinking_level: std::env::var("RHO_LIVE_CLAUDE_THINKING").ok(),
        ..Config::default()
    };
    let credential = StoredCredential::oauth(
        std::env::var("RHO_LIVE_CLAUDE_ACCESS").expect("RHO_LIVE_CLAUDE_ACCESS must be set for the live Claude check"),
        std::env::var("RHO_LIVE_CLAUDE_REFRESH").ok(),
        Some(chrono::Utc::now().timestamp_millis() + 30 * 60 * 1000),
    );
    let mut auth_store = AuthStore::load(&config.auth_file).unwrap();
    auth_store.set_credential("claude", credential).unwrap();
    let engine = AgentEngine::new(config, auth_store, None).await.unwrap();
    let presenter: Arc<dyn Presenter> = Arc::new(StructuredPresenter::recording(RecordingSink::default()));

    let acknowledgement = completed_reply(
        &engine,
        presenter.clone(),
        "My secret word is PHOENIX-99. Reply with exactly: OK-PHOENIX-RECEIVED",
    )
    .await;
    assert!(acknowledgement.contains("OK-PHOENIX-RECEIVED"), "{acknowledgement}");

    let recall = completed_reply(
        &engine,
        presenter,
        "What is my secret word? Answer with only the secret word, nothing else.",
    )
    .await;
    assert!(recall.to_lowercase().contains("phoenix-99"), "{recall}");
}

async fn completed_reply(engine: &AgentEngine, presenter: Arc<dyn Presenter>, prompt: &str) -> String {
    let outcome = engine.run_turn(TurnRequest::new(prompt), presenter).await.unwrap();
    assert_eq!(outcome.status, TerminalStatus::Completed);
    outcome.final_text
}
