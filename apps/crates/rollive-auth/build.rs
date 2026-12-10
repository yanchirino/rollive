use std::path::Path;

const ENV_FILE: &str = "../../../.env.local";
const PREFIX: &str = "ROLLIVE_";

/// App credentials are compile-time values; local builds read them from the git-ignored
/// `.env.local`, while CI passes them through the environment, which wins.
fn main() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(ENV_FILE);
    println!("cargo:rerun-if-changed={}", file.display());
    let Ok(contents) = std::fs::read_to_string(&file) else {
        return;
    };
    for line in contents.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.starts_with(PREFIX) && std::env::var_os(key).is_none() {
            let value = value.trim().trim_matches('"');
            println!("cargo:rustc-env={key}={value}");
        }
    }
}
