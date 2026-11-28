use crate::repl::commands::CommandResult;
use crate::repl::live::message::handle_session_diagnostics;
use crate::repl::live::message::types::{LiveCommandContext, SessionCommandIo};
use test_case::test_case;

#[test_case(
    CommandResult::Rewind { turn: 999 },
    "Rewound context to Turn 999 (0 messages retained)";
    "rewind reports the turn and retained count"
)]
#[test_case(
    CommandResult::NameSession { name: "daily".to_string() },
    "Session name: \"daily\"";
    "name session reports the quoted name"
)]
#[tokio::test]
async fn session_commands_report_their_outcome_in_live_mode(result: CommandResult, expected: &str) {
    let temp = rho_test_support::TestDir::new();
    let (mut session, mut engine) = super::common::keyed_session_and_engine(&temp).await;
    let mut controller = crate::repl::test_controller();
    let (renderer, mut events) = crate::repl::collecting_renderer();
    session.renderer = renderer;
    let mut ctx = LiveCommandContext {
        session: &mut session,
        engine: &mut engine,
    };
    let mut io = SessionCommandIo {
        controller: &mut controller,
    };

    let handled = handle_session_diagnostics(&mut ctx, &mut io, &result).await;

    assert!(handled.unwrap());
    assert!(crate::repl::collected_output(&mut events).contains(expected));
}

#[tokio::test]
async fn session_diagnostics_open_name_and_rewind_commands() {
    let temp = rho_test_support::TestDir::new();
    let (mut session, mut engine) = super::common::keyed_session_and_engine(&temp).await;
    let mut controller = crate::repl::test_controller();
    let mut ctx = LiveCommandContext {
        session: &mut session,
        engine: &mut engine,
    };
    let mut io = SessionCommandIo {
        controller: &mut controller,
    };

    assert!(
        handle_session_diagnostics(&mut ctx, &mut io, &CommandResult::OpenSessionSelector)
            .await
            .unwrap()
    );
    assert!(io.controller.state().active_modal().is_some());
    io.controller.state_mut().pop_modal();

    for result in [
        CommandResult::NameSession {
            name: "daily".to_string(),
        },
        CommandResult::Rewind { turn: 0 },
    ] {
        assert!(handle_session_diagnostics(&mut ctx, &mut io, &result).await.unwrap());
    }
    assert!(
        !handle_session_diagnostics(&mut ctx, &mut io, &CommandResult::Continue)
            .await
            .unwrap()
    );
}
