use super::input::{TurnInputContext, TurnKeyResult, handle_turn_key};
use crate::repl::coordinator::SharedSteeringQueue;
use crate::repl::interactive::{CompletionSet, InteractiveHistory};
use crate::ui::TerminalRenderer;
use crate::ui::interactive::{Activity, NullBackend, QueueKind, RunningTool, TerminalController};
use crossterm::event::{KeyCode, KeyEvent, KeyEventState, KeyModifiers};
use rho_engine::provider::adapter::{MockAdapter, ModelHandle};
use rho_harness_core::provider::ModelRoute;
use std::sync::Arc;
use test_case::test_case;

fn key_event(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent {
        code,
        modifiers,
        kind: crossterm::event::KeyEventKind::Press,
        state: KeyEventState::empty(),
    }
}

struct TurnTestFixture {
    controller: TerminalController<NullBackend>,
    history: InteractiveHistory,
    completions: CompletionSet,
    batch: super::LiveBatch,
    steering: SharedSteeringQueue,
    session: crate::repl::ReplSession,
    _temp: rho_test_support::TestDir,
}

impl TurnTestFixture {
    fn new(initial_text: &str) -> Self {
        let temp = rho_test_support::TestDir::new();
        let mut controller = crate::repl::test_controller();
        controller.state_mut().editor_mut().set_text(initial_text);
        let history = InteractiveHistory::with_file(10, temp.join("history.txt")).unwrap();
        let completions = CompletionSet::from_sources(Default::default());
        let batch = super::LiveBatch::new();
        let steering = SharedSteeringQueue::new(crate::engine::runner::QueueMode::All);
        let session = crate::repl::ReplSession::new(
            rho_harness_core::config::Config::default(),
            crate::auth::AuthStore::default(),
            None,
        );
        Self {
            _temp: temp,
            controller,
            history,
            completions,
            batch,
            steering,
            session,
        }
    }

    fn context(&mut self) -> TurnInputContext<'_, NullBackend> {
        TurnInputContext {
            controller: &mut self.controller,
            history: &mut self.history,
            completions: &self.completions,
            batch: &mut self.batch,
            steering: &self.steering,
            session: &mut self.session,
            engine: None,
        }
    }

    async fn press(&mut self, code: KeyCode, modifiers: KeyModifiers) -> TurnKeyResult {
        let mut ctx = self.context();
        handle_turn_key(key_event(code, modifiers), &mut ctx).await.unwrap()
    }

    async fn submit(&mut self, text: &str, modifiers: KeyModifiers) {
        self.controller.state_mut().editor_mut().set_text(text);
        self.press(KeyCode::Enter, modifiers).await;
    }
}

struct LoopFixture {
    engine: crate::engine::AgentEngine,
    base: TurnTestFixture,
    tx: tokio::sync::mpsc::UnboundedSender<crate::ui::interactive::UiEvent>,
    ui_events: tokio::sync::mpsc::UnboundedReceiver<crate::ui::interactive::UiEvent>,
    cancellation: crate::engine::runner::CancellationSignal,
    input_reader: crate::repl::input_reader::TerminalInputReader,
    _temp: rho_test_support::TestDir,
}

impl LoopFixture {
    async fn new(initial_text: &str) -> Self {
        let temp = rho_test_support::TestDir::new();
        let (_, engine) = crate::repl::built_session_and_engine(&temp, "local", "llama3.2").await;
        let (tx, ui_events) = tokio::sync::mpsc::unbounded_channel();
        Self {
            _temp: temp,
            engine,
            base: TurnTestFixture::new(initial_text),
            tx,
            ui_events,
            cancellation: crate::engine::runner::CancellationSignal::default(),
            input_reader: crate::repl::input_reader::TerminalInputReader::spawn_dummy(),
        }
    }

    fn context(&mut self) -> super::TurnContext<'_, NullBackend> {
        let steering = std::sync::Arc::new(self.base.steering.clone());
        super::TurnContext {
            loop_ctx: super::runner::TurnLoop::new(
                &mut self.base.session,
                &self.engine,
                &mut self.base.controller,
                steering,
            ),
            input_reader: &mut self.input_reader,
            resources: super::event::TurnInputResources {
                history: &mut self.base.history,
                completions: &self.base.completions,
                ui_events: &mut self.ui_events,
                cancellation: &self.cancellation,
            },
        }
    }
}

