use super::super::helpers::{scripted_model, test_engine, text};
use crate::auth::AuthStore;
use crate::config::Config;
use rho_engine::engine::metrics::TerminalStatus;
use rho_engine::provider::adapter::{FinishReason, ModelStreamEvent};

#[tokio::test]
async fn normalized_usage_is_exposed_when_available() {
    let usage = rho_engine::engine::metrics::StructuralUsage {
        input_tokens: 10,
        output_tokens: 4,
        total_tokens: 14,
        cached_input_tokens: Some(3),
        cache_creation_input_tokens: Some(2),
        tool_use_prompt_tokens: None,
        reasoning_tokens: Some(2),
    };
    let model = scripted_model([vec![
        text("done"),
        Ok(ModelStreamEvent::Usage(usage)),
        Ok(ModelStreamEvent::Finish(FinishReason::Stop)),
    ]]);
    let output = test_engine(model, Config::default()).run("prompt").await;

    assert_eq!(output.usage, Some(usage));
    assert!(output.metrics.usage_available);
    assert_eq!(output.metrics.usage.unwrap().cached_input_tokens, Some(3));
    assert_eq!(output.metrics.usage.unwrap().reasoning_tokens, Some(2));
}

#[tokio::test]
async fn content_filter_finish_is_distinct() {
    let model = scripted_model([vec![
        text("filtered partial"),
        Ok(ModelStreamEvent::Finish(FinishReason::ContentFilter)),
    ]]);
    let output = test_engine(model, Config::default()).run("prompt").await;

    assert_eq!(output.status, TerminalStatus::ContentFiltered);
}

#[tokio::test]
async fn a_content_filter_error_is_recorded_as_filtered_not_completed() {
    let model = scripted_model([vec![Err(rho_harness_core::error::AppError::ContentFiltered)]]);
    let output = test_engine(model, Config::default()).run("prompt").await;

    assert_eq!(output.status, TerminalStatus::ContentFiltered);
    assert_eq!(output.metrics.terminal_status, TerminalStatus::ContentFiltered);
}

#[test]
fn auth_store_type_remains_constructible_for_public_engine_api() {
    let _ = AuthStore::default();
}
