use std::sync::Mutex;

pub(crate) use rho_test_support::TestDir;

use rho_harness_core::presentation::activity::ActivityToken;
use rho_harness_core::presentation::presenter::Presenter;
use rho_harness_core::presentation::stream::ToolStreamPort;
use rho_harness_core::presentation::{SessionStatus, ToolLine, WelcomeDisplay};

/// A headless presenter that records notices and spinner messages.
#[derive(Default)]
pub(crate) struct CapturingPresenter {
    pub notices: Mutex<Vec<String>>,
    pub spinner_messages: Mutex<Vec<String>>,
    pub interactive: bool,
}

#[async_trait::async_trait]
impl Presenter for CapturingPresenter {
    fn write_output(&self, _text: &str) {}
    fn print_welcome(&self, _display: &WelcomeDisplay) {}
    fn print_session_status(&self, _display: &SessionStatus) {}
    fn print_notice(&self, text: &str) {
        self.notices.lock().unwrap().push(text.to_string());
    }
    fn print_user_block(&self, _input: &str) {}
    fn print_token(&self, _token: &str) {}
    fn print_thinking_token(&self, _token: &str) {}
    fn finish_tool_line(&self, _line: ToolLine) {}
    fn flush(&self) {}
    fn has_interactive_ui(&self) -> bool {
        self.interactive
    }
    fn start_spinner(&self, message: &str) -> ActivityToken {
        self.spinner_messages.lock().unwrap().push(message.to_string());
        ActivityToken::default()
    }
    fn start_tool_spinner(&self, _name: &str, _arguments: &serde_json::Value) -> ActivityToken {
        ActivityToken::default()
    }
    fn start_tool_run(&self, _name: &str, _arguments: &serde_json::Value) {}
    fn stream_port(&self) -> ToolStreamPort {
        ToolStreamPort::default()
    }
}

/// A model turn that calls `tool` with `args` as call `id`, then reports `usage` for its request.
pub(crate) fn tool_step(
    id: impl Into<String>,
    tool: &str,
    args: serde_json::Value,
    usage: crate::engine::metrics::StructuralUsage,
) -> Vec<crate::provider::adapter::ModelStreamEvent> {
    use crate::provider::adapter::ModelStreamEvent;
    use rho_harness_core::model::{ToolCall, ToolFunction};
    vec![
        ModelStreamEvent::ToolCall(ToolCall::new(id, ToolFunction::new(tool, args))),
        ModelStreamEvent::Usage(usage),
    ]
}

/// A catalog listing only model `id` of `provider`, with a context window of `tokens`.
pub(crate) fn catalog_with(provider: &str, id: &str, tokens: usize) -> crate::provider::ModelCatalog {
    use crate::provider::{DiscoveredModel, ModelCatalog, ProviderModels};
    let catalog = ModelCatalog::default();
    let model = DiscoveredModel {
        context_tokens: Some(tokens),
        ..DiscoveredModel::new(id, id, "")
    };
    catalog.set(provider, ProviderModels::Ready(vec![model]));
    catalog
}

pub(crate) fn temp_dir(label: &str) -> TestDir {
    TestDir::with_prefix(&format!("rho-{label}-"))
}

pub(crate) fn temp_auth_store() -> (TestDir, crate::auth::AuthStore) {
    let dir = TestDir::new();
    let auth_store = crate::auth::AuthStore::load(dir.join("auth.json")).unwrap();
    (dir, auth_store)
}

/// A non-expiring OAuth login with no refresh token.
pub(crate) fn oauth_login(
    token: &str,
    account_id: Option<&str>,
    email: Option<&str>,
) -> rho_harness_core::auth::StoredCredential {
    rho_harness_core::auth::StoredCredential::OAuth {
        access_token: token.to_string(),
        refresh_token: None,
        expires_at_ms: None,
        account_id: account_id.map(str::to_string),
        account_email: email.map(str::to_string),
    }
}

