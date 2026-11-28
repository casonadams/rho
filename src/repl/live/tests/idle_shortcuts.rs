use crate::repl::live::batch::LiveBatch;
use crate::repl::live::idle::shortcut::{IdleShortcutContext, handle_shortcut_action};
use crate::ui::interactive::NullBackend;
use crate::ui::interactive::{InputAction, ModalMode, TerminalController};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

struct ShortcutHarness {
    controller: TerminalController<NullBackend>,
    session: crate::repl::ReplSession,
    engine: crate::engine::AgentEngine,
    last_escape_time: Option<std::time::Instant>,
    batch: LiveBatch,
    _temp: rho_test_support::TestDir,
}

impl ShortcutHarness {
    async fn new() -> Self {
        let temp = rho_test_support::TestDir::new();
        std::fs::create_dir_all(temp.join("sessions")).unwrap();
        let (session, engine) = crate::repl::test_session_and_engine(&temp).await;
        Self {
            controller: crate::repl::test_controller(),
            session,
            engine,
            last_escape_time: None,
            batch: LiveBatch::new(),
            _temp: temp,
        }
    }

    async fn act(&mut self, action: InputAction) {
        let ctx = IdleShortcutContext {
            controller: &mut self.controller,
            session: &mut self.session,
            engine: &mut self.engine,
            last_escape_time: &mut self.last_escape_time,
        };
        handle_shortcut_action(action, ctx, &mut self.batch).await.unwrap();
    }
}

#[tokio::test]
async fn test_idle_shortcut_ctrl_c_clears_editor_without_opening_tree() {
    let mut h = ShortcutHarness::new().await;
    h.controller.state_mut().editor_mut().set_text("draft message to clear");

    h.act(InputAction::Clear).await;
    assert_eq!(h.controller.state().editor().text(), "");

    h.act(InputAction::Clear).await;
    assert!(h.controller.state().active_modal().is_none() && h.last_escape_time.is_none());
}

#[tokio::test]
async fn test_idle_shortcut_double_escape_opens_tree_when_empty() {
    let mut h = ShortcutHarness::new().await;

    h.act(InputAction::Cancel).await;
    assert!(h.last_escape_time.is_some() && h.controller.state().active_modal().is_none());

    h.act(InputAction::Cancel).await;
    assert_eq!(h.controller.state().active_modal().unwrap().title, "Conversation Tree");
}

fn send_modal_key(
    controller: &mut TerminalController<NullBackend>,
    event: KeyEvent,
) -> crate::repl::live::modal::ModalKeyResult {
    super::super::modal::handle_modal_key(controller, event, &mut None).unwrap()
}

#[test]
fn test_modal_filter_ctrl_c_clears_query_and_esc_dismisses() {
    let mut controller = crate::repl::test_controller();
    let temp = rho_test_support::TestDir::new();
    let config = rho_harness_core::config::Config {
        config_dir: temp.to_path_buf(),
        sessions_dir: temp.join("sessions"),
        ..Default::default()
    };
    let session = crate::repl::ReplSession::new(config, crate::auth::AuthStore::default(), None);
    super::super::modal::open_model_selector(&session, &mut controller);
    controller.state_mut().active_modal_mut().unwrap().set_filter("claude");

    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(
        send_modal_key(&mut controller, ctrl_c),
        super::super::modal::ModalKeyResult::Handled
    );
    assert_eq!(controller.state().active_modal().unwrap().filter_query, "");

    let esc = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(
        send_modal_key(&mut controller, esc),
        super::super::modal::ModalKeyResult::Handled
    );
    assert!(controller.state().active_modal().is_none());
}

#[test]
fn test_modal_tree_input_ctrl_c_clears_input_text() {
    let tree = crate::repl::single_turn_tree(
        "node-100",
        None,
        vec![rho_harness_core::model::ChatMessage::user("test")],
    );
    let mut controller = crate::repl::test_controller();
    super::super::modal::open_tree_selector(&tree, &mut controller);

    send_modal_key(
        &mut controller,
        KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL),
    );
    send_modal_key(&mut controller, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
    assert_eq!(controller.state().active_modal().unwrap().input.text(), "x");

    send_modal_key(
        &mut controller,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    );
    let modal = controller.state().active_modal().unwrap();
    assert_eq!(modal.input.text(), "");
    assert!(matches!(modal.mode, ModalMode::Input { .. }));
}

#[tokio::test]
async fn test_resume_session_does_not_deadlock_idle_step() {
    let mut h = ShortcutHarness::new().await;
    let temp_dir = rho_test_support::TestDir::new();
    h.session.config.sessions_dir = temp_dir.to_path_buf();
    let mgr = rho_harness_core::session::SessionManager::new(&temp_dir, None).unwrap();
    let session_id = mgr.session_id.clone();

    let mut input =
        crate::repl::input_reader::TerminalInputReader::spawn_with_events(vec![crossterm::event::Event::Key(
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
        )]);

    let modal_ctx = crate::repl::live::idle::modal_action::ModalActionContext {
        controller: &mut h.controller,
        session: &mut h.session,
        engine: &mut h.engine,
        input: &mut input,
    };

    let result = crate::repl::live::idle::modal_action::apply_modal_key_result(
        crate::repl::live::modal::ModalKeyResult::SessionSelected { session_id },
        modal_ctx,
        &mut h.batch,
    )
    .await
    .unwrap();
    assert!(result);

    let event = input.recv().await;
    assert!(event.is_some());
}

#[tokio::test]
async fn test_idle_shortcut_ui_toggles() {
    let mut h = ShortcutHarness::new().await;
    assert!(!h.controller.tools_expanded());

    h.act(InputAction::ToggleExpandTools).await;
    assert!(h.controller.tools_expanded());
    assert_eq!(h.controller.state().system_message(), Some("Tool output: expanded"));

    h.act(InputAction::ToggleExpandTools).await;
    assert!(!h.controller.tools_expanded());
    assert_eq!(h.controller.state().system_message(), Some("Tool output: collapsed"));

    h.act(InputAction::ThinkingToggle).await;
    assert!(h.controller.hide_thinking());
    assert_eq!(h.controller.state().system_message(), Some("Thinking blocks: hidden"));

    h.act(InputAction::ThinkingToggle).await;
    assert!(!h.controller.hide_thinking());
    assert_eq!(h.controller.state().system_message(), Some("Thinking blocks: visible"));
}

#[tokio::test]
async fn test_idle_shortcut_model_selector() {
    let mut h = ShortcutHarness::new().await;

    h.act(InputAction::ModelSelect).await;
    assert_eq!(h.controller.state().active_modal().unwrap().title, "Select Model");
    h.controller.state_mut().pop_modal();
}

#[tokio::test]
async fn test_idle_shortcut_model_cycle_and_auxiliary_actions() {
    let mut h = ShortcutHarness::new().await;

    for action in [
        InputAction::ModelCycleForward,
        InputAction::ModelCycleBackward,
        InputAction::ThinkingCycle,
        InputAction::MessageCopy,
    ] {
        h.act(action).await;
    }

    let _ = h
        .controller
        .push_transcript_item(crate::ui::interactive::TranscriptItem::AssistantText(
            "assistant message to copy".into(),
        ));
    for action in [
        InputAction::MessageCopy,
        InputAction::ClipboardPasteImage,
        InputAction::Ignore,
    ] {
        h.act(action).await;
    }
}
