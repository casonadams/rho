use super::provider::{AuthMethod, login_choices, resolve_provider_name, select_login_provider};
use crate::config::Config;
use rho_harness_core::provider::ProviderId;
use test_case::test_case;

#[test_case(Some("Google"), "anthropic", "gemini"; "google alias")]
#[test_case(Some("google-antigravity"), "anthropic", "antigravity"; "antigravity alias")]
#[test_case(None, "GROQ", "groq"; "default is lowercased")]
#[test_case(Some("acme"), "anthropic", "acme"; "custom name")]
#[test_case(Some("Acme Cloud"), "anthropic", "acme cloud"; "custom name with space")]
fn built_in_names_canonicalize_and_custom_names_are_kept(input: Option<&str>, default: &str, expected: &str) {
    assert_eq!(resolve_provider_name(input, default), expected);
}

#[test]
fn login_choices_offer_every_builtin_login_then_custom_providers() {
    let mut config = Config::default();
    config.providers.insert(
        "custom-llm".to_string(),
        rho_harness_core::config::ProviderConfig {
            base_url: "http://localhost:8000".to_string(),
            key_env: None,
            default_model: None,
        },
    );
    let (_temp_auth, mut auth_store) = temp_auth_store();
    auth_store.set_key("ollama-cloud", "test-key-not-real").unwrap();

    let choices = login_choices(&config, &auth_store);
    let names: Vec<&str> = choices.iter().map(|c| c.name.as_str()).collect();
    let mut expected: Vec<&str> = ProviderId::ALL
        .into_iter()
        .filter(|&id| id != ProviderId::Local)
        .map(ProviderId::as_str)
        .collect();
    expected.push("custom-llm");
    expected.push("exa-search");
    assert_eq!(names, expected);

    let choice = |name: &str| choices.iter().find(|c| c.name == name).unwrap();
    assert!(choice("ollama-cloud").signed_in);
    assert!(choice("ollama-cloud").description.ends_with("(API key)"));
    assert!(choice("openrouter").description.ends_with("(OAuth or API key)"));
    assert!(!choice("custom-llm").signed_in);
    assert_eq!(choice("exa-search").description, "Exa Web Search (API key)");

    auth_store.set_key("exa-search", "exa-test-key").unwrap();
    let updated = login_choices(&config, &auth_store);
    assert!(updated.iter().find(|c| c.name == "exa-search").unwrap().signed_in);
}

#[test]
fn select_login_provider_lists_each_choice_and_returns_the_pick() {
    use super::provider::LoginChoice;

    let choices = [
        LoginChoice {
            name: "claude".to_string(),
            description: "Claude subscription".to_string(),
            signed_in: true,
        },
        LoginChoice {
            name: "ollama-cloud".to_string(),
            description: "Hosted open models".to_string(),
            signed_in: false,
        },
    ];
    let picked = select_login_provider(&choices, |prompt, items| {
        assert_eq!(prompt, "Select provider to log in:");
        assert_eq!(
            items,
            [
                "claude         Claude subscription  ✓",
                "ollama-cloud   Hosted open models"
            ]
        );
        Ok(1)
    })
    .unwrap();
    assert_eq!(picked, "ollama-cloud");
}

#[test]
fn auth_method_equality() {
    assert_eq!(AuthMethod::OAuth, AuthMethod::OAuth);
    assert_eq!(AuthMethod::ApiKey, AuthMethod::ApiKey);
    assert_ne!(AuthMethod::OAuth, AuthMethod::ApiKey);
}

fn temp_auth_store() -> (rho_test_support::TestFile, crate::auth::AuthStore) {
    let temp_auth = rho_test_support::TestFile::new();
    let auth_store = crate::auth::AuthStore::load(temp_auth.path()).unwrap();
    (temp_auth, auth_store)
}

#[test_case("sk-my-api-key-123\n", "sk-my-api-key-123"; "unix line ending")]
#[test_case("sk-my-api-key-456\r\n", "sk-my-api-key-456"; "crlf line ending")]
fn read_key_from_reader_reads_clean_lines_and_crlf(input: &str, expected: &str) {
    let key = super::read_key_from_reader(input.as_bytes()).unwrap();
    assert_eq!(key, expected);
}

#[test_case(""; "empty")]
#[test_case("   \r\n"; "whitespace")]
fn read_key_from_reader_empty_or_whitespace_fails(input: &str) {
    let err = super::read_key_from_reader(input.as_bytes()).unwrap_err();
    assert!(err.to_string().contains("No API key provided on stdin"));
}

#[tokio::test]
async fn login_provider_key_stdin_without_provider_fails() {
    let config = Config::default();
    let (_temp_auth, mut auth_store) = temp_auth_store();
    let err = super::login_provider(None, true, &config, &mut auth_store)
        .await
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("Provider name required when using --key-stdin")
    );
}

#[test_case(ProviderId::ChatGpt, true; "chatgpt")]
#[test_case(ProviderId::Antigravity, true; "antigravity")]
#[test_case(ProviderId::ClaudeCode, true; "claude code")]
#[test_case(ProviderId::OpenAi, false; "openai")]
#[test_case(ProviderId::OpenRouter, false; "openrouter")]
#[test_case(ProviderId::Groq, false; "groq")]
#[test_case(ProviderId::Local, false; "local")]
fn default_oauth_provider_checks(id: ProviderId, expected: bool) {
    assert_eq!(super::is_default_oauth_provider(id), expected);
    if id != ProviderId::OpenRouter {
        assert_eq!(super::should_default_oauth(id).unwrap(), expected);
    }
}

