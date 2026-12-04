use reqwest::Method;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::account::Account;
use crate::data::Data;
use crate::error::BroadcastError;
use crate::session::{Session, send};

pub const API: &str = "https://api.twitch.tv/helix";

#[derive(Debug, Deserialize)]
struct User {
    id: String,
    login: String,
    display_name: String,
}

#[derive(Debug, Deserialize)]
struct Key {
    stream_key: String,
}

#[derive(Debug, Deserialize)]
struct Category {
    id: String,
    name: String,
}

fn user(session: &Session, login: Option<&str>) -> Result<User, BroadcastError> {
    let query: &[(&str, &str)] = match login {
        Some(login) => &[("login", login)],
        None => &[],
    };
    session.get::<Data<User>>("/users", query)?.first("user")
}

/// `None` looks up the token's own user.
pub fn user_id(session: &Session, login: Option<&str>) -> Result<String, BroadcastError> {
    user(session, login).map(|u| u.id)
}

pub(crate) fn account(session: &Session) -> Result<Account, BroadcastError> {
    let user = user(session, None)?;
    let key = session
        .get::<Data<Key>>("/streams/key", &[("broadcaster_id", &user.id)])?
        .first("stream key")?;
    Ok(Account {
        name: user.display_name,
        channel: user.login,
        key: key.stream_key,
    })
}

pub(crate) fn categories(
    session: &Session,
    query: &str,
) -> Result<Vec<(String, String)>, BroadcastError> {
    let found: Data<Category> = session.get("/search/categories", &[("query", query)])?;
    Ok(found.data.into_iter().map(|c| (c.id, c.name)).collect())
}

pub(crate) fn update(
    session: &Session,
    title: &str,
    category: Option<&str>,
) -> Result<(), BroadcastError> {
    let broadcaster = user_id(session, None)?;
    let mut body = Map::new();
    if !title.is_empty() {
        body.insert("title".into(), title.into());
    }
    if let Some(category) = category {
        body.insert("game_id".into(), category.into());
    }
    send(
        session
            .request(Method::PATCH, "/channels")
            .query(&[("broadcaster_id", &broadcaster)])
            .json(&Value::Object(body)),
    )?;
    Ok(())
}
