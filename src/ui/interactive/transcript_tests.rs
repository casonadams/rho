use super::*;
use crate::ui::theme::Theme;
use rho_test_support::assert_mentions;
use test_case::test_case;

fn render_item(item: &TranscriptItem, theme: &Theme, width: usize, tools_expanded: bool) -> String {
    render_transcript_item(TranscriptRenderInput {
        item,
        theme,
        width,
        tools_expanded,
        hide_thinking: false,
    })
}

fn render_tool_item(item: &TranscriptItem, theme: &Theme, expanded: bool) -> String {
    render_item(item, theme, 80, expanded)
}

fn tool_item(
    name: &str,
    arguments: serde_json::Value,
    output: &str,
    output_summary: &str,
    duration_ms: Option<u64>,
) -> TranscriptItem {
    TranscriptItem::tool(ToolItem {
        name: name.into(),
        arguments,
        is_error: false,
        output: output.into(),
        output_summary: output_summary.into(),
        duration_ms,
        file_change: None,
    })
}

fn assert_outlined(rendered: &str, border_sgr: &str) {
    assert_mentions(rendered, &["╭", "╰", "│", border_sgr], &[]);
}

const TEN_LINE_OUTPUT: &str =
    "line_one\nline_two\nline_three\nline_four\nline_five\nline_six\nline_seven\nline_eight\nline_nine\nline_ten";

fn read_item() -> TranscriptItem {
    tool_item(
        "read",
        serde_json::json!({"path": "src/main.rs"}),
        "fn main() { println!(\"hello\"); }",
        "summary",
        None,
    )
}

fn web_search_item() -> TranscriptItem {
    tool_item(
        "web_search",
        serde_json::json!({"query": "rust async"}),
        "Found 10 results from crates.io\n1. tokio\n2. futures",
        "summary",
        None,
    )
}

fn skill_read_item() -> TranscriptItem {
    tool_item(
        "read",
        serde_json::json!({"path": "/Users/cadams/.agents/skills/plan/SKILL.md"}),
        "# Plan Skill\n\nFull instructions here...",
        "summary",
        None,
    )
}

fn skill_invocation_item() -> TranscriptItem {
    TranscriptItem::UserMessage(
        "<skill name=\"plan\" location=\"/path/to/SKILL.md\">\nPlan skill body\n</skill>\n\nSkill input: create feature"
            .into(),
    )
}

fn ten_line_bash_item() -> TranscriptItem {
    tool_item(
        "bash",
        serde_json::json!({"command": "cargo test"}),
        TEN_LINE_OUTPUT,
        "summary",
        Some(150),
    )
}

fn mcp_call_item() -> TranscriptItem {
    tool_item(
        "mcp",
        serde_json::json!({
            "action": "call",
            "server": "playwright",
            "tool": "browser_navigate",
            "args": {
                "url": "http://localhost:3000/hub/"
            }
        }),
        "Navigated to http://localhost:3000/hub/",
        "Navigated",
        Some(250),
    )
}

#[test_case(read_item(), 80, false, &["read", "src/main.rs"], &["println"]; "read collapsed")]
#[test_case(read_item(), 80, true, &["read", "src/main.rs", "println", "  1 │ ", "\x1b["], &[]; "read expanded")]
#[test_case(web_search_item(), 80, false, &["web_search", "rust async"], &["Found 10 results"]; "web search collapsed")]
#[test_case(web_search_item(), 80, true, &["web_search", "Found 10 results from crates.io"], &[]; "web search expanded")]
#[test_case(skill_read_item(), 80, false, &["[skill]", "plan"], &["Full instructions here"]; "skill read collapsed")]
#[test_case(skill_read_item(), 80, true, &["[skill]", "plan", "Full instructions here..."], &[]; "skill read expanded")]
#[test_case(skill_invocation_item(), 80, false, &["[skill]", "plan", "create feature"], &["Plan skill body"]; "skill invocation collapsed")]
#[test_case(skill_invocation_item(), 80, true, &["[skill]", "plan", "Plan skill body", "create feature"], &[]; "skill invocation expanded")]
#[test_case(ten_line_bash_item(), 80, false, &["line_ten", "5 earlier lines", "Took 150ms"], &["line_one"]; "bash collapsed shows preview")]
#[test_case(ten_line_bash_item(), 80, true, &["line_one", "line_ten", "Took 150ms"], &["earlier lines"]; "bash expanded shows full output")]
#[test_case(mcp_call_item(), 80, false, &["mcp", "playwright:browser_navigate", "url=\"http://localhost:3000/hub/\""], &[]; "mcp shows server and call")]
#[test_case(TranscriptItem::UserMessage("hello world".into()), 60, false, &["hello world", "╭", "╰", "\x1b[34m"], &[]; "user message")]
#[test_case(
    TranscriptItem::AssistantText("This is a long response from the assistant explaining the architecture in detail.".into()),
    30,
    false,
    &["explaining", "architecture", "in detail."],
    &["architec-\nture"];
    "assistant text wraps on word boundaries"
)]
fn render_transcript_item_text(item: TranscriptItem, width: usize, expanded: bool, contains: &[&str], absent: &[&str]) {
    assert_mentions(
        &render_item(&item, &Theme::default(), width, expanded),
        contains,
        absent,
    );
}

