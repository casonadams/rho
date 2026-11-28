use crate::auth::claude::*;
use async_trait::async_trait;
use rho_harness_core::auth::{DeviceCodeInfo, OAuthLoginCallbacks, SelectOption, StoredCredential};
use rho_harness_core::error::Result;
use test_case::test_case;

struct MockCallbacks {
    prompt_response: String,
    select_response: Option<String>,
}

#[async_trait]
impl OAuthLoginCallbacks for MockCallbacks {
    async fn on_auth_url(&self, _url: &str, _instructions: Option<&str>) -> Result<()> {
        Ok(())
    }
    async fn on_device_code(&self, _info: &DeviceCodeInfo<'_>) -> Result<()> {
        Ok(())
    }
    async fn on_prompt(&self, _message: &str, _secret: bool) -> Result<String> {
        Ok(self.prompt_response.clone())
    }
    async fn on_select(&self, _message: &str, _options: &[SelectOption]) -> Result<Option<String>> {
        Ok(self.select_response.clone())
    }
    async fn on_progress(&self, _message: &str) -> Result<()> {
        Ok(())
    }
}

#[test]
fn test_build_authorize_url() {
    let url = build_authorize_url(
        "https://platform.claude.com/oauth/code/callback",
        "challenge123",
        "state456",
    );
    assert!(url.starts_with(AUTHORIZE_URL));
    let fragments = [
        "client_id=9d1c250a-e61b-44d9-88ed-5944d1962f5e",
        "code_challenge=challenge123",
        "code_challenge_method=S256",
        "state=state456",
        "code=true",
        "redirect_uri=https%3A%2F%2Fplatform.claude.com%2Foauth%2Fcode%2Fcallback",
    ];
    for f in fragments {
        assert!(url.contains(f));
    }
}

#[test_case(
    "https://platform.claude.com/oauth/code/callback?code=abc-123&state=xyz-789",
    "abc-123",
    Some("xyz-789");
    "query params"
)]
#[test_case("auth_code_value#state_token_value", "auth_code_value", Some("state_token_value"); "fragment")]
#[test_case("  simple_auth_code  ", "simple_auth_code", None; "plain code")]
fn test_parse_auth_code_and_state(input: &str, expected_code: &str, expected_state: Option<&str>) {
    let (code, state) = parse_auth_code_and_state(input);
    assert_eq!(code, expected_code);
    assert_eq!(state.as_deref(), expected_state);
}

#[test]
fn test_parse_auth_code_and_state_query_params_extra_and_missing() {
    let input = "https://platform.claude.com/oauth/code/callback?unrelated=foo&bare_flag&code=c1&state=s1&other=bar";
    let (code, state) = parse_auth_code_and_state(input);
    assert_eq!(code, "c1");
    assert_eq!(state.as_deref(), Some("s1"));

    let input_no_code = "https://platform.claude.com/oauth/code/callback?other=bar";
    let (code, state) = parse_auth_code_and_state(input_no_code);
    assert_eq!(code, input_no_code);
    assert_eq!(state, None);
}

fn prompting(response: &str) -> MockCallbacks {
    MockCallbacks {
        prompt_response: response.to_string(),
        select_response: None,
    }
}

#[test_case("auth_code_123#state_xyz", "auth_code_123"; "with state")]
#[test_case("just_the_code", "just_the_code"; "plain code")]
#[tokio::test]
async fn test_acquire_auth_code_success(response: &str, expected_code: &str) {
    let (code, redirect_uri) = acquire_auth_code(&prompting(response), "challenge", "state_xyz")
        .await
        .unwrap();
    assert_eq!(code, expected_code);
    assert_eq!(redirect_uri, REDIRECT_URI);
}

#[test_case("   ", "state_xyz", "cannot be empty"; "empty code")]
#[test_case("code_123#wrong_state", "expected_state", "OAuth state mismatch"; "state mismatch")]
#[tokio::test]
async fn test_acquire_auth_code_error(response: &str, state: &str, expected: &str) {
    let err = acquire_auth_code(&prompting(response), "challenge", state)
        .await
        .unwrap_err();
    assert!(err.to_string().contains(expected), "{err}");
}

#[tokio::test]
async fn test_refresh_credential_missing_refresh_token() {
    let cred = StoredCredential::oauth("access".to_string(), None, None);
    let result = refresh_credential(&cred).await;
    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("has expired and has no refresh token"));
}

#[tokio::test]
async fn test_refresh_credential_api_key_errors() {
    let cred = StoredCredential::api_key("sk-ant-test");
    let result = refresh_credential(&cred).await;
    assert!(result.is_err());
}

#[test_case(
    r#"{"access_token":"sk-ant-oat-2","refresh_token":"sk-ant-ort-2","expires_in":3600}"#,
    "sk-ant-ort-2";
    "rotated refresh token"
)]
#[test_case(r#"{"access_token":"sk-ant-oat-2","expires_in":3600}"#, "sk-ant-ort-1"; "refresh token kept")]
#[tokio::test]
async fn exchange_refresh_token_keeps_account_and_previous_refresh_when_not_rotated(
    body: &str,
    expected_refresh: &str,
) {
    crate::test_support::assert_refresh_keeps_account(
        body,
        "sk-ant-ort-1",
        "sk-ant-oat-2",
        expected_refresh,
        exchange_refresh_token,
    )
    .await;
}

#[tokio::test]
async fn test_perform_login_accept_local_credentials() {
    let callbacks = MockCallbacks {
        prompt_response: String::new(),
        select_response: Some("import".to_string()),
    };

    if detect_local_claude_credentials_async().await.is_some() {
        let cred = perform_login(&callbacks).await.unwrap();
        assert!(matches!(cred, StoredCredential::OAuth { .. }));
    }
}

#[tokio::test]
async fn test_perform_login_no_local_credentials_fails_on_empty_code() {
    let callbacks = MockCallbacks {
        prompt_response: "   ".to_string(),
        select_response: None,
    };
    let result = perform_login(&callbacks).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_confirm_import_local_credentials_cases() {
    use crate::auth::claude::confirm_import_local_credentials;

    let callbacks_none = MockCallbacks {
        prompt_response: String::new(),
        select_response: None,
    };
    let res = confirm_import_local_credentials(None, &callbacks_none).await.unwrap();
    assert!(res.is_none());

    let cred = StoredCredential::oauth("tok".to_string(), None, None);
    let callbacks_import = MockCallbacks {
        prompt_response: String::new(),
        select_response: Some("import".to_string()),
    };
    let res = confirm_import_local_credentials(Some(cred.clone()), &callbacks_import)
        .await
        .unwrap();
    assert_eq!(res.unwrap().raw_secret(), "tok");

    let callbacks_browser = MockCallbacks {
        prompt_response: String::new(),
        select_response: Some("browser".to_string()),
    };
    let res = confirm_import_local_credentials(Some(cred), &callbacks_browser)
        .await
        .unwrap();
    assert!(res.is_none());
}
