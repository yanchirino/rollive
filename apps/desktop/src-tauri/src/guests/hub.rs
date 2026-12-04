use crate::shared::lock;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rollive_guest::media::{GuestMedia, host_address};
use rollive_guest::{
    GuestOptions, GuestServer, GuestSettings, Hooks, OnAir, OnChange, OnChat, Room, RoomError,
    StudioInfo, Tunnel, TunnelMode,
};

use super::invite::Invite;
use uuid::Uuid;

/// The guest server (started on first use) and every guest's media.
#[derive(Debug, Clone, Default)]
pub struct GuestHub {
    server: Arc<Mutex<Option<GuestServer>>>,
    media: GuestMedia,
    settings: Arc<Mutex<GuestSettings>>,
    tunnel: Arc<Mutex<Option<Tunnel>>>,
    studio: Arc<Mutex<StudioInfo>>,
    on_air: Arc<Mutex<OnAir>>,
}

impl GuestHub {
    pub fn media(&self) -> &GuestMedia {
        &self.media
    }

    /// Starts serving `page` once; returns the plain port the tunnel reaches.
    pub fn open(
        &self,
        page: &Path,
        tls_dir: &Path,
        changed: OnChange,
        chat: OnChat,
    ) -> std::io::Result<u16> {
        let mut server = lock(&self.server);
        if server.is_none() {
            let media = self.media.clone();
            let answering = self.media.clone();
            let hooks = Hooks {
                answer: Arc::new(move |guest, offer| {
                    answering
                        .connect(guest, offer, host_address())
                        .map_err(|e| e.to_string())
                }),
                changed: Arc::new(move |room: &Room| {
                    for guest in media.guests() {
                        if !room.admitted().any(|g| g.id == guest) {
                            media.disconnect(guest);
                        }
                    }
                    changed(room);
                }),
                chat,
            };
            let started = GuestServer::start(page, tls_dir, self.settings().room, hooks)?;
            started.set_studio(lock(&self.studio).clone());
            started.set_on_air(*lock(&self.on_air));
            *server = Some(started);
        }
        Ok(server.as_ref().map_or(0, GuestServer::port))
    }

    /// Stops the server and tunnel and drops every guest's media.
    pub fn close(&self) {
        lock(&self.server).take();
        lock(&self.tunnel).take();
        for guest in self.media.guests() {
            self.media.disconnect(guest);
        }
    }

    /// The public tunnel link when `cloudflared` runs, otherwise the local-network one.
    pub fn invite(&self, port: u16, cloudflared: Option<&Path>, mode: &TunnelMode) -> Invite {
        let mut tunnel = lock(&self.tunnel);
        if tunnel.is_none()
            && let Some(binary) = cloudflared
        {
            *tunnel = Tunnel::start(binary, &format!("http://127.0.0.1:{port}"), mode).ok();
        }
        let secure = lock(&self.server)
            .as_ref()
            .map_or(0, GuestServer::secure_port);
        tunnel.as_ref().map_or_else(
            || Invite {
                url: format!("https://{}:{secure}", host_address()),
                tunneled: false,
            },
            |t| Invite {
                url: t.url().to_string(),
                tunneled: true,
            },
        )
    }

    fn settings(&self) -> GuestSettings {
        *lock(&self.settings)
    }

    /// The options of the slot the guest fills.
    pub fn options(&self, guest: Uuid) -> GuestOptions {
        let slot = self.room().guests.into_iter().find(|g| g.id == guest);
        self.settings()
            .slot(slot.and_then(|g| g.slot).unwrap_or_default())
    }

    /// Connected guests that asked for the program picture.
    pub fn feed_targets(&self) -> Vec<Uuid> {
        self.media
            .guests()
            .into_iter()
            .filter(|g| self.media.is_connected(*g) && self.options(*g).return_feed)
            .collect()
    }

    pub fn room(&self) -> Room {
        lock(&self.server)
            .as_ref()
            .map_or_else(Room::default, GuestServer::room)
    }

    pub fn set_settings(&self, settings: GuestSettings) {
        *lock(&self.settings) = settings;
        if let Some(server) = lock(&self.server).as_ref() {
            server.set_settings(settings.room);
        }
    }

    /// Kept while the server is closed, so the next guest page shows it at once.
    pub fn set_studio(&self, name: &str) {
        let studio = StudioInfo { name: name.into() };
        *lock(&self.studio) = studio.clone();
        if let Some(server) = lock(&self.server).as_ref() {
            server.set_studio(studio);
        }
    }

    pub fn set_on_air(&self, on_air: OnAir) {
        *lock(&self.on_air) = on_air;
        if let Some(server) = lock(&self.server).as_ref() {
            server.set_on_air(on_air);
        }
    }

    pub fn admit(&self, guest: Uuid) -> Result<(), RoomError> {
        lock(&self.server)
            .as_ref()
            .ok_or(RoomError::UnknownGuest)?
            .admit(guest)
    }

    /// Posts a studio message to every admitted guest.
    pub fn say(&self, text: &str) {
        if let Some(server) = lock(&self.server).as_ref() {
            server.say(text);
        }
    }

    pub fn remove(&self, guest: Uuid) -> Result<(), RoomError> {
        lock(&self.server)
            .as_ref()
            .ok_or(RoomError::UnknownGuest)?
            .remove(guest)
    }
}
