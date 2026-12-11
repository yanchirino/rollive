use std::net::TcpStream;

use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use super::badge_images::BadgeImages;
use super::irc_line::IrcLine;
use super::updates::to_update;
use crate::chat_update::ChatUpdate;
use crate::error::ChatError;

pub const TWITCH_IRC: &str = "wss://irc-ws.chat.twitch.tv:443";
/// Twitch lets anyone read chat under a `justinfan` nick without credentials.
const ANONYMOUS: &str = "justinfan5172";
const CAPABILITIES: &str = "CAP REQ :twitch.tv/tags twitch.tv/commands";
const PING: &str = "PING";

/// A Twitch chat connection; read-only without a token.
#[derive(Debug)]
pub struct TwitchChat {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    channel: String,
    badges: BadgeImages,
}

impl TwitchChat {
    /// `login` and `token` together authenticate as that user, enabling [`Self::send`].
    pub fn connect(
        url: &str,
        channel: &str,
        account: Option<(&str, &str)>,
    ) -> Result<Self, ChatError> {
        let (mut socket, _) = tungstenite::connect(url)?;
        let channel = channel.trim().trim_start_matches('#').to_ascii_lowercase();
        socket.send(Message::text(CAPABILITIES))?;
        if let Some((login, token)) = account {
            socket.send(Message::text(format!("PASS oauth:{token}")))?;
            socket.send(Message::text(format!("NICK {login}")))?;
        } else {
            socket.send(Message::text(format!("NICK {ANONYMOUS}")))?;
        }
        socket.send(Message::text(format!("JOIN #{channel}")))?;
        Ok(Self {
            socket,
            channel,
            badges: BadgeImages::default(),
        })
    }

    /// Blocks for the next frame and returns the chat updates it carried; answers pings.
    pub fn read(&mut self) -> Result<Vec<ChatUpdate>, ChatError> {
        let Message::Text(frame) = self.socket.read()? else {
            return Ok(Vec::new());
        };
        let mut updates = Vec::new();
        for line in frame.lines().filter_map(IrcLine::parse) {
            if line.command == PING {
                self.socket
                    .send(Message::text(format!("PONG :{}", line.trailing)))?;
            } else if let Some(update) = to_update(&line, &self.badges) {
                updates.push(update);
            }
        }
        Ok(updates)
    }

    #[must_use]
    pub fn with_badges(mut self, badges: BadgeImages) -> Self {
        self.badges = badges;
        self
    }

    pub fn send(&mut self, text: &str) -> Result<(), ChatError> {
        let line = format!(
            "PRIVMSG #{} :{}",
            self.channel,
            text.replace(['\r', '\n'], " ")
        );
        self.socket.send(Message::text(line))?;
        Ok(())
    }
}
