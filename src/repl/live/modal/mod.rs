pub(crate) mod actions;
pub mod agents;
pub mod branch_summary;
pub mod btw;
pub mod interaction;
pub mod selectors;
pub mod settings;
#[cfg(test)]
mod tests;
pub mod tree;

use crate::error::Result;
use crate::ui::interactive::{
    EditorState, InputAction, ModalKind, ModalMode, ModalState, TerminalBackend, TerminalController, UiAction, map_key,
    modal_body_max_scroll,
};
use crossterm::event::{KeyCode, KeyEvent};
use rho_harness_core::config::ModelRole;
use rho_harness_core::provider::ModelRoute;

pub use interaction::{PendingModal, install_interaction};
pub use selectors::{SessionListing, refresh_session_selector};
pub use selectors::{
    open_help_selector, open_login_selector, open_mcp_selector, open_model_selector, open_model_selector_with_default,
    open_models_selector, open_role_model_selector, open_search_engine_selector, open_session_selector,
    open_tools_selector, refresh_open_model_selector, update_models_role_description, update_tools_search_engine,
};
pub use settings::{open_settings_selector, update_settings_model_description};
pub use tree::open_tree_selector;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModalKeyResult {
    NotHandled,
    Handled,
    ModelSelected {
        model: String,
        provider: String,
        save_as_default: bool,
    },
    TreeNodeSelected {
        node_id: String,
    },
    NodeLabelUpdated {
        node_id: String,
        label: String,
    },
    SessionSelected {
        session_id: String,
    },
    SessionDeleted {
        session_id: String,
    },
    BranchSummaryChosen {
        leaf_id: String,
        old_leaf: String,
        summarize: bool,
    },
    ThinkingLevelSelected {
        level: Option<String>,
        save_as_default: bool,
    },
    LoginProviderSelected {
        provider: String,
    },
    McpServerToggled {
        server: String,
    },
    HelpCommandSelected {
        command: String,
    },
    OpenModelSelector {
        save_as_default: bool,
    },
    OpenModelsMenu,
    OpenRoleModelSelector {
        role: ModelRole,
    },
    RoleModelSelected {
        role: ModelRole,
        model: Option<ModelRoute>,
    },
    OpenToolsMenu,
    OpenSearchEngineSelector,
    SearchEngineSelected {
        engine: String,
    },
    WebSearchToggled {
        enabled: bool,
    },
    WebFetchToggled {
        enabled: bool,
    },
    McpToggled {
        enabled: bool,
    },
    PermissionToggled {
        enabled: bool,
    },
    BlockStyleToggled {
        style: String,
    },
    AgentBoxToggled {
        boxed: bool,
    },
    ShowLabelToggled {
        shown: bool,
    },
    ThinkingOutputToggled {
        hidden: bool,
    },
    ToolOutputToggled {
        expanded: bool,
    },
    CursorToggled {
        cursor: String,
    },
    BtwSubmit(String),
    BtwCopy,
    BtwClose,
}

fn apply_motion_action(input: &mut EditorState, action: &UiAction) -> bool {
    match action {
        UiAction::MoveLeft => input.move_left(),
        UiAction::MoveRight => input.move_right(),
        UiAction::MoveWordLeft => input.move_word_left(),
        UiAction::MoveWordRight => input.move_word_right(),
        UiAction::MoveToStart => input.move_to_start(),
        UiAction::MoveToEnd => input.move_to_end(),
        _ => return false,
    }
    true
}

fn apply_mutation_action(input: &mut EditorState, action: UiAction) {
    match action {
        UiAction::Insert(c) => input.insert(c),
        UiAction::InsertNewline => input.insert_newline(),
        UiAction::Backspace => input.backspace(),
        UiAction::Delete => input.delete(),
        UiAction::DeleteWordBackward => input.delete_word_backward(),
        UiAction::DeleteWordForward => input.delete_word_forward(),
        UiAction::DeleteToLineStart => input.delete_to_line_start(),
        UiAction::DeleteToLineEnd => input.delete_to_line_end(),
        UiAction::Yank => input.yank(),
        UiAction::Undo => input.undo(),
        UiAction::Paste(text) => input.handle_paste(&text),
        _ => {}
    }
}

pub(crate) fn apply_modal_edit_key<B: TerminalBackend>(controller: &mut TerminalController<B>, key: KeyEvent) {
    match map_key(key) {
        InputAction::Clear => {
            if let Some(modal) = controller.state_mut().active_modal_mut() {
                modal.input.set_text("");
            }
        }
        InputAction::ClipboardPasteImage => {
            if let Some(text) = crate::platform::clipboard::get_text_or_image_path_bounded()
                && let Some(modal) = controller.state_mut().active_modal_mut()
            {
                apply_input_edit(&mut modal.input, UiAction::Paste(text));
            }
        }
        InputAction::Edit(action) => {
            if let Some(modal) = controller.state_mut().active_modal_mut() {
                apply_input_edit(&mut modal.input, action);
            }
        }
        _ => {}
    }
}

