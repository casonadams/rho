//! REPL frontends: `live` (raw-mode TUI with modals and streaming
//! transcript), `line_mode` (readline fallback), and the shared command,
//! completion, and coordination plumbing used by both.

mod branch_summary;
pub mod commands;
pub mod completer;
pub mod coordinator;
mod fork_launch;
pub(crate) mod input_reader;
pub mod interactive;
mod line_mode;
pub(crate) mod live;
mod model_switch;
mod prompt;
pub(crate) mod session_ops;
#[cfg(test)]
mod tests;

pub use completer::RhoCompleter;
#[cfg(test)]
pub(crate) use line_mode::submitted_input_rows;
pub use prompt::SimplePrompt;

#[cfg(test)]
pub(crate) fn test_controller() -> crate::ui::interactive::TerminalController<crate::ui::interactive::NullBackend> {
    crate::ui::interactive::TerminalController::new(
        crate::ui::interactive::NullBackend,
        crate::ui::interactive::InteractiveState::default(),
    )
    .unwrap()
}

#[cfg(test)]
pub(crate) async fn test_session_and_engine(dir: &std::path::Path) -> (ReplSession, crate::engine::AgentEngine) {
    let config = rho_harness_core::config::Config {
        config_dir: dir.to_path_buf(),
        sessions_dir: dir.join("sessions"),
        ..Default::default()
    };
    let session = ReplSession::new(config, crate::auth::AuthStore::default(), None);
    let engine = session.new_engine(None).await.unwrap();
    (session, engine)
}

#[cfg(test)]
pub(crate) async fn built_session_and_engine(
    dir: &std::path::Path,
    provider: &str,
    model: &str,
) -> (ReplSession, crate::engine::AgentEngine) {
    let config = rho_harness_core::config::Config {
        provider: provider.to_string(),
        model: model.to_string(),
        sessions_dir: dir.join("sessions"),
        auth_file: dir.join("auth.json"),
        ..Default::default()
    };
    let mut auth_store = crate::auth::AuthStore::load(&config.auth_file).unwrap();
    if provider
        .parse::<rho_harness_core::provider::ProviderId>()
        .is_ok_and(|id| id.api_key_env().is_some())
    {
        auth_store.set_key(provider, "test-key").unwrap();
    }
    let engine = crate::engine::builder::AgentEngineBuilder::new(config.clone(), auth_store.clone())
        .base_dir(dir.to_path_buf())
        .build()
        .await
        .unwrap();
    (ReplSession::new(config, auth_store, None), engine)
}

#[cfg(test)]
pub(crate) fn single_turn_tree(
    id: &str,
    label: Option<&str>,
    messages: Vec<rho_harness_core::model::ChatMessage>,
) -> rho_harness_core::session::tree::SessionTree {
    let mut tree = rho_harness_core::session::tree::SessionTree::new();
    tree.add_node(rho_harness_core::session::tree::TreeNodeData {
        id: id.into(),
        parent_id: None,
        timestamp: chrono::Utc::now(),
        kind: rho_harness_core::session::tree::TreeNodeKind::UserTurn,
        messages,
        label: label.map(Into::into),
        metadata: None,
    });
    tree
}

#[cfg(test)]
pub(crate) fn test_option(
    label: &str,
    input: Option<crate::ui::interactive::InteractionInput>,
) -> crate::ui::interactive::InteractionOption {
    crate::ui::interactive::InteractionOption {
        label: label.into(),
        description: None,
        input,
    }
}

#[cfg(test)]
pub(crate) fn test_prompt(
    title: &str,
    body: &str,
    options: Vec<crate::ui::interactive::InteractionOption>,
    option_layout: crate::ui::interactive::OptionLayout,
) -> crate::ui::interactive::InteractionPrompt {
    crate::ui::interactive::InteractionPrompt {
        title: title.into(),
        body: body.into(),
        options,
        initial_selection: 0,
        allow_custom: false,
        initial_text: None,
        option_layout,
    }
}

#[cfg(test)]
pub(crate) fn install_test_interaction(
    controller: &mut crate::ui::interactive::TerminalController<crate::ui::interactive::NullBackend>,
    prompt: crate::ui::interactive::InteractionPrompt,
    pending: &mut Option<live::modal::PendingModal>,
) -> tokio::sync::oneshot::Receiver<crate::ui::interactive::InteractionResponse> {
    let (responder, response) = tokio::sync::oneshot::channel();
    live::modal::install_interaction(
        controller,
        crate::ui::interactive::UiEvent::Interaction {
            prompt,
            responder: crate::ui::interactive::InteractionResponder { responder },
        },
        pending,
    )
    .unwrap();
    response
}