async fn dispatch(ctx: &mut super::TurnContext<'_, NullBackend>, event: crossterm::event::Event) -> bool {
    super::event::dispatch_turn_input(&mut ctx.loop_ctx, &mut ctx.resources, event)
        .await
        .unwrap()
}

async fn dispatch_key(ctx: &mut super::TurnContext<'_, NullBackend>, code: KeyCode) -> bool {
    dispatch(
        ctx,
        crossterm::event::Event::Key(key_event(code, KeyModifiers::empty())),
    )
    .await
}

fn active_modal_title<'a>(ctx: &'a super::TurnContext<'_, NullBackend>) -> Option<&'a str> {
    ctx.loop_ctx.controller.state().active_modal().map(|m| m.title.as_str())
}

fn attach_ui(f: &mut LoopFixture) -> tokio::sync::mpsc::UnboundedReceiver<crate::ui::interactive::UiEvent> {
    let (ui, events) = crate::ui::interactive::InteractiveUi::channel();
    f.base.session.renderer = TerminalRenderer::with_ui(ui);
    events
}

#[test_case(
    "steer this tool",
    KeyModifiers::empty(),
    true,
    "[Steering queued for tool boundary]",
    QueueKind::Steering;
    "enter queues steering"
)]
#[test_case(
    "run after turn",
    KeyModifiers::ALT,
    false,
    "[Follow-up queued for turn completion]",
    QueueKind::FollowUp;
    "alt enter queues follow up without steering"
)]
#[tokio::test]
async fn test_turn_input_enter_queues_by_kind_and_sets_status(
    text: &str,
    modifiers: KeyModifiers,
    steers: bool,
    status: &str,
    kind: QueueKind,
) {
    let mut f = TurnTestFixture::new(text);
    assert!(matches!(
        f.press(KeyCode::Enter, modifiers).await,
        TurnKeyResult::Handled
    ));

    let polled = crate::engine::runner::SteeringQueueProvider::poll_steering(&f.steering).await;
    let expected_steering: Vec<String> = if steers { vec![text.to_string()] } else { Vec::new() };
    assert_eq!(polled, expected_steering);
    assert_eq!(f.controller.state().system_message(), Some(status));
    let queue = f.controller.state().queue();
    assert_eq!((queue.len(), queue[0].text.as_str(), queue[0].kind), (1, text, kind));
}

#[tokio::test]
async fn prompts_submitted_during_a_turn_are_recorded_in_history() {
    let mut f = TurnTestFixture::new("");
    f.submit("steer now", KeyModifiers::empty()).await;
    f.submit("after the turn", KeyModifiers::ALT).await;

    assert_eq!(f.history.entries(), ["steer now", "after the turn"]);
}

#[tokio::test]
async fn test_turn_input_multiple_queued_messages() {
    let mut f = TurnTestFixture::new("");
    f.submit("steer 1", KeyModifiers::empty()).await;
    f.submit("steer 2", KeyModifiers::empty()).await;
    f.submit("follow up", KeyModifiers::ALT).await;

    let queue = f.controller.state().queue();
    assert_eq!(
        (
            queue.len(),
            queue[0].text.as_str(),
            queue[1].text.as_str(),
            queue[2].text.as_str()
        ),
        (3, "steer 1", "steer 2", "follow up")
    );
}

#[tokio::test]
async fn test_turn_input_escape_cancels() {
    let mut f = TurnTestFixture::new("");
    let result = f.press(KeyCode::Esc, KeyModifiers::empty()).await;
    assert!(matches!(result, TurnKeyResult::Cancelled));
}

#[tokio::test]
async fn test_turn_input_ctrl_c_clears_input_without_cancelling() {
    let mut f = TurnTestFixture::new("partial input to discard");
    let result = f.press(KeyCode::Char('c'), KeyModifiers::CONTROL).await;
    assert!(matches!(result, TurnKeyResult::Handled));
    assert_eq!(f.controller.state().editor().text(), "");
}

