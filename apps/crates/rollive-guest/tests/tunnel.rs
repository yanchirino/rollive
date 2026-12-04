use rollive_guest::quick_url;

#[test]
fn finds_the_quick_tunnel_address_in_the_log() {
    let line = "2026-12-01T10:00:00Z INF |  https://calm-fox-tide.trycloudflare.com  |";
    assert_eq!(
        quick_url(line).as_deref(),
        Some("https://calm-fox-tide.trycloudflare.com")
    );
    assert_eq!(
        quick_url("INF Starting metrics server on https://127.0.0.1:2000"),
        None
    );
    assert_eq!(quick_url("no address here"), None);
}

#[cfg(unix)]
#[test]
fn runs_cloudflared_and_reports_its_address() {
    use rollive_guest::{Tunnel, TunnelMode};
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let fake = dir.path().join("cloudflared");
    std::fs::write(
        &fake,
        "#!/bin/sh\necho 'INF | https://a-b-c.trycloudflare.com |' >&2\necho \"$@\" >&2\nsleep 30\n",
    )
    .unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let quick = Tunnel::start(&fake, "http://127.0.0.1:9", &TunnelMode::Quick).unwrap();
    assert_eq!(quick.url(), "https://a-b-c.trycloudflare.com");
    let named = TunnelMode::Named {
        token: "t".into(),
        hostname: "studio.example.com".into(),
    };
    let tunnel = Tunnel::start(&fake, "http://127.0.0.1:9", &named).unwrap();
    assert_eq!(tunnel.url(), "https://studio.example.com");
    assert!(Tunnel::start(&dir.path().join("missing"), "x", &TunnelMode::Quick).is_err());
}
