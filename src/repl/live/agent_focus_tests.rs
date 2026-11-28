use super::*;
use crate::repl::live::batch::LiveBatch;
use crate::ui::interactive::{InteractionResponder, NullBackend, OptionLayout, UiEvent};
use rho_harness_core::agents::AgentHandle;
use rho_harness_core::config::ApprovalFocus;

fn controller() -> TerminalController<NullBackend> {
    crate::repl::test_controller()
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn running_agent(monitor: &AgentMonitor, label: &str) -> AgentHandle {
    let handle = monitor.start("subagents", label, "acme/smol", 10);
    handle.event(AgentEvent::Task("Audit the parser".into()));
    handle
}

#[test]
fn a_running_agent_streams_its_reply_and_shows_its_running_tool_like_the_main_agent() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "audit");
    handle.event(AgentEvent::tool_call(
        "bash",
        serde_json::json!({ "command": "make test" }),
        None,
    ));
    let with_tool = frame(monitor.record(handle.id()).unwrap());
    assert_eq!(
        with_tool.items,
        [TranscriptItem::UserMessage("Audit the parser".into())]
    );
    let tool = with_tool.running_tool.expect("bash gets a live card");
    assert_eq!(tool.name, "bash");

    handle.event(AgentEvent::Tool(
        rho_harness_core::presentation::ToolLine::new("bash", serde_json::json!({ "command": "make test" }))
            .with_output("ok")
            .with_output_summary("ok")
            .with_duration_ms(5),
    ));
    handle.event(AgentEvent::Text("Tests pass".into()));
    let streaming = frame(monitor.record(handle.id()).unwrap());
    assert_eq!(streaming.items.len(), 2, "{:?}", streaming.items);
    assert_eq!(
        streaming.streaming,
        Some(StreamingText {
            kind: StreamKind::Reply,
            text: "Tests pass".into()
        })
    );
    assert_eq!(streaming.running_tool, None);

    handle.finish(AgentStatus::Done);
    let settled = frame(monitor.record(handle.id()).unwrap());
    assert_eq!(
        settled.items.last(),
        Some(&TranscriptItem::AssistantText("Tests pass".into()))
    );
    assert_eq!(settled.streaming, None);
}

#[test]
fn a_running_agents_thinking_streams_like_its_reply() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "audit");
    handle.stream(rho_harness_core::agents::Streamed::Thinking, "Checking the parser");

    let thinking = frame(monitor.record(handle.id()).unwrap());

    assert_eq!(thinking.items, [TranscriptItem::UserMessage("Audit the parser".into())]);
    assert_eq!(
        thinking.streaming,
        Some(StreamingText {
            kind: StreamKind::Thinking,
            text: "Checking the parser".into()
        })
    );
}

#[test]
fn tools_without_a_live_card_and_unfinished_calls_follow_the_main_agents_rules() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "scout");
    handle.event(AgentEvent::tool_call("rg", serde_json::json!({ "pattern": "x" }), None));
    assert_eq!(frame(monitor.record(handle.id()).unwrap()).running_tool, None);

    handle.finish(AgentStatus::Cancelled);
    let stopped = frame(monitor.record(handle.id()).unwrap());
    assert_eq!(
        stopped.items.last(),
        Some(&TranscriptItem::Notice("\u{2717} rg did not finish".into()))
    );
}

#[test]
fn a_fast_tool_started_beside_a_running_bash_leaves_its_card_up_like_the_main_agent() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "scout");
    handle.event(AgentEvent::tool_call(
        "bash",
        serde_json::json!({ "command": "make" }),
        None,
    ));
    handle.call_output("building\n");
    handle.event(AgentEvent::tool_call("rg", serde_json::json!({ "pattern": "x" }), None));

    let shown = frame(monitor.record(handle.id()).unwrap());

    assert_eq!(shown.running_tool.map(|tool| tool.name).as_deref(), Some("bash"));
    assert_eq!(shown.running_output, "building\n");
}

#[test]
fn the_shown_agents_write_streams_into_its_card_as_the_model_writes_it() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "writer");
    let mut c = controller();
    show_agent(&mut c, Some(&monitor), Some(handle.id())).unwrap();
    let tail = |c: &TerminalController<NullBackend>| c.state().active_tool().map(|tool| tool.output.clone());

    handle.preview_call("write", serde_json::json!({}), None);
    handle.call_output("alpha\n");
    assert!(refresh(&mut c, &monitor).unwrap());
    assert_eq!(tail(&c).as_deref(), Some("alpha\n"));

    handle.call_output("beta\n");
    assert!(refresh(&mut c, &monitor).unwrap());
    assert_eq!(tail(&c).as_deref(), Some("alpha\nbeta\n"));

    handle.preview_call("write", serde_json::json!({ "path": "a.txt" }), None);
    handle.call_output("alpha\n");
    assert!(refresh(&mut c, &monitor).unwrap());
    let tool = c.state().active_tool().expect("the write keeps its card");
    assert_eq!(tool.output, "alpha\n");

    let args = serde_json::json!({ "path": "a.txt", "text": "alpha\n" });
    handle.event(AgentEvent::Tool(
        rho_harness_core::presentation::ToolLine::new("write", args).with_duration_ms(5),
    ));
    refresh(&mut c, &monitor).unwrap();
    assert!(c.state().active_tool().is_none());
    assert_eq!(c.transcript().len(), 2);
}

