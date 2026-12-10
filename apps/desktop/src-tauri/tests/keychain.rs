use rollive_desktop::keychain::{Secret, SecretName};
use rollive_setup::Platform;
use uuid::Uuid;

#[test]
fn secrets_keep_their_entry_names() {
    let id = Uuid::new_v4();
    assert_eq!(SecretName::StreamKey(id).to_string(), id.to_string());
    assert_eq!(
        SecretName::AccountToken(Platform::Youtube).to_string(),
        "oauth-youtube"
    );
    assert_eq!(
        SecretName::RefreshToken(Platform::Kick).to_string(),
        "oauth-kick-refresh"
    );
    assert_eq!(
        SecretName::CloudflareTunnel.to_string(),
        "cloudflare-tunnel"
    );
    assert_eq!(SecretName::RemotePassword.to_string(), "remote-password");
    assert_eq!(SecretName::McpToken.to_string(), "mcp-token");
}

#[test]
fn secrets_never_serialize_their_value() {
    let secret: Secret = serde_json::from_value(serde_json::json!("sk-live")).unwrap();
    assert_eq!(secret, Secret::Value("sk-live".into()));
    let shown = serde_json::to_string(&secret).unwrap();
    assert_eq!(shown, r#"{"configured":true}"#);
    assert!(!format!("{secret:?}").contains("sk-live"));
    assert_eq!(
        serde_json::to_string(&Secret::Configured(false)).unwrap(),
        r#"{"configured":false}"#
    );
}

#[test]
fn secret_schema_is_a_write_only_string() {
    let schema = serde_json::to_value(schemars::schema_for!(Secret)).unwrap();
    assert_eq!(schema["type"], "string");
    assert_eq!(schema["writeOnly"], true);
}
