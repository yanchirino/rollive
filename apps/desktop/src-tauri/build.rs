use serde_json::Value;

/// Debug builds are their own app to the system: the permissions, data and updates of an installed
/// Rollive are never theirs. Keep the identifier equal to `APP_ID`.
fn dev_config() -> Value {
    let mut config = std::env::var("TAURI_CONFIG")
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_else(|| Value::Object(serde_json::Map::new()));
    config["identifier"] = "com.rollive.app.dev".into();
    config["productName"] = "Rollive Dev".into();
    config["plugins"]["updater"]["pubkey"] = "UNCONFIGURED".into();
    config
}

fn main() {
    tauri_build::build();
    if std::env::var("PROFILE").is_ok_and(|profile| profile == "debug") {
        println!("cargo:rustc-env=TAURI_CONFIG={}", dev_config());
    }
}
