use crossterm::event::{KeyCode, KeyEvent};

use super::super::{ModalKeyResult, clear_active_filter, with_active_modal_scroll};
use super::types::{PendingModal, prompt_label_for};
use crate::error::Result;
use crate::ui::interactive::{
    InputAction, InteractionResponse, ModalState, OptionLayout, TerminalBackend, TerminalController, UiAction, map_key,
};

fn captures_typing<B: TerminalBackend>(controller: &TerminalController<B>) -> bool {
    controller
        .state()
        .active_modal()
        .is_some_and(|m| m.allow_custom || m.is_searchable)
}

fn pop_and_cancel_interaction<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    pending: &mut Option<PendingModal>,
) {
    let was_bottom = controller.state().modal_depth() <= 1;
    controller.state_mut().pop_modal();
    if was_bottom && let Some(pending) = pending.take() {
        pending.respond_interaction(InteractionResponse::Cancelled);
    }
}

fn is_horizontal<B: TerminalBackend>(controller: &TerminalController<B>) -> bool {
    controller
        .state()
        .active_modal()
        .is_some_and(|m| m.option_layout == OptionLayout::Horizontal)
}

#[derive(Clone, Copy)]
enum NavKey {
    Left,
    Right,
    Up,
    Down,
}

fn apply_nav_key<B: TerminalBackend>(controller: &mut TerminalController<B>, nav: NavKey) -> bool {
    match (is_horizontal(controller), nav) {
        (true, NavKey::Left) | (false, NavKey::Up) => controller.state_mut().select_previous_modal_option(),
        (true, NavKey::Right) | (false, NavKey::Down) => controller.state_mut().select_next_modal_option(),
        (true, NavKey::Up) => with_active_modal_scroll(controller, |modal, max_scroll| {
            modal.clamp_body_scroll(max_scroll);
            modal.scroll_body_up();
        }),
        (true, NavKey::Down) => {
            with_active_modal_scroll(controller, |modal, max_scroll| modal.scroll_body_down(max_scroll));
        }
        (false, NavKey::Left | NavKey::Right) => return false,
    }
    true
}

fn dispatch_nav_char<B: TerminalBackend>(controller: &mut TerminalController<B>, code: KeyCode) -> bool {
    if captures_typing(controller) {
        return false;
    }
    let nav = match code {
        KeyCode::Char('h') => NavKey::Left,
        KeyCode::Char('l') => NavKey::Right,
        KeyCode::Char('k') => NavKey::Up,
        KeyCode::Char('j') => NavKey::Down,
        _ => return false,
    };
    apply_nav_key(controller, nav)
}

fn insert_modal_character(modal: &mut ModalState, c: char) {
    if modal.is_searchable {
        let mut query = modal.filter_query.clone();
        query.push(c);
        modal.set_filter(&query);
    } else if modal.allow_custom {
        let prompt = prompt_label_for(&modal.title);
        modal.enter_input_mode(prompt);
        modal.input.insert(c);
    }
}

fn handle_char_key<B: TerminalBackend>(controller: &mut TerminalController<B>, key: KeyEvent) {
    if dispatch_nav_char(controller, key.code) {
        return;
    }
    if let InputAction::Edit(UiAction::Insert(c)) = map_key(key)
        && let Some(modal) = controller.state_mut().active_modal_mut()
    {
        insert_modal_character(modal, c);
    }
}

fn clear_filter_or_cancel<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    pending: &mut Option<PendingModal>,
) -> Result<bool> {
    if clear_active_filter(controller)? {
        return Ok(true);
    }
    pop_and_cancel_interaction(controller, pending);
    Ok(false)
}

fn handle_backspace<B: TerminalBackend>(controller: &mut TerminalController<B>) {
    if let Some(modal) = controller.state_mut().active_modal_mut()
        && modal.is_searchable
    {
        let mut query = modal.filter_query.clone();
        query.pop();
        modal.set_filter(&query);
    }
}

fn handle_arrow_key<B: TerminalBackend>(controller: &mut TerminalController<B>, code: KeyCode) {
    let nav = match code {
        KeyCode::Left => NavKey::Left,
        KeyCode::Right => NavKey::Right,
        KeyCode::Up => NavKey::Up,
        KeyCode::Down => NavKey::Down,
        _ => return,
    };
    apply_nav_key(controller, nav);
}

fn select_option_input<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    selected: usize,
    spec: crate::ui::interactive::InteractionInput,
) {
    if let Some(modal) = controller.state_mut().active_modal_mut() {
        modal.selected = selected;
        modal.input_option = Some(selected);
        modal.enter_input_mode(&spec.label);
        if let Some(prefill) = spec.value {
            modal.input.set_text(prefill);
        }
    }
}

