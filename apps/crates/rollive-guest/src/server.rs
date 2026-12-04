use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use rollive_http::{HttpServer, tls_identity};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tower_http::services::ServeDir;
use uuid::Uuid;

use crate::chat_line::ChatLine;
use crate::guest_message::GuestMessage;
use crate::guest_state::GuestState;
use crate::hooks::Hooks;
use crate::media::host_address;
use crate::on_air::OnAir;
use crate::room::Room;
use crate::room_error::RoomError;
use crate::server_message::ServerMessage;
use crate::studio_info::StudioInfo;
use rollive_setup::RoomSettings;

const SIGNALING: &str = "/ws";
const STUDIO: &str = "/studio";
/// Every interface, so guests on the same network can join without the tunnel.
const ANY: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);
/// Plain HTTP stays on this machine: the tunnel and a local browser are secure contexts already.
const LOOPBACK: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
const LOCALHOST: &str = "localhost";
const MAX_CHAT_CHARS: usize = 500;

#[derive(Debug)]
struct Shared {
    room: Mutex<Room>,
    links: Mutex<HashMap<Uuid, UnboundedSender<ServerMessage>>>,
    hooks: Hooks,
    on_air: Mutex<OnAir>,
    studio: Mutex<StudioInfo>,
}

impl Shared {
    fn room(&self) -> std::sync::MutexGuard<'_, Room> {
        self.room.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn notify(&self, id: Uuid, message: ServerMessage) {
        let links = self.links.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(link) = links.get(&id) {
            let _ = link.send(message);
        }
    }

    /// Sends `message` to every admitted guest except `skip`.
    fn broadcast(&self, message: &ServerMessage, skip: Option<Uuid>) {
        let admitted: Vec<Uuid> = self.room().admitted().map(|g| g.id).collect();
        for id in admitted.into_iter().filter(|id| Some(*id) != skip) {
            self.notify(id, message.clone());
        }
    }

    fn on_air(&self) -> OnAir {
        *self.on_air.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// An admitted guest learns the broadcast state at once, not on the next change.
    fn admitted(&self, id: Uuid) {
        self.notify(id, ServerMessage::Admitted);
        self.notify(id, ServerMessage::OnAir(self.on_air()));
    }

    fn changed(&self) {
        let room = self.room().clone();
        (self.hooks.changed)(&room);
    }
}

/// Serves the guest page and its signaling socket on localhost; the tunnel exposes it.
#[derive(Debug)]
pub struct GuestServer {
    http: HttpServer,
    https: HttpServer,
    shared: Arc<Shared>,
}

impl GuestServer {
    /// Browsers only give the camera to secure pages, so the local network gets HTTPS with a
    /// self-signed certificate kept in `tls_dir`.
    pub fn start(
        page: &Path,
        tls_dir: &Path,
        settings: RoomSettings,
        hooks: Hooks,
    ) -> std::io::Result<Self> {
        let shared = Arc::new(Shared {
            room: Mutex::new(Room::new(settings)),
            links: Mutex::new(HashMap::new()),
            hooks,
            on_air: Mutex::default(),
            studio: Mutex::default(),
        });
        let app = Router::new()
            .route(SIGNALING, get(upgrade))
            .route(STUDIO, get(studio))
            .fallback_service(ServeDir::new(page))
            .with_state(Arc::clone(&shared));
        let hosts = [host_address().to_string(), LOCALHOST.to_string()];
        let https = HttpServer::start_tls(ANY, app.clone(), tls_identity(tls_dir, &hosts)?)?;
        let http = HttpServer::start(LOOPBACK, app)?;
        Ok(Self {
            http,
            https,
            shared,
        })
    }

    /// The plain HTTP port on this machine, for the tunnel.
    pub fn port(&self) -> u16 {
        self.http.port()
    }

    /// The HTTPS port every interface listens on, for the local network.
    pub fn secure_port(&self) -> u16 {
        self.https.port()
    }

    pub fn room(&self) -> Room {
        self.shared.room().clone()
    }

    pub fn set_settings(&self, settings: RoomSettings) {
        self.shared.room().settings = settings;
        self.shared.changed();
    }

    pub fn admit(&self, id: Uuid) -> Result<(), RoomError> {
        self.shared.room().admit(id)?;
        self.shared.admitted(id);
        self.shared.changed();
        Ok(())
    }

