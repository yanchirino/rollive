use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rollive_desktop::guests::{GuestHub, guest_sources};
use rollive_guest::{GuestSettings, OnAir, Room, RoomError, RoomSettings};
use rollive_scene::{SceneCollection, SceneCommand, SourceKind};
use tungstenite::{Message, connect};
use uuid::Uuid;

#[test]
fn guest_sources_follow_whoever_fills_their_slot() {
    let mut scenes = SceneCollection::new("Escena");
    let scene = scenes.program;
    for slot in [1, 2] {
        let kind = SourceKind::RemoteGuest {
            slot,
            follows_guest: true,
        };
        let command = SceneCommand::AddSource {
            scene,
            name: "G".into(),
            kind,
        };
        scenes.apply(command).unwrap();
    }
    let mut room = Room::default();
    assert_eq!(guest_sources(&scenes, &room), []);
    let guest = room.join("Ana", "", false).unwrap();
    room.admit(guest.id).unwrap();
    let found = guest_sources(&scenes, &room);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, guest.id);
}

#[test]
fn hub_serves_the_room_and_lets_the_host_decide() {
    let hub = GuestHub::default();
    assert_eq!(hub.admit(Uuid::new_v4()), Err(RoomError::UnknownGuest));
    assert_eq!(hub.remove(Uuid::new_v4()), Err(RoomError::UnknownGuest));
    let mut settings = GuestSettings::default();
    settings.slots[0].mix_minus = false;
    hub.set_settings(settings);
    hub.set_studio("Ensayo");
    hub.set_on_air(OnAir::default());
    hub.say("nadie escucha");
    assert_eq!(hub.room().guests.len(), 0);
    let page = tempfile::tempdir().unwrap();
    let changes = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&changes);
    let url = hub
        .open(
            page.path(),
            &page.path().join("tls"),
            Arc::new(move |_| {
                counted.fetch_add(1, Ordering::SeqCst);
            }),
            Arc::new(|_| {}),
        )
        .unwrap();
    assert_eq!(
        hub.open(
            page.path(),
            &page.path().join("tls"),
            Arc::new(|_| {}),
            Arc::new(|_| {}),
        )
        .unwrap(),
        url
    );
    hub.say("sin invitados");
    let mut studio = std::net::TcpStream::connect(("127.0.0.1", url)).unwrap();
    std::io::Write::write_all(
        &mut studio,
        b"GET /studio HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    )
    .unwrap();
    let mut body = String::new();
    std::io::Read::read_to_string(&mut studio, &mut body).unwrap();
    assert!(body.ends_with(r#"{"name":"Ensayo"}"#));
    let ws = format!("ws://127.0.0.1:{url}/ws");
    let (mut socket, _) = connect(ws).unwrap();
    socket
        .send(Message::text(r#"{"type":"join","name":"Leo","agent":""}"#))
        .unwrap();
    socket.read().unwrap();
    let id = hub.room().guests[0].id;
    hub.set_studio("Podcast");
    hub.set_on_air(OnAir {
        live: true,
        recording: false,
    });
    hub.admit(id).unwrap();
    assert!(!hub.options(id).mix_minus);
    socket.read().unwrap();
    assert!(
        socket
            .read()
            .unwrap()
            .to_text()
            .unwrap()
            .contains(r#""live":true"#)
    );
    hub.say("hola");
    assert!(socket.read().unwrap().to_text().unwrap().contains("hola"));
    hub.set_settings(GuestSettings {
        room: RoomSettings {
            allow_audio_only: true,
            ..RoomSettings::default()
        },
        ..GuestSettings::default()
    });
    assert!(hub.room().settings.allow_audio_only);
    hub.remove(id).unwrap();
    assert_eq!(hub.room().guests.len(), 0);
    assert!(changes.load(Ordering::SeqCst) >= 3);
    assert_eq!(hub.media().guests().len(), 0);
    hub.close();
    assert_eq!(hub.room().guests.len(), 0);
    assert!(std::net::TcpStream::connect(("127.0.0.1", url)).is_err());
}

#[test]
fn mix_minus_removes_only_the_guests_own_voice() {
    use rollive_desktop::guests::mix_for;
    use rollive_scene::SourceId;
    use rollive_setup::{Monitoring, Setup, SetupKind, SourceAudio};

    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let (guest, other) = (Uuid::new_v4(), Uuid::new_v4());
    let (own, mic, cue) = (SourceId::new(), SourceId::new(), SourceId::new());
    let only_monitor = SourceAudio {
        monitoring: Monitoring::MonitorOnly,
        ..SourceAudio::default()
    };
    setup.audio.sources.insert(cue, only_monitor);
    let processed = [
        (own, vec![0.5; 4]),
        (mic, vec![0.25; 4]),
        (cue, vec![0.125; 4]),
    ];
    let bound = [(own, guest)];
    let minus = mix_for(guest, true, &processed, &bound, &setup);
    let full = mix_for(guest, false, &processed, &bound, &setup);
    let stranger = mix_for(other, true, &processed, &bound, &setup);
    assert!((minus[0] - 0.25).abs() < 1e-6);
    assert!((full[0] - 0.75).abs() < 1e-6);
    assert_eq!(stranger, full);
}

#[test]
fn guests_without_a_slot_get_the_default_options() {
    use rollive_guest::GuestOptions;

    let hub = GuestHub::default();
    let mut settings = GuestSettings::default();
    settings.slots[0].return_feed = false;
    hub.set_settings(settings);
    assert_eq!(hub.options(Uuid::new_v4()), GuestOptions::default());
    assert_eq!(hub.feed_targets().len(), 0);
}

#[test]
fn invites_fall_back_to_the_local_network_without_cloudflared() {
    use rollive_desktop::guests::find_cloudflared;
    use rollive_guest::TunnelMode;

    let hub = GuestHub::default();
    let empty = tempfile::tempdir().unwrap();
    let plain = hub
        .open(
            empty.path(),
            &empty.path().join("tls"),
            Arc::new(|_| {}),
            Arc::new(|_| {}),
        )
        .unwrap();
    let invite = hub.invite(plain, None, &TunnelMode::Quick);
    assert!(!invite.tunneled);
    assert!(invite.url.starts_with("https://"));
    assert!(!invite.url.ends_with(&format!(":{plain}")));
    hub.close();
    assert_eq!(find_cloudflared(&[empty.path()], None), None);
    let bundled = empty.path().join(if cfg!(windows) {
        "cloudflared.exe"
    } else {
        "cloudflared"
    });
    std::fs::write(&bundled, "").unwrap();
    assert_eq!(
        find_cloudflared(&[empty.path()], None),
        Some(bundled.clone())
    );
    let elsewhere = tempfile::tempdir().unwrap();
    assert_eq!(
        find_cloudflared(&[elsewhere.path(), empty.path()], None),
        Some(bundled.clone())
    );
    let path = std::env::join_paths([empty.path()]).unwrap();
    assert_eq!(
        find_cloudflared(&[elsewhere.path()], Some(&path)),
        Some(bundled)
    );
}

#[cfg(unix)]
#[test]
fn invites_use_the_tunnel_when_cloudflared_runs() {
    use std::os::unix::fs::PermissionsExt;

    use rollive_guest::TunnelMode;

    let dir = tempfile::tempdir().unwrap();
    let fake = dir.path().join("cloudflared");
    std::fs::write(
        &fake,
        "#!/bin/sh\necho 'https://x-y.trycloudflare.com' >&2\nsleep 30\n",
    )
    .unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let hub = GuestHub::default();
    let invite = hub.invite(9, Some(&fake), &TunnelMode::Quick);
    assert_eq!(invite.url, "https://x-y.trycloudflare.com");
    assert!(invite.tunneled);
    assert_eq!(hub.invite(9, None, &TunnelMode::Quick), invite);
}

#[test]
fn guest_following_sources_are_named_after_the_admitted_guest() {
    use rollive_desktop::guests::named_after_guests;
    use rollive_guest::{Guest, GuestState};

    let mut scenes = SceneCollection::new("Escena");
    let scene = scenes.program;
    let kind = SourceKind::RemoteGuest {
        slot: 1,
        follows_guest: true,
    };
    let id = scenes.add_source(scene, "Invitado remoto 1", kind).unwrap();
    let mut room = Room::default();
    room.guests = vec![Guest {
        id: Uuid::new_v4(),
        name: "yan".into(),
        agent: String::new(),
        audio_only: false,
        state: GuestState::Waiting,
        slot: None,
    }];
    assert!(named_after_guests(&scenes, &room).is_none());
    room.guests[0].state = GuestState::Admitted;
    room.guests[0].slot = Some(1);
    let named = named_after_guests(&scenes, &room).unwrap();
    assert_eq!(named.source(id).unwrap().name, "yan");
    assert!(named_after_guests(&named, &room).is_none());
}
