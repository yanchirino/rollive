use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use rollive_remote::{
    ClientMessage, RemoteAction, RemoteServer, RemoteState, ServerMessage, matches,
};
use rollive_scene::SceneId;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket, connect};

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

fn server(log: Arc<Mutex<Vec<RemoteAction>>>) -> RemoteServer {
    let handler = Arc::new(move |action: RemoteAction| {
        if action == RemoteAction::Transition {
            return Err("nothing cued".to_string());
        }
        log.lock().unwrap().push(action);
        Ok(())
    });
    let state = Arc::new(|| RemoteState {
        recording: true,
        ..RemoteState::default()
    });
    RemoteServer::start(0, "secreto", handler, state).unwrap()
}

fn open(server: &RemoteServer) -> Socket {
    connect(format!("ws://127.0.0.1:{}/", server.port()))
        .unwrap()
        .0
}

fn send(socket: &mut Socket, message: &ClientMessage) {
    socket
        .send(Message::text(serde_json::to_string(message).unwrap()))
        .unwrap();
}

fn next(socket: &mut Socket) -> ServerMessage {
    loop {
        if let Message::Text(text) = socket.read().unwrap() {
            return serde_json::from_str(&text).unwrap();
        }
    }
}

#[test]
fn wrong_password_is_denied_and_garbage_closes() {
    let server = server(Arc::default());
    let mut socket = open(&server);
    send(
        &mut socket,
        &ClientMessage::Hello {
            password: "nope".into(),
        },
    );
    assert_eq!(next(&mut socket), ServerMessage::Denied);
    let mut rude = open(&server);
    rude.send(Message::text("{}")).unwrap();
    assert!(rude.read().is_err() || matches!(rude.read(), Err(_) | Ok(Message::Close(_))));
    assert!(matches("abc", "abc"));
    assert!(!matches("abcd", "abc"));
    assert!(!matches("ab", "abc"));
}

#[test]
fn authenticated_clients_run_actions_and_receive_state() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let server = server(Arc::clone(&log));
    let mut socket = open(&server);
    send(
        &mut socket,
        &ClientMessage::Hello {
            password: "secreto".into(),
        },
    );
    let ServerMessage::Welcome { state } = next(&mut socket) else {
        panic!("expected welcome");
    };
    assert!(state.recording);
    let scene = SceneId::new();
    socket.send(Message::text("not json")).unwrap();
    send(
        &mut socket,
        &ClientMessage::Request {
            id: 7,
            action: RemoteAction::SetProgram { scene },
        },
    );
    assert_eq!(
        next(&mut socket),
        ServerMessage::Response { id: 7, error: None }
    );
    send(
        &mut socket,
        &ClientMessage::Request {
            id: 8,
            action: RemoteAction::Transition,
        },
    );
    assert_eq!(
        next(&mut socket),
        ServerMessage::Response {
            id: 8,
            error: Some("nothing cued".into())
        }
    );
    server.publish(RemoteState {
        streaming: true,
        ..RemoteState::default()
    });
    let ServerMessage::State { state } = next(&mut socket) else {
        panic!("expected state");
    };
    assert!(state.streaming);
    assert_eq!(*log.lock().unwrap(), [RemoteAction::SetProgram { scene }]);
    assert!(format!("{server:?}").contains("RemoteServer"));
}

#[test]
fn starts_and_stops_from_inside_an_async_task() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let port = runtime.block_on(async {
        tokio::spawn(async { server(Arc::default()).port() })
            .await
            .unwrap()
    });
    assert!(port > 0);
}
