//! Live model discovery: each provider's model-list API, fetched on demand.

pub(crate) mod fetch;

#[cfg(test)]
mod tests;

use crate::auth::AuthStore;
use crate::claude::http::ClaudeAuth;
use rho_harness_core::config::Config;
use rho_harness_core::error::{AppError, Result};
use rho_harness_core::provider::ProviderId;
use std::str::FromStr;

const OLLAMA_CLOUD_HOST: &str = "https://ollama.com";

/// One model in a provider's list; the provider is the catalog entry it is listed under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredModel {
    pub id: String,
    pub name: String,
    pub description: String,
    pub context_tokens: Option<usize>,
}

impl DiscoveredModel {
    pub fn new(id: &str, name: &str, description: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            description: description.to_string(),
            context_tokens: None,
        }
    }
}

fn model_recency_key(id: &str) -> (u32, u32) {
    let mut tokens = id.split('-');
    while let Some(token) = tokens.next() {
        if let Some((major, minor)) = token.split_once('.')
            && let (Ok(major), Ok(minor)) = (major.parse(), minor.parse())
        {
            return (major, minor);
        }
        if let Ok(major) = token.parse() {
            let minor = tokens.next().and_then(|next| next.parse().ok()).unwrap_or(0);
            return (major, minor);
        }
    }
    (0, 0)
}

/// Newest (highest version number) first; ties keep input order.
pub fn sort_models_newest_first(mut models: Vec<DiscoveredModel>) -> Vec<DiscoveredModel> {
    models.sort_by_key(|model| std::cmp::Reverse(model_recency_key(&model.id)));
    models
}

pub fn format_context_tokens(ctx: usize) -> String {
    if ctx.is_power_of_two() {
        if ctx >= 1024 * 1024 {
            format!("{}M ctx", ctx / (1024 * 1024))
        } else {
            format!("{}k ctx", ctx / 1024)
        }
    } else if ctx >= 1_000_000 {
        format!("{}M ctx", ctx / 1_000_000)
    } else {
        format!("{}k ctx", ctx / 1000)
    }
}

/// The login used to list `provider`'s models: its default login, else any other account.
fn list_connection(auth: &AuthStore, provider: ProviderId) -> String {
    auth.logins(provider)
        .into_iter()
        .next()
        .map_or_else(|| provider.as_str().to_string(), |login| login.connection.to_string())
}

async fn require_key(auth: &mut AuthStore, provider: ProviderId) -> Result<String> {
    auth.get_key(&list_connection(auth, provider))
        .await?
        .ok_or_else(|| AppError::Auth(format!("Not logged in to {provider}. Run 'rho login {provider}'.")))
}

fn chatgpt_account_id(auth: &AuthStore, token: &str) -> Option<String> {
    auth.chatgpt_account_id(&list_connection(auth, ProviderId::ChatGpt), token)
}

async fn discover_builtin(provider: ProviderId, mut auth: AuthStore) -> Result<Vec<DiscoveredModel>> {
    match provider {
        ProviderId::Local => fetch::fetch_ollama(&crate::ollama::local::local_host(), None, "local").await,
        ProviderId::OllamaCloud => {
            let key = require_key(&mut auth, provider).await?;
            fetch::fetch_ollama(OLLAMA_CLOUD_HOST, Some(&key), provider.as_str()).await
        }
        ProviderId::ClaudeCode | ProviderId::Anthropic => {
            let token = require_key(&mut auth, provider).await?;
            let mode = if provider == ProviderId::ClaudeCode {
                ClaudeAuth::Login
            } else {
                ClaudeAuth::ApiKey
            };
            fetch::fetch_anthropic(fetch::ANTHROPIC_MODELS_URL, mode, &token, provider.as_str()).await
        }
        ProviderId::ChatGpt => {
            let token = require_key(&mut auth, provider).await?;
            let account_id = chatgpt_account_id(&auth, &token);
            fetch::fetch_codex(fetch::CODEX_MODELS_URL, &token, account_id.as_deref()).await
        }
        ProviderId::Gemini => {
            let key = require_key(&mut auth, provider).await?;
            fetch::fetch_gemini(openai_endpoint_models(provider)?, &key).await
        }
        other => {
            let url = openai_endpoint_models(other)?;
            let key = require_key(&mut auth, other).await?;
            fetch::fetch_openai_compatible(url, Some(&key), other.as_str()).await
        }
    }
}

fn openai_endpoint_models(provider: ProviderId) -> Result<&'static str> {
    crate::provider::builders::openai_endpoint(provider)
        .map(|endpoint| endpoint.models)
        .ok_or_else(|| AppError::Provider(format!("{provider} has no model-list endpoint")))
}

/// Lists the models `provider` currently offers, straight from its API.
pub async fn discover_models(provider: &str, config: &Config, auth: AuthStore) -> Result<Vec<DiscoveredModel>> {
    crate::install_crypto_provider();
    let provider = rho_harness_core::provider::Connection::parse(provider).provider;
    let provider = provider.as_str();
    if let Some(spec) = config.providers.get(provider) {
        let key = crate::provider::router::custom_key(provider, spec, &auth)?;
        let url = format!("{}/models", spec.base_url.trim_end_matches('/'));
        return fetch::fetch_openai_compatible(&url, key.as_deref(), provider).await;
    }
    discover_builtin(ProviderId::from_str(provider)?, auth).await
}
