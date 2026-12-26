//! Layered configuration: defaults → config file → environment → CLI flags,
//! with validation and atomic persistence for settings.

pub mod cli;
mod edit;
pub mod mcp;
mod merge;
mod scalar;
mod storage;
mod types;
mod validate;

pub use validate::SUPPORTED_SEARCH_ENGINES;

#[cfg(test)]
mod tests;

pub use types::{
    A2uiConfig, ApprovalFocus, BashConfig, CacheRetention, Config, ContextLineMode, DEFAULT_MAX_TURNS, DisplayUiConfig,
    DividerStyle, GitSegmentOptions, LspConfig, McpConfig, McpDirectTools, McpExposureMode, McpLifecycleMode,
    McpOAuthConfig, McpServerConfig, McpTransportKind, ModelRole, ModelSegmentOptions, ModelsConfig,
    PathSegmentOptions, PermissionConfig, ProjectMcpServers, PromptUiConfig, ProviderConfig, RecapConfig, SearchEngine,
    StatusBarConfig, StatusBarIconMode, StatusBarPreset, StatusBarSegmentId, StatusBarSegmentOptions,
    StatusBarSeparator, SubagentsConfig, TimeFormat, TimeSegmentOptions, ToolsConfig, UiConfig, WebFetchConfig,
    WebSearchConfig, WebToolsConfig, WorktreeConfig, config_dir, default_config_dir, default_idle_timeout_seconds,
    dirs_fallback, home_dir,
};

use crate::error::{AppError, Result};
use std::path::Path;
use types::FileConfig;

impl Config {
    pub fn load(cli: Option<&cli::Cli>) -> Result<Self> {
        let cwd = std::env::current_dir()
            .ok()
            .filter(|path| *path != types::dirs_fallback());
        Self::load_for_workspace(cli, cwd.as_deref())
    }

    pub fn load_for_workspace(cli: Option<&cli::Cli>, workspace: Option<&Path>) -> Result<Self> {
        let mut config = Config::default();
        let env_file = config.config_dir.join(".env");
        match dotenvy::from_path(&env_file) {
            Ok(()) => {}
            Err(e) if e.not_found() => {}
            Err(e) => config
                .config_warnings
                .push(format!("Ignoring {}: {e}", env_file.display())),
        }

        let config_file = config.config_dir.join("config.toml");
        match std::fs::read_to_string(&config_file) {
            Ok(content) => {
                let file_cfg: FileConfig = toml::from_str(&content)
                    .map_err(|e| AppError::Config(format!("Failed to parse config file: {e}")))?;
                merge::merge_file(&mut config, file_cfg);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => config
                .config_warnings
                .push(format!("Ignoring {}: {e}", config_file.display())),
        }

        match mcp::load_global_mcp_config(&config.config_dir) {
            Ok(Some(global_mcp)) => config.mcp.servers.extend(global_mcp.servers),
            Ok(None) => {}
            Err(e) => config.config_warnings.push(format!("Ignoring global MCP config: {e}")),
        }

        if let Some(workspace) = workspace {
            merge_project_config(&mut config, workspace);
            merge_project_mcp(&mut config, workspace);
        }

        merge::apply_env_overrides(&mut config)?;
        merge::apply_cli_overrides(&mut config, cli);
        config.validate()?;
        Ok(config)
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        std::fs::create_dir_all(&self.config_dir)?;
        std::fs::create_dir_all(&self.sessions_dir)?;
        Ok(())
    }

    pub async fn ensure_dirs_async(&self) -> Result<()> {
        tokio::fs::create_dir_all(&self.config_dir).await?;
        tokio::fs::create_dir_all(&self.sessions_dir).await?;
        Ok(())
    }
}

fn merge_project_config(config: &mut Config, workspace: &Path) {
    let path = workspace.join(".rho").join("config.toml");
    let parsed = match std::fs::read_to_string(&path) {
        Ok(content) => toml::from_str::<FileConfig>(&content).map_err(|e| e.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => Err(error.to_string()),
    };
    match parsed {
        Ok(file) => merge::merge_project_file(config, &file),
        Err(e) => config
            .config_warnings
            .push(format!("Ignoring project config {}: {e}", path.display())),
    }
}

fn merge_project_mcp(config: &mut Config, workspace: &Path) {
    match mcp::load_project_mcp_config(workspace) {
        Ok(Some(project_mcp)) => {
            config.mcp.project = Some(ProjectMcpServers {
                workspace: workspace.to_path_buf(),
                names: project_mcp.servers.keys().cloned().collect(),
            });
            config.mcp.servers.extend(project_mcp.servers);
        }
        Ok(None) => {}
        Err(e) => config
            .config_warnings
            .push(format!("Ignoring project MCP config in {}: {e}", workspace.display())),
    }
}
