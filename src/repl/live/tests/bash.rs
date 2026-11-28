use super::super::bash_runner::outcome::UserBashResult;
use crate::repl::input_reader::TerminalInputReader;
use crate::ui::interactive::{NullBackend, TerminalController};

async fn run_bash(
    command: &str,
    mut input_reader: TerminalInputReader,
    log_dir: Option<&std::path::Path>,
) -> (UserBashResult, TerminalController<NullBackend>) {
    let mut controller = crate::repl::test_controller();
    let (ui, mut events_rx) = crate::ui::interactive::InteractiveUi::channel();
    let renderer = crate::ui::TerminalRenderer::with_ui(ui);
    let mut live_io = super::super::LiveIo {
        controller: &mut controller,
        events: &mut events_rx,
        input: &mut input_reader,
    };
    let res = match log_dir {
        Some(dir) => {
            super::super::bash_runner::stream::run_user_bash_logging_to(command, &renderer, &mut live_io, dir).await
        }
        None => super::super::bash_runner::run_user_bash(command, &renderer, &mut live_io).await,
    };
    (res.unwrap(), controller)
}

fn key(code: crossterm::event::KeyCode, modifiers: crossterm::event::KeyModifiers) -> crossterm::event::Event {
    crossterm::event::Event::Key(crossterm::event::KeyEvent::new(code, modifiers))
}

#[tokio::test]
async fn test_user_bash_runner_streams_and_completes() {
    let (res, _) = run_bash("echo 'hello from user bash'", TerminalInputReader::spawn_dummy(), None).await;

    assert!(!res.is_cancelled);
    assert!(!res.is_error);
    assert!(res.output.contains("hello from user bash"));
}

#[tokio::test]
async fn test_user_bash_runner_cancellation_preempts_and_terminates() {
    let cancel_event = key(crossterm::event::KeyCode::Esc, crossterm::event::KeyModifiers::empty());
    let input_reader = TerminalInputReader::spawn_with_events(vec![cancel_event]);

    let (res, _) = tokio::time::timeout(
        std::time::Duration::from_secs(2),
        run_bash("sleep 30 & wait", input_reader, None),
    )
    .await
    .expect("Esc must stop the 30 second command promptly");

    assert!(res.is_cancelled);
    assert!(res.is_error);
}

#[tokio::test]
async fn test_user_bash_runner_ctrl_c_does_not_cancel() {
    let ctrl_c_event = key(
        crossterm::event::KeyCode::Char('c'),
        crossterm::event::KeyModifiers::CONTROL,
    );
    let input_reader = TerminalInputReader::spawn_with_events(vec![ctrl_c_event]);

    let (res, _) = run_bash("echo 'still running'", input_reader, None).await;

    assert!(!res.is_cancelled);
    assert!(!res.is_error);
    assert!(res.output.contains("still running"));
}

fn assert_spool_file(output: &str) {
    let start_marker = "; log: ";
    let start_idx = output.find(start_marker).expect("spool marker");
    let after = &output[start_idx + start_marker.len()..];
    let end_idx = after.find(']').expect("closing bracket");
    let path = std::path::Path::new(&after[..end_idx]);
    assert!(path.exists());
    let spooled = std::fs::read_to_string(path).expect("spool log");
    assert!(spooled.starts_with("1\n") && spooled.ends_with("2500\n"));
}

#[tokio::test]
async fn test_user_bash_runner_large_output_spools_to_disk() {
    let logs = rho_test_support::TestDir::new();
    let log_dir = logs.join("rho-bash");

    let (res, _) = run_bash("seq 1 2500", TerminalInputReader::spawn_dummy(), Some(&log_dir)).await;

    assert!(!res.is_cancelled && !res.is_error);
    for fragment in [
        "[... 2475 lines omitted]",
        "[exit 0; 2500 lines, ",
        "; log: ",
        "rho-bash/",
    ] {
        assert!(res.output.contains(fragment), "{fragment}: {}", res.output);
    }
    assert_spool_file(&res.output);
}

#[tokio::test]
async fn test_user_bash_runner_failed_command_includes_exit_code() {
    let (res, _) = run_bash(
        "sh -c 'echo \"failure details\" >&2; exit 42'",
        TerminalInputReader::spawn_dummy(),
        None,
    )
    .await;

    assert!(!res.is_cancelled);
    assert!(res.is_error);
    assert!(res.output.contains("failure details"));
    assert!(res.output.contains("[exit 42]"));
}

#[tokio::test]
async fn test_user_bash_runner_handles_ui_events_and_toggles() {
    let events = vec![
        crossterm::event::Event::Resize(120, 50),
        crossterm::event::Event::FocusLost,
        crossterm::event::Event::FocusGained,
        crossterm::event::Event::Key(crossterm::event::KeyEvent {
            code: crossterm::event::KeyCode::Char('o'),
            modifiers: crossterm::event::KeyModifiers::CONTROL,
            kind: crossterm::event::KeyEventKind::Release,
            state: crossterm::event::KeyEventState::empty(),
        }),
        key(
            crossterm::event::KeyCode::Char('o'),
            crossterm::event::KeyModifiers::CONTROL,
        ),
        key(
            crossterm::event::KeyCode::Char('t'),
            crossterm::event::KeyModifiers::CONTROL,
        ),
        key(
            crossterm::event::KeyCode::Char('z'),
            crossterm::event::KeyModifiers::empty(),
        ),
        crossterm::event::Event::Mouse(crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::Moved,
            column: 0,
            row: 0,
            modifiers: crossterm::event::KeyModifiers::empty(),
        }),
    ];
    let (input_reader, all_delivered) = TerminalInputReader::spawn_with_events_delivered(events);
    all_delivered.await.unwrap();

    let (res, controller) = run_bash("echo 'ui events tested'", input_reader, None).await;

    assert!(!res.is_cancelled);
    assert!(!res.is_error);
    assert!(res.output.contains("ui events tested"));
    assert!(controller.tools_expanded());
    assert!(controller.hide_thinking());
}