#[test]
fn render_transcript_user_message_with_border_style() {
    let theme = Theme {
        block_style: BlockStyle::Border,
        user_border: anstyle::Style::new().fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::BrightBlack))),
        ..Default::default()
    };
    let item = TranscriptItem::UserMessage("hello bordered user message".into());
    let rendered = render_item(&item, &theme, 60, false);
    assert_outlined(&rendered, "\x1b[90m");
    assert!(rendered.contains("hello bordered user message"));
}

#[test]
fn render_transcript_thinking_collapsed_and_expanded() {
    let theme = Theme::default();
    let item = TranscriptItem::Thinking("Let me analyze the code step by step...".into());

    let expanded = render_item(&item, &theme, 80, false);
    assert!(expanded.contains("analyze the code"));

    let collapsed = render_transcript_item(TranscriptRenderInput {
        item: &item,
        theme: &theme,
        width: 80,
        tools_expanded: false,
        hide_thinking: true,
    });
    assert!(collapsed.contains("Thinking..."));
    assert!(!collapsed.contains("analyze the code"));
}

#[test]
fn render_transcript_thinking_wraps_on_word_boundaries() {
    let theme = Theme::default();
    let item = TranscriptItem::Thinking("alpha beta gamma delta epsilon zeta eta".into());
    let rendered = render_item(&item, &theme, 20, false);
    let lines: Vec<&str> = rendered.trim().lines().collect();
    assert!(lines.len() >= 2);
    assert!(lines[0].contains("alpha beta gamma"));
    assert!(lines[1].contains("delta epsilon"));
}

#[test]
fn render_transcript_assistant_text_emits_osc133_zones() {
    let theme = Theme::default();
    let item = TranscriptItem::AssistantText("Hello from assistant".into());
    let rendered = render_item(&item, &theme, 80, false);
    assert!(rendered.starts_with(OSC133_ZONE_START));
    assert!(rendered.ends_with(&format!("{OSC133_ZONE_END}{OSC133_ZONE_FINAL}")));
    assert!(rendered.contains("Hello from assistant"));
}

fn assert_lines_within_width(rendered: &str, max_width: usize) {
    for line in rendered.lines() {
        assert!(crate::ui::block::visible_width(line) <= max_width);
    }
}

#[test]
fn render_transcript_tool_output_replaces_tabs_so_block_widths_hold() {
    let theme = Theme::default();
    let item = tool_item(
        "bash",
        serde_json::json!({"command": "cat /etc/hosts"}),
        "##\n127.0.0.1\tlocalhost\n255.255.255.255\tbroadcasthost\n::1\tlocalhost",
        "completed",
        Some(8),
    );

    let rendered = render_tool_item(&item, &theme, false);

    assert!(!rendered.contains('\t'));
    assert_lines_within_width(&rendered, 80);
    assert!(rendered.contains("127.0.0.1") && rendered.contains("localhost"));
}

#[test]
fn render_transcript_bash_with_timeout_styles_timeout_with_dimmed() {
    let theme = Theme::default();
    let item = tool_item(
        "bash",
        serde_json::json!({"command": "cargo clippy", "timeout": 300}),
        "finished",
        "completed",
        Some(250),
    );

    let rendered = render_tool_item(&item, &theme, false);

    let dim = theme.dimmed;
    assert!(rendered.contains(&format!("{dim}(timeout 300s){dim:#}")));
    assert!(rendered.contains(&format!("{dim}Took 250ms{dim:#}")));
}

#[test]
fn render_transcript_tool_with_border_style_uses_outline() {
    let theme = Theme {
        block_style: BlockStyle::Border,
        bash_success_border: anstyle::Style::new().fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Green))),
        ..Default::default()
    };
    let item = tool_item(
        "bash",
        serde_json::json!({"command": "cargo test"}),
        "ok",
        "ok",
        Some(100),
    );

    let rendered = render_item(&item, &theme, 40, false);

    assert_outlined(&rendered, "\x1b[32m");
    assert!(
        !rendered.starts_with('\n'),
        "border mode tool items should not have leading newline"
    );
}

