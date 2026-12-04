use std::time::Duration;

use reqwest::Method;
use rollive_broadcast::{Data, Session, send};
use serde_json::json;

use super::payload::{Broadcast, MessagePage};
use super::updates::to_update;
use crate::chat_update::ChatUpdate;
use crate::error::ChatError;

const MIN_POLL: Duration = Duration::from_secs(2);

/// The live chat of the account's active broadcast, read by polling as the API requires.
#[derive(Debug)]
pub struct YoutubeChat {
    session: Session,
    live_chat_id: String,
    page: Option<String>,
}

impl YoutubeChat {
    pub fn connect(api: &str, token: &str) -> Result<Self, ChatError> {
        let session = Session::new(api, "", token);
        let broadcasts: Data<Broadcast> = session.get(
            "/liveBroadcasts",
            &[
                ("part", "snippet"),
                ("broadcastStatus", "active"),
                ("mine", "true"),
            ],
        )?;
        let live_chat_id = broadcasts
            .data
            .into_iter()
            .find_map(|b| b.snippet.live_chat_id)
            .ok_or(ChatError::NoLiveChat)?;
        Ok(Self {
            session,
            live_chat_id,
            page: None,
        })
    }

    /// New updates and how long the API asks to wait before the next poll.
    pub fn poll(&mut self) -> Result<(Vec<ChatUpdate>, Duration), ChatError> {
        let mut query = vec![
            ("liveChatId", self.live_chat_id.clone()),
            ("part", "snippet,authorDetails".to_string()),
        ];
        if let Some(page) = &self.page {
            query.push(("pageToken", page.clone()));
        }
        let page: MessagePage = send(
            self.session
                .request(Method::GET, "/liveChat/messages")
                .query(&query),
        )?
        .json()?;
        self.page = page.next_page_token;
        let wait = Duration::from_millis(page.polling_interval_millis).max(MIN_POLL);
        Ok((page.items.into_iter().filter_map(to_update).collect(), wait))
    }

    pub fn send(&self, text: &str) -> Result<(), ChatError> {
        let body = json!({ "snippet": {
            "liveChatId": self.live_chat_id,
            "type": "textMessageEvent",
            "textMessageDetails": { "messageText": text },
        }});
        send(
            self.session
                .request(Method::POST, "/liveChat/messages")
                .query(&[("part", "snippet")])
                .json(&body),
        )?;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Result<(), ChatError> {
        send(
            self.session
                .request(Method::DELETE, "/liveChat/messages")
                .query(&[("id", id)]),
        )?;
        Ok(())
    }

    pub fn timeout(&self, channel_id: &str, seconds: u32) -> Result<(), ChatError> {
        let body = json!({ "snippet": {
            "liveChatId": self.live_chat_id,
            "type": "temporary",
            "banDurationSeconds": seconds,
            "bannedUserDetails": { "channelId": channel_id },
        }});
        send(
            self.session
                .request(Method::POST, "/liveChat/bans")
                .query(&[("part", "snippet")])
                .json(&body),
        )?;
        Ok(())
    }
}
