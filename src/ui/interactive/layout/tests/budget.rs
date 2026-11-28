use crate::ui::interactive::layout::budget::{
    MAX_MODAL_HEIGHT_RATIO, MAX_WIDGET_HEIGHT_RATIO, NormalBudgetInput, compute_normal_budget,
};
use test_case::test_case;

fn sample_budget_input(terminal_height: usize, total_editor_lines: usize, is_modal: bool) -> NormalBudgetInput {
    NormalBudgetInput {
        terminal_height,
        raw_queued_count: 0,
        raw_widgets_count: 0,
        raw_below_widgets_count: 0,
        raw_footer_count: 1,
        total_editor_lines,
        autocomplete_desired: 0,
        is_modal,
    }
}

#[test]
fn test_max_modal_height_ratio_constant() {
    assert_eq!(MAX_MODAL_HEIGHT_RATIO, 0.66);
}

fn modal_cap_at_30_rows() -> usize {
    (30.0 * MAX_MODAL_HEIGHT_RATIO).round() as usize
}

#[test]
fn test_modal_budget_caps_at_66_percent_terminal_height() {
    let budget = compute_normal_budget(&sample_budget_input(30, 50, true));
    assert_eq!(budget.editor_max_lines, modal_cap_at_30_rows());
}

#[test]
fn test_non_modal_budget_does_not_apply_66_percent_cap() {
    let budget = compute_normal_budget(&sample_budget_input(30, 50, false));
    assert!(budget.editor_max_lines > modal_cap_at_30_rows());
}

#[test]
fn test_modal_budget_scales_with_content_below_cap() {
    let input = sample_budget_input(30, 6, true);
    let budget = compute_normal_budget(&input);
    assert_eq!(budget.editor_max_lines, 6);
}

#[test_case(1; "one row")]
#[test_case(2; "two rows")]
#[test_case(4; "four rows")]
#[test_case(8; "eight rows")]
fn test_modal_budget_minimum_allocation_on_tiny_terminal(height: usize) {
    let input = sample_budget_input(height, 20, true);
    let budget = compute_normal_budget(&input);
    assert!(budget.editor_max_lines >= 1);
}

#[test]
fn test_max_widget_height_ratio_constant() {
    assert_eq!(MAX_WIDGET_HEIGHT_RATIO, 0.60);
}

#[test_case(50, (30.0 * MAX_WIDGET_HEIGHT_RATIO).round() as usize; "capped at 60 percent of the terminal height")]
#[test_case(8, 8; "collapsed widgets unaffected by the cap")]
fn test_widget_budget(raw_widgets_count: usize, widget_count: usize) {
    let input = NormalBudgetInput {
        raw_widgets_count,
        ..sample_budget_input(30, 1, false)
    };
    assert_eq!(compute_normal_budget(&input).widget_count, widget_count);
}
