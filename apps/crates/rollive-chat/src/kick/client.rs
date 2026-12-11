use std::net::TcpStream;

use reqwest::Method;
use reqwest::blocking::Client;
use rollive_broadcast::{Data, Session, send};
use serde_json::json;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use super::payload::{Channel, Frame, PublicChannel};
use super::updates::to_update;
use crate::chat_update::ChatUpdate;
use crate::error::ChatError;

/// Kick's public Pusher app; chat has no official streaming API, only this socket.
pub const KICK_PUSHER: &str =
    "wss://ws-us2.pusher.com/app/34bf7a0ff419a2a775b9?protocol=7&client=js&version=8.4.0";
pub const KICK_SITE: &str = "https://kick.com/api/v2";
const PING: &str = "pusher:ping";
const REJECTED: &str = "pusher:error";

/// Reads a Kick chatroom.
#[derive(Debug)]
pub struct KickChat {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
}

impl KickChat {
    pub fn connect(pusher: &str, site: &str, slug: &str) -> Result<Self, ChatError> {
        let channel: Channel = Client::new()
            .get(format!("{site}/channels/{slug}"))
            .send()?
            .error_for_status()?
            .json()?;
        let (mut socket, _) = tungstenite::connect(pusher)?;
        // Gifts and other channel-wide events arrive on the channel's own topics, not the chatroom.
        let topics = [
            format!("chatrooms.{}.v2", channel.chatroom.id),
            format!("chatroom_{}", channel.chatroom.id),
            format!("channel_{}", channel.id),
        ];
        for topic in topics {
            let subscribe = json!({
                "event": "pusher:subscribe",
                "data": { "auth": "", "channel": topic },
            });
            socket.send(Message::text(subscribe.to_string()))?;
        }
        Ok(Self { socket })
    }

    pub fn read(&mut self) -> Result<Vec<ChatUpdate>, ChatError> {
        let Message::Text(text) = self.socket.read()? else {
            return Ok(Vec::new());
        };
        let frame: Frame = serde_json::from_str(&text)?;
        if frame.event == REJECTED {
            return Err(ChatError::Rejected(frame.data.to_string()));
        }
        if frame.event == PING {
            let pong = json!({ "event": "pusher:pong", "data": {} });
            self.socket.send(Message::text(pong.to_string()))?;
        }
        let update = to_update(&frame);
        if update.is_none() && !frame.event.starts_with("pusher") {
            tracing::info!(event = %frame.event, data = %frame.data, "unhandled Kick event");
        }
        Ok(update.into_iter().collect())
    }
}

/// Posting and moderation through Kick's official API.
#[derive(Debug)]
pub struct KickApi {
    session: Session,
    broadcaster: u64,
}

impl KickApi {
    pub fn connect(api: &str, token: &str, slug: &str) -> Result<Self, ChatError> {
        let session = Session::new(api, "", token);
        let channel = session
            .get::<Data<PublicChannel>>("/channels", &[("slug", slug)])?
            .first("channel")
            .map_err(|_| ChatError::NoLiveChat)?;
        Ok(Self {
            session,
            broadcaster: channel.broadcaster_user_id,
        })
    }

    pub fn send(&self, text: &str) -> Result<(), ChatError> {
        let body =
            json!({ "broadcaster_user_id": self.broadcaster, "content": text, "type": "user" });
        send(self.session.request(Method::POST, "/chat").json(&body))?;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Result<(), ChatError> {
        send(self.session.request(Method::DELETE, &format!("/chat/{id}")))?;
        Ok(())
    }

    /// Kick bans are expressed in minutes.
    pub fn timeout(&self, user_id: &str, minutes: u32) -> Result<(), ChatError> {
        let user_id: u64 = user_id.parse().map_err(|_| ChatError::Denied)?;
        let body = json!({
            "broadcaster_user_id": self.broadcaster,
            "user_id": user_id,
            "duration": minutes,
        });
        send(
            self.session
                .request(Method::POST, "/moderation/bans")
                .json(&body),
        )?;
        Ok(())
    }
}