#[test]
fn the_shown_agents_edit_card_follows_its_arguments_as_they_stream() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "fixer");
    let mut c = controller();
    show_agent(&mut c, Some(&monitor), Some(handle.id())).unwrap();
    let shown = |c: &TerminalController<NullBackend>| c.state().active_tool().map(|tool| tool.arguments.clone());

    let partial = serde_json::json!({ "path": "a.rs", "edits": [{ "oldText": "fn a" }] });
    handle.preview_call("edit", partial.clone(), None);
    assert!(refresh(&mut c, &monitor).unwrap());
    assert_eq!(shown(&c), Some(partial));

    let full = serde_json::json!({ "path": "a.rs", "edits": [{ "oldText": "fn a", "newText": "fn b" }] });
    handle.preview_call("edit", full.clone(), None);
    assert!(refresh(&mut c, &monitor).unwrap());
    assert_eq!(shown(&c), Some(full));
}

#[test]
fn a_long_outputs_card_keeps_tailing_after_the_record_starts_cutting_its_front() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "builder");
    let mut c = controller();
    show_agent(&mut c, Some(&monitor), Some(handle.id())).unwrap();
    handle.preview_call("bash", serde_json::json!({ "command": "make" }), None);

    for round in 0..6 {
        handle.call_output(&format!("{}round {round}\n", "x".repeat(99_000)));
        assert!(refresh(&mut c, &monitor).unwrap(), "round {round} changed the card");
        let tail = c
            .state()
            .active_tool()
            .map(|tool| tool.output.clone())
            .unwrap_or_default();
        assert!(tail.ends_with(&format!("round {round}\n")), "round {round} is the tail");
    }
    let events = monitor.record(handle.id()).unwrap().events;
    assert!(matches!(events.last(), Some(AgentEvent::ToolCall { dropped, .. }) if *dropped > 0));
}

#[test]
fn the_shown_agents_reply_streams_in_place_and_settles_into_the_transcript() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "audit");
    let mut c = controller();
    show_agent(&mut c, Some(&monitor), Some(handle.id())).unwrap();
    handle.stream(rho_harness_core::agents::Streamed::Text, "Look");
    assert!(refresh(&mut c, &monitor).unwrap());
    handle.stream(rho_harness_core::agents::Streamed::Text, "ing closer");
    assert!(refresh(&mut c, &monitor).unwrap());
    assert_eq!(c.transcript().len(), 1, "a reply being written is not settled yet");

    handle.finish_text("Looking closer");
    handle.finish(AgentStatus::Done);
    refresh(&mut c, &monitor).unwrap();
    assert_eq!(
        c.transcript().last(),
        Some(&TranscriptItem::AssistantText("Looking closer".into()))
    );
    assert_eq!(c.transcript().len(), 2);
}

#[test]
fn the_main_agents_output_is_held_while_an_agent_is_shown_and_replayed_on_return() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "audit");
    let mut c = controller();
    let mut batch = LiveBatch::turn();
    c.push_transcript_item(TranscriptItem::UserMessage("main prompt".into()))
        .unwrap();
    show_agent(&mut c, Some(&monitor), Some(handle.id())).unwrap();

    batch
        .enqueue(
            &mut c,
            UiEvent::Transcript(TranscriptItem::Notice("main kept working".into())),
        )
        .unwrap();
    assert_eq!(c.transcript(), [TranscriptItem::UserMessage("Audit the parser".into())]);

    show_agent(&mut c, Some(&monitor), None).unwrap();
    assert_eq!(
        c.transcript(),
        [
            TranscriptItem::UserMessage("main prompt".into()),
            TranscriptItem::Notice("main kept working".into()),
        ]
    );
}

#[test]
fn the_view_follows_the_agent_into_the_round_that_continues_its_task() {
    let monitor = AgentMonitor::default();
    let first = running_agent(&monitor, "audit");
    first.finish(AgentStatus::Done);
    let mut c = controller();
    show_agent(&mut c, Some(&monitor), Some(first.id())).unwrap();
    let other = running_agent(&monitor, "other");
    refresh(&mut c, &monitor).unwrap();
    assert_eq!(c.viewed_agent(), Some(first.id()), "another agent is not followed");

    let next = monitor.start("subagents", "audit", "acme/smol", 10);
    next.event(AgentEvent::Task("Also check tests".into()));
    assert!(refresh(&mut c, &monitor).unwrap());

    assert_eq!(c.viewed_agent(), Some(next.id()));
    assert_ne!(c.viewed_agent(), Some(other.id()));
    assert_eq!(c.transcript(), [TranscriptItem::UserMessage("Also check tests".into())]);
}

