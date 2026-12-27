use rollive_desktop::mcp::{APP_ID, BridgeError, Discovery, McpEndpoint, McpHub, endpoint_of};
use rollive_mcp::{ToolInfo, Tools};
use serde_json::Value;

#[derive(Debug)]
struct NoTools;

impl Tools for NoTools {
    fn list(&self) -> Vec<ToolInfo> {
        Vec::new()
    }

    fn call(&self, name: &str, _: Value) -> Result<Value, String> {
        Err(name.to_owned())
    }
}

#[test]
fn the_data_folder_follows_the_bundle_identifier() {
    let config: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let shipped = config["identifier"].as_str().unwrap();
    assert_eq!(APP_ID, format!("{shipped}.dev"));
}

#[test]
fn discovery_round_trips_and_only_the_user_can_read_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("mcp.json");
    let discovery = Discovery {
        pid: std::process::id(),
        server: Some(McpEndpoint {
            url: "http://127.0.0.1:1/mcp".into(),
            token: "t".into(),
        }),
    };
    discovery.write(&path).unwrap();
    assert_eq!(Discovery::read(&path), Some(discovery.clone()));
    assert_eq!(Discovery::read_live(&path), Some(discovery));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}

#[test]
fn a_file_left_by_a_closed_app_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mcp.json");
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("--list")
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    child.wait().unwrap();
    Discovery { pid, server: None }.write(&path).unwrap();
    assert!(Discovery::read(&path).is_some());
    assert_eq!(Discovery::read_live(&path), None);
}

#[test]
fn the_bridge_says_when_agent_access_is_off() {
    let off = Discovery {
        pid: 1,
        server: None,
    };
    let error = endpoint_of(off).unwrap_err();
    assert!(matches!(error, BridgeError::Disabled));
    assert!(error.to_string().contains("Settings"));
}

#[test]
fn the_hub_starts_keeps_restarts_and_stops_the_server() {
    let hub = McpHub::default();
    assert_eq!(hub.apply(None, || NoTools).unwrap(), None);
    let first = hub.apply(Some("a"), || NoTools).unwrap().unwrap();
    assert!(first.url.starts_with("http://127.0.0.1:"));
    assert_eq!(first.token, "a");
    let kept = hub
        .apply(Some("a"), || -> NoTools { unreachable!() })
        .unwrap();
    assert_eq!(kept, Some(first.clone()));
    let renewed = hub.apply(Some("b"), || NoTools).unwrap().unwrap();
    assert_eq!(renewed.token, "b");
    assert_eq!(hub.apply(None, || NoTools).unwrap(), None);
    let port = renewed
        .url
        .rsplit(':')
        .next()
        .unwrap()
        .trim_end_matches("/mcp");
    // The runtime shuts down in the background, so the port closes shortly after.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::net::TcpStream::connect(format!("127.0.0.1:{port}")).is_ok() {
        assert!(
            std::time::Instant::now() < deadline,
            "the server kept listening"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