pub(crate) async fn assert_refresh_keeps_account(
    body: &str,
    old_refresh: &str,
    expected_access: &str,
    expected_refresh: &str,
    exchange: impl AsyncFn(
        &str,
        String,
        crate::auth::oauth::OAuthAccount,
    ) -> rho_harness_core::error::Result<rho_harness_core::auth::StoredCredential>,
) {
    let token_url = serve_http(vec![("200 OK", body.to_string())]).await;
    let account = crate::auth::oauth::OAuthAccount {
        id: Some("acct-1".to_string()),
        email: Some("dev@example.com".to_string()),
    };
    let credential = exchange(&token_url, old_refresh.to_string(), account).await.unwrap();
    let rho_harness_core::auth::StoredCredential::OAuth {
        access_token,
        refresh_token,
        account_id,
        account_email,
        ..
    } = credential
    else {
        panic!("expected OAuth credential");
    };
    let actual = (
        access_token.as_str(),
        refresh_token.as_deref(),
        account_id.as_deref(),
        account_email.as_deref(),
    );
    let expected = (
        expected_access,
        Some(expected_refresh),
        Some("acct-1"),
        Some("dev@example.com"),
    );
    assert_eq!(actual, expected);
}

pub(crate) fn solid_image(format: image::ImageFormat, width: u32, height: u32) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(width, height, |_, _| image::Rgba([180, 60, 30, 255]));
    let mut buf = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buf, format).unwrap();
    buf.into_inner()
}

pub(crate) fn assert_debug_redacts(value: &impl std::fmt::Debug, secret: &str, shown: &str) {
    let debug = format!("{value:?}");
    assert!(!debug.contains(secret), "{debug}");
    assert!(debug.contains(shown), "{debug}");
}

pub(crate) fn schema_property_order<T: schemars::JsonSchema>() -> Vec<String> {
    let schema = crate::tools::types::generated_schema::<T>();
    schema["properties"].as_object().unwrap().keys().cloned().collect()
}

pub(crate) fn write_file(path: &std::path::Path, contents: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

pub(crate) fn assert_quota_cases(
    cases: &[(&str, &str, Option<&str>, Option<&str>)],
    now: chrono::DateTime<chrono::Utc>,
    parse: impl Fn(&serde_json::Value, Option<&str>, chrono::DateTime<chrono::Utc>) -> Option<String>,
) {
    for (name, json, model, expected) in cases {
        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(parse(&value, *model, now), expected.map(str::to_string), "{name}");
    }
}

/// Serves one HTTP response per accepted connection, in order, on a loopback port.
/// Returns the base URL (`http://127.0.0.1:<port>`). Each request body is drained by its
/// `Content-Length` before replying, so clients that stream a form body never see a reset.
pub(crate) async fn serve_http(responses: Vec<(&'static str, String)>) -> String {
    serve_http_recording(responses).await.0
}

/// Like [`serve_http`], also recording each request's line and headers (lowercased).
pub(crate) async fn serve_http_recording(
    responses: Vec<(&'static str, String)>,
) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = requests.clone();
    tokio::spawn(async move {
        for (status, body) in responses {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let mut raw = Vec::new();
            let mut chunk = [0u8; 1024];
            let header_end = loop {
                if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    break pos + 4;
                }
                match socket.read(&mut chunk).await {
                    Ok(0) | Err(_) => return,
                    Ok(n) => raw.extend_from_slice(&chunk[..n]),
                }
            };
            let headers = String::from_utf8_lossy(&raw[..header_end]).to_ascii_lowercase();
            recorded.lock().unwrap().push(headers.clone());
            let content_length = headers
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse::<usize>().ok())
                .unwrap_or(0);
            while raw.len() < header_end + content_length {
                match socket.read(&mut chunk).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) => raw.extend_from_slice(&chunk[..n]),
                }
            }
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(response.as_bytes()).await;
            let _ = socket.shutdown().await;
        }
    });
    (format!("http://{addr}"), requests)
}

/// Accepts one connection per raw response string, reads the request once, and writes the
/// response verbatim. Returns the base URL (`http://127.0.0.1:<port>`).
pub(crate) async fn serve_raw_http(responses: Vec<String>) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        for response in responses {
            if let Ok((mut socket, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let _ = socket.read(&mut buf).await;
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.flush().await;
            }
        }
    });
    format!("http://{addr}")
}

/// A loopback URL whose port was just released, so connecting to it is refused.
pub(crate) fn dead_port_url() -> String {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    format!("http://127.0.0.1:{port}")
}

/// Token provider with scripted `token()` and `force_refresh()` results.
pub(crate) struct ScriptedTokenProvider {
    token: Result<String, String>,
    refresh: Result<String, String>,
    pub refresh_count: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl ScriptedTokenProvider {
    pub(crate) fn new(token: Result<&str, &str>, refresh: Result<&str, &str>) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            token: token.map(str::to_string).map_err(str::to_string),
            refresh: refresh.map(str::to_string).map_err(str::to_string),
            refresh_count: std::sync::Arc::default(),
        })
    }
}