#[test]
fn consecutive_bordered_tool_items_have_no_empty_lines_between_them() {
    let theme = Theme {
        block_style: BlockStyle::Border,
        ..Default::default()
    };
    let item1 = tool_item(
        "rg",
        serde_json::json!({"pattern": "foo"}),
        "match 1",
        "1 match",
        Some(5),
    );
    let item2 = tool_item(
        "read",
        serde_json::json!({"path": "src/main.rs"}),
        "fn main() {}",
        "1 line",
        Some(2),
    );

    let rendered1 = render_item(&item1, &theme, 40, false);
    let rendered2 = render_item(&item2, &theme, 40, false);

    let combined = format!("{rendered1}{rendered2}");
    assert!(
        !combined.contains("╯\x1b[39m\n\n"),
        "bordered tools must touch without an empty line between them"
    );
    let plain = crate::ui::block::strip_ansi(&combined);
    assert!(
        plain.contains("╯\n╭"),
        "bordered tools should transition directly from bottom to top border"
    );
}

fn sample_welcome_item() -> WelcomeItem {
    WelcomeItem {
        version: "0.1.0".into(),
        model: "gpt-4".into(),
        provider: "openai".into(),
        resumed: false,
        location: ".".into(),
        agents: vec!["AGENTS.md".into()],
        tools: vec!["read".into(), "write".into(), "playwright_click".into()],
        skills: vec!["plan".into(), "spec".into()],
        mcp: Vec::new(),
    }
}

fn render_welcome(welcome: WelcomeItem) -> String {
    render_item(&TranscriptItem::Welcome(welcome), &Theme::default(), 80, false)
}

#[test]
fn render_transcript_welcome() {
    assert_mentions(
        &render_welcome(sample_welcome_item()),
        &[
            "rho",
            "Type /help for commands",
            "[agents]",
            "AGENTS.md",
            "[skills]",
            "plan, spec",
            "[tools]",
            "read, write",
            "[mcp]",
            "playwright (1 tool)",
        ],
        &[],
    );
}

#[test]
fn render_transcript_welcome_without_agents() {
    let rendered = render_welcome(WelcomeItem {
        agents: Vec::new(),
        tools: vec!["read".into()],
        skills: Vec::new(),
        ..sample_welcome_item()
    });
    assert_mentions(&rendered, &["[tools]"], &["[agents]", "[skills]"]);
}

#[test]
fn render_transcript_welcome_wraps_long_items_on_word_boundaries() {
    let rendered = render_welcome(WelcomeItem {
        version: "0.6.2".into(),
        agents: vec!["~/.agents/AGENTS.md".into(), "AGENTS.md".into()],
        tools: vec!["read".into(), "write".into()],
        skills: vec![
            "dream-weiver".into(),
            "google-agents-cli-adk-code".into(),
            "google-agents-cli-deploy".into(),
            "google-agents-cli-eval".into(),
            "google-agents-cli-observability".into(),
            "google-agents-cli-publish".into(),
            "google-agents-cli-scaffold".into(),
            "google-agents-cli-workflow".into(),
            "plan".into(),
            "spec".into(),
        ],
        mcp: vec!["playwright".into()],
        ..sample_welcome_item()
    });

    assert_mentions(
        &rendered,
        &[
            "google-agents-cli-eval",
            "google-agents-cli-observability",
            "google-agents-cli-publish",
            "google-agents-cli-scaffold",
            "google-agents-cli-workflow",
        ],
        &["google-a\n", "\n  gents-cli-eval"],
    );
}

#[test]
fn render_transcript_welcome_with_mcp_servers() {
    let rendered = render_welcome(WelcomeItem {
        version: "0.7.1".into(),
        agents: Vec::new(),
        tools: vec![
            "read".into(),
            "write".into(),
            "mcp".into(),
            "mcpScript".into(),
            "tool_search".into(),
        ],
        skills: Vec::new(),
        mcp: vec!["playwright".into()],
        ..sample_welcome_item()
    });

    assert_mentions(
        &rendered,
        &["[tools]", "read, write, tool_search", "[mcp]", "playwright"],
        &["tool (1 tool)", "mcpScript"],
    );
}

#[test]
fn render_transcript_welcome_lists_every_builtin_tool_and_no_custom_section() {
    let names = ["read", "undo", "lsp", "todo", "memory", "subagent", "worktree"];
    let rendered = render_welcome(WelcomeItem {
        version: "0.7.1".into(),
        agents: Vec::new(),
        tools: names.iter().map(ToString::to_string).collect(),
        skills: Vec::new(),
        mcp: Vec::new(),
        ..sample_welcome_item()
    });

    assert_mentions(
        &rendered,
        &["[tools]", "read, undo, lsp, todo, memory, subagent, worktree"],
        &["[custom]"],
    );
}
