use rollive_desktop::keychain::SecretName;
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
}