#[async_trait::async_trait]
impl crate::auth::token::TokenProvider for ScriptedTokenProvider {
    async fn token(&self) -> Result<String, String> {
        self.token.clone()
    }
    async fn force_refresh(&self) -> Result<String, String> {
        self.refresh_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.refresh.clone()
    }
}

pub(crate) const UNAUTHORIZED_RESPONSE: &str =
    "HTTP/1.1 401 Unauthorized\r\nContent-Length: 12\r\nConnection: close\r\n\r\nUnauthorized";

type SharedTokenProvider = std::sync::Arc<dyn crate::auth::token::TokenProvider>;

pub(crate) async fn assert_refreshes_once_after_401(
    retry_response: &str,
    expected_status: Option<u16>,
    open: impl AsyncFn(String, SharedTokenProvider) -> crate::provider::error::HttpResult,
) {
    let url = serve_raw_http(vec![UNAUTHORIZED_RESPONSE.to_string(), retry_response.to_string()]).await;
    let provider = ScriptedTokenProvider::new(Ok("stale-token"), Ok("refreshed-token"));
    let refresh_count = provider.refresh_count.clone();
    let result = open(url, provider).await;
    assert_eq!(result.err().map(|err| err.status_code()), expected_status.map(Some));
    assert_eq!(refresh_count.load(std::sync::atomic::Ordering::SeqCst), 1);
}

pub(crate) async fn failure_after_401_with_failed_refresh(
    refresh_error: &str,
    open: impl AsyncFn(String, SharedTokenProvider) -> crate::provider::error::HttpResult,
) -> crate::provider::error::HttpFailure {
    let url = serve_raw_http(vec![UNAUTHORIZED_RESPONSE.to_string(); 2]).await;
    let provider = ScriptedTokenProvider::new(Ok("stale-token"), Err(refresh_error));
    open(url, provider).await.unwrap_err()
}

pub(crate) fn sample_search_tree() -> TestDir {
    let dir = TestDir::new();
    let root: &std::path::Path = &dir;
    write_file(&root.join("src/main.rs"), "fn main() {}\n");
    write_file(&root.join("src/lib.rs"), "pub mod ui;\n");
    write_file(&root.join("src/ui/widget.rs"), "pub struct Widget;\n");
    write_file(&root.join("README.md"), "# Fixture\n");
    write_file(&root.join("notes.txt"), "secret notes\n");
    write_file(&root.join(".hidden_file"), "x\n");
    write_file(&root.join(".gitignore"), "notes.txt\n");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    dir
}

pub(crate) async fn search_outside_workspace(
    contents: &str,
    search: impl AsyncFn(String) -> crate::tools::types::ToolResult,
) -> crate::tools::types::ToolResult {
    let outside = TestDir::new();
    write_file(&outside.join("external.txt"), contents);
    let result = search(outside.to_str().unwrap().to_string()).await;
    assert!(!result.is_error, "{}", result.content);
    result
}

pub(crate) async fn assert_hidden_respects_gitignore(
    search_hidden: impl AsyncFn(&str) -> crate::tools::types::ToolResult,
    ignored_pattern: &str,
    miss: &str,
    dotfile_pattern: &str,
    dotfile_hit: &str,
) {
    assert_eq!(search_hidden(ignored_pattern).await.content, miss);
    assert_eq!(search_hidden(dotfile_pattern).await.content, dotfile_hit);
}

pub(crate) fn assert_invalid_pattern(result: &crate::tools::types::ToolResult, pattern: &str) {
    assert!(result.is_error);
    assert!(result.content.contains("invalid pattern"));
    assert!(result.content.contains(&format!("{pattern:?}")));
}

pub(crate) fn assert_timeout_error(result: &crate::tools::types::ToolResult) {
    assert!(result.is_error);
    assert!(result.content.contains("Search timed out"));
}

pub(crate) async fn assert_smart_case(
    search: impl AsyncFn(&str) -> crate::tools::types::ToolResult,
    [lower, upper, mixed]: [&str; 3],
    lower_hit: &str,
    miss: &str,
) {
    assert_eq!(search(lower).await.content, lower_hit);
    assert_eq!(search(upper).await.content, miss);
    assert_eq!(search(mixed).await.content, miss);
}