pub(crate) fn apply_input_edit(input: &mut EditorState, action: UiAction) {
    if !apply_motion_action(input, &action) {
        apply_mutation_action(input, action);
    }
}

pub(crate) fn pop_and_cancel<B: TerminalBackend>(controller: &mut TerminalController<B>) -> Result<()> {
    controller.state_mut().pop_modal();
    controller.redraw()?;
    Ok(())
}

pub(crate) fn apply_filter<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    character: Option<char>,
) -> Result<()> {
    if let Some(modal) = controller.state_mut().active_modal_mut() {
        let mut query = modal.filter_query.clone();
        if let Some(c) = character {
            query.push(c);
        } else {
            query.pop();
        }
        modal.set_filter(&query);
    }
    controller.redraw()?;
    Ok(())
}

pub(crate) fn clear_active_filter<B: TerminalBackend>(controller: &mut TerminalController<B>) -> Result<bool> {
    let has_filter = controller
        .state()
        .active_modal()
        .is_some_and(|m| !m.filter_query.is_empty());
    if has_filter {
        if let Some(modal) = controller.state_mut().active_modal_mut() {
            modal.set_filter("");
        }
        controller.redraw()?;
    }
    Ok(has_filter)
}

pub(crate) fn clear_filter_or_cancel<B: TerminalBackend>(controller: &mut TerminalController<B>) -> Result<bool> {
    if clear_active_filter(controller)? {
        Ok(false)
    } else {
        pop_and_cancel(controller)?;
        Ok(true)
    }
}

pub(crate) fn with_active_modal_scroll<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    apply: impl FnOnce(&mut ModalState, usize),
) {
    let (w, h) = (controller.terminal_width(), controller.terminal_height());
    let draft = controller.state().editor().text().to_string();
    if let Some(modal) = controller.state_mut().active_modal_mut() {
        let max_scroll = modal_body_max_scroll(modal, &draft, w, h);
        apply(modal, max_scroll);
    }
}

pub(crate) fn is_newline_key(key: &KeyEvent) -> bool {
    use crossterm::event::KeyModifiers;
    (key.code == KeyCode::Enter
        && key
            .modifiers
            .intersects(KeyModifiers::SHIFT | KeyModifiers::ALT | KeyModifiers::CONTROL))
        || (key.code == KeyCode::Char('j') && key.modifiers.contains(KeyModifiers::CONTROL))
        || key.code == KeyCode::Char('\n')
}

fn is_nav_prev(key: &KeyEvent, is_searchable: bool) -> bool {
    use crossterm::event::{KeyCode, KeyModifiers};
    match key.code {
        KeyCode::Up | KeyCode::BackTab => true,
        KeyCode::Tab if key.modifiers.contains(KeyModifiers::SHIFT) => true,
        KeyCode::Char('k') if !is_searchable && key.modifiers.is_empty() => true,
        _ => false,
    }
}

fn is_nav_next(key: &KeyEvent, is_searchable: bool) -> bool {
    use crossterm::event::{KeyCode, KeyModifiers};
    match key.code {
        KeyCode::Down => true,
        KeyCode::Tab if !key.modifiers.contains(KeyModifiers::SHIFT) => true,
        KeyCode::Char('j') if !is_searchable && key.modifiers.is_empty() => true,
        _ => false,
    }
}

fn try_digit_jump<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    key: &KeyEvent,
    is_searchable: bool,
) -> Result<bool> {
    use crossterm::event::{KeyCode, KeyModifiers};
    if is_searchable || key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) {
        return Ok(false);
    }
    let KeyCode::Char(c) = key.code else {
        return Ok(false);
    };
    if !('1'..='9').contains(&c) {
        return Ok(false);
    }
    let idx = (c as usize).saturating_sub('1' as usize);
    let count = controller.state().active_modal().map_or(0, |m| m.options.len());
    if idx < count
        && let Some(modal) = controller.state_mut().active_modal_mut()
    {
        modal.selected = idx;
        controller.redraw()?;
    }
    Ok(true)
}

fn try_search_key<B: TerminalBackend>(controller: &mut TerminalController<B>, key: &KeyEvent) -> Result<bool> {
    use crossterm::event::{KeyCode, KeyModifiers};
    match key.code {
        KeyCode::Backspace => {
            apply_filter(controller, None)?;
            Ok(true)
        }
        KeyCode::Char(c) if !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => {
            apply_filter(controller, Some(c))?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

pub(crate) fn handle_selector_nav<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    key: &KeyEvent,
) -> Result<bool> {
    use crossterm::event::{KeyCode, KeyModifiers};

    let is_searchable = controller.state().active_modal().is_some_and(|m| m.is_searchable);

    if is_nav_prev(key, is_searchable) {
        controller.state_mut().select_previous_modal_option();
        controller.redraw()?;
        return Ok(true);
    }
    if is_nav_next(key, is_searchable) {
        controller.state_mut().select_next_modal_option();
        controller.redraw()?;
        return Ok(true);
    }
    if try_digit_jump(controller, key, is_searchable)? {
        return Ok(true);
    }
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        clear_filter_or_cancel(controller)?;
        return Ok(true);
    }
    if is_searchable {
        return try_search_key(controller, key);
    }
    Ok(false)
}

pub(crate) fn handle_selector_key<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    key: KeyEvent,
    select: impl FnOnce(&mut TerminalController<B>) -> Result<ModalKeyResult>,
) -> Result<ModalKeyResult> {
    match key.code {
        KeyCode::Enter => select(controller),
        KeyCode::Esc => {
            pop_and_cancel(controller)?;
            Ok(ModalKeyResult::Handled)
        }
        _ => {
            handle_selector_nav(controller, &key)?;
            Ok(ModalKeyResult::Handled)
        }
    }
}