/// A renderer whose output arrives on the returned channel.
#[cfg(test)]
pub(crate) fn collecting_renderer() -> (
    crate::ui::TerminalRenderer,
    tokio::sync::mpsc::UnboundedReceiver<crate::ui::interactive::UiEvent>,
) {
    let (ui, events) = crate::ui::interactive::InteractiveUi::channel();
    (crate::ui::TerminalRenderer::with_ui(ui), events)
}

/// The text, notices and system messages a [`collecting_renderer`] has shown so far.
#[cfg(test)]
pub(crate) fn collected_output(
    events: &mut tokio::sync::mpsc::UnboundedReceiver<crate::ui::interactive::UiEvent>,
) -> String {
    use crate::ui::interactive::{OutputEvent, TranscriptItem, UiEvent};
    std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|event| match event {
            UiEvent::Output(OutputEvent::Text(text) | OutputEvent::StreamText(text)) => Some(text),
            UiEvent::Transcript(TranscriptItem::Notice(text)) => Some(text),
            UiEvent::SystemMessage(Some(text)) => Some(text),
            _ => None,
        })
        .collect()
}

use crate::auth::AuthStore;
use crate::config::Config;
use crate::engine::AgentEngine;
use crate::error::Result;
use crate::ui::TerminalRenderer;
use crossterm::tty::IsTty;
use rho_harness_core::session::SessionManager;

pub struct ReplSession {
    pub config: Config,
    pub auth_store: AuthStore,
    pub renderer: TerminalRenderer,
    pub resume_id: Option<String>,
    pub cli: Option<crate::config::cli::Cli>,
    pub(crate) mcp_completions: crate::repl::interactive::McpServerList,
    pub catalog: rho_engine::provider::ModelCatalog,
    pub(crate) btw: Option<crate::repl::live::modal::btw::BtwSession>,
    /// The sessions the open `/resume` selector is still waiting for.
    pub(crate) session_listing: Option<crate::repl::live::modal::SessionListing>,
    fetch_models: bool,
    pub(crate) pending_resume_recap: bool,
}

impl ReplSession {
    pub fn new(config: Config, auth_store: AuthStore, resume_id: Option<String>) -> Self {
        let mut renderer = TerminalRenderer::default();
        renderer.theme.apply_ui_config(&config.ui);
        if let Some(display) = &config.ui.display {
            renderer.set_display_config(display.clone());
        }
        let mcp_completions = crate::repl::interactive::McpServerList::default();
        mcp_completions.set_from(&config.mcp);
        Self {
            config,
            auth_store,
            renderer,
            resume_id,
            cli: None,
            mcp_completions,
            catalog: rho_engine::provider::ModelCatalog::default(),
            btw: None,
            session_listing: None,
            fetch_models: false,
            pending_resume_recap: false,
        }
    }

    /// Fetches live model lists into `catalog`; without this the session only shows what is put
    /// in `catalog` directly.
    pub fn with_live_models(mut self) -> Self {
        self.fetch_models = true;
        self
    }

    /// A fresh engine for this session's config, sharing its model catalog.
    pub(crate) async fn new_engine(&self, resume: Option<&str>) -> Result<AgentEngine> {
        let presenter: std::sync::Arc<dyn rho_harness_core::presentation::Presenter> =
            std::sync::Arc::new(self.renderer.clone());
        crate::platform::agent_engine_with_presenter(
            self.config.clone(),
            self.auth_store.clone(),
            self.catalog.clone(),
            resume,
            Some(presenter),
        )
        .await
    }

    /// Re-fetches every reachable provider's model list in the background.
    pub(crate) fn refresh_model_catalog(&self) {
        if self.fetch_models {
            self.catalog.spawn_refresh_all(&self.config, &self.auth_store);
        }
    }

    pub(crate) fn model_list(&self) -> crate::repl::interactive::ModelList {
        crate::repl::interactive::ModelList::live(
            self.config.clone(),
            self.catalog.clone(),
            self.auth_store.stored_logins(),
        )
    }

    /// Every model the session can switch to right now, across all logins.
    pub(crate) fn listed_models(&self) -> Vec<crate::repl::interactive::ModelItem> {
        crate::repl::interactive::discover_models(&self.config, &self.catalog, &self.auth_store.stored_logins())
    }

    /// Retained so /reload can re-apply CLI overrides after re-reading config.
    pub fn with_cli(mut self, cli: Option<crate::config::cli::Cli>) -> Self {
        self.cli = cli;
        self
    }

