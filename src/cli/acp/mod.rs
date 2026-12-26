mod presenter;
mod protocol;
mod session;
#[cfg(test)]
mod tests;

use self::presenter::AcpPresenter;
use self::protocol::{
    Initialize, NewSession, Prompt, ProtocolError, ProtocolResult, Request, SessionRef, prompt_text, reply,
};
use crate::{config::cli::Cli, error::Result};
use futures::future::BoxFuture;
use futures::stream::{FuturesUnordered, StreamExt};
use rho_engine::engine::AgentEngine;
use rho_engine::engine::metrics::TerminalStatus;
use rho_engine::engine::runner::{CancellationSignal, TurnOutput, TurnRequest};
use rho_harness_core::error::AppError;
use rho_harness_core::rpc::transport::JsonLinesWriter;
use serde_json::{Value, json};
use std::{collections::HashMap, future::Future, sync::Arc};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, BufReader};
use tokio::sync::mpsc::{self, UnboundedSender};

pub(super) async fn run_stdio(cli: Cli) -> Result<()> {
    let cli = Arc::new(cli);
    serve(tokio::io::stdin(), tokio::io::stdout(), move |params| {
        let cli = Arc::clone(&cli);
        async move { session::create_session(&cli, params).await }
    })
    .await
}

struct Session {
    engine: Arc<AgentEngine>,
    cancellation: Option<CancellationSignal>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.engine.inbox().cancel_jobs();
    }
}

enum Completed {
    New(Value, ProtocolResult<Arc<AgentEngine>>),
    Turn {
        id: Value,
        session_id: String,
        result: ProtocolResult,
    },
}

struct Connection {
    initialized: bool,
    jobs: FuturesUnordered<BoxFuture<'static, Completed>>,
    sessions: HashMap<String, Session>,
    updates: UnboundedSender<Value>,
}

impl Connection {
    fn request<F: Future<Output = ProtocolResult<AgentEngine>> + Send + 'static>(
        &mut self,
        request: Request,
        create_session: &impl Fn(NewSession) -> F,
    ) -> Option<Value> {
        let id = request.id.clone();
        let method = request.method.as_str();
        if id.is_none() {
            if self.initialized && method == "session/cancel" {
                self.cancel(request.params::<SessionRef>());
            }
            return None;
        }
        let id = id?;
        let result = match method {
            "initialize" => self.initialize(request),
            _ if !self.initialized => Err(ProtocolError::invalid("Initialize ACP before starting a session")),
            "session/new" => return self.start_session(id, request.params(), create_session),
            "session/prompt" => return self.prompt(id, request.params()),
            _ => Err(ProtocolError::method_not_found()),
        };
        Some(reply(id, result))
    }

    fn initialize(&mut self, request: Request) -> ProtocolResult {
        let Initialize { protocol_version } = request.params()?;
        if protocol_version == 0 || self.initialized {
            return Err(ProtocolError::invalid("Expected an initial, positive protocol version"));
        }
        self.initialized = true;
        Ok(json!({
            "protocolVersion": 1, "agentCapabilities": {}, "authMethods": [],
            "agentInfo": {"name": "rho", "title": "Rho", "version": env!("CARGO_PKG_VERSION")}
        }))
    }

    fn start_session<F: Future<Output = ProtocolResult<AgentEngine>> + Send + 'static>(
        &mut self,
        id: Value,
        params: ProtocolResult<NewSession>,
        create_session: &impl Fn(NewSession) -> F,
    ) -> Option<Value> {
        match params {
            Ok(params) => {
                let creation = create_session(params);
                self.jobs.push(Box::pin(
                    async move { Completed::New(id, creation.await.map(Arc::new)) },
                ));
                None
            }
            Err(error) => Some(reply(id, Err(error))),
        }
    }

    fn prepare_prompt(&mut self, params: Prompt) -> ProtocolResult<(String, Arc<AgentEngine>, CancellationSignal)> {
        let session = self
            .sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| ProtocolError::invalid("Unknown session"))?;
        if session.cancellation.is_some() {
            return Err(ProtocolError::invalid("A prompt is already running in this session"));
        }
        let text = prompt_text(params.prompt)?;
        let cancellation = CancellationSignal::default();
        session.cancellation = Some(cancellation.clone());
        Ok((text, Arc::clone(&session.engine), cancellation))
    }

    fn prompt(&mut self, id: Value, params: ProtocolResult<Prompt>) -> Option<Value> {
        let start = params.and_then(|params| {
            let session_id = params.session_id.clone();
            self.prepare_prompt(params)
                .map(|(text, engine, cancellation)| (session_id, text, engine, cancellation))
        });
        match start {
            Ok((session_id, text, engine, cancellation)) => {
                let presenter = Arc::new(AcpPresenter::new(session_id.clone(), self.updates.clone()));
                self.jobs.push(Box::pin(async move {
                    let result = run_turn(&engine, &text, presenter.clone(), &cancellation).await;
                    presenter.finish_pending_tools(if cancellation.is_cancelled() {
                        "Turn cancelled"
                    } else {
                        "Turn ended"
                    });
                    Completed::Turn { id, session_id, result }
                }));
                None
            }
            Err(error) => Some(reply(id, Err(error))),
        }
    }

    fn cancel(&self, params: ProtocolResult<SessionRef>) {
        if let Ok(params) = params
            && let Some(session) = self.sessions.get(&params.session_id)
            && let Some(signal) = &session.cancellation
        {
            signal.cancel();
            session.engine.inbox().cancel_jobs();
        }
    }

    fn complete(&mut self, job: Completed) -> Value {
        match job {
            Completed::New(id, result) => reply(
                id,
                result.map(|engine| {
                    let session_id = engine.session_manager.session_id.clone();
                    self.sessions.insert(
                        session_id.clone(),
                        Session {
                            engine,
                            cancellation: None,
                        },
                    );
                    json!({"sessionId": session_id})
                }),
            ),
            Completed::Turn { id, session_id, result } => {
                if let Some(session) = self.sessions.get_mut(&session_id) {
                    session.cancellation = None;
                }
                reply(id, result)
            }
        }
    }
}

