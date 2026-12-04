use serde_json::Value;

/// What `tauri.conf.json` ships until the maintainer pastes the release signing public key;
/// while it is there updates stay off instead of trusting an unsigned channel.
pub const UNCONFIGURED_PUBKEY: &str = "UNCONFIGURED";

const PLUGIN: &str = "updater";
const PUBKEY: &str = "pubkey";

/// The updater public key from the app config, when there is one.
pub fn updater_pubkey(config: &tauri::Config) -> Option<&str> {
    config
        .plugins
        .0
        .get(PLUGIN)
        .and_then(|updater| updater.get(PUBKEY))
        .and_then(Value::as_str)
}

pub fn is_configured(pubkey: Option<&str>) -> bool {
    pubkey.is_some_and(|key| !key.trim().is_empty() && key.trim() != UNCONFIGURED_PUBKEY)
}
