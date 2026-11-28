use super::base_input;
use crate::ui::block::visible_width;
use crate::ui::interactive::layout::{InteractiveLayout, LayoutInput, layout};
use crate::ui::interactive::{Activity, EditorState, FooterState, ModalMode, ModalState};
use rho_harness_core::config::{ContextLineMode, DividerStyle, PromptUiConfig, StatusBarConfig};
use rho_test_support::assert_mentions;
use test_case::test_case;

fn render(editor: &EditorState, footer: &FooterState, modal: Option<&ModalState>, width: usize) -> InteractiveLayout {
    layout(LayoutInput {
        modal,
        terminal_width: width,
        ..base_input(editor, footer)
    })
}

fn render_footer(footer: &FooterState, width: usize) -> InteractiveLayout {
    render(&EditorState::default(), footer, None, width)
}

fn context_line_footer(percent: f64, mode: ContextLineMode, divider_style: Option<DividerStyle>) -> FooterState {
    FooterState {
        context_percent: Some(percent),
        prompt_config: divider_style.map(|style| PromptUiConfig {
            divider_style: Some(style),
            ..PromptUiConfig::default()
        }),
        status_bar_config: Some(StatusBarConfig {
            context_line: Some(mode),
            ..StatusBarConfig::default()
        }),
        ..FooterState::default()
    }
}

fn footer_with_thinking(level: Option<&str>) -> FooterState {
    FooterState {
        thinking_level: level.map(ToString::to_string),
        ..FooterState::default()
    }
}

#[test]
fn border_colors_follow_thinking_level_and_bash_mode() {
    let levels = [
        (None, "\u{1b}[2m"),
        (Some("off"), "\u{1b}[2m"),
        (Some("minimal"), "\u{1b}[90m"),
        (Some("low"), "\u{1b}[34m"),
        (Some("medium"), "\u{1b}[36m"),
        (Some("high"), "\u{1b}[35m"),
        (Some("xhigh"), "\u{1b}[31m"),
        (Some("max"), "\u{1b}[1;31m"),
    ];

    for (level, expected_style) in levels {
        let layout = render_footer(&footer_with_thinking(level), 10);
        assert!(layout.top_divider.starts_with(expected_style));
        assert!(layout.bottom_divider.starts_with(expected_style));
    }

    let mut editor = EditorState::default();
    editor.set_text("!cargo check");
    let layout = render(&editor, &FooterState::default(), None, 10);

    assert!(layout.top_divider.starts_with("\u{1b}[33m"));
    assert!(layout.bottom_divider.starts_with("\u{1b}[33m"));
}

#[test]
fn top_divider_shows_name_and_version_when_label_enabled() {
    let footer = FooterState {
        show_label: true,
        ..FooterState::default()
    };
    let layout = render_footer(&footer, 25);

    let stripped = visible_width(&layout.top_divider);
    assert_eq!(stripped, 25, "divider must stay exactly one terminal row wide");
    let label = concat!("rho ", env!("CARGO_PKG_VERSION"));
    assert!(layout.top_divider.contains(label));
    assert!(layout.bottom_divider.contains('─') && !layout.bottom_divider.contains("rho"));

    let wide = render_footer(&footer, 80);
    assert_eq!(visible_width(&wide.top_divider), 80);
    assert!(wide.top_divider.contains(rho_harness_core::build_info::divider_label()));
}

#[test_case(25; "wide")]
#[test_case(6; "narrow")]
fn top_divider_without_label_fills_the_width(width: usize) {
    let layout = render_footer(&FooterState::default(), width);
    assert_eq!(visible_width(&layout.top_divider), width);
    assert!(!layout.top_divider.contains("rho"));
}

#[test]
fn top_divider_without_label_is_plain_dashes() {
    let layout = render_footer(&FooterState::default(), 25);
    assert_eq!(layout.top_divider.matches('─').count(), 25);
}

#[test]
fn modal_top_divider_reflects_active_input_mode() {
    let mut modal = ModalState::new("Permission Required", "body", vec![]);
    let layout = render(&EditorState::default(), &FooterState::default(), Some(&modal), 80);
    assert!(layout.top_divider.contains("Permission Required"));
    let modes = [
        ("edit", "edit"),
        ("args", "edit"),
        ("reason", "reason"),
        ("pattern", "pattern"),
    ];
    for (mode_label, expected_title) in modes {
        modal.mode = ModalMode::Input {
            prompt_label: mode_label.to_string(),
        };
        let l = render(&EditorState::default(), &FooterState::default(), Some(&modal), 80);
        assert!(l.top_divider.contains(expected_title) && !l.top_divider.contains("Permission Required"));
    }
}

