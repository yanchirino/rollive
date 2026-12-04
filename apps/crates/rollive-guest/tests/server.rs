use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rollive_guest::{
    ChatLine, GuestServer, Hooks, OnAir, Room, RoomSettings, ServerMessage, StudioInfo,
};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket, connect};

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

type Chats = Arc<Mutex<Vec<ChatLine>>>;
type LastRoom = Arc<Mutex<Option<Room>>>;

fn server() -> (
    tempfile::TempDir,
    GuestServer,
    LastRoom,
    Arc<AtomicUsize>,
    Chats,
) {
    let page = tempfile::tempdir().unwrap();
    std::fs::write(page.path().join("index.html"), "<p>guest</p>").unwrap();
    let last = Arc::new(Mutex::new(None));
    let offers = Arc::new(AtomicUsize::new(0));
    let (seen, counted) = (Arc::clone(&last), Arc::clone(&offers));
    let chats: Chats = Arc::default();
    let heard = Arc::clone(&chats);
    let hooks = Hooks {
        answer: Arc::new(move |_, sdp: &str| {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(format!("answer to {sdp}"))
        }),
        changed: Arc::new(move |room: &Room| *seen.lock().unwrap() = Some(room.clone())),
        chat: Arc::new(move |line: &ChatLine| heard.lock().unwrap().push(line.clone())),
    };
    let server = GuestServer::start(
        page.path(),
        &page.path().join("tls"),
        RoomSettings::default(),
        hooks,
    )
    .unwrap();
    (page, server, last, offers, chats)
}

fn join(server: &GuestServer, body: &str) -> Socket {
    let (mut socket, _) = connect(format!("ws://127.0.0.1:{}/ws", server.port())).unwrap();
    socket.send(Message::text("not json")).unwrap();
    socket.send(Message::text(body)).unwrap();
    socket
}

fn next(socket: &mut Socket) -> ServerMessage {
    loop {
        if let Message::Text(text) = socket.read().unwrap() {
            return serde_json::from_str(&text).unwrap();
        }
    }
}

fn wait_until(check: impl Fn() -> bool) {
    let start = Instant::now();
    while !check() && start.elapsed() < Duration::from_secs(5) {
        thread::sleep(Duration::from_millis(10));
    }
    assert!(check());
}