/// Closes the selector and maps its highlighted option; `Handled` when `on_enter` yields nothing.
pub(crate) fn select_highlighted<B: TerminalBackend, F>(
    controller: &mut TerminalController<B>,
    on_enter: F,
) -> Result<ModalKeyResult>
where
    F: FnOnce(&crate::ui::interactive::ModalOption) -> Option<ModalKeyResult>,
{
    let selected = controller
        .state()
        .active_modal()
        .and_then(|m| m.selected_option())
        .cloned();
    pop_and_cancel(controller)?;
    Ok(selected.as_ref().and_then(on_enter).unwrap_or(ModalKeyResult::Handled))
}

pub(crate) fn dispatch_simple_selector<B: TerminalBackend, F>(
    controller: &mut TerminalController<B>,
    key: KeyEvent,
    on_enter: F,
) -> Result<ModalKeyResult>
where
    F: FnOnce(&crate::ui::interactive::ModalOption) -> Option<ModalKeyResult>,
{
    handle_selector_key(controller, key, |controller| select_highlighted(controller, on_enter))
}

pub fn handle_modal_paste<B: TerminalBackend>(controller: &mut TerminalController<B>, text: &str) -> bool {
    let Some(active) = controller.state().active_modal() else {
        return false;
    };
    let is_input_mode = matches!(active.mode, ModalMode::Input { .. });
    let is_searchable = active.is_searchable;
    let allow_custom = active.allow_custom;
    let title = active.title.clone();
    let filter_query = active.filter_query.clone();
    let selected = active.selected;
    let option_input = active.options.get(selected).and_then(|o| o.input.clone());

    if is_input_mode {
        if let Some(modal) = controller.state_mut().active_modal_mut() {
            apply_input_edit(&mut modal.input, UiAction::Paste(text.to_string()));
        }
    } else if active.a2ui.is_some() {
        return interaction::handle_a2ui_modal_paste(controller, text);
    } else if is_searchable {
        let mut query = filter_query;
        query.push_str(text);
        if let Some(modal) = controller.state_mut().active_modal_mut() {
            modal.set_filter(&query);
        }
    } else if allow_custom {
        let prompt = interaction::prompt_label_for(&title);
        if let Some(modal) = controller.state_mut().active_modal_mut() {
            modal.enter_input_mode(prompt);
            apply_input_edit(&mut modal.input, UiAction::Paste(text.to_string()));
        }
    } else if let Some(spec) = option_input
        && let Some(modal) = controller.state_mut().active_modal_mut()
    {
        modal.selected = selected;
        modal.input_option = Some(selected);
        modal.enter_input_mode(&spec.label);
        if let Some(prefill) = spec.value {
            modal.input.set_text(prefill);
        }
        apply_input_edit(&mut modal.input, UiAction::Paste(text.to_string()));
    }
    true
}

pub fn handle_modal_key<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    key: KeyEvent,
    pending: &mut Option<PendingModal>,
) -> Result<ModalKeyResult> {
    let Some(active) = controller.state().active_modal() else {
        return Ok(ModalKeyResult::NotHandled);
    };

    if key.kind == crossterm::event::KeyEventKind::Release {
        return Ok(ModalKeyResult::Handled);
    }

    if active.a2ui.is_some() {
        return interaction::handle_a2ui_modal_key(controller, key, pending);
    }

    match active.kind.clone() {
        ModalKind::Model => selectors::handle_model_key(controller, key),
        ModalKind::RoleModel(role) => selectors::handle_role_model_key(controller, key, role),
        ModalKind::Help => selectors::handle_help_key(controller, key),
        ModalKind::Settings => settings::handle_settings_key(controller, key),
        ModalKind::Session => selectors::handle_session_key(controller, key),
        ModalKind::BranchSummary { leaf_id, old_leaf } => {
            branch_summary::handle_branch_summary_key(controller, key, leaf_id, old_leaf)
        }
        ModalKind::Tree => tree::handle_tree_key(controller, key),
        ModalKind::SearchEngine => selectors::handle_search_engine_key(controller, key),
        ModalKind::Tools => selectors::handle_tools_key(controller, key),
        ModalKind::Mcp => selectors::handle_mcp_key(controller, key),
        ModalKind::Login => selectors::handle_login_key(controller, key),
        ModalKind::Models => selectors::handle_models_key(controller, key),
        ModalKind::Btw => btw::handle_btw_key(controller, key),
        ModalKind::Generic => interaction::handle_interaction_key(controller, key, pending),
    }
}