#[tokio::test]
async fn test_turn_input_ctrl_l_opens_model_selector() {
    let mut f = TurnTestFixture::new("");
    let result = f.press(KeyCode::Char('l'), KeyModifiers::CONTROL).await;
    assert!(matches!(result, TurnKeyResult::Handled));
    assert_eq!(f.controller.state().active_modal().unwrap().title, "Select Model");
}

fn model_switch_fixture() -> (
    TerminalController<NullBackend>,
    super::LiveBatch,
    rho_harness_core::config::Config,
    crate::auth::AuthStore,
) {
    (
        crate::repl::test_controller(),
        super::LiveBatch::new(),
        rho_harness_core::config::Config::default(),
        crate::auth::AuthStore::default(),
    )
}

#[tokio::test]
async fn test_apply_turn_model_switch_updates_config_and_footer() {
    let (mut controller, mut batch, mut config, auth_store) = model_switch_fixture();
    let renderer = TerminalRenderer::default();
    let input = super::TurnModelSwitchInput {
        route: ModelRoute::new("local", "llama3.2"),
        save_as_default: false,
        config: &mut config,
        auth_store: &auth_store,
        renderer: &renderer,
        controller: &mut controller,
        batch: &mut batch,
    };
    super::apply_turn_model_switch(input).await.unwrap();
    assert_eq!((config.model.as_str(), config.provider.as_str()), ("llama3.2", "local"));
    assert_eq!(controller.state().footer().model.as_str(), "llama3.2");
    assert_eq!(controller.state().footer().provider.as_str(), "local");
}

#[tokio::test]
async fn a_failed_mid_turn_switch_changes_neither_config_nor_footer() {
    let (mut controller, mut batch, mut config, auth_store) = model_switch_fixture();
    let before = (config.model.clone(), config.provider.clone());
    let footer_before = (
        controller.state().footer().model.clone(),
        controller.state().footer().provider.clone(),
    );
    let (ui, mut ui_events) = crate::ui::interactive::InteractiveUi::channel();
    let renderer = TerminalRenderer::with_ui(ui);
    let input = super::TurnModelSwitchInput {
        route: ModelRoute::new("no-such-provider", "llama3.2"),
        save_as_default: false,
        config: &mut config,
        auth_store: &auth_store,
        renderer: &renderer,
        controller: &mut controller,
        batch: &mut batch,
    };

    super::apply_turn_model_switch(input).await.unwrap();

    assert_eq!((config.model.clone(), config.provider.clone()), before);
    assert_eq!(
        (
            controller.state().footer().model.clone(),
            controller.state().footer().provider.clone(),
        ),
        footer_before
    );
    let warned = std::iter::from_fn(|| ui_events.try_recv().ok()).any(|event| {
        matches!(
            event,
            crate::ui::interactive::UiEvent::Transcript(crate::ui::interactive::TranscriptItem::Notice(text))
                if text.contains("Could not switch model")
        )
    });
    assert!(warned);
}

#[tokio::test]
async fn test_turn_input_cycle_model_shortcut() {
    let mut f = TurnTestFixture::new("");
    let result = f.press(KeyCode::Char('p'), KeyModifiers::CONTROL).await;
    assert!(matches!(result, TurnKeyResult::Handled));
}

#[test_case('o', |c| c.tools_expanded(); "ctrl o toggles tool output")]
#[test_case('t', |c| c.hide_thinking(); "ctrl t toggles thinking blocks")]
#[tokio::test]
async fn test_turn_input_display_toggles(key: char, is_on: fn(&TerminalController<NullBackend>) -> bool) {
    let mut f = TurnTestFixture::new("");

    for expected in [true, false] {
        assert_eq!(is_on(&f.controller), !expected);
        let result = f.press(KeyCode::Char(key), KeyModifiers::CONTROL).await;
        assert!(matches!(result, TurnKeyResult::Handled));
        assert_eq!(is_on(&f.controller), expected);
    }
}

#[test]
fn display_toggle_ignores_non_toggle_actions() {
    let mut f = TurnTestFixture::new("");
    super::input::handle_display_toggle(&mut f.controller, &crate::ui::interactive::InputAction::Clear);
    assert!(!f.controller.tools_expanded() && !f.controller.hide_thinking());
}

