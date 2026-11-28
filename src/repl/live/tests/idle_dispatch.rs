use crate::repl::interactive::{CompletionSet, InteractiveHistory};
use crate::repl::live::batch::LiveBatch;
use crate::repl::live::idle::LiveIdleContext;
use crate::repl::live::idle::dispatch::{
    IdleInputResult, RawInput, classify_event, handle_focus, handle_misc_action, handle_raw_paste, handle_resize,
    process_raw_input,
};
use crate::repl::live::types::EditorResources;
use crate::ui::interactive::NullBackend;
use crate::ui::interactive::{InputAction, QueueKind, QueuedMessage, TerminalController};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

struct IdleHarness {
    controller: TerminalController<NullBackend>,
    history: InteractiveHistory,
    completions: CompletionSet,
    batch: LiveBatch,
    session: crate::repl::ReplSession,
    engine: crate::engine::AgentEngine,
    input: crate::repl::input_reader::TerminalInputReader,
    last_escape_time: Option<std::time::Instant>,
    _temp: rho_test_support::TestDir,
}

impl IdleHarness {
    async fn new() -> Self {
        let temp = rho_test_support::TestDir::new();
        let (session, engine) = super::common::keyed_session_and_engine(&temp).await;
        Self {
            controller: crate::repl::test_controller(),
            history: InteractiveHistory::with_file(10, temp.join("history.txt")).unwrap(),
            completions: CompletionSet::from_sources(Default::default()),
            batch: LiveBatch::new(),
            session,
            engine,
            input: crate::repl::input_reader::TerminalInputReader::spawn_dummy(),
            last_escape_time: None,
            _temp: temp,
        }
    }

    async fn raw(&mut self, event: Event) -> IdleInputResult {
        let mut resources = EditorResources {
            history: &mut self.history,
            completions: &self.completions,
        };
        let mut ctx = LiveIdleContext {
            session: &mut self.session,
            engine: &mut self.engine,
            last_escape_time: &mut self.last_escape_time,
        };
        process_raw_input(
            &mut self.controller,
            event,
            &mut self.batch,
            &mut resources,
            &mut self.input,
            &mut ctx,
        )
        .await
        .unwrap()
    }

    async fn key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> IdleInputResult {
        self.raw(Event::Key(KeyEvent::new(code, modifiers))).await
    }

    async fn misc(&mut self, action: InputAction) {
        let mut resources = EditorResources {
            history: &mut self.history,
            completions: &self.completions,
        };
        handle_misc_action(
            &mut self.controller,
            &action,
            &mut self.batch,
            &mut resources,
            &mut self.input,
        )
        .await
        .unwrap();
    }
}

fn key_with_kind(kind: KeyEventKind) -> KeyEvent {
    KeyEvent {
        code: KeyCode::Char('x'),
        modifiers: KeyModifiers::NONE,
        kind,
        state: KeyEventState::NONE,
    }
}

#[test]
fn test_classify_event_resize_and_paste() {
    assert!(matches!(
        classify_event(Event::Resize(100, 40)),
        RawInput::Resize(100, 40)
    ));
    assert!(matches!(
        classify_event(Event::Paste("test".to_string())),
        RawInput::Paste(ref s) if s == "test"
    ));
    assert!(matches!(classify_event(Event::FocusGained), RawInput::Focus(true)));
    assert!(matches!(classify_event(Event::FocusLost), RawInput::Focus(false)));
}

#[test]
fn test_classify_event_keys_and_mouse() {
    assert!(matches!(
        classify_event(Event::Key(key_with_kind(KeyEventKind::Press))),
        RawInput::Key(_)
    ));
    assert!(matches!(
        classify_event(Event::Key(key_with_kind(KeyEventKind::Release))),
        RawInput::Skip
    ));

    let mouse_event = Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 0,
        row: 0,
        modifiers: KeyModifiers::NONE,
    });
    assert!(matches!(classify_event(mouse_event), RawInput::Skip));
}

#[tokio::test]
async fn test_resize_and_focus_helpers() {
    let mut h = IdleHarness::new().await;
    let renderer = &h.session.renderer;

    assert!(handle_resize(&mut h.controller, renderer, &mut h.batch, 90, 35).is_ok());
    assert_eq!(h.controller.width(), 90);
    assert_eq!(h.controller.height(), 35);

    assert!(handle_focus(&mut h.controller, renderer, &mut h.batch, true).is_ok());
    assert!(h.controller.focused());

    assert!(handle_focus(&mut h.controller, renderer, &mut h.batch, false).is_ok());
    assert!(!h.controller.focused());
}

#[tokio::test]
async fn test_handle_raw_paste() {
    let mut h = IdleHarness::new().await;

    assert!(
        handle_raw_paste(
            &mut h.controller,
            &h.session.renderer,
            &mut h.batch,
            "hello world".to_string(),
            &h.completions
        )
        .is_ok()
    );
    assert_eq!(h.controller.state().editor().text(), "hello world");
}

