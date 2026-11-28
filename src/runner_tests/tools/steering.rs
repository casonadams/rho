use super::super::helpers::{read_call, scripted_model, test_engine, text};
use crate::config::Config;
use rho_harness_core::model::{AssistantContent, ChatMessage, UserContent};

async fn assert_steering_event_order(sm: &crate::session::SessionManager) {
    let events = sm.load_events().await.unwrap();
    let tool_res = events
        .iter()
        .position(|e| e.kind == crate::session::SessionEventKind::ToolResult)
        .unwrap();
    let active_res = events
        .iter()
        .position(|e| {
            e.kind == crate::session::SessionEventKind::AssistantResponse
                && e.payload["content"] == "active run complete"
        })
        .unwrap();
    let queued_user = events
        .iter()
        .position(|e| {
            e.kind == crate::session::SessionEventKind::UserMessage && e.payload["prompt"] == "queued steering"
        })
        .unwrap();
    assert!(tool_res < active_res && active_res < queued_user);
}

#[tokio::test]
async fn queued_steering_is_delivered_after_the_active_tool_run_completes() {
    let model = scripted_model([
        vec![read_call("call-1", serde_json::json!({"path": "missing"}))],
        vec![text("active run complete")],
        vec![text("queued response")],
    ]);

    let engine = test_engine(model.clone(), Config::default());

    engine.run("active prompt").await;
    assert_eq!(model.requests().len(), 2);
    engine.run("queued steering").await;

    assert_steering_event_order(&engine.session_manager).await;
    let encoded = serde_json::to_string(&*model.requests()[2].messages).unwrap();
    assert!(encoded.contains("active run complete") && encoded.contains("queued steering"));
}

fn count_calls_and_results(history: &[ChatMessage]) -> (usize, usize) {
    let mut calls = 0;
    let mut results = 0;
    for m in history {
        match m {
            ChatMessage::Assistant { content, .. } => {
                calls += content
                    .iter()
                    .filter(|c| matches!(c, AssistantContent::ToolCall(_)))
                    .count();
            }
            ChatMessage::User { content } => {
                results += content
                    .iter()
                    .filter(|c| matches!(c, UserContent::ToolResult(_)))
                    .count();
            }
            _ => {}
        }
    }
    (calls, results)
}

#[tokio::test]
async fn one_tool_round_preserves_canonical_call_and_one_result() {
    let model = scripted_model([
        vec![read_call("call-1", serde_json::json!({"path": "missing"}))],
        vec![text("done")],
    ]);

    let output = test_engine(model.clone(), Config::default()).run("read").await;

    assert_eq!(output.tool_calls_count, 1);
    assert_eq!(count_calls_and_results(&model.requests()[1].messages), (1, 1));
}

#[tokio::test]
async fn multiple_tool_calls_have_one_correlated_result_each() {
    let model = scripted_model([
        vec![
            read_call("call-1", serde_json::json!({"path": "missing-a"})),
            read_call("call-2", serde_json::json!({"path": "missing-b"})),
        ],
        vec![text("done")],
    ]);

    let output = test_engine(model.clone(), Config::default()).run("read both").await;

    assert_eq!(output.tool_calls_count, 2);
    assert_eq!(output.tool_failures_count, 2);
    let req = &model.requests()[1];
    let serialized = serde_json::to_value(&*req.messages).unwrap();
    let calls = serialized.to_string().matches("toolcall").count();
    let results = serialized.to_string().matches("toolresult").count();
    assert_eq!((calls, results), (2, 2));
}