    /// Re-read config (keeping CLI overrides and the runtime model choice),
    /// rebuild the engine, and preserve the session history.
    pub(crate) async fn reload_engine(&mut self, engine: &AgentEngine) -> Result<AgentEngine> {
        let mut config = Config::load(self.cli.as_ref())?;
        for warning in &config.config_warnings {
            self.renderer.notice(crate::ui::render::NoticeKind::Warn, warning);
        }
        config.sessions_dir = self.config.sessions_dir.clone();
        config.config_dir = self.config.config_dir.clone();
        config.auth_file = self.config.auth_file.clone();
        config.model = self.config.model.clone();
        config.provider = self.config.provider.clone();
        let rebuilt = engine.rebuild(config.clone(), self.auth_store.clone()).await?;
        self.config = config;
        self.refresh_model_catalog();
        self.renderer.theme.apply_ui_config(&self.config.ui);

        let skills: Vec<String> = crate::skills::resolved_skills_async(std::env::current_dir().ok().as_deref())
            .await
            .into_iter()
            .map(|s| s.metadata.name)
            .collect();
        let tools = rebuilt.tool_names();

        self.renderer.print_notice(&format!(
            "  [Reloaded config, skills, and tools ({} skills, {} tools); session preserved]\n",
            skills.len(),
            tools.len()
        ));
        report_mcp_diagnostics(self, &rebuilt);
        Ok(rebuilt)
    }

    pub(crate) fn sync_engine_settings(&self, engine: &mut AgentEngine) {
        engine.config.model_roles = self.config.model_roles.clone();
        engine.config.tools.web = self.config.tools.web.clone();
        engine.config.mcp.enabled = self.config.mcp.enabled;
        engine.config.permission.enabled = self.config.permission.enabled;
        engine.config.ui = self.config.ui.clone();
        engine.config.show_label = self.config.show_label;
    }

    pub(crate) async fn sync_engine_model(&self, engine: &mut AgentEngine) {
        self.sync_engine_settings(engine);
        if self.config.model != engine.config.model
            || self.config.provider != engine.config.provider
            || self.config.thinking_level != engine.config.thinking_level
        {
            engine.config.model = self.config.model.clone();
            engine.config.provider = self.config.provider.clone();
            engine.config.thinking_level = self.config.thinking_level.clone();
            let result = engine.update_model().await;
            model_switch::report_model_update(self, engine, result, "Could not update model");
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        let stdin_is_tty = std::io::stdin().is_tty();
        let stdout_is_tty = std::io::stdout().is_tty();
        if live::live_ui_supported(stdin_is_tty, stdout_is_tty) {
            self.run_live().await
        } else {
            line_mode::run_line_mode(self, stdin_is_tty).await
        }
    }
}

pub(crate) async fn init_engine(session: &mut ReplSession) -> Result<AgentEngine> {
    let engine = session.new_engine(session.resume_id.as_deref()).await?;
    if let Some(name) = session.cli.as_ref().and_then(|cli| cli.name.as_deref()) {
        let _ = engine.session_manager.set_session_name(name).await;
    }
    session.config = engine.config.clone();
    engine.spawn_refresh_quota();
    Ok(engine)
}

/// Command that resumes the session, or `None` when it has no content worth resuming.
pub(crate) async fn resume_hint(session_manager: &SessionManager) -> Option<String> {
    let tree = session_manager.load_tree().await.ok()?;
    (!tree.is_empty() || tree.session_name.is_some())
        .then(|| format!("Resume this session:\nrho --resume {}", session_manager.session_id))
}

pub(crate) async fn print_resume_hint(engine: &AgentEngine) {
    if let Some(hint) = resume_hint(&engine.session_manager).await {
        eprintln!("{hint}");
    }
}

pub(crate) async fn print_welcome(session: &ReplSession, engine: &AgentEngine) -> Vec<crate::skills::ResolvedSkill> {
    let skills = crate::skills::resolved_skills_async(std::env::current_dir().ok().as_deref()).await;
    let skill_names: Vec<String> = skills.iter().map(|s| s.metadata.name.clone()).collect();
    let tools = engine.tool_names();
    let mcp = session.config.mcp.servers.keys().cloned().collect::<Vec<_>>();
    let agents = engine.instruction_files().await;
    session.renderer.print_welcome(&crate::ui::render::WelcomeDisplay {
        model: session.config.model.clone(),
        provider: session.config.provider.clone(),
        resumed: session.resume_id.is_some(),
        agents,
        tools,
        skills: skill_names,
        mcp,
    });
    report_mcp_diagnostics(session, engine);
    skills
}

pub(crate) fn report_mcp_diagnostics(session: &ReplSession, engine: &AgentEngine) {
    session.mcp_completions.set_from(&engine.config.mcp);
    warn_mcp(session, engine.mcp_diagnostics());
}

pub(crate) fn report_late_mcp_problems(session: &ReplSession, engine: &AgentEngine) {
    if let Some(runtime) = engine.mcp_runtime() {
        warn_mcp(session, &runtime.take_problems());
    }
}

fn warn_mcp(session: &ReplSession, diagnostics: &[rho_engine::mcp::McpDiagnostic]) {
    let lines = crate::cli::mcp::mcp_diagnostic_lines(diagnostics);
    if !lines.is_empty() {
        session
            .renderer
            .notice(crate::ui::render::NoticeKind::Warn, &lines.join("\n"));
    }
}