async fn run_turn(
    engine: &AgentEngine,
    text: &str,
    presenter: Arc<AcpPresenter>,
    cancellation: &CancellationSignal,
) -> ProtocolResult {
    let request = TurnRequest::new(text).with_cancellation(cancellation);
    tokio::select! {
        biased;
        () = cancellation.wait_cancelled() => {
            if let Err(error) = engine.record_cancellation("ACP client cancelled the turn").await {
                eprintln!("Error: could not record the cancelled ACP turn: {error}");
            }
            Ok(json!({"stopReason": "cancelled"}))
        }
        result = engine.run_turn(request, presenter) => turn_result(result),
    }
}

fn turn_result(result: Result<TurnOutput>) -> ProtocolResult {
    let reason = match result {
        Ok(output) => match output.status {
            TerminalStatus::Completed => completed_reason(&output),
            TerminalStatus::ContentFiltered => "refusal",
            TerminalStatus::BudgetExhausted => "max_turn_requests",
            TerminalStatus::Cancelled => "cancelled",
            TerminalStatus::Failed => return Err(ProtocolError::internal("Turn failed")),
        },
        Err(AppError::ContentFiltered) => "refusal",
        Err(AppError::ModelBudgetExhausted { .. }) => "max_turn_requests",
        Err(AppError::Cancelled(_)) => "cancelled",
        Err(AppError::Auth(_)) => return Err(ProtocolError::auth_required()),
        Err(error) => return Err(ProtocolError::internal(error)),
    };
    Ok(json!({"stopReason": reason}))
}

fn completed_reason(output: &TurnOutput) -> &'static str {
    let finish = output
        .metrics
        .completion_calls
        .last()
        .and_then(|call| call.finish_status);
    if finish == Some(rho_engine::provider::adapter::FinishReason::Length) {
        "max_tokens"
    } else {
        "end_turn"
    }
}

async fn serve<R, W, F>(reader: R, writer: W, create_session: impl Fn(NewSession) -> F) -> Result<()>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
    F: Future<Output = ProtocolResult<AgentEngine>> + Send + 'static,
{
    let mut lines = BufReader::new(reader).lines();
    let mut writer = JsonLinesWriter::new(writer);
    let (updates, mut notifications) = mpsc::unbounded_channel();
    let mut conn = Connection {
        initialized: false,
        sessions: HashMap::new(),
        jobs: FuturesUnordered::new(),
        updates,
    };
    loop {
        tokio::select! {
            line = lines.next_line() => {
                let Some(line) = line? else { break };
                let response = match Request::parse(&line) {
                    Ok(request) => conn.request(request, &create_session),
                    Err(error) => Some(reply(Value::Null, Err(error))),
                };
                if let Some(response) = response {
                    writer.write_message(&response).await?;
                }
            }
            Some(update) = notifications.recv() => writer.write_message(&update).await?,
            Some(job) = conn.jobs.next(), if !conn.jobs.is_empty() => {
                while let Ok(update) = notifications.try_recv() {
                    writer.write_message(&update).await?;
                }
                writer.write_message(&conn.complete(job)).await?;
            }
        }
    }
    Ok(())
}