#[test]
fn top_divider_busy_renders_spinner_and_activity_matching_thinking_color() {
    let footer = FooterState {
        activity: Activity::Working,
        thinking_level: Some("medium".into()),
        show_label: true,
        ..FooterState::default()
    };
    let layout = render_footer(&footer, 60);

    assert!(layout.top_divider.starts_with("\x1b[36m"));
    assert!(layout.top_divider.contains("working"));
    assert!(layout.top_divider.contains('\u{280b}'));
    assert!(layout.top_divider.contains("── \u{280b} working "));
    let label = concat!("rho ", env!("CARGO_PKG_VERSION"));
    assert!(layout.top_divider.contains(label));
    assert!(layout.top_divider.contains("───"));
    let stripped = visible_width(&layout.top_divider);
    assert_eq!(stripped, 60, "busy divider must match terminal width");
}

#[test_case(20, &["working", "\u{280b}", "── \u{280b} working "], &["rho"]; "spinner and label")]
#[test_case(10, &["\u{280b}"], &["working"]; "spinner only")]
#[test_case(7, &["── \u{280b} ──"], &["working"]; "spinner between dashes")]
#[test_case(5, &[], &["\u{280b}"]; "dashes only")]
fn top_divider_busy_degrades_with_width(width: usize, present: &[&str], absent: &[&str]) {
    let footer = FooterState {
        activity: Activity::Working,
        show_label: true,
        ..FooterState::default()
    };
    let layout = render_footer(&footer, width);
    assert_mentions(&layout.top_divider, present, absent);
    assert_eq!(visible_width(&layout.top_divider), width);
}

#[test]
fn prompt_show_version_false_omits_version_label() {
    let footer = FooterState {
        show_label: true,
        prompt_config: Some(PromptUiConfig {
            show_version: Some(false),
            ..PromptUiConfig::default()
        }),
        ..FooterState::default()
    };
    let layout = render_footer(&footer, 60);
    assert_eq!(visible_width(&layout.top_divider), 60);
    assert!(!layout.top_divider.contains("rho"));
}

#[test]
fn prompt_divider_label_renders_custom_unicode_glyph_with_exact_width() {
    let idle_footer = FooterState {
        show_label: true,
        prompt_config: Some(PromptUiConfig {
            show_version: Some(false),
            divider_label: Some("ϱ".to_string()),
            ..PromptUiConfig::default()
        }),
        ..FooterState::default()
    };
    let idle = render_footer(&idle_footer, 40);
    assert_eq!(visible_width(&idle.top_divider), 40);
    assert!(idle.top_divider.contains(" ϱ ───"));
    assert!(!idle.top_divider.contains("rho"));

    let busy_footer = FooterState {
        activity: Activity::Working,
        ..idle_footer
    };
    let busy = render_footer(&busy_footer, 40);
    assert_eq!(visible_width(&busy.top_divider), 40);
    assert!(busy.top_divider.contains("working"));
    assert!(busy.top_divider.contains(" ϱ ───"));
}

#[test]
fn divider_style_dim_and_none_behave_cleanly() {
    let dim_footer = FooterState {
        thinking_level: Some("high".into()),
        prompt_config: Some(PromptUiConfig {
            divider_style: Some(DividerStyle::Dim),
            ..PromptUiConfig::default()
        }),
        ..FooterState::default()
    };
    let dim_layout = render_footer(&dim_footer, 20);
    assert!(dim_layout.top_divider.starts_with("\x1b[2m"));

    let none_footer = FooterState {
        prompt_config: Some(PromptUiConfig {
            divider_style: Some(DividerStyle::None),
            ..PromptUiConfig::default()
        }),
        ..FooterState::default()
    };
    let none_layout = render_footer(&none_footer, 20);
    assert_eq!(none_layout.top_divider, "");
    assert_eq!(none_layout.bottom_divider, "");
    assert!(none_layout.cursor_row() < none_layout.height());
}

#[test]
fn context_line_embedded_renders_percentage_and_window_in_bottom_divider() {
    use crate::ui::block::strip_ansi;

    let footer = FooterState {
        context_window: 200_000,
        ..context_line_footer(42.0, ContextLineMode::Embedded, None)
    };
    let layout = render_footer(&footer, 40);
    assert_eq!(visible_width(&layout.bottom_divider), 40);
    let plain = strip_ansi(&layout.bottom_divider);
    assert!(plain.contains("42% / 200k"), "got {plain:?}");
}

#[test]
fn context_line_annotated_with_divider_style_none_ends_with_ansi_reset() {
    let footer = context_line_footer(42.0, ContextLineMode::Annotated, Some(DividerStyle::None));
    let layout = render_footer(&footer, 40);
    assert_eq!(visible_width(&layout.bottom_divider), 40);
    assert!(
        layout.bottom_divider.ends_with("\x1b[0m"),
        "got {:?}",
        layout.bottom_divider
    );
}

#[test]
fn context_line_percentage_with_divider_style_dim_distinguishes_used_and_rest() {
    let footer = context_line_footer(25.0, ContextLineMode::Percentage, Some(DividerStyle::Dim));
    let layout = render_footer(&footer, 40);
    assert_eq!(
        layout.bottom_divider,
        format!("\x1b[32m{}\x1b[2m{}\x1b[0m", "─".repeat(10), "─".repeat(30))
    );
}
