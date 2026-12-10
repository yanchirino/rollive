use std::path::Path;

use reqwest::Method;
use rollive_setup::{Privacy, RegionRule, YoutubeOptions};
use serde::Deserialize;
use serde_json::json;

use crate::account::Account;
use crate::data::Data;
use crate::error::BroadcastError;
use crate::health_issue::HealthIssue;
use crate::live_stage::LiveStage;
use crate::live_status::LiveStatus;
use crate::session::{Session, send};
use crate::stream_health::StreamHealth;

pub const API: &str = "https://www.googleapis.com/youtube/v3";
/// Categories are listed per region; the US list is the complete one.
const REGION: &str = "US";
const LIVE: &str = "live";
const TESTING: &str = "testing";
const COMPLETE: &str = "complete";
const EMBED_REFUSED: &str = "invalidEmbedSetting";
/// Stages from which a broadcast has been on air, including the moves into testing and live.
const ON_AIR: [&str; 4] = ["testStarting", TESTING, "liveStarting", LIVE];
const MS_PER_SECOND: u32 = 1000;
const CATEGORY: &str = "categoryId";
/// Snippet fields an update must resend: YouTube clears the description when it is left out and
/// refuses a snippet without its start time.
const KEPT: [&str; 2] = ["description", "scheduledStartTime"];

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

#[derive(Debug, Deserialize)]
struct Upcoming {
    id: String,
    #[serde(rename = "contentDetails")]
    details: Bound,
    status: LifecycleStatus,
}

#[derive(Debug, Deserialize)]
struct Bound {
    #[serde(rename = "boundStreamId", default)]
    stream: String,
}

#[derive(Debug, Deserialize)]
struct Lifecycle {
    status: LifecycleStatus,
}

#[derive(Debug, Deserialize)]
struct LifecycleStatus {
    #[serde(rename = "lifeCycleStatus")]
    stage: String,
}

#[derive(Debug, Deserialize)]
struct Watched {
    status: LifecycleStatus,
    #[serde(default)]
    statistics: Statistics,
    #[serde(rename = "contentDetails")]
    details: Bound,
}

