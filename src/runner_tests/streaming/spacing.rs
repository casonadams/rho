use super::super::helpers::{drain_ui_events, presenter, terminal_session};
use crate::engine::runner::{TerminalApprovalSink, TerminalSinkConfig};
use crate::ui::TerminalRenderer;
use crate::ui::interactive::{InteractiveUi, OutputEvent, UiEvent};
use test_case::test_case;

fn collect_output_events(events: &mut tokio::sync::mpsc::UnboundedReceiver<UiEvent>) -> String {
    drain_ui_events(events, |event| match event {
        UiEvent::Output(OutputEvent::Text(text) | OutputEvent::StreamText(text)) => Some(text),
        _ => None,
    })
    .concat()
}

fn sink_output(drive: impl FnOnce(&TerminalApprovalSink)) -> String {
    let (ui, mut events) = InteractiveUi::channel();
    let renderer = TerminalRenderer::with_ui(ui);
    let (session, _dir) = terminal_session();
    let sink = TerminalApprovalSink::new(
        &presenter(&renderer),
        TerminalSinkConfig {
            run_tracker: crate::engine::metrics::RunTracker::default(),
        },
        session,
    );
    drive(&sink);
    collect_output_events(&mut events)
}

fn assert_no_excess_newlines(output: &str) {
    assert!(
        !output.contains("\n\n\n"),
        "Output contained excess newlines: {output:?}"
    );
}

#[test_case(&["Analyzing the code.\n\n\n"], "Here is the summary."; "single reasoning chunk")]
#[test_case(&["Analyzing", " step 1.", "\n\n\n"], "Summary."; "token by token reasoning")]
fn trailing_reasoning_newlines_collapse_to_single_blank_line_before_text(reasoning: &[&str], answer: &str) {
    let output = sink_output(|sink| {
        for chunk in reasoning {
            sink.emit_reasoning(chunk);
        }
        sink.emit_text(answer);
    });

    assert_no_excess_newlines(&output);
    assert!(output.contains(&format!("\n\n {answer}")));
}

#[test]
fn internal_reasoning_paragraphs_preserve_single_blank_line() {
    let output = sink_output(|sink| {
        sink.emit_reasoning("Paragraph 1.\n\n\n\n");
        sink.emit_reasoning("Paragraph 2.\n\n\n");
        sink.emit_text("Answer.");
    });

    assert_no_excess_newlines(&output);
    let clean = crate::ui::block::strip_ansi(&output);
    assert!(clean.contains("Paragraph 1."));
    assert!(clean.contains("Paragraph 2."));
    assert!(output.contains("\n\n Answer."));
}

#[test]
fn thinking_followed_by_tool_closes_line_cleanly() {
    let output = sink_output(|sink| {
        sink.emit_reasoning("Let me read the file.\n\n\n");
        sink.tool_start("read", &serde_json::json!({ "path": "src/lib.rs" }));
    });

    assert_no_excess_newlines(&output);
    assert!(output.ends_with('\n'), "Output should end with newline: {output:?}");
}

#[test]
fn thinking_followed_by_skipped_tool_flushes_reasoning_and_closes_line() {
    let output = sink_output(|sink| {
        sink.emit_reasoning("Let me read the file.\n\n\n");
        sink.tool_finished(crate::engine::runner::ToolFinishDetails {
            name: "bash",
            arguments: &serde_json::json!({ "command": "rm -rf *" }),
            output: "destructive command",
            is_error: true,
        });
    });

    assert!(output.ends_with('\n'), "Output should end with newline: {output:?}");
}

fn render_tool_card(
    tool: crate::ui::interactive::ToolItem,
    block_style: Option<crate::ui::theme::BlockStyle>,
) -> String {
    let mut theme = crate::ui::theme::Theme::default();
    if let Some(style) = block_style {
        theme.block_style = style;
    }
    crate::ui::interactive::render_transcript_item(crate::ui::interactive::TranscriptRenderInput {
        item: &crate::ui::interactive::TranscriptItem::tool(tool),
        theme: &theme,
        width: 80,
        tools_expanded: false,
        hide_thinking: false,
    })
}

fn tool_item(
    name: &str,
    arguments: serde_json::Value,
    output: &str,
    summary: &str,
) -> crate::ui::interactive::ToolItem {
    crate::ui::interactive::ToolItem {
        name: name.to_string(),
        arguments,
        is_error: false,
        output: output.to_string(),
        output_summary: summary.to_string(),
        duration_ms: None,
        file_change: None,
    }
}

#[test]
fn bash_with_output_transcript_card_has_empty_block_break() {
    let tool = crate::ui::interactive::ToolItem {
        duration_ms: Some(150),
        ..tool_item(
            "bash",
            serde_json::json!({ "command": "cargo test" }),
            "test result: ok",
            "test result: ok",
        )
    };

    let rendered = render_tool_card(tool, Some(crate::ui::theme::BlockStyle::Solid));
    assert!(
        rendered.starts_with('\n'),
        "rendered tool card should begin with an empty block break newline"
    );
    let plain = crate::ui::block::strip_ansi(&rendered);
    assert!(plain.contains("cargo test"));
    assert!(plain.contains("test result: ok"));
}

#[test]
fn write_transcript_card_renders_syntax_highlighting_without_backticks() {
    let tool = crate::ui::interactive::ToolItem {
        duration_ms: Some(2),
        ..tool_item(
            "write",
            serde_json::json!({
                "path": "test.py",
                "content": "def greet():\n    return 'hello'\n"
            }),
            "Successfully wrote 33 bytes to test.py",
            "33 bytes written",
        )
    };

    let rendered = render_tool_card(tool, None);
    assert!(!rendered.contains("```diff"), "should not have ```diff");
    assert!(!rendered.contains("```"), "should not have ```");
    assert!(!rendered.contains("+ def greet"), "should not have diff + prefix");
    assert!(rendered.contains("greet"), "should contain function name");
}