#[test]
fn serves_the_guest_page() {
    let (_page, server, _, _, _) = server();
    let mut stream = TcpStream::connect(("127.0.0.1", server.port())).unwrap();
    write!(
        stream,
        "GET /index.html HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    assert!(response.contains("<p>guest</p>"));
}

#[test]
fn guests_wait_get_admitted_negotiate_and_leave() {
    let (_page, server, last, offers, _) = server();
    let mut guest = join(
        &server,
        r#"{"type":"join","name":"Marta","agent":"Chrome"}"#,
    );
    assert_eq!(next(&mut guest), ServerMessage::Waiting);
    let id = server.room().guests[0].id;
    assert!(last.lock().unwrap().is_some());
    server.admit(id).unwrap();
    assert_eq!(next(&mut guest), ServerMessage::Admitted);
    assert_eq!(next(&mut guest), ServerMessage::OnAir(OnAir::default()));
    guest
        .send(Message::text(
            r#"{"type":"join","name":"again","agent":""}"#,
        ))
        .unwrap();
    guest
        .send(Message::text(r#"{"type":"offer","sdp":"v=0"}"#))
        .unwrap();
    assert_eq!(
        next(&mut guest),
        ServerMessage::Answer {
            sdp: "answer to v=0".into()
        }
    );
    assert_eq!(offers.load(Ordering::SeqCst), 1);
    assert_eq!(server.room().guests.len(), 1);
    guest.close(None).unwrap();
    wait_until(|| server.room().guests.is_empty());
}

#[test]
fn host_can_remove_and_settings_can_refuse() {
    let (_page, server, last, _, _) = server();
    let mut guest = join(&server, r#"{"type":"join","name":"Leo","agent":""}"#);
    assert_eq!(next(&mut guest), ServerMessage::Waiting);
    server.remove(server.room().guests[0].id).unwrap();
    assert_eq!(next(&mut guest), ServerMessage::Removed);
    assert!(server.remove(uuid::Uuid::new_v4()).is_err());
    let mut nameless = join(&server, r#"{"type":"join","name":"","agent":""}"#);
    assert!(matches!(next(&mut nameless), ServerMessage::Refused { .. }));
    server.set_settings(RoomSettings {
        waiting_room: false,
        ..RoomSettings::default()
    });
    assert!(!last.lock().unwrap().as_ref().unwrap().settings.waiting_room);
    let mut direct = join(&server, r#"{"type":"join","name":"Ana","agent":""}"#);
    assert_eq!(next(&mut direct), ServerMessage::Admitted);
    assert_eq!(next(&mut direct), ServerMessage::OnAir(OnAir::default()));
}

#[test]
fn admitted_guests_chat_with_the_studio_and_each_other() {
    let (_page, server, _, _, chats) = server();
    let mut ana = join(&server, r#"{"type":"join","name":"Ana","agent":""}"#);
    assert_eq!(next(&mut ana), ServerMessage::Waiting);
    server.admit(server.room().guests[0].id).unwrap();
    assert_eq!(next(&mut ana), ServerMessage::Admitted);
    assert_eq!(next(&mut ana), ServerMessage::OnAir(OnAir::default()));
    let mut leo = join(&server, r#"{"type":"join","name":"Leo","agent":""}"#);
    assert_eq!(next(&mut leo), ServerMessage::Waiting);
    server.admit(server.room().guests[1].id).unwrap();
    assert_eq!(next(&mut leo), ServerMessage::Admitted);
    assert_eq!(next(&mut leo), ServerMessage::OnAir(OnAir::default()));
    ana.send(Message::text(r#"{"type":"chat","text":"  hola  "}"#))
        .unwrap();
    ana.send(Message::text(r#"{"type":"chat","text":"   "}"#))
        .unwrap();
    assert_eq!(
        next(&mut leo),
        ServerMessage::Chat {
            author: Some("Ana".into()),
            text: "hola".into()
        }
    );
    server.say("bienvenidos");
    server.say(" ");
    let studio = ServerMessage::Chat {
        author: None,
        text: "bienvenidos".into(),
    };
    assert_eq!(next(&mut ana), studio);
    assert_eq!(next(&mut leo), studio);
    assert_eq!(
        *chats.lock().unwrap(),
        [ChatLine {
            author: Some("Ana".into()),
            text: "hola".into()
        }]
    );
}

#[test]
fn starts_and_stops_from_inside_an_async_task() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let port = runtime.block_on(async {
        tokio::spawn(async {
            let (_page, server, ..) = server();
            server.port()
        })
        .await
        .unwrap()
    });
    assert!(port > 0);
}

fn get(server: &GuestServer, path: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", server.port())).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn serves_the_studio_name() {
    let (_page, server, ..) = server();
    server.set_studio(StudioInfo {
        name: "Podcast".into(),
    });
    assert!(get(&server, "/studio").ends_with(r#"{"name":"Podcast"}"#));
}

#[test]
fn only_admitted_guests_hear_the_broadcast_state() {
    let (_page, server, ..) = server();
    let recording = OnAir {
        live: false,
        recording: true,
    };
    let mut waiting = join(&server, r#"{"type":"join","name":"Leo","agent":""}"#);
    assert_eq!(next(&mut waiting), ServerMessage::Waiting);
    server.set_on_air(recording);
    server.set_on_air(recording);
    server.admit(server.room().guests[0].id).unwrap();
    assert_eq!(next(&mut waiting), ServerMessage::Admitted);
    assert_eq!(next(&mut waiting), ServerMessage::OnAir(recording));
    let live = OnAir {
        live: true,
        recording: true,
    };
    server.set_on_air(live);
    assert_eq!(next(&mut waiting), ServerMessage::OnAir(live));
}
