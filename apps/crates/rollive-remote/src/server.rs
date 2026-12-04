use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use axum::routing::get;
use futures_util::{SinkExt, StreamExt};
use rollive_http::HttpServer;
use tokio::sync::broadcast;

use crate::client_message::ClientMessage;
use crate::hooks::{Handler, StateSource};
use crate::password::matches;
use crate::remote_state::RemoteState;
use crate::server_message::ServerMessage;

const PATH: &str = "/";
const UPDATES: usize = 16;

struct Shared {
    password: String,
    handler: Handler,
    state: StateSource,
    updates: broadcast::Sender<RemoteState>,
}

/// WebSocket control API on every interface, so phones and Stream Decks on the LAN can connect.
pub struct RemoteServer {
    http: HttpServer,
    updates: broadcast::Sender<RemoteState>,
}

impl std::fmt::Debug for RemoteServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteServer")
            .field("http", &self.http)
            .finish_non_exhaustive()
    }
}

impl RemoteServer {
    /// Listens on `port` (0 picks a free one); the server stops when dropped.
    pub fn start(
        port: u16,
        password: &str,
        handler: Handler,
        state: StateSource,
    ) -> std::io::Result<Self> {
        let (updates, _) = broadcast::channel(UPDATES);
        let shared = Arc::new(Shared {
            password: password.to_string(),
            handler,
            state,
            updates: updates.clone(),
        });
        let app = Router::new().route(PATH, get(upgrade)).with_state(shared);
        let http = HttpServer::start(SocketAddr::from(([0, 0, 0, 0], port)), app)?;
        Ok(Self { http, updates })
    }

    pub fn port(&self) -> u16 {
        self.http.port()
    }

    /// Sends the new state to every authenticated client.
    pub fn publish(&self, state: RemoteState) {
        let _ = self.updates.send(state);
    }
}

async fn upgrade(ws: WebSocketUpgrade, State(shared): State<Arc<Shared>>) -> Response {
    ws.on_upgrade(move |socket| session(socket, shared))
}

fn text(message: &ServerMessage) -> Message {
    Message::text(serde_json::to_string(message).unwrap_or_default())
}

fn parse(frame: Option<Result<Message, axum::Error>>) -> Option<ClientMessage> {
    match frame? {
        Ok(Message::Text(body)) => serde_json::from_str(&body).ok(),
        _ => None,
    }
}

async fn session(socket: WebSocket, shared: Arc<Shared>) {
    let (mut sink, mut stream) = socket.split();
    let Some(ClientMessage::Hello { password }) = parse(stream.next().await) else {
        return;
    };
    if !matches(&password, &shared.password) {
        let _ = sink.send(text(&ServerMessage::Denied)).await;
        return;
    }
    let welcome = ServerMessage::Welcome {
        state: (shared.state)(),
    };
    if sink.send(text(&welcome)).await.is_err() {
        return;
    }
    let mut updates = shared.updates.subscribe();
    loop {
        tokio::select! {
            frame = stream.next() => {
                let Some(frame) = frame else { break };
                let Some(ClientMessage::Request { id, action }) = parse(Some(frame)) else {
                    continue;
                };
                let handler = Arc::clone(&shared.handler);
                let result = tokio::task::spawn_blocking(move || handler(action)).await;
                let error = match result {
                    Ok(Ok(())) => None,
                    Ok(Err(error)) => Some(error),
                    Err(error) => Some(error.to_string()),
                };
                if sink.send(text(&ServerMessage::Response { id, error })).await.is_err() {
                    break;
                }
            }
            Ok(state) = updates.recv() => {
                if sink.send(text(&ServerMessage::State { state })).await.is_err() {
                    break;
                }
            }
        }
    }
}