fn enter_label_input<B: TerminalBackend>(controller: &mut TerminalController<B>, selected_label: &str) {
    let prompt = prompt_label_for(selected_label);
    if let Some(modal) = controller.state_mut().active_modal_mut() {
        modal.enter_input_mode(prompt);
    }
}

fn respond_selected<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    pending: &mut Option<PendingModal>,
    selected: usize,
) {
    controller.state_mut().pop_modal();
    if let Some(pending) = pending.take() {
        pending.respond_interaction(InteractionResponse::Selected(selected));
    }
}

fn handle_select_enter<B: TerminalBackend>(controller: &mut TerminalController<B>, pending: &mut Option<PendingModal>) {
    let selected = controller.state().active_modal().map_or(0, |modal| modal.selected);
    let selected_label = controller
        .state()
        .active_modal()
        .and_then(|m| m.selected_option())
        .map(|opt| opt.label.clone())
        .unwrap_or_default();
    let option_input = controller
        .state()
        .active_modal()
        .and_then(|m| m.options.get(selected))
        .and_then(|opt| opt.input.clone());

    if let Some(spec) = option_input {
        select_option_input(controller, selected, spec);
    } else if super::types::is_input_trigger(&selected_label) {
        enter_label_input(controller, &selected_label);
    } else {
        respond_selected(controller, pending, selected);
    }
}

fn handle_navigation_key<B: TerminalBackend>(controller: &mut TerminalController<B>, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down => {
            handle_arrow_key(controller, key.code);
            true
        }
        KeyCode::BackTab => {
            controller.state_mut().select_previous_modal_option();
            true
        }
        KeyCode::Tab if key.modifiers.contains(crossterm::event::KeyModifiers::SHIFT) => {
            controller.state_mut().select_previous_modal_option();
            true
        }
        KeyCode::Tab => {
            controller.state_mut().select_next_modal_option();
            true
        }
        _ => false,
    }
}

fn handle_fallback_input<B: TerminalBackend>(controller: &mut TerminalController<B>, key: KeyEvent) {
    match map_key(key) {
        InputAction::ClipboardPasteImage => {
            if let Some(text) = crate::platform::clipboard::get_text_or_image_path_bounded() {
                crate::repl::live::modal::handle_modal_paste(controller, &text);
            }
        }
        InputAction::Edit(UiAction::Insert(c)) => {
            if let Some(modal) = controller.state_mut().active_modal_mut() {
                insert_modal_character(modal, c);
            }
        }
        _ => {}
    }
}

fn handle_action_key<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    key: KeyEvent,
    pending: &mut Option<PendingModal>,
) -> Result<bool> {
    match key.code {
        KeyCode::Char('h') | KeyCode::Char('j') | KeyCode::Char('k') | KeyCode::Char('l') => {
            handle_char_key(controller, key);
        }
        KeyCode::Esc => pop_and_cancel_interaction(controller, pending),
        KeyCode::Char('c') if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => {
            if clear_filter_or_cancel(controller, pending)? {
                return Ok(true);
            }
        }
        KeyCode::Backspace => handle_backspace(controller),
        KeyCode::Enter => handle_select_enter(controller, pending),
        _ => handle_fallback_input(controller, key),
    }
    Ok(false)
}