#[test]
fn test_store_api_key_valid_and_empty() {
    let (_temp_auth, mut auth_store) = temp_auth_store();

    let err = super::store_api_key("gemini", "  ", &mut auth_store).unwrap_err();
    assert!(err.to_string().contains("API key cannot be empty"));

    super::store_api_key("gemini", "test-key-123", &mut auth_store).unwrap();
    assert_eq!(
        auth_store.get_key_sync("gemini").unwrap().as_deref(),
        Some("test-key-123")
    );
}

#[test_case("1\n", Ok("anthropic"); "first")]
#[test_case("2\n", Ok("gemini"); "second")]
#[test_case("0\n", Err(()); "zero")]
#[test_case("3\n", Err(()); "out of range")]
#[test_case("abc\n", Err(()); "not a number")]
fn test_prompt_logout_selection_maps_invalid_input_to_cancelled(input: &str, expected: Result<&str, ()>) {
    use std::io::Cursor;
    let configured = vec!["anthropic".to_string(), "gemini".to_string()];
    let mut reader = Cursor::new(input.as_bytes());
    let mut writer = Vec::new();
    let result = super::prompt_logout_selection(&mut reader, &mut writer, &configured);
    match expected {
        Ok(name) => assert_eq!(result.unwrap(), name),
        Err(()) => {
            assert!(matches!(result, Err(crate::error::AppError::Cancelled(ref msg)) if msg == "Logout cancelled"))
        }
    }
}

#[test]
fn test_prompt_logout_selection() {
    use std::io::Cursor;

    let configured = vec!["anthropic".to_string(), "gemini".to_string()];
    let mut reader = Cursor::new(b"2\n");
    let mut writer = Vec::new();
    let chosen = super::prompt_logout_selection(&mut reader, &mut writer, &configured).unwrap();
    assert_eq!(chosen, "gemini");
    assert_numbered_menu(writer, "Select provider credentials to remove:", &configured);
}

fn assert_numbered_menu(writer: Vec<u8>, header: &str, items: &[String]) {
    let output = String::from_utf8(writer).unwrap();
    assert!(output.contains(header));
    for (index, item) in items.iter().enumerate() {
        assert!(output.contains(&format!("{}. {item}", index + 1)), "{output}");
    }
}

#[test]
fn test_logout_provider_named_and_empty_list() {
    let config = Config::default();
    let (_temp_auth, mut auth_store) = temp_auth_store();

    assert!(super::logout_provider(None, &config, &mut auth_store).is_ok());

    auth_store.set_key("openrouter", "key-val").unwrap();
    assert!(auth_store.get_key_sync("openrouter").unwrap().is_some());
    assert!(super::logout_provider(Some("openrouter"), &config, &mut auth_store).is_ok());
    assert!(auth_store.get_key_sync("openrouter").unwrap().is_none());

    let err = super::logout_provider(Some("openrouter"), &config, &mut auth_store).unwrap_err();
    assert!(
        err.to_string().contains("No stored credentials for openrouter"),
        "{err}"
    );
}

#[tokio::test]
async fn test_try_oauth_login_skips_when_api_key_or_unsupported() {
    let config = Config::default();
    let (_temp_auth, mut auth_store) = temp_auth_store();

    let res = super::try_oauth_login(ProviderId::OpenAi, &config, &mut auth_store)
        .await
        .unwrap();
    assert!(!res);
}

#[test_case("1", Some(0); "first")]
#[test_case("3", Some(2); "last")]
#[test_case("0", None; "zero")]
#[test_case("4", None; "out of range")]
#[test_case("abc", None; "not a number")]
fn test_parse_selection_choice(input: &str, expected: Option<usize>) {
    assert_eq!(super::provider::parse_selection_choice(input, 3).ok(), expected);
}

#[test]
fn test_prompt_select_from() {
    use super::provider::prompt_select_from;
    use std::io::Cursor;

    let items = vec!["Option A".to_string(), "Option B".to_string()];
    let mut reader = Cursor::new(b"2\n");
    let mut writer = Vec::new();
    let idx = prompt_select_from(&mut reader, &mut writer, "Pick:", &items).unwrap();
    assert_eq!(idx, 1);
    assert_numbered_menu(writer, "Pick:", &items);
}

#[test_case(Some(0), Some(AuthMethod::ApiKey); "api key")]
#[test_case(Some(1), Some(AuthMethod::OAuth); "oauth")]
#[test_case(None, None; "cancelled")]
fn test_prompt_auth_choice_maps_selection_to_method(selected: Option<usize>, expected: Option<AuthMethod>) {
    use super::provider::prompt_auth_choice;
    use crate::error::AppError;

    let select = move |prompt: &str, items: &[String]| {
        assert_eq!(prompt, "Pick:");
        assert_eq!(items, ["first".to_string(), "second".to_string()]);
        selected.ok_or_else(|| AppError::Cancelled("cancelled".to_string()))
    };
    let result = prompt_auth_choice(
        select,
        "Pick:",
        ["first", "second"],
        [AuthMethod::ApiKey, AuthMethod::OAuth],
    );
    match expected {
        Some(method) => assert_eq!(result.unwrap(), method),
        None => assert!(result.is_err()),
    }
}

#[test]
fn test_prompt_auth_fns_unavailable_without_terminal() {
    use super::provider::{prompt_auth_method, prompt_select_login_provider};
    use crate::error::AppError;

    let (_temp_auth, auth_store) = temp_auth_store();
    let provider = prompt_select_login_provider(&Config::default(), &auth_store);
    assert!(matches!(provider, Err(AppError::Cancelled(msg)) if msg == "Interactive selection unavailable"));
    let method = prompt_auth_method("Anthropic");
    assert!(matches!(method, Err(AppError::Cancelled(msg)) if msg == "Interactive selection unavailable"));
}