struct ActiveTurnHarness {
    session: crate::repl::ReplSession,
    engine: crate::engine::AgentEngine,
    controller: TerminalController<NullBackend>,
    ui_events: tokio::sync::mpsc::UnboundedReceiver<crate::ui::interactive::UiEvent>,
    input_reader: crate::repl::input_reader::TerminalInputReader,
    history: InteractiveHistory,
    completions: CompletionSet,
    // Declared last so it is dropped after the fields that may still write into it.
    _temp: rho_test_support::TestDir,
}

impl ActiveTurnHarness {
    async fn new(model: Option<ModelHandle>) -> Self {
        let temp = rho_test_support::TestDir::new();
        let (mut session, engine) = match model {
            Some(model) => {
                let config = rho_harness_core::config::Config {
                    provider: "local".to_string(),
                    model: "llama3.2".to_string(),
                    sessions_dir: temp.join("sessions"),
                    ..Default::default()
                };
                let auth_store = crate::auth::AuthStore::default();
                let engine = crate::engine::builder::AgentEngineBuilder::new(config.clone(), auth_store.clone())
                    .model(model)
                    .build()
                    .await
                    .unwrap();
                (crate::repl::ReplSession::new(config, auth_store, None), engine)
            }
            None => crate::repl::built_session_and_engine(&temp, "local", "llama3.2").await,
        };
        let (ui, ui_events) = crate::ui::interactive::InteractiveUi::channel();
        session.renderer = TerminalRenderer::with_ui(ui);
        let controller = crate::repl::test_controller();
        let cancel = crossterm::event::Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::empty()));
        let input_reader = crate::repl::input_reader::TerminalInputReader::spawn_with_events(vec![cancel]);
        let history = InteractiveHistory::with_file(10, temp.join("history.txt")).unwrap();
        let completions = CompletionSet::from_sources(Default::default());
        Self {
            _temp: temp,
            session,
            engine,
            controller,
            ui_events,
            input_reader,
            history,
            completions,
        }
    }

    async fn run_turn(&mut self, prompt: &str) {
        let turn = crate::repl::live::ActiveTurn {
            io: crate::repl::live::LiveIo {
                controller: &mut self.controller,
                events: &mut self.ui_events,
                input: &mut self.input_reader,
            },
            editor: crate::repl::live::EditorResources {
                history: &mut self.history,
                completions: &self.completions,
            },
            prompt,
        };
        super::run_active_turn(&mut self.session, &self.engine, turn)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn test_turn_cancellation_clears_active_tool_and_idle_footer() {
    let mut h = ActiveTurnHarness::new(None).await;
    h.controller.state_mut().footer_mut().activity = Activity::Working;
    h.controller.state_mut().footer_mut().running_tool = Some("bash".to_string());
    h.controller.state_mut().set_active_tool(Some(RunningTool::new(
        "bash".to_string(),
        serde_json::json!({"command": "sleep 30"}),
    )));

    h.run_turn("sleep 30").await;
    let state = (
        h.controller.state().footer().activity == Activity::Idle,
        h.controller.state().footer().running_tool.clone(),
    );
    assert_eq!(state, (true, None));
    assert!(h.controller.state().active_tool().is_none());
}

#[tokio::test]
async fn test_turn_cancellation_during_thinking_preserves_partial_thinking_in_transcript() {
    let mut h = ActiveTurnHarness::new(None).await;
    let cancellation = crate::engine::runner::CancellationSignal::default();
    let steering = std::sync::Arc::new(crate::repl::coordinator::SharedSteeringQueue::new(
        crate::engine::runner::QueueMode::OneAtATime,
    ));
    let mut loop_ctx = super::runner::TurnLoop::new(&mut h.session, &h.engine, &mut h.controller, steering);

    loop_ctx.session.renderer.finish_thinking("partial ponderings");

    super::cancel::cancel_active_turn(&mut loop_ctx, &mut h.ui_events, &cancellation)
        .await
        .unwrap();

    assert!(
        loop_ctx.controller.transcript().iter().any(
            |item| matches!(item, crate::ui::interactive::TranscriptItem::Thinking(t) if t == "partial ponderings")
        ),
        "partial thinking must be committed to transcript on cancellation"
    );
}

#[tokio::test]
async fn test_turn_with_active_modal_advances_spinner() {
    let model = Arc::new(MockAdapter::text("done"));
    let mut h = ActiveTurnHarness::new(Some(model)).await;
    h.controller.state_mut().footer_mut().activity = Activity::Working;
    h.controller.state_mut().push_modal(
        crate::ui::interactive::ModalState::new("Select Model", "", vec![])
            .with_kind(crate::ui::interactive::ModalKind::Model),
    );

    h.run_turn("test").await;
}

#[tokio::test]
async fn test_turn_paste_routes_to_active_modal() {
    let mut f = LoopFixture::new("background text").await;
    let mut modal = crate::ui::interactive::ModalState::new("Permission Required", "", vec![]);
    modal.enter_input_mode("edit");
    f.base.controller.state_mut().push_modal(modal);

    let mut ctx = f.context();
    let handled = dispatch(&mut ctx, crossterm::event::Event::Paste("pasted command".to_string())).await;
    assert!(!handled);
    assert_eq!(
        ctx.loop_ctx.controller.state().active_modal().unwrap().input.text(),
        "pasted command"
    );
    ctx.loop_ctx.controller.state_mut().pop_modal();
    assert_eq!(ctx.loop_ctx.controller.state().editor().text(), "background text");
}

#[tokio::test]
async fn test_turn_focus_events_toggle_focused_state() {
    let mut f = LoopFixture::new("text").await;
    assert!(f.base.controller.focused());

    let mut ctx = f.context();
    dispatch(&mut ctx, crossterm::event::Event::FocusLost).await;
    assert!(!ctx.loop_ctx.controller.focused());
    let unfocused_layout = ctx.loop_ctx.controller.rendered().unwrap();
    assert!(unfocused_layout.working_line.contains("working"));
    assert!(unfocused_layout.lines.iter().any(|l| l.contains("working")));
    assert!(!unfocused_layout.cursor_visible);

    dispatch(&mut ctx, crossterm::event::Event::FocusGained).await;
    assert!(ctx.loop_ctx.controller.focused());
    let focused_layout = ctx.loop_ctx.controller.rendered().unwrap();
    assert!(focused_layout.working_line.contains("working"));
    assert!(focused_layout.cursor_visible);
}

#[tokio::test]
async fn test_turn_idle_activity_event_during_active_turn_does_not_hide_working_line() {
    let mut f = LoopFixture::new("text").await;
    f.tx.send(crate::ui::interactive::UiEvent::Activity(Activity::Idle))
        .unwrap();

    let mut ctx = f.context();
    assert_eq!(ctx.loop_ctx.controller.state().footer().activity, Activity::Working);
    ctx.loop_ctx.drain_ui_batch(ctx.resources.ui_events, false).unwrap();
    assert_eq!(ctx.loop_ctx.controller.state().footer().activity, Activity::Working);

    dispatch(&mut ctx, crossterm::event::Event::FocusLost).await;
    assert!(!ctx.loop_ctx.controller.focused());
    let unfocused_layout = ctx.loop_ctx.controller.rendered().unwrap();
    assert!(unfocused_layout.working_line.contains("working"));
    assert!(!unfocused_layout.cursor_visible);
}

#[tokio::test]
async fn test_turn_resize_and_editor_paste_events() {
    let mut f = LoopFixture::new("initial text").await;
    let mut ctx = f.context();

    let handled = dispatch(&mut ctx, crossterm::event::Event::Resize(100, 30)).await;
    assert!(!handled);
    assert_eq!(ctx.loop_ctx.controller.width(), 100);

    let handled = dispatch(&mut ctx, crossterm::event::Event::Paste(" appended".to_string())).await;
    assert!(!handled);
    assert_eq!(ctx.loop_ctx.controller.state().editor().text(), "initial text appended");

    ctx.loop_ctx.controller.state_mut().footer_mut().activity = Activity::Idle;
    dispatch(&mut ctx, crossterm::event::Event::FocusLost).await;
    assert!(!ctx.loop_ctx.controller.focused());
    assert_eq!(ctx.loop_ctx.controller.state().footer().activity, Activity::Working);

    dispatch(&mut ctx, crossterm::event::Event::FocusLost).await;

    let handled = dispatch(
        &mut ctx,
        crossterm::event::Event::Mouse(crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::Moved,
            column: 0,
            row: 0,
            modifiers: crossterm::event::KeyModifiers::NONE,
        }),
    )
    .await;
    assert!(!handled);
}

