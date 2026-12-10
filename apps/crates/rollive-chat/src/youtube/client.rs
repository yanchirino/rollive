use std::thread;
use std::time::Duration;

use reqwest::blocking::{RequestBuilder, Response};
use reqwest::{Method, StatusCode};
use rollive_broadcast::{BroadcastError, Data, Session, send};
use serde_json::{Value, json};

use super::page_stream::PageStream;
use super::payload::{Broadcast, Created, MessagePage};
use super::updates::to_update;
use crate::chat_update::ChatUpdate;
use crate::error::ChatError;

const MIN_POLL: Duration = Duration::from_secs(2);
const PARTS: &str = "snippet,authorDetails";
/// The reason YouTube gives when the broadcast's chat is over.
const ENDED: &str = "liveChatEnded";

/// The live chat of the account's active broadcast. It is streamed, and polled instead when
/// YouTube refuses the stream.
#[derive(Debug)]
pub struct YoutubeChat {
    session: Session,
    live_chat_id: String,
    page: Option<String>,
    stream: Option<PageStream>,
    polling: bool,
    wait: Duration,
}

impl YoutubeChat {
    pub fn connect(api: &str, token: &str) -> Result<Self, ChatError> {
        let session = Session::new(api, "", token);
        let broadcasts: Data<Broadcast> = session.get(
            "/liveBroadcasts",
            &[("part", "snippet"), ("broadcastStatus", "active")],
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
            stream: None,
            polling: false,
            wait: Duration::ZERO,
        })
    }

    /// The next batch of updates; empty when a stream closes, so the next call reopens it.
    pub fn read(&mut self) -> Result<Vec<ChatUpdate>, ChatError> {
        if self.polling {
            thread::sleep(self.wait);
            return self.poll();
        }
        if self.stream.is_none() {
            let request = self
                .session
                .request(Method::GET, "/liveChat/messages/stream")
                .query(&self.query());
            match checked(request) {
                Ok(response) => self.stream = Some(PageStream::new(response)),
                Err(ChatError::Http(error)) if error.status().is_some() => {
                    self.polling = true;
                    return self.poll();
                }
                Err(error) => return Err(error),
            }
        }
        let page = self
            .stream
            .as_mut()
            .map(PageStream::next_page)
            .transpose()?;
        if let Some(page) = page.flatten() {
            return Ok(self.take(page));
        }
        self.stream = None;
        Ok(Vec::new())
    }

    fn poll(&mut self) -> Result<Vec<ChatUpdate>, ChatError> {
        let request = self
            .session
            .request(Method::GET, "/liveChat/messages")
            .query(&self.query());
        let page: MessagePage = checked(request)?.json()?;
        self.wait = Duration::from_millis(page.polling_interval_millis).max(MIN_POLL);
        Ok(self.take(page))
    }

    fn query(&self) -> Vec<(&str, &str)> {
        let mut query = vec![("liveChatId", self.live_chat_id.as_str()), ("part", PARTS)];
        if let Some(page) = &self.page {
            query.push(("pageToken", page));
        }
        query
    }

    fn take(&mut self, page: MessagePage) -> Vec<ChatUpdate> {
        if page.next_page_token.is_some() {
            self.page = page.next_page_token;
        }
        page.items.into_iter().filter_map(to_update).collect()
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
        self.insert_ban(
            channel_id,
            json!({ "type": "temporary", "banDurationSeconds": seconds }),
        )?;
        Ok(())
    }

    /// Bans for good and returns the ban's id, which lifting it needs.
    pub fn ban(&self, channel_id: &str) -> Result<String, ChatError> {
        self.insert_ban(channel_id, json!({ "type": "permanent" }))
    }

    pub fn unban(&self, ban_id: &str) -> Result<(), ChatError> {
        send(
            self.session
                .request(Method::DELETE, "/liveChat/bans")
                .query(&[("id", ban_id)]),
        )?;
        Ok(())
    }

    fn insert_ban(&self, channel_id: &str, mut snippet: Value) -> Result<String, ChatError> {
        snippet["liveChatId"] = self.live_chat_id.clone().into();
        snippet["bannedUserDetails"] = json!({ "channelId": channel_id });
        let ban: Created = send(
            self.session
                .request(Method::POST, "/liveChat/bans")
                .query(&[("part", "snippet")])
                .json(&json!({ "snippet": snippet })),
        )?
        .json()?;
        Ok(ban.id)
    }
}

/// A closed chat answers 403 with its own reason, which ends reading instead of retrying.
fn checked(request: RequestBuilder) -> Result<Response, ChatError> {
    let response = request.send()?;
    match response.status() {
        StatusCode::UNAUTHORIZED => Err(BroadcastError::Unauthorized.into()),
        StatusCode::FORBIDDEN => {
            let body = response.text()?;
            if body.contains(ENDED) {
                Err(ChatError::Ended)
            } else {
                Err(ChatError::Rejected(body))
            }
        }
        _ => Ok(response.error_for_status()?),
    }
}
