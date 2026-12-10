use reqwest::Method;
use rollive_setup::Privacy;
use serde::Deserialize;
use serde_json::json;

use crate::account::Account;
use crate::data::Data;
use crate::error::BroadcastError;
use crate::session::{Session, send};

pub const API: &str = "https://www.googleapis.com/youtube/v3";
/// Categories are listed per region; the US list is the complete one.
const REGION: &str = "US";
/// `ultraLow` would cap resolution below 1440p and drop captions.
const LATENCY: &str = "low";

#[derive(Debug, Deserialize)]
struct Channel {
    id: String,
    snippet: Titled,
}

#[derive(Debug, Deserialize)]
struct Titled {
    title: String,
}

#[derive(Debug, Deserialize)]
struct LiveStream {
    id: String,
    snippet: StreamSnippet,
    cdn: Cdn,
}

#[derive(Debug, Deserialize)]
struct StreamSnippet {
    #[serde(rename = "isDefaultStream", default)]
    default: bool,
}

#[derive(Debug, Deserialize)]
struct Cdn {
    #[serde(rename = "ingestionInfo")]
    ingestion: Ingestion,
}

#[derive(Debug, Deserialize)]
struct Ingestion {
    #[serde(rename = "streamName")]
    stream_name: String,
}

#[derive(Debug, Deserialize)]
struct Category {
    id: String,
    snippet: CategorySnippet,
}

#[derive(Debug, Deserialize)]
struct CategorySnippet {
    title: String,
    #[serde(default)]
    assignable: bool,
}

#[derive(Debug, Deserialize)]
struct Created {
    id: String,
}

/// The reusable stream every broadcast binds to, so the key never changes.
fn stream(session: &Session) -> Result<LiveStream, BroadcastError> {
    let mut streams: Data<LiveStream> = session.get(
        "/liveStreams",
        &[("part", "id,snippet,cdn"), ("mine", "true")],
    )?;
    let index = streams
        .data
        .iter()
        .position(|s| s.snippet.default)
        .unwrap_or(0);
    if index >= streams.data.len() {
        return Err(BroadcastError::Missing("live stream"));
    }
    Ok(streams.data.swap_remove(index))
}

pub(crate) fn account(session: &Session) -> Result<Account, BroadcastError> {
    let channel = session
        .get::<Data<Channel>>("/channels", &[("part", "snippet"), ("mine", "true")])?
        .first("channel")?;
    Ok(Account {
        name: channel.snippet.title,
        channel: channel.id,
        key: stream(session)?.cdn.ingestion.stream_name,
    })
}

pub(crate) fn categories(
    session: &Session,
    query: &str,
) -> Result<Vec<(String, String)>, BroadcastError> {
    let all: Data<Category> = session.get(
        "/videoCategories",
        &[("part", "snippet"), ("regionCode", REGION)],
    )?;
    let query = query.to_lowercase();
    Ok(all
        .data
        .into_iter()
        .filter(|c| c.snippet.assignable && c.snippet.title.to_lowercase().contains(&query))
        .map(|c| (c.id, c.snippet.title))
        .collect())
}

pub(crate) fn start(
    session: &Session,
    title: &str,
    category: Option<&str>,
    privacy: Privacy,
) -> Result<String, BroadcastError> {
    let stream = stream(session)?;
    let created: Created = send(
        session
            .request(Method::POST, "/liveBroadcasts")
            .query(&[("part", "snippet,status,contentDetails")])
            .json(&json!({
                "snippet": {
                    "title": title,
                    "scheduledStartTime": now(),
                },
                "status": { "privacyStatus": privacy, "selfDeclaredMadeForKids": false },
                "contentDetails": {
                    "enableAutoStart": true,
                    "enableAutoStop": true,
                    "latencyPreference": LATENCY,
                },
            })),
    )?
    .json()?;
    send(
        session
            .request(Method::POST, "/liveBroadcasts/bind")
            .query(&[
                ("part", "id"),
                ("id", &created.id),
                ("streamId", &stream.id),
            ]),
    )?;
    if category.is_some() {
        update(session, &created.id, title, category)?;
    }
    Ok(created.id)
}

/// A broadcast is also a video; its title and category live in the video's snippet.
pub(crate) fn update(
    session: &Session,
    broadcast: &str,
    title: &str,
    category: Option<&str>,
) -> Result<(), BroadcastError> {
    let mut snippet = json!({ "title": title });
    if let Some(category) = category {
        snippet["categoryId"] = category.into();
    }
    send(
        session
            .request(Method::PUT, "/videos")
            .query(&[("part", "snippet")])
            .json(&json!({ "id": broadcast, "snippet": snippet })),
    )?;
    Ok(())
}

fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}
