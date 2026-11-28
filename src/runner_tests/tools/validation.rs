use super::super::helpers::{read_call, scripted_model, test_engine, text};
use crate::config::Config;

#[tokio::test]
async fn malformed_tool_arguments_are_model_visible_tool_failures() {
    let model = scripted_model([
        vec![read_call("call-1", serde_json::json!({"unexpected": true}))],
        vec![text("recovered")],
    ]);

    let output = test_engine(model, Config::default()).run("read").await;

    assert_eq!(output.tool_failures_count, 1);
}
