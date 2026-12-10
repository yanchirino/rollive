use reqwest::Method;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::account::Account;
use crate::data::Data;
use crate::error::BroadcastError;
use crate::live_status::LiveStatus;
use crate::session::{Session, send};

pub const API: &str = "https://api.kick.com/public/v1";

#[derive(Debug, Deserialize)]
struct User {
    name: String,
}

#[derive(Debug, Deserialize)]
struct Channel {
    slug: String,
    stream: Stream,
}

#[derive(Debug, Deserialize)]
struct Stream {
    key: String,
    #[serde(default)]
    is_live: bool,
    viewer_count: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct Category {
    id: u64,
    name: String,
}

pub(crate) fn account(session: &Session) -> Result<Account, BroadcastError> {
    let user = session.get::<Data<User>>("/users", &[])?.first("user")?;
    let channel: Channel = session
        .get::<Data<Channel>>("/channels", &[])?
        .first("channel")?;
    Ok(Account {
        name: user.name,
        channel: channel.slug,
        key: channel.stream.key,
    })
}

pub(crate) fn live(session: &Session) -> Result<LiveStatus, BroadcastError> {
    let stream = session
        .get::<Data<Channel>>("/channels", &[])?
        .first("channel")?
        .stream;
    Ok(LiveStatus::on_air(stream.is_live, stream.viewer_count))
}

pub(crate) fn categories(
    session: &Session,
    query: &str,
) -> Result<Vec<(String, String)>, BroadcastError> {
    let found: Data<Category> = session.get("/categories", &[("q", query)])?;
    Ok(found
        .data
        .into_iter()
        .map(|c| (c.id.to_string(), c.name))
        .collect())
}

pub(crate) fn update(
    session: &Session,
    title: &str,
    category: Option<&str>,
) -> Result<(), BroadcastError> {
    let mut body = Map::new();
    if !title.is_empty() {
        body.insert("stream_title".into(), title.into());
    }
    if let Some(id) = category.and_then(|c| c.parse::<u64>().ok()) {
        body.insert("category_id".into(), id.into());
    }
    if body.is_empty() {
        return Ok(());
    }
    send(
        session
            .request(Method::PATCH, "/channels")
            .json(&Value::Object(body)),
    )?;
    Ok(())
}
