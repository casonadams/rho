use crate::ui::interactive::layout::render_running_tool_widget;
use crate::ui::interactive::layout::widget::RunningToolWidgetInput;
use crate::ui::interactive::state::{LiveCardView, RunningTool};
use crate::ui::render::live_card::LiveCard;
use crate::ui::theme::Theme;
use rho_harness_core::presentation::ToolLine;
use rho_test_support::assert_mentions;
use std::rc::Rc;
use test_case::test_case;

fn tool_with_n_lines(n: usize) -> RunningTool {
    let command = format!("seq 1 {n}");
    let mut tool = RunningTool::new("bash", serde_json::json!({"command": command}));
    let out = (1..=n).map(|i| format!("line {i}\n")).collect::<String>();
    tool.append_chunk(&out);
    tool
}

fn widget_lines(tool: &RunningTool, theme: &Theme, expanded: bool) -> Vec<String> {
    render_running_tool_widget(RunningToolWidgetInput {
        tool,
        theme,
        width: 60,
        tools_expanded: expanded,
    })
}

fn render_tool_widget(tool: &RunningTool, expanded: bool) -> String {
    widget_lines(tool, &Theme::default(), expanded).join("\n")
}

#[test]
fn a_streamed_write_past_the_buffer_keeps_its_file_line_numbers() {
    let mut tool = RunningTool::new("write", serde_json::json!({"path": "big.txt"}));
    let lines = 20_000;
    for n in 1..=lines {
        tool.append_chunk(&format!("line {n}\n"));
    }
    assert!(tool.dropped_lines > 0);

    let card = crate::ui::block::strip_ansi(&render_tool_widget(&tool, false));
    assert!(card.contains(&format!("{lines} total")), "{card}");
    assert!(card.contains(&format!("{lines} \u{2502} line {lines}")), "{card}");
}

#[test_case(
    120,
    false,
    &["... (115 earlier lines, Ctrl+O to expand)", "line 116", "line 120"],
    &["line 1\n", "line 50\n", "line 100\n"];
    "large output collapsed"
)]
#[test_case(120, true, &["line 1", "line 120"], &["earlier lines"]; "large output expanded")]
#[test_case(50, false, &["... (45 earlier lines, Ctrl+O to expand)", "line 50"], &[]; "boundary 50 lines")]
#[test_case(
    51,
    false,
    &["... (46 earlier lines, Ctrl+O to expand)", "line 47", "line 51"],
    &["line 46\n"];
    "boundary 51 lines"
)]
fn running_tool_widget_shows_the_output_tail_unless_expanded(
    lines: usize,
    expanded: bool,
    contains: &[&str],
    absent: &[&str],
) {
    assert_mentions(
        &render_tool_widget(&tool_with_n_lines(lines), expanded),
        contains,
        absent,
    );
}

#[test]
fn running_tool_widget_large_output_with_soft_wrapping() {
    let mut tool = RunningTool::new("bash", serde_json::json!({"command": "wrapped"}));
    let mut output = String::new();
    for i in 1..=55 {
        output.push_str(&format!("line {i}\n"));
    }
    // Add a wide line at line 56 that wraps into 2 visual lines at width 30
    output
        .push_str("line 56: this is a very long line that will definitely wrap across multiple visual terminal rows\n");
    tool.append_chunk(&output);

    let full = render_tool_widget(&tool, false);
    // 56 total logical lines. Line 56 wraps into 4 visual lines at inner width 26.
    // 55 single lines + 4 wrapped lines = 59 visual lines. Showing 5 visual lines means 54 skipped.
    assert!(full.contains("earlier lines"));
    assert!(full.contains("line 56"));
}

fn streamed_tool(name: &str) -> RunningTool {
    let mut tool = RunningTool::new(name, serde_json::json!({"prompt": "step"}));
    tool.append_chunk(&(1..=8).map(|i| format!("step line {i}\n")).collect::<String>());
    tool
}

#[test_case("subagent"; "subagent")]
#[test_case("workflow"; "workflow")]
fn running_subagent_and_workflow_cards_show_streamed_output_tail(name: &str) {
    let structured = Theme {
        structured_tool_cards: true,
        ..Theme::default()
    };
    for theme in [Theme::default(), structured] {
        let lines = widget_lines(&streamed_tool(name), &theme, false);
        let text = crate::ui::block::strip_ansi(&lines.join("\n"));
        assert!(text.contains("... (3 earlier lines, Ctrl+O to expand)"), "{text}");
        assert!(text.contains("step line 4") && text.contains("step line 8"), "{text}");
        assert!(!text.contains("step line 3"), "{text}");
    }
}

#[test]
fn a_redraw_reuses_the_card_until_the_output_or_view_changes() {
    let mut tool = tool_with_n_lines(120);
    let view = LiveCardView {
        width: 60,
        expanded: false,
        theme: Theme::default(),
    };
    render_tool_widget(&tool, false);
    let drawn = tool.live_card(view.clone(), || unreachable!("the widget drew this card"));
    render_tool_widget(&tool, false);
    let redrawn = tool.live_card(view.clone(), || unreachable!("nothing changed"));
    assert!(Rc::ptr_eq(&drawn, &redrawn));

    let wider = LiveCardView {
        width: 80,
        ..view.clone()
    };
    let mut draws = 0;
    let blank = || {
        LiveCard::new(
            &ToolLine::new("bash", serde_json::json!({})),
            0,
            60,
            false,
            &Theme::default(),
        )
    };
    tool.live_card(wider, || {
        draws += 1;
        blank()
    });
    tool.append_chunk("line 121\n");
    tool.live_card(view, || {
        draws += 1;
        blank()
    });
    assert_eq!(draws, 2);
}

#[test]
fn running_tool_widget_starts_with_empty_line_pad() {
    let mut theme = Theme::default();
    theme.block_style = crate::ui::theme::BlockStyle::Solid;
    let tool = RunningTool::new("bash", serde_json::json!({"command": "echo hello"}));
    let lines = widget_lines(&tool, &theme, false);
    assert!(!lines.is_empty());
    assert_eq!(
        lines[0], "",
        "running tool widget must start with an empty line to preserve padding between blocks"
    );
}