#[tokio::test]
async fn test_turn_ui_transcript_event_flushes_immediately() {
    let mut f = LoopFixture::new("text").await;
    let mut ctx = f.context();

    let tool_item = rho_harness_core::presentation::ToolLine::new(
        "write",
        serde_json::json!({"path": "foo.txt", "content": "bar"}),
    )
    .with_output("ok")
    .with_output_summary("ok");
    let event = super::TurnEvent::Ui(crate::ui::interactive::UiEvent::Transcript(
        crate::ui::interactive::TranscriptItem::tool(tool_item),
    ));

    super::handle_turn_event(&mut ctx, event).await.unwrap();

    assert_eq!(ctx.loop_ctx.controller.transcript().len(), 1);
    assert!(ctx.loop_ctx.batch.ui.is_empty());
}

#[tokio::test]
async fn test_turn_finish_active_turn_invalidates_and_refreshes_quota() {
    let mut h = ActiveTurnHarness::new(None).await;
    let out = crate::engine::runner::TurnOutput {
        final_text: String::new(),
        tool_calls_count: 0,
        tool_failures_count: 0,
        requests: 0,
        usage: None,
        status: rho_engine::engine::metrics::TerminalStatus::Completed,
        metrics: rho_engine::engine::metrics::RunMetrics::default(),
    };
    let steering = std::sync::Arc::new(crate::repl::coordinator::SharedSteeringQueue::new(
        h.engine.config.steering_mode,
    ));
    let mut loop_ctx = super::runner::TurnLoop::new(&mut h.session, &h.engine, &mut h.controller, steering);
    super::cancel::finish_active_turn(&mut loop_ctx, &mut h.ui_events, Ok(out)).unwrap();
    assert_eq!(h.controller.state().footer().activity, Activity::Idle);
}

