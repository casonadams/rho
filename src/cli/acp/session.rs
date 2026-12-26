use super::protocol::{NewSession, ProtocolError, ProtocolResult};
use crate::{auth::AuthStore, config::Config, config::cli::Cli};
use rho_engine::engine::{AgentEngine, builder::AgentEngineBuilder};
use rho_harness_core::config::{McpConfig, McpServerConfig};
use rho_harness_core::error::AppError;

pub(super) async fn create_session(cli: &Cli, params: NewSession) -> ProtocolResult<AgentEngine> {
    if !params.cwd.is_absolute() || !params.cwd.is_dir() {
        return Err(ProtocolError::invalid(
            "cwd must be an absolute path to an existing directory",
        ));
    }
    if params.system_prompt.is_some() {
        return Err(ProtocolError::invalid(
            "Client-supplied system prompts are not supported",
        ));
    }
    let mut config = Config::load_for_workspace(Some(cli), Some(&params.cwd)).map_err(ProtocolError::internal)?;
    for warning in &config.config_warnings {
        eprintln!("Warning: {warning}");
    }
    add_client_servers(&mut config.mcp, params.mcp_servers)?;
    config.ensure_dirs_async().await.map_err(ProtocolError::internal)?;
    let auth = AuthStore::load_async(&config.auth_file)
        .await
        .map_err(ProtocolError::internal)?;
    let session = rho_harness_core::session::SessionManager::new_in_workspace_async(
        &config.sessions_dir,
        None,
        auth.resolved_secret_values().await,
        Some(&params.cwd),
    )
    .await
    .map_err(ProtocolError::internal)?;
    AgentEngineBuilder::new(config, auth)
        .session(session)
        .base_dir(params.cwd)
        .build()
        .await
        .map_err(|error| match error {
            AppError::Auth(_) => ProtocolError::auth_required(),
            _ => ProtocolError::internal(error),
        })
}

fn add_client_servers(config: &mut McpConfig, servers: Vec<super::protocol::McpServer>) -> ProtocolResult<()> {
    if !config.enabled && !servers.is_empty() {
        return Err(ProtocolError::invalid("MCP is disabled in rho's configuration"));
    }
    for server in servers {
        if !matches!(server.transport.as_deref(), None | Some("stdio")) {
            return Err(ProtocolError::invalid(
                "Only stdio MCP servers can be supplied by the client",
            ));
        }
        if server.name.trim().is_empty() || server.command.trim().is_empty() {
            return Err(ProtocolError::invalid("MCP server name and command must be nonempty"));
        }
        if config.servers.contains_key(&server.name) {
            return Err(ProtocolError::invalid("Duplicate MCP server name"));
        }
        let mut definition = McpServerConfig::stdio(server.command, server.args);
        definition.env = server.env.into_iter().map(|var| (var.name, var.value)).collect();
        config.servers.insert(server.name, definition);
    }
    Ok(())
}
