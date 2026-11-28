use crate::auth::claude::local::*;
use crate::test_support::TestDir;
use rho_harness_core::auth::StoredCredential;
use test_case::test_case;

const ISO_DATE: &str = r#"{
    "claudeAiOauth": {
        "accessToken": "sk-ant-oat01-test-token",
        "refreshToken": "sk-ant-ort01-refresh-token",
        "expiresAt": "2026-06-01T12:00:00.000Z",
        "scopes": ["user:inference"]
    }
}"#;
const NUMERIC_MS: &str = r#"{
    "claudeAiOauth": {
        "accessToken": "sk-ant-oat01-numeric-token",
        "refreshToken": "sk-ant-ort01-numeric-refresh",
        "expiresAt": 1777684466674
    }
}"#;
const NUMERIC_SECONDS: &str = r#"{
    "claudeAiOauth": {
        "accessToken": "sk-ant-oat01-sec-token",
        "expiresAt": 1800000000
    }
}"#;
const FLAT_OBJECT: &str = r#"{
    "accessToken": "sk-ant-oat01-flat",
    "refreshToken": "sk-ant-ort01-flat-ref"
}"#;

#[test_case(ISO_DATE, "sk-ant-oat01-test-token", Some("sk-ant-ort01-refresh-token"), Some(1780315200000); "iso date")]
#[test_case(NUMERIC_MS, "sk-ant-oat01-numeric-token", Some("sk-ant-ort01-numeric-refresh"), Some(1777684466674); "numeric ms")]
#[test_case(NUMERIC_SECONDS, "sk-ant-oat01-sec-token", None, Some(1800000000000); "numeric seconds")]
#[test_case(FLAT_OBJECT, "sk-ant-oat01-flat", Some("sk-ant-ort01-flat-ref"), None; "flat object")]
fn test_parse_credentials(raw: &str, access: &str, refresh: Option<&str>, expires_at_ms: Option<i64>) {
    let (actual_access, actual_refresh, actual_expiry) = parse_claude_credentials_json(raw).unwrap();
    assert_eq!(
        (actual_access.as_str(), actual_refresh.as_deref(), actual_expiry),
        (access, refresh, expires_at_ms)
    );
}

#[test_case(r#"{"claudeAiOauth": {"refreshToken": "sk-ant-ort01-only"}}"#; "absent")]
#[test_case(r#"{"claudeAiOauth": {"accessToken": "   "}}"#; "blank")]
fn test_parse_credentials_missing_access_token(raw: &str) {
    assert!(parse_claude_credentials_json(raw).is_none());
}

#[test_case(
    r#"{"oauthAccount": {"accountUuid": "user-uuid-123", "organizationUuid": "org-uuid-456", "emailAddress": "dev@example.com"}}"#,
    Some("org-uuid-456"),
    Some("dev@example.com");
    "valid"
)]
#[test_case(
    r#"{"oauthAccount": {"accountUuid": "fallback-user-uuid", "emailAddress": "fallback@example.com"}}"#,
    Some("fallback-user-uuid"),
    Some("fallback@example.com");
    "account uuid fallback"
)]
#[test_case(r#"{"other": 123}"#, None, None; "missing")]
fn test_parse_claude_json_metadata(raw: &str, id: Option<&str>, email: Option<&str>) {
    let (actual_id, actual_email) = parse_claude_json_metadata(raw);
    assert_eq!((actual_id.as_deref(), actual_email.as_deref()), (id, email));
}

fn assert_detected_oauth(cred: StoredCredential) {
    let StoredCredential::OAuth {
        access_token,
        refresh_token,
        expires_at_ms,
        account_id,
        account_email,
    } = cred
    else {
        panic!("expected OAuth credential");
    };
    let actual = (
        access_token.as_str(),
        refresh_token.as_deref(),
        expires_at_ms,
        account_id.as_deref(),
        account_email.as_deref(),
    );
    let expected = (
        "test-access",
        Some("test-refresh"),
        Some(1800000000000),
        Some("org-1"),
        Some("user@test.com"),
    );
    assert_eq!(actual, expected);
}

#[tokio::test]
async fn test_detect_credentials_from_paths_async_success() {
    let dir = TestDir::new();
    let (creds_path, config_path) = (dir.join(".credentials.json"), dir.join(".claude.json"));
    std::fs::write(
        &creds_path,
        r#"{"claudeAiOauth": {"accessToken": "test-access", "refreshToken": "test-refresh", "expiresAt": 1800000000000}}"#,
    )
    .unwrap();
    std::fs::write(
        &config_path,
        r#"{"oauthAccount": {"organizationUuid": "org-1", "emailAddress": "user@test.com"}}"#,
    )
    .unwrap();

    let cred = detect_credentials_from_paths_async(&creds_path, Some(&config_path))
        .await
        .unwrap();
    assert_detected_oauth(cred);
}