#[tokio::test]
async fn test_process_raw_input_events() {
    let mut h = IdleHarness::new().await;

    assert!(matches!(h.raw(Event::Resize(110, 45)).await, IdleInputResult::None));
    assert_eq!(h.controller.width(), 110);

    assert!(matches!(h.raw(Event::FocusGained).await, IdleInputResult::None));
    assert!(h.controller.focused());

    assert!(matches!(h.raw(Event::FocusLost).await, IdleInputResult::None));
    assert!(!h.controller.focused());

    let paste_res = h.raw(Event::Paste("line 1\nline 2".to_string())).await;
    assert!(matches!(paste_res, IdleInputResult::None));
    assert!(h.controller.state().editor().text().contains("line 1"));

    let release = KeyEvent {
        code: KeyCode::Char('a'),
        ..key_with_kind(KeyEventKind::Release)
    };
    assert!(matches!(h.raw(Event::Key(release)).await, IdleInputResult::None));
}

#[tokio::test]
async fn test_process_raw_input_typing_and_submit() {
    let mut h = IdleHarness::new().await;

    h.key(KeyCode::Char('h'), KeyModifiers::NONE).await;
    h.key(KeyCode::Char('i'), KeyModifiers::NONE).await;
    assert_eq!(h.controller.state().editor().text(), "hi");

    match h.key(KeyCode::Enter, KeyModifiers::NONE).await {
        IdleInputResult::Message(msg) => assert_eq!(msg.text, "hi"),
        _ => panic!("Expected message queued result"),
    }
}

#[tokio::test]
async fn prompts_submitted_from_the_editor_are_recorded_in_history() {
    let mut h = IdleHarness::new().await;

    for (text, modifiers) in [("run now", KeyModifiers::NONE), ("run later", KeyModifiers::ALT)] {
        h.controller.state_mut().editor_mut().set_text(text);
        let submitted = h.key(KeyCode::Enter, modifiers).await;
        assert!(matches!(submitted, IdleInputResult::Message(ref m) if m.text == text));
    }

    assert_eq!(h.history.entries(), ["run now", "run later"]);
}

#[tokio::test]
async fn a_prompt_typed_to_a_shown_agent_is_recorded_as_typed() {
    let mut h = IdleHarness::new().await;
    let agent = h.engine.agent_monitor().start("subagents", "audit", "acme/smol", 10);
    agent.set_task("audit-1234");
    agent.finish(rho_harness_core::agents::AgentStatus::Done);
    crate::repl::live::agent_focus::show_agent(&mut h.controller, Some(h.engine.agent_monitor()), Some(agent.id()))
        .unwrap();

    h.controller.state_mut().editor_mut().set_text("also check tests");
    let submitted = h.key(KeyCode::Enter, KeyModifiers::NONE).await;

    assert!(matches!(submitted, IdleInputResult::Message(ref m) if m.text.starts_with("Continue subagent task")));
    assert_eq!(h.history.entries(), ["also check tests"]);
}

#[tokio::test]
async fn test_process_raw_input_shift_enter_inserts_newline() {
    let mut h = IdleHarness::new().await;

    h.key(KeyCode::Char('a'), KeyModifiers::NONE).await;
    let res = h.key(KeyCode::Enter, KeyModifiers::SHIFT).await;
    assert!(matches!(res, IdleInputResult::None));
    assert_eq!(h.controller.state().editor().text(), "a\n");

    h.key(KeyCode::Char('b'), KeyModifiers::NONE).await;
    assert_eq!(h.controller.state().editor().text(), "a\nb");

    match h.key(KeyCode::Enter, KeyModifiers::NONE).await {
        IdleInputResult::Message(msg) => assert_eq!(msg.text, "a\nb"),
        _ => panic!("Expected message queued result"),
    }
}

#[tokio::test]
async fn test_process_raw_input_ctrl_d_exit() {
    let mut h = IdleHarness::new().await;

    let res = h.key(KeyCode::Char('d'), KeyModifiers::CONTROL).await;
    assert!(matches!(res, IdleInputResult::Exit));

    h.controller.state_mut().editor_mut().set_text("not empty");
    let res_non_empty = h.key(KeyCode::Char('d'), KeyModifiers::CONTROL).await;
    assert!(matches!(res_non_empty, IdleInputResult::None));
}

#[tokio::test]
async fn test_misc_action_completion_and_dequeue() {
    let mut h = IdleHarness::new().await;

    h.misc(InputAction::Complete).await;
    h.misc(InputAction::DequeueQueued).await;

    h.controller.state_mut().push_front_queued(QueuedMessage {
        text: "queued item 2".to_string(),
        kind: QueueKind::FollowUp,
    });
    h.controller.state_mut().push_front_queued(QueuedMessage {
        text: "queued item 1".to_string(),
        kind: QueueKind::Steering,
    });

    h.misc(InputAction::DequeueQueued).await;

    assert_eq!(h.controller.state().editor().text(), "queued item 1\nqueued item 2");
}