#[test]
fn an_event_past_the_kept_cap_is_appended_without_replaying_the_view() {
    use crate::ui::interactive::controller::ansi::CLEAR_SCREEN_AND_SCROLLBACK;
    use crate::ui::interactive::controller::tests::fake::{Operation, controller as fake_controller};
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "audit");
    for n in 0..600 {
        handle.event(AgentEvent::Task(format!("step {n}")));
    }
    let (mut c, operations, _) = fake_controller(80);
    show_agent(&mut c, Some(&monitor), Some(handle.id())).unwrap();
    refresh(&mut c, &monitor).unwrap();
    operations.borrow_mut().clear();

    handle.event(AgentEvent::Task("step 600".into()));
    assert!(refresh(&mut c, &monitor).unwrap());

    let ops = operations.borrow();
    assert!(
        !ops.iter()
            .any(|op| matches!(op, Operation::Write(text) if text == CLEAR_SCREEN_AND_SCROLLBACK)),
        "the view is not replayed"
    );
    let written: String = ops
        .iter()
        .filter_map(|op| match op {
            Operation::Write(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(written.contains("step 600"));
    assert!(!written.contains("step 599"), "only the new event is written");
    assert_eq!(
        c.transcript().last(),
        Some(&TranscriptItem::UserMessage("step 600".into()))
    );
}

#[test]
fn dropped_events_are_counted_in_the_footer_title_not_the_transcript() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "audit");
    for n in 0..500 {
        handle.event(AgentEvent::Task(format!("step {n}")));
    }
    let mut c = controller();
    show_agent(&mut c, Some(&monitor), Some(handle.id())).unwrap();
    assert_eq!(
        c.transcript().first(),
        Some(&TranscriptItem::UserMessage("step 0".into()))
    );
    let title = c.state().footer().viewing.clone().unwrap();
    assert!(title.contains("1 earlier event not kept"), "{title}");
}

#[test]
fn the_shown_agent_is_resynced_only_when_the_monitor_changes() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "audit");
    let mut c = controller();
    show_agent(&mut c, Some(&monitor), Some(handle.id())).unwrap();
    assert_eq!(c.view_synced_version(), None);

    assert!(!refresh(&mut c, &monitor).unwrap());
    assert_eq!(c.view_synced_version(), Some(monitor.version()));
    assert!(!refresh(&mut c, &monitor).unwrap());

    handle.stream(rho_harness_core::agents::Streamed::Text, "Look");
    assert_ne!(c.view_synced_version(), Some(monitor.version()));
    assert!(refresh(&mut c, &monitor).unwrap());
    assert_eq!(c.view_synced_version(), Some(monitor.version()));
}

#[test]
fn enter_while_an_agent_is_shown_takes_the_prompt_for_that_agent() {
    let monitor = AgentMonitor::default();
    let handle = running_agent(&monitor, "audit");
    let mut c = controller();
    c.state_mut().editor_mut().set_text("also check tests");
    assert_eq!(
        take_submission(&mut c, &key(KeyCode::Enter)),
        None,
        "not while the main agent is shown"
    );

    show_agent(&mut c, Some(&monitor), Some(handle.id())).unwrap();
    let shifted = KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT);
    assert_eq!(take_submission(&mut c, &shifted), None, "Shift+Enter adds a line");
    assert_eq!(
        take_submission(&mut c, &key(KeyCode::Enter)).as_deref(),
        Some("also check tests")
    );
    assert!(c.state().editor().text().is_empty());
    assert_eq!(take_submission(&mut c, &key(KeyCode::Enter)), None, "nothing typed");
}

async fn engine() -> (crate::engine::AgentEngine, rho_test_support::TestDir) {
    let temp = rho_test_support::TestDir::new();
    let config = rho_harness_core::config::Config {
        provider: "local".to_string(),
        model: "llama3.2".to_string(),
        ..crate::repl::live::modal::selectors::test_support::test_config(&temp)
    };
    let engine = crate::engine::builder::AgentEngineBuilder::new(config, rho_engine::auth::AuthStore::default())
        .build()
        .await
        .unwrap();
    (engine, temp)
}