    /// Posts a studio message to every admitted guest.
    pub fn say(&self, text: &str) {
        if let Some(text) = chat_text(text) {
            self.shared
                .broadcast(&ServerMessage::Chat { author: None, text }, None);
        }
    }

    pub fn set_on_air(&self, on_air: OnAir) {
        let previous = std::mem::replace(
            &mut *self
                .shared
                .on_air
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
            on_air,
        );
        if previous != on_air {
            self.shared.broadcast(&ServerMessage::OnAir(on_air), None);
        }
    }

    pub fn set_studio(&self, studio: StudioInfo) {
        *self
            .shared
            .studio
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = studio;
    }

    pub fn remove(&self, id: Uuid) -> Result<(), RoomError> {
        self.shared.room().remove(id)?;
        self.shared.notify(id, ServerMessage::Removed);
        self.shared.changed();
        Ok(())
    }
}

async fn studio(State(shared): State<Arc<Shared>>) -> Json<StudioInfo> {
    Json(
        shared
            .studio
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone(),
    )
}

async fn upgrade(ws: WebSocketUpgrade, State(shared): State<Arc<Shared>>) -> Response {
    ws.on_upgrade(move |socket| session(socket, shared))
}

async fn session(socket: WebSocket, shared: Arc<Shared>) {
    let (mut sink, mut stream) = socket.split();
    let (link, mut outbox) = unbounded_channel::<ServerMessage>();
    let writer = tokio::spawn(async move {
        while let Some(message) = outbox.recv().await {
            let Ok(text) = serde_json::to_string(&message) else {
                continue;
            };
            if sink.send(Message::text(text)).await.is_err() {
                break;
            }
        }
    });
    let mut joined: Option<Uuid> = None;
    let mut token: Option<String> = None;
    while let Some(Ok(frame)) = stream.next().await {
        let Message::Text(text) = frame else { continue };
        let Ok(message) = serde_json::from_str::<GuestMessage>(&text) else {
            continue;
        };
        match message {
            GuestMessage::Join {
                name,
                agent,
                audio_only,
                token: kept,
            } if joined.is_none() => {
                let result = {
                    let mut room = shared.room();
                    kept.as_deref()
                        .and_then(|t| room.rejoin(t, &name, &agent, audio_only, Instant::now()))
                        .map_or_else(|| room.join(&name, &agent, audio_only), Ok)
                };
                token = kept;
                match result {
                    Ok(guest) => {
                        joined = Some(guest.id);
                        shared
                            .links
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .insert(guest.id, link.clone());
                        match guest.state {
                            GuestState::Waiting => {
                                let _ = link.send(ServerMessage::Waiting);
                            }
                            GuestState::Admitted => shared.admitted(guest.id),
                        }
                        shared.changed();
                    }
                    Err(reason) => {
                        let _ = link.send(ServerMessage::Refused { reason });
                    }
                }
            }
            GuestMessage::Offer { sdp } => {
                let Some(id) = joined.filter(|id| is_admitted(&shared, *id)) else {
                    continue;
                };
                let answer = Arc::clone(&shared.hooks.answer);
                let reply = tokio::task::spawn_blocking(move || answer(id, &sdp)).await;
                if let Ok(Ok(sdp)) = reply {
                    let _ = link.send(ServerMessage::Answer { sdp });
                }
            }
            GuestMessage::Chat { text } => {
                if let Some(id) = joined {
                    relay(&shared, id, &text);
                }
            }
            GuestMessage::Join { .. } => {}
        }
    }
    if let Some(id) = joined {
        shared
            .links
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&id);
        let left = shared.room().leave(id, token.as_deref(), Instant::now());
        if left.is_ok() {
            shared.changed();
        }
    }
    drop(link);
    let _ = writer.await;
}

fn chat_text(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.chars().take(MAX_CHAT_CHARS).collect())
}

/// Hands an admitted guest's message to the studio and the other guests.
fn relay(shared: &Shared, id: Uuid, text: &str) {
    let author = shared
        .room()
        .admitted()
        .find(|g| g.id == id)
        .map(|g| g.name.clone());
    let (Some(author), Some(text)) = (author, chat_text(text)) else {
        return;
    };
    let line = ChatLine {
        author: Some(author),
        text,
    };
    (shared.hooks.chat)(&line);
    let message = ServerMessage::Chat {
        author: line.author,
        text: line.text,
    };
    shared.broadcast(&message, Some(id));
}

fn is_admitted(shared: &Shared, id: Uuid) -> bool {
    shared.room().admitted().any(|g| g.id == id)
}