pub(crate) fn handle_select_mode_key<B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    key: KeyEvent,
    pending: &mut Option<PendingModal>,
) -> Result<ModalKeyResult> {
    if handle_navigation_key(controller, key) {
        controller.redraw()?;
        return Ok(ModalKeyResult::Handled);
    }
    let typing = captures_typing(controller);
    if super::super::try_digit_jump(controller, &key, typing)? {
        return Ok(ModalKeyResult::Handled);
    }
    if handle_action_key(controller, key, pending)? {
        return Ok(ModalKeyResult::Handled);
    }
    controller.redraw()?;
    Ok(ModalKeyResult::Handled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repl::{install_test_interaction, test_option, test_prompt};
    use crate::ui::interactive::InteractionPrompt;
    use crate::ui::interactive::NullBackend;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use tokio::sync::oneshot;

    fn sample_prompt() -> InteractionPrompt {
        test_prompt(
            "Permission",
            "Run tool?",
            vec![test_option("Allow", None), test_option("Deny", None)],
            OptionLayout::Vertical,
        )
    }

    fn setup_test_modal(
        prompt: InteractionPrompt,
    ) -> (
        TerminalController<NullBackend>,
        Option<PendingModal>,
        oneshot::Receiver<InteractionResponse>,
    ) {
        let mut controller = crate::repl::test_controller();
        let mut pending = None;
        let rx = install_test_interaction(&mut controller, prompt, &mut pending);
        (controller, pending, rx)
    }

    #[test]
    fn digits_jump_to_the_numbered_option_without_confirming_it() {
        let (mut controller, mut pending, mut rx) = setup_test_modal(sample_prompt());
        let digit = |c| key(KeyCode::Char(c));

        handle_select_mode_key(&mut controller, digit('2'), &mut pending).unwrap();
        assert_eq!(controller.state().active_modal().unwrap().selected, 1);
        handle_select_mode_key(&mut controller, digit('1'), &mut pending).unwrap();
        assert_eq!(controller.state().active_modal().unwrap().selected, 0);

        handle_select_mode_key(&mut controller, digit('9'), &mut pending).unwrap();
        assert_eq!(
            controller.state().active_modal().unwrap().selected,
            0,
            "a digit past the last option leaves the selection alone"
        );
        handle_select_mode_key(&mut controller, digit('0'), &mut pending).unwrap();
        assert!(
            pending.is_some() && rx.try_recv().is_err(),
            "jumping never answers the prompt"
        );

        handle_select_mode_key(&mut controller, digit('2'), &mut pending).unwrap();
        handle_select_mode_key(&mut controller, key(KeyCode::Enter), &mut pending).unwrap();
        assert_eq!(rx.try_recv().unwrap(), InteractionResponse::Selected(1));
    }

    #[test]
    fn digits_stay_typed_text_when_the_modal_captures_typing() {
        let digit = key(KeyCode::Char('2'));

        let mut custom = sample_prompt();
        custom.allow_custom = true;
        let (mut controller, mut pending, _rx) = setup_test_modal(custom);
        handle_select_mode_key(&mut controller, digit, &mut pending).unwrap();
        let modal = controller.state().active_modal().unwrap();
        assert_eq!(modal.selected, 0);
        assert_eq!(modal.input.text(), "2");

        let (mut controller, mut pending, _rx) = setup_test_modal(sample_prompt());
        controller.state_mut().active_modal_mut().unwrap().is_searchable = true;
        handle_select_mode_key(&mut controller, digit, &mut pending).unwrap();
        let modal = controller.state().active_modal().unwrap();
        assert_eq!(modal.filter_query, "2");
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn test_select_mode_navigation_tab_and_backtab() {
        let (mut controller, mut pending, _rx) = setup_test_modal(sample_prompt());
        assert_eq!(controller.state().active_modal().unwrap().selected, 0);

        let steps = [
            (key(KeyCode::Tab), 1),
            (key(KeyCode::BackTab), 0),
            (key(KeyCode::Tab), 1),
            (KeyEvent::new(KeyCode::Tab, KeyModifiers::SHIFT), 0),
        ];
        for (step, expected) in steps {
            handle_select_mode_key(&mut controller, step, &mut pending).unwrap();
            assert_eq!(controller.state().active_modal().unwrap().selected, expected);
        }
    }

    #[test]
    fn test_select_mode_search_filtering_and_ctrl_c() {
        let (mut controller, mut pending, _rx) = setup_test_modal(sample_prompt());
        controller.state_mut().active_modal_mut().unwrap().is_searchable = true;

        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        let steps = [
            (key(KeyCode::Char('a')), "a"),
            (key(KeyCode::Backspace), ""),
            (key(KeyCode::Char('d')), "d"),
            (ctrl_c, ""),
        ];
        for (step, expected) in steps {
            handle_select_mode_key(&mut controller, step, &mut pending).unwrap();
            assert_eq!(controller.state().active_modal().unwrap().filter_query, expected);
        }
        assert!(controller.state().active_modal().is_some());

        handle_select_mode_key(&mut controller, ctrl_c, &mut pending).unwrap();
        assert!(controller.state().active_modal().is_none());
        assert!(pending.is_none());
    }

    #[test]
    fn test_select_mode_allow_custom_typing() {
        let mut prompt = sample_prompt();
        prompt.allow_custom = true;
        let (mut controller, mut pending, _rx) = setup_test_modal(prompt);

        let char_z = key(KeyCode::Char('z'));
        handle_select_mode_key(&mut controller, char_z, &mut pending).unwrap();
        let modal = controller.state().active_modal().unwrap();
        assert!(matches!(modal.mode, crate::ui::interactive::ModalMode::Input { .. }));
        assert_eq!(modal.input.text(), "z");
    }

    #[test]
    fn test_select_mode_enter_responds() {
        let (mut controller, mut pending, mut rx) = setup_test_modal(sample_prompt());
        let enter = key(KeyCode::Enter);
        handle_select_mode_key(&mut controller, enter, &mut pending).unwrap();
        assert!(controller.state().active_modal().is_none());
        assert!(pending.is_none());
        assert_eq!(rx.try_recv().unwrap(), InteractionResponse::Selected(0));
    }
}
