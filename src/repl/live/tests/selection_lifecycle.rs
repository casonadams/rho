use crate::repl::{install_test_interaction, test_option, test_prompt};
use crate::ui::interactive::NullBackend;
use crate::ui::interactive::{
    InteractionInput, InteractionPrompt, InteractionResponse, ModalMode, OptionLayout, TerminalController,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokio::sync::oneshot;

struct ModalDriver {
    controller: TerminalController<NullBackend>,
    pending: Option<crate::repl::live::modal::PendingModal>,
}

impl ModalDriver {
    fn new(draft: Option<&str>) -> Self {
        let mut controller = crate::repl::test_controller();
        if let Some(draft) = draft {
            controller.state_mut().editor_mut().set_text(draft);
        }
        Self {
            controller,
            pending: None,
        }
    }

    fn with_prompt(draft: Option<&str>, prompt: InteractionPrompt) -> (Self, oneshot::Receiver<InteractionResponse>) {
        let mut driver = Self::new(draft);
        let rx = install_test_interaction(&mut driver.controller, prompt, &mut driver.pending);
        (driver, rx)
    }

    fn send(&mut self, code: KeyCode) {
        self.send_mod(code, KeyModifiers::NONE);
    }

    fn send_mod(&mut self, code: KeyCode, mods: KeyModifiers) {
        let _ =
            super::super::modal::handle_modal_key(&mut self.controller, KeyEvent::new(code, mods), &mut self.pending)
                .unwrap();
    }

    fn assert_top(&self, depth: usize, title: &str) {
        assert_eq!(self.controller.state().modal_depth(), depth);
        assert_eq!(self.controller.state().active_modal().unwrap().title, title);
    }

    fn assert_escapes_back_to_draft(&mut self, titles_below: &[&str], draft: &str) {
        for (depth, title) in titles_below.iter().enumerate().rev() {
            self.send(KeyCode::Esc);
            self.assert_top(depth + 1, title);
        }
        self.send(KeyCode::Esc);
        assert_eq!(self.controller.state().modal_depth(), 0);
        assert!(self.controller.state().active_modal().is_none());
        assert_eq!(self.controller.state().editor().text(), draft);
    }
}

fn test_session(temp: &std::path::Path, model: &str) -> crate::repl::ReplSession {
    let config = rho_harness_core::config::Config {
        config_dir: temp.to_path_buf(),
        model: model.to_string(),
        ..Default::default()
    };
    crate::repl::ReplSession::new(config, crate::auth::AuthStore::default(), None)
}

fn setup_searchable_modal() -> (ModalDriver, rho_test_support::TestDir, usize) {
    let mut driver = ModalDriver::new(Some("in-progress user draft"));
    let cursor = driver.controller.state().editor().cursor();
    let temp = rho_test_support::TestDir::new();
    let session = test_session(&temp, &rho_harness_core::config::Config::default().model);
    super::super::modal::open_model_selector(&session, &mut driver.controller);
    (driver, temp, cursor)
}

#[test]
fn test_searchable_selection_typing_and_ctrl_c() {
    let (mut driver, _temp, _) = setup_searchable_modal();
    driver.send(KeyCode::Char('c'));
    assert_eq!(driver.controller.state().active_modal().unwrap().filter_query, "c");
    driver.send_mod(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(driver.controller.state().active_modal().unwrap().filter_query, "");
}

#[test]
fn test_searchable_selection_esc_restores_draft() {
    let (mut driver, _temp, cursor_before) = setup_searchable_modal();
    driver.send(KeyCode::Esc);
    assert!(driver.controller.state().active_modal().is_none());
    assert_eq!(
        (
            driver.controller.state().editor().text(),
            driver.controller.state().editor().cursor()
        ),
        ("in-progress user draft", cursor_before)
    );
}

fn input(label: &str, value: Option<&str>) -> Option<InteractionInput> {
    Some(InteractionInput {
        label: label.into(),
        value: value.map(str::to_string),
    })
}

fn sample_permission_prompt() -> InteractionPrompt {
    test_prompt(
        "Perm",
        "run",
        vec![test_option("Allow", None), test_option("Deny", input("reason", None))],
        OptionLayout::Vertical,
    )
}

#[test]
fn test_interaction_input_transition_and_escape_back() {
    let (mut driver, _rx) = ModalDriver::with_prompt(None, sample_permission_prompt());

    driver.send(KeyCode::Down);
    driver.send(KeyCode::Enter);
    assert!(matches!(
        driver.controller.state().active_modal().unwrap().mode,
        ModalMode::Input { .. }
    ));

    driver.send(KeyCode::Char('s'));
    driver.send(KeyCode::Esc);
    assert!(matches!(
        driver.controller.state().active_modal().unwrap().mode,
        ModalMode::Select
    ));
}

#[test]
fn test_interaction_double_escape_cancels_and_restores_draft() {
    let (mut driver, mut rx) = ModalDriver::with_prompt(Some("prompt waiting to send"), sample_permission_prompt());

    driver.send(KeyCode::Esc);
    assert!(
        driver.controller.state().active_modal().is_none()
            && driver.controller.state().editor().text() == "prompt waiting to send"
    );
    assert_eq!(rx.try_recv().unwrap(), InteractionResponse::Cancelled);
}

fn custom_input_prompt(label: &str, tag: &str, value: &str) -> InteractionPrompt {
    test_prompt(
        "Input",
        "Prompt:",
        vec![test_option(label, input(tag, Some(value)))],
        OptionLayout::Vertical,
    )
}

#[test]
fn test_interaction_custom_input_submit_delivers_input_and_restores_draft() {
    let prompt = custom_input_prompt("Custom", "tag", "v1.0.0");
    let (mut driver, mut rx) = ModalDriver::with_prompt(Some("queued user question"), prompt);

    driver.send(KeyCode::Enter);
    assert_eq!(driver.controller.state().active_modal().unwrap().input.text(), "v1.0.0");

    driver.send(KeyCode::Enter);
    assert!(
        driver.controller.state().active_modal().is_none()
            && driver.controller.state().editor().text() == "queued user question"
    );
    assert_eq!(
        rx.try_recv().unwrap(),
        InteractionResponse::SelectedWithInput {
            index: 0,
            text: "v1.0.0".into()
        }
    );
}

#[test]
fn test_tree_and_settings_ctrl_c_dismiss_restores_draft() {
    let mut driver = ModalDriver::new(Some("my unsent prompt"));

    super::super::modal::open_settings_selector(None, None, None, &mut driver.controller);
    driver.send_mod(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(
        driver.controller.state().active_modal().is_none()
            && driver.controller.state().editor().text() == "my unsent prompt"
    );

    let tree = rho_harness_core::session::tree::SessionTree::new();
    super::super::modal::open_tree_selector(&tree, &mut driver.controller);
    driver.send_mod(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(
        driver.controller.state().active_modal().is_none()
            && driver.controller.state().editor().text() == "my unsent prompt"
    );
}

#[test]
fn test_interaction_custom_input_shift_enter_inserts_newline() {
    let (mut driver, mut rx) = ModalDriver::with_prompt(None, custom_input_prompt("Edit", "cmd", "echo line1"));

    driver.send(KeyCode::Enter);
    driver.send_mod(KeyCode::Enter, KeyModifiers::SHIFT);
    driver.send(KeyCode::Char('2'));
    assert_eq!(
        driver.controller.state().active_modal().unwrap().input.text(),
        "echo line1\n2"
    );

    driver.send(KeyCode::Enter);
    assert!(driver.controller.state().active_modal().is_none());
    assert_eq!(
        rx.try_recv().unwrap(),
        InteractionResponse::SelectedWithInput {
            index: 0,
            text: "echo line1\n2".into()
        }
    );
}

#[test]
fn test_install_interaction_forwards_option_layout() {
    let mut prompt = sample_permission_prompt();
    prompt.option_layout = OptionLayout::Horizontal;
    let (driver, _rx) = ModalDriver::with_prompt(None, prompt);

    let modal = driver.controller.state().active_modal().unwrap();
    assert_eq!(modal.option_layout, OptionLayout::Horizontal);
    assert_eq!(modal.body_scroll, 0);
}

#[test]
fn test_settings_hierarchical_escape_back_navigation() {
    let mut driver = ModalDriver::new(Some("draft to preserve"));
    let temp = rho_test_support::TestDir::new();
    let session = test_session(&temp, "claude-3-7-sonnet");

    super::super::modal::open_settings_selector(Some("claude-3-7-sonnet"), None, None, &mut driver.controller);
    driver.assert_top(1, "Settings");

    super::super::modal::open_models_selector(&session, &mut driver.controller);
    driver.assert_top(2, "Models");

    super::super::modal::open_model_selector_with_default(&session, &mut driver.controller, true);
    driver.assert_top(3, "Select Model");

    driver.assert_escapes_back_to_draft(&["Settings", "Models"], "draft to preserve");
}

#[test]
fn test_tools_and_permissions_hierarchical_escape_back_navigation() {
    let mut driver = ModalDriver::new(Some("unsent prompt"));
    let temp = rho_test_support::TestDir::new();
    let session = test_session(&temp, &rho_harness_core::config::Config::default().model);

    super::super::modal::open_settings_selector(None, None, None, &mut driver.controller);
    driver.assert_top(1, "Settings");

    super::super::modal::open_tools_selector(&session, &mut driver.controller);
    driver.assert_top(2, "Tools & Permissions");

    super::super::modal::open_search_engine_selector(&session, &mut driver.controller);
    driver.assert_top(3, "Select Search Engine");

    driver.assert_escapes_back_to_draft(&["Settings", "Tools & Permissions"], "unsent prompt");
}