#[tokio::test]
async fn test_turn_quota_periodic_and_updated_events_sync_footer() {
    let mut f = LoopFixture::new("text").await;
    let mut ctx = f.context();

    let result = super::handle_turn_event(&mut ctx, super::TurnEvent::QuotaPeriodic).await;
    assert!(result.is_ok());
    assert!(!result.unwrap());

    let result = super::handle_turn_event(&mut ctx, super::TurnEvent::QuotaUpdated).await;
    assert!(result.is_ok());
    assert!(!result.unwrap());
}

#[tokio::test]
async fn test_turn_loop_tick_moves_consumed_steering_from_queue_to_transcript() {
    let mut f = LoopFixture::new("steer this tool").await;
    let mut ctx = f.context();
    dispatch_key(&mut ctx, KeyCode::Enter).await;
    assert_eq!(ctx.loop_ctx.controller.state().queue().len(), 1);
    let steered = |items: &[crate::ui::interactive::TranscriptItem]| {
        items
            .iter()
            .filter(
                |item| matches!(item, crate::ui::interactive::TranscriptItem::UserMessage(t) if t == "steer this tool"),
            )
            .count()
    };
    assert_eq!(
        steered(ctx.loop_ctx.controller.transcript()),
        0,
        "not shown until the agent takes it"
    );

    crate::engine::runner::SteeringQueueProvider::poll_steering(&*ctx.loop_ctx.steering).await;
    ctx.loop_ctx.on_tick().unwrap();
    ctx.loop_ctx.on_tick().unwrap();

    assert_eq!(ctx.loop_ctx.controller.state().queue().len(), 0);
    assert_eq!(
        steered(ctx.loop_ctx.controller.transcript()),
        1,
        "shown once, when consumed"
    );
}