/// YouTube sends counts as decimal strings.
#[derive(Debug, Default, Deserialize)]
struct Statistics {
    #[serde(rename = "concurrentViewers")]
    viewers: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Monitored {
    status: MonitoredStatus,
}

#[derive(Debug, Deserialize)]
struct MonitoredStatus {
    #[serde(rename = "healthStatus")]
    health: Health,
}

#[derive(Debug, Deserialize)]
struct Health {
    status: StreamHealth,
    #[serde(rename = "configurationIssues", default)]
    issues: Vec<HealthIssue>,
}

#[derive(Debug, Deserialize)]
struct Broadcast {
    snippet: serde_json::Value,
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
    options: &YoutubeOptions,
) -> Result<String, BroadcastError> {
    let stream = stream(session)?;
    if let Some(id) = pending(session, &stream.id)? {
        embed_optional(content_details(options, privacy), |details| {
            send(
                session
                    .request(Method::PUT, "/liveBroadcasts")
                    .query(&[("part", "status,contentDetails")])
                    .json(&json!({
                        "id": id,
                        "status": status(privacy),
                        "contentDetails": details,
                    })),
            )
        })?;
        write_snippet(session, &id, title, category, Some(now()))?;
        return Ok(id);
    }
    let created: Created = embed_optional(content_details(options, privacy), |details| {
        send(
            session
                .request(Method::POST, "/liveBroadcasts")
                .query(&[("part", "snippet,status,contentDetails")])
                .json(&json!({
                    "snippet": snippet(title, category, json!({ "scheduledStartTime": now() })),
                    "status": status(privacy),
                    "contentDetails": details,
                })),
        )
    })?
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
    Ok(created.id)
}

/// Auto-start only fires when the stream turns active, so a broadcast bound to a stream that is
/// already sending waits forever. Going live is refused until YouTube sees the stream, and a
/// broadcast with a monitor stream has to pass through testing first, so a refusal moves it
/// there for the caller's next attempt.
pub(crate) fn go_live(session: &Session, broadcast: &str) -> Result<(), BroadcastError> {
    let current: Data<Lifecycle> =
        session.get("/liveBroadcasts", &[("part", "status"), ("id", broadcast)])?;
    if current.first("broadcast")?.status.stage == LIVE {
        return Ok(());
    }
    let live = transition(session, broadcast, LIVE);
    if live.is_err() {
        let _ = transition(session, broadcast, TESTING);
    }
    live
}

pub(crate) fn live(session: &Session, broadcast: &str) -> Result<LiveStatus, BroadcastError> {
    let watched = session
        .get::<Data<Watched>>(
            "/liveBroadcasts",
            &[
                ("part", "status,statistics,contentDetails"),
                ("id", broadcast),
            ],
        )?
        .first("broadcast")?;
    let monitored = session
        .get::<Data<Monitored>>(
            "/liveStreams",
            &[("part", "status"), ("id", &watched.details.stream)],
        )?
        .first("live stream")?;
    Ok(LiveStatus {
        stage: LiveStage::of_youtube(&watched.status.stage),
        viewers: watched.statistics.viewers.and_then(|v| v.parse().ok()),
        health: Some(monitored.status.health.status),
        issues: monitored.status.health.issues,
    })
}

/// YouTube answers 403 when the channel may not use custom thumbnails, which needs a verified
/// channel.
pub(crate) fn thumbnail(
    session: &Session,
    broadcast: &str,
    path: &Path,
) -> Result<(), BroadcastError> {
    let (data, content_type) = crate::thumbnail::upload(path).map_err(BroadcastError::Thumbnail)?;
    send(
        session
            .upload(Method::POST, "/thumbnails/set")
            .query(&[("videoId", broadcast)])
            .header(reqwest::header::CONTENT_TYPE, content_type)
            .body(data),
    )?;
    Ok(())
}

/// Like going live, testing is refused until YouTube sees the stream, so callers retry.
pub(crate) fn preview(session: &Session, broadcast: &str) -> Result<(), BroadcastError> {
    let current: Data<Lifecycle> =
        session.get("/liveBroadcasts", &[("part", "status"), ("id", broadcast)])?;
    if [TESTING, LIVE].contains(&current.first("broadcast")?.status.stage.as_str()) {
        return Ok(());
    }
    transition(session, broadcast, TESTING)
}

/// A broadcast that never started stays upcoming so the next session takes it over; one that
/// did is closed, otherwise it keeps waiting on the stream and the next session's data revives it.
pub(crate) fn end(session: &Session, broadcast: &str) -> Result<(), BroadcastError> {
    let current: Data<Lifecycle> =
        session.get("/liveBroadcasts", &[("part", "status"), ("id", broadcast)])?;
    if ON_AIR.contains(&current.first("broadcast")?.status.stage.as_str()) {
        transition(session, broadcast, COMPLETE)?;
    }
    Ok(())
}

fn transition(session: &Session, broadcast: &str, status: &str) -> Result<(), BroadcastError> {
    send(
        session
            .request(Method::POST, "/liveBroadcasts/transition")
            .query(&[
                ("part", "status"),
                ("broadcastStatus", status),
                ("id", broadcast),
            ]),
    )?;
    Ok(())
}

/// Two broadcasts waiting on the same stream keep each other from auto-starting, so one that
/// YouTube Studio or an earlier session left there is taken over instead of adding another.
/// One left in testing was on air and can no longer change its settings, so it is closed.
fn pending(session: &Session, stream: &str) -> Result<Option<String>, BroadcastError> {
    let upcoming: Data<Upcoming> = session.get(
        "/liveBroadcasts",
        &[
            ("part", "id,contentDetails,status"),
            ("broadcastStatus", "upcoming"),
            ("broadcastType", "all"),
        ],
    )?;
    let mut waiting = None;
    for broadcast in upcoming
        .data
        .into_iter()
        .filter(|b| b.details.stream == stream)
    {
        if ON_AIR.contains(&broadcast.status.stage.as_str()) {
            let _ = transition(session, &broadcast.id, COMPLETE);
        } else if waiting.is_none() {
            waiting = Some(broadcast.id);
        }
    }
    Ok(waiting)
}

/// Region limits are only sent when set: they need geo-restriction eligibility, and YouTube
/// refuses the whole request without it.
/// YouTube refuses any embed setting on a private broadcast, so private ones leave it out.
fn content_details(options: &YoutubeOptions, privacy: Privacy) -> serde_json::Value {
    let mut details = json!({
        "enableAutoStart": !options.preview,
        "enableAutoStop": true,
        "latencyPreference": options.latency,
        "enableDvr": options.dvr,
        "enableEmbed": options.embed,
        "recordFromStart": options.record_from_start,
        "projection": options.projection,
        "monitorStream": { "enableMonitorStream": options.preview },
    });
    if privacy == Privacy::Private {
        details
            .as_object_mut()
            .map(|fields| fields.remove("enableEmbed"));
    }
    if options.preview {
        details["monitorStream"]["broadcastStreamDelayMs"] =
            (options.delay_seconds * MS_PER_SECOND).into();
    }
    if !options.regions.is_empty() {
        details["availabilityConfig"] = match options.region_rule {
            RegionRule::Blocked => {
                json!({ "globalConfig": { "excludedRegionCodes": options.regions } })
            }
            RegionRule::Allowed => {
                let intervals: Vec<_> = options
                    .regions
                    .iter()
                    .map(|code| json!({ "regionCode": code }))
                    .collect();
                json!({ "regionsConfig": { "regionIntervals": intervals } })
            }
        };
    }
    details
}

/// Channels YouTube does not let embed live streams get the whole request refused over the embed
/// setting, so it is sent once more without it.
fn embed_optional<T>(
    mut details: serde_json::Value,
    request: impl Fn(&serde_json::Value) -> Result<T, BroadcastError>,
) -> Result<T, BroadcastError> {
    match request(&details) {
        Err(BroadcastError::Refused { reason, .. }) if reason.contains(EMBED_REFUSED) => {
            details
                .as_object_mut()
                .map(|fields| fields.remove("enableEmbed"));
            request(&details)
        }
        result => result,
    }
}

fn status(privacy: Privacy) -> serde_json::Value {
    json!({ "privacyStatus": privacy, "selfDeclaredMadeForKids": false })
}

pub(crate) fn update(
    session: &Session,
    broadcast: &str,
    title: &str,
    category: Option<&str>,
) -> Result<(), BroadcastError> {
    write_snippet(session, broadcast, title, category, None)
}

/// Updating replaces the whole snippet, so the current one is the base for what is not changed.
/// A broadcast taken over keeps the start time it was created with unless one is given.
fn write_snippet(
    session: &Session,
    broadcast: &str,
    title: &str,
    category: Option<&str>,
    start: Option<String>,
) -> Result<(), BroadcastError> {
    let current = session
        .get::<Data<Broadcast>>("/liveBroadcasts", &[("part", "snippet"), ("id", broadcast)])?
        .first("broadcast")?
        .snippet;
    let mut base = json!({});
    for kept in KEPT.into_iter().chain([CATEGORY]) {
        if !current[kept].is_null() {
            base[kept] = current[kept].clone();
        }
    }
    if let Some(start) = start {
        base["scheduledStartTime"] = start.into();
    }
    let snippet = snippet(title, category, base);
    send(
        session
            .request(Method::PUT, "/liveBroadcasts")
            .query(&[("part", "snippet")])
            .json(&json!({ "id": broadcast, "snippet": snippet })),
    )?;
    Ok(())
}

fn snippet(title: &str, category: Option<&str>, mut base: serde_json::Value) -> serde_json::Value {
    base["title"] = title.into();
    if let Some(category) = category {
        base[CATEGORY] = category.into();
    }
    base
}

fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}
