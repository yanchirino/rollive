use std::sync::Arc;

use rollive_desktop::remote::{RemoteHub, connection_qr, remote_state};
use rollive_remote::RemoteState;
use rollive_scene::SourceKind;
use rollive_setup::{RemoteSettings, Setup, SetupKind};

#[test]
fn state_lists_scenes_and_audio_sources() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    let scene = setup.scenes.program;
    setup
        .scenes
        .add_source(
            scene,
            "Mic",
            SourceKind::AudioInput {
                device_id: String::new(),
                downmix: true,
                channel_map: Vec::new(),
            },
        )
        .unwrap();
    setup
        .scenes
        .add_source(scene, "Fondo", SourceKind::color())
        .unwrap();
    let state = remote_state(Some(&setup), true, false);
    assert_eq!(state.scenes.len(), 1);
    assert_eq!(state.program, Some(scene));
    assert_eq!(state.audio.len(), 1);
    assert_eq!(state.audio[0].name, "Mic");
    assert!(state.recording && !state.streaming);
    assert!(remote_state(None, false, true).streaming);
}

#[test]
fn qr_is_an_inline_svg() {
    let qr = connection_qr("ws://192.168.1.5:4455/", "secreto").unwrap();
    assert!(qr.starts_with("data:image/svg+xml;utf8,<?xml"));
    assert!(!qr.contains('#'));
}

#[test]
fn hub_starts_only_when_enabled_with_a_password() {
    let hub = RemoteHub::default();
    let handler: rollive_remote::Handler = Arc::new(|_| Ok(()));
    let state: rollive_remote::StateSource = Arc::new(RemoteState::default);
    let on = RemoteSettings {
        enabled: true,
        port: 0,
    };
    hub.apply(on, "", Arc::clone(&handler), Arc::clone(&state))
        .unwrap();
    assert_eq!(hub.port(), None);
    hub.apply(on, "secreto", Arc::clone(&handler), Arc::clone(&state))
        .unwrap();
    let port = hub.port().unwrap();
    hub.apply(on, "secreto", Arc::clone(&handler), Arc::clone(&state))
        .unwrap();
    assert_eq!(hub.port(), Some(port));
    hub.publish(RemoteState::default());
    let off = RemoteSettings {
        enabled: false,
        port: 0,
    };
    hub.apply(off, "secreto", handler, state).unwrap();
    assert_eq!(hub.port(), None);
    hub.publish(RemoteState::default());
}