#[tokio::test]
async fn a_message_to_a_finished_agent_asks_the_main_agent_to_continue_its_task() {
    let (engine, _temp) = engine().await;
    let monitor = engine.agent_monitor();
    let saved = running_agent(monitor, "audit");
    saved.set_task("audit-1234");
    saved.finish(AgentStatus::Done);
    let unsaved = running_agent(monitor, "scratch");
    unsaved.finish(AgentStatus::Done);
    let mut c = controller();

    show_agent(&mut c, Some(monitor), Some(saved.id())).unwrap();
    assert_eq!(route(&mut c, &engine, "/model"), Routed::Handled);
    assert!(
        c.state()
            .system_message()
            .is_some_and(|m| m.contains("Commands act on the main session"))
    );
    let Routed::ContinueThroughMain(prompt) = route(&mut c, &engine, "Also check the error path") else {
        panic!("a finished agent is continued through the main agent");
    };
    assert!(
        prompt.starts_with("Continue subagent task `audit-1234` (audit) with the subagent tool"),
        "{prompt}"
    );
    assert!(prompt.ends_with("\n\nAlso check the error path"), "{prompt}");

    show_agent(&mut c, Some(monitor), Some(unsaved.id())).unwrap();
    assert_eq!(route(&mut c, &engine, "hi"), Routed::Handled);
    assert!(c.state().system_message().is_some_and(|m| m.contains("not saved")));
}

fn approval() -> UiEvent {
    let (responder, _) = tokio::sync::oneshot::channel();
    UiEvent::Interaction {
        prompt: crate::repl::test_prompt(
            "Permission required",
            "bash make",
            vec![crate::repl::test_option("Allow", None)],
            OptionLayout::Vertical,
        ),
        responder: InteractionResponder { responder },
    }
}

struct ApprovalFixture {
    monitor: AgentMonitor,
    agent: AgentHandle,
    c: TerminalController<NullBackend>,
    batch: LiveBatch,
}

fn approval_fixture(label: &str, focus: Option<ApprovalFocus>) -> ApprovalFixture {
    let monitor = AgentMonitor::default();
    let agent = running_agent(&monitor, label);
    let mut c = controller();
    if let Some(focus) = focus {
        c.set_approval_focus(focus);
    }
    let batch = LiveBatch::turn().with_monitor(monitor.clone());
    ApprovalFixture {
        monitor,
        agent,
        c,
        batch,
    }
}

#[test]
fn an_agents_approval_switches_the_view_to_it_by_default() {
    let ApprovalFixture {
        agent: asker,
        mut c,
        mut batch,
        ..
    } = approval_fixture("builder", None);
    let _waiting = asker.awaiting_approval();

    batch.enqueue(&mut c, approval()).unwrap();

    assert_eq!(c.viewed_agent(), Some(asker.id()));
    assert_eq!(
        c.state().active_modal().map(|m| m.title.as_str()),
        Some("Permission required")
    );
}

#[test]
fn the_main_agents_approval_switches_back_from_a_shown_agent() {
    let ApprovalFixture {
        monitor,
        agent: shown,
        mut c,
        mut batch,
    } = approval_fixture("audit", None);
    show_agent(&mut c, Some(&monitor), Some(shown.id())).unwrap();

    batch.enqueue(&mut c, approval()).unwrap();

    assert_eq!(c.viewed_agent(), None);
    assert!(c.state().active_modal().is_some());
}

#[test]
fn with_indicate_an_approval_waits_in_the_footer_until_its_agent_is_shown() {
    let ApprovalFixture {
        monitor,
        agent: asker,
        mut c,
        mut batch,
    } = approval_fixture("builder", Some(ApprovalFocus::Indicate));
    let _waiting = asker.awaiting_approval();

    batch.enqueue(&mut c, approval()).unwrap();

    assert_eq!(c.viewed_agent(), None, "the view stays on the main agent");
    assert!(c.state().active_modal().is_none());
    assert_eq!(c.state().footer().awaiting_approval.as_deref(), Some("builder"));

    show_agent(&mut c, Some(&monitor), Some(asker.id())).unwrap();
    batch.flush(&mut c, false).unwrap();
    assert_eq!(
        c.state().active_modal().map(|m| m.title.as_str()),
        Some("Permission required")
    );
    assert_eq!(c.state().footer().awaiting_approval, None);
}

#[test]
fn a_held_approval_that_is_withdrawn_clears_its_indicator() {
    let ApprovalFixture {
        monitor,
        agent: asker,
        mut c,
        mut batch,
    } = approval_fixture("builder", Some(ApprovalFocus::Indicate));
    let waiting = asker.awaiting_approval();
    batch.enqueue(&mut c, approval()).unwrap();
    drop(waiting);

    batch.enqueue(&mut c, UiEvent::DismissInteraction).unwrap();

    assert_eq!(c.state().footer().awaiting_approval, None);
    show_agent(&mut c, Some(&monitor), Some(asker.id())).unwrap();
    batch.flush(&mut c, false).unwrap();
    assert!(c.state().active_modal().is_none());
}
