use std::task::Poll;

use tokio::sync::mpsc;

use crate::repl::ReplSession;
use crate::repl::input_reader::PausedInput;
pub(crate) use crate::repl::input_reader::TerminalInputReader;
use crate::repl::interactive::{CompletionSet, InteractiveHistory};
use crate::ui::interactive::{QueuedMessage, TerminalBackend, TerminalController, UiEvent};

pub struct LiveIo<'a, B: crate::ui::interactive::TerminalBackend = crate::ui::interactive::CrosstermBackend> {
    pub controller: &'a mut TerminalController<B>,
    pub events: &'a mut mpsc::UnboundedReceiver<UiEvent>,
    pub input: &'a mut TerminalInputReader,
}

pub(crate) async fn wait_version_change(rx: &mut tokio::sync::watch::Receiver<u64>) {
    if rx.changed().await.is_err() {
        std::future::pending::<()>().await;
    }
}

pub(crate) enum FrameOrUi {
    Frame,
    Ui(crate::ui::interactive::UiEvent),
}

pub(crate) async fn next_frame_or_ui(
    frame: &mut tokio::time::Interval,
    ui: &mut mpsc::UnboundedReceiver<UiEvent>,
) -> FrameOrUi {
    std::future::poll_fn(|cx| {
        if frame.poll_tick(cx).is_ready() {
            return Poll::Ready(FrameOrUi::Frame);
        }
        match ui.poll_recv(cx) {
            Poll::Ready(Some(ev)) => Poll::Ready(FrameOrUi::Ui(ev)),
            _ => Poll::Pending,
        }
    })
    .await
}

pub(crate) fn suspend_terminal<'i, B: TerminalBackend>(
    input: &'i mut TerminalInputReader,
    controller: &mut TerminalController<B>,
) -> crate::error::Result<PausedInput<'i>> {
    let mut paused = input.pause()?;
    paused.drain();
    controller.suspend()?;
    Ok(paused)
}

pub(crate) fn resume_terminal<'i, B: TerminalBackend>(
    controller: &mut TerminalController<B>,
    paused: PausedInput<'i>,
    resume_input: impl FnOnce(PausedInput<'i>) -> std::io::Result<()>,
) -> crate::error::Result<()> {
    let controller_res = controller.resume();
    let input_res = resume_input(paused);
    controller_res?;
    input_res?;
    Ok(())
}

impl<'a, B: TerminalBackend> LiveIo<'a, B> {
    pub fn suspend_for<R, F: FnOnce() -> R>(&mut self, action: F) -> crate::error::Result<R> {
        let paused = suspend_terminal(self.input, self.controller)?;
        let result = action();
        resume_terminal(self.controller, paused, PausedInput::resume_and_drain)?;
        Ok(result)
    }

    pub async fn suspend_for_async<R, Fut: std::future::Future<Output = R>, F: FnOnce() -> Fut>(
        &mut self,
        action: F,
    ) -> crate::error::Result<R> {
        let paused = suspend_terminal(self.input, self.controller)?;
        let result = action().await;
        resume_terminal(self.controller, paused, PausedInput::resume_and_drain)?;
        Ok(result)
    }
}

pub struct EditorResources<'a> {
    pub history: &'a mut InteractiveHistory,
    pub completions: &'a CompletionSet,
}

pub struct LiveMessage<'a, B: crate::ui::interactive::TerminalBackend = crate::ui::interactive::CrosstermBackend> {
    pub io: LiveIo<'a, B>,
    pub editor: EditorResources<'a>,
    pub message: QueuedMessage,
}

pub struct ActiveTurn<'a, B: crate::ui::interactive::TerminalBackend = crate::ui::interactive::CrosstermBackend> {
    pub io: LiveIo<'a, B>,
    pub editor: EditorResources<'a>,
    pub prompt: &'a str,
}

pub struct IdleContext<'a, 'b, B: crate::ui::interactive::TerminalBackend = crate::ui::interactive::CrosstermBackend> {
    pub io: LiveIo<'a, B>,
    pub editor: EditorResources<'a>,
    pub session: &'b mut ReplSession,
    pub engine: &'b mut crate::engine::AgentEngine,
}

pub fn live_ui_supported(stdin_is_tty: bool, stdout_is_tty: bool) -> bool {
    stdin_is_tty && stdout_is_tty
}

#[cfg(test)]
mod tests {
    use super::{FrameOrUi, next_frame_or_ui, wait_version_change};
    use crate::ui::interactive::UiEvent;
    use std::time::Duration;
    use tokio::sync::mpsc;

    #[derive(Clone, Copy)]
    enum Expect {
        Frame,
        ToolEnd,
    }

    struct Scenario {
        period: Duration,
        settle: Option<Duration>,
        queue_tool_end: bool,
        sender_open: bool,
        expected: &'static [Expect],
    }

    const SCENARIOS: [Scenario; 3] = [
        Scenario {
            period: Duration::from_secs(60),
            settle: Some(Duration::from_millis(1)),
            queue_tool_end: true,
            sender_open: true,
            expected: &[Expect::Frame, Expect::ToolEnd],
        },
        Scenario {
            period: Duration::from_millis(1),
            settle: None,
            queue_tool_end: false,
            sender_open: false,
            expected: &[Expect::Frame, Expect::Frame],
        },
        Scenario {
            period: Duration::from_secs(60),
            settle: Some(Duration::from_millis(1)),
            queue_tool_end: true,
            sender_open: false,
            expected: &[Expect::Frame, Expect::ToolEnd],
        },
    ];

    fn matches_expect(got: &FrameOrUi, want: Expect) -> bool {
        matches!(
            (got, want),
            (FrameOrUi::Frame, Expect::Frame) | (FrameOrUi::Ui(UiEvent::ToolEnd), Expect::ToolEnd)
        )
    }

    #[tokio::test]
    async fn next_frame_or_ui_follows_scenarios() {
        for scenario in SCENARIOS {
            let mut frame = tokio::time::interval(scenario.period);
            if let Some(settle) = scenario.settle {
                tokio::time::sleep(settle).await;
            }
            let (tx, mut rx) = mpsc::unbounded_channel::<UiEvent>();
            if scenario.queue_tool_end {
                tx.send(UiEvent::ToolEnd).unwrap();
            }
            let _sender = scenario.sender_open.then_some(tx);
            for want in scenario.expected {
                assert!(matches_expect(&next_frame_or_ui(&mut frame, &mut rx).await, *want));
            }
        }
    }

    #[tokio::test]
    async fn wait_version_change_resolves_on_change_and_stays_pending_after_sender_drop() {
        let (tx, mut rx) = tokio::sync::watch::channel(0_u64);
        tx.send(1).unwrap();
        let changed = tokio::time::timeout(Duration::from_millis(100), wait_version_change(&mut rx)).await;
        assert!(changed.is_ok());
        drop(tx);
        let pending = tokio::time::timeout(Duration::from_millis(1), wait_version_change(&mut rx)).await;
        assert!(pending.is_err());
    }
}