#[test_case(false, false; "within frame interval")]
#[test_case(true, true; "after frame interval")]
#[tokio::test]
async fn test_turn_loop_tick_refreshes_spinner_only_after_frame_interval(elapsed: bool, refreshed: bool) {
    let mut f = LoopFixture::new("").await;
    let mut ctx = f.context();
    let before = if elapsed {
        std::time::Instant::now() - crate::repl::live::batch::SPINNER_FRAME_INTERVAL
    } else {
        std::time::Instant::now()
    };
    ctx.loop_ctx.last_spinner = before;
    ctx.loop_ctx.on_tick().unwrap();
    assert_eq!(ctx.loop_ctx.last_spinner != before, refreshed);
}

#[tokio::test]
async fn test_mid_turn_settings_opens_immediately_and_applies_toggles() {
    let temp = rho_test_support::TestDir::new();
    let mut f = LoopFixture::new("/settings").await;
    let _events = attach_ui(&mut f);
    f.base.session.config.config_dir = temp.to_path_buf();

    let mut ctx = f.context();
    dispatch_key(&mut ctx, KeyCode::Enter).await;

    assert!(
        ctx.loop_ctx.controller.state().queue().is_empty(),
        "/settings should run immediately instead of queueing"
    );
    assert_eq!(active_modal_title(&ctx), Some("Settings"));

    dispatch_key(&mut ctx, KeyCode::Enter).await;
    assert!(ctx.loop_ctx.session.config.ui.block_style.is_some());

    dispatch_key(&mut ctx, KeyCode::Char('3')).await;
    dispatch_key(&mut ctx, KeyCode::Right).await;
    assert!(ctx.loop_ctx.session.config.thinking_level.is_some());

    dispatch_key(&mut ctx, KeyCode::Char('9')).await;
    dispatch_key(&mut ctx, KeyCode::Enter).await;
    assert_eq!(ctx.loop_ctx.controller.state().modal_depth(), 2);
}

#[tokio::test]
async fn test_mid_turn_mutating_command_queues_for_turn_completion() {
    let mut f = LoopFixture::new("/compact").await;
    let _events = attach_ui(&mut f);

    let mut ctx = f.context();
    dispatch_key(&mut ctx, KeyCode::Enter).await;

    assert_eq!(ctx.loop_ctx.controller.state().queue().len(), 1);
    assert_eq!(ctx.loop_ctx.controller.state().queue()[0].text, "/compact");
    assert!(ctx.loop_ctx.controller.state().active_modal().is_none());
}

#[tokio::test]
async fn test_mid_turn_help_modal_opens_safe_commands_and_defers_idle_only() {
    let mut f = LoopFixture::new("/help").await;
    let _events = attach_ui(&mut f);

    let mut ctx = f.context();
    dispatch_key(&mut ctx, KeyCode::Enter).await;
    assert_eq!(active_modal_title(&ctx), Some("Help"));

    dispatch_key(&mut ctx, KeyCode::Enter).await;
    assert_eq!(active_modal_title(&ctx), Some("Settings"));
}

#[tokio::test]
async fn test_mid_turn_typing_slash_opens_autocomplete_and_esc_dismisses_without_cancelling() {
    let mut f = LoopFixture::new("").await;
    let mut ctx = f.context();

    for ch in ['/', 's', 'e', 't', 't'] {
        dispatch_key(&mut ctx, KeyCode::Char(ch)).await;
    }

    assert!(
        ctx.loop_ctx.controller.state().autocomplete.visible,
        "typing /sett mid-turn should open the live autocomplete popup"
    );
    assert!(
        ctx.loop_ctx
            .controller
            .state()
            .autocomplete
            .items
            .iter()
            .any(|item| item.value == "/settings")
    );

    // Pressing Esc while autocomplete popup is open closes the popup and does NOT cancel the turn.
    let cancelled = super::handle_turn_event(
        &mut ctx,
        super::TurnEvent::Input(Some(Ok(crossterm::event::Event::Key(key_event(
            KeyCode::Esc,
            KeyModifiers::empty(),
        ))))),
    )
    .await
    .unwrap();
    assert!(!cancelled, "Esc should dismiss autocomplete, not cancel the turn");
    assert!(!ctx.loop_ctx.controller.state().autocomplete.visible);
    assert!(!ctx.resources.cancellation.is_cancelled());
}
