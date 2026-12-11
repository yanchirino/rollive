use reqwest::Method;
use reqwest::StatusCode;
use reqwest::blocking::{Client, RequestBuilder, Response};
use serde::de::DeserializeOwned;

use crate::error::BroadcastError;

/// Enough of an error body to hold the platform's reason without flooding the log.
/// YouTube's reason when the project's daily units are spent; nothing works until they reset.
const QUOTA_EXCEEDED: &str = "quotaExceeded";
const REASON_CHARS: usize = 600;

const CLIENT_ID: &str = "Client-Id";
const UPLOAD: &str = "/upload";

/// One authenticated base URL; every platform module talks through it.
#[derive(Debug)]
pub struct Session {
    http: Client,
    base: String,
    client_id: String,
    token: String,
}

impl Session {
    /// An empty `client_id` sends no `Client-Id`; only Twitch needs one.
    pub fn new(base: &str, client_id: &str, token: &str) -> Self {
        Self {
            http: Client::new(),
            base: base.trim_end_matches('/').to_string(),
            client_id: client_id.to_string(),
            token: token.to_string(),
        }
    }

    pub fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let request = self
            .http
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(&self.token);
        if self.client_id.is_empty() {
            return request;
        }
        request.header(CLIENT_ID, &self.client_id)
    }

    /// Same as `request` on the media-upload host, which serves the API path under `/upload`.
    pub fn upload(&self, method: Method, path: &str) -> RequestBuilder {
        let host_end = self
            .base
            .find("://")
            .and_then(|scheme| self.base[scheme + 3..].find('/').map(|i| scheme + 3 + i))
            .unwrap_or(self.base.len());
        let url = format!(
            "{}{UPLOAD}{}{path}",
            &self.base[..host_end],
            &self.base[host_end..]
        );
        self.http.request(method, url).bearer_auth(&self.token)
    }

    pub fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, BroadcastError> {
        Ok(send(self.request(Method::GET, path).query(query))?.json()?)
    }
}

pub fn send(request: RequestBuilder) -> Result<Response, BroadcastError> {
    // A pooled connection the platform already closed fails before anything reaches it, so
    // one fresh attempt is safe even for requests that change something.
    let retry = request.try_clone();
    let response = match request.send() {
        Err(error) if error.is_request() || error.is_connect() => match retry {
            Some(again) => again.send()?,
            None => return Err(error.into()),
        },
        sent => sent?,
    };
    if response.status() == StatusCode::UNAUTHORIZED {
        return Err(BroadcastError::Unauthorized);
    }
    let status = response.status();
    if status.is_client_error() || status.is_server_error() {
        let body = response.text().unwrap_or_default();
        if status == StatusCode::FORBIDDEN && body.contains(QUOTA_EXCEEDED) {
            return Err(BroadcastError::QuotaExceeded);
        }
        return Err(BroadcastError::Refused {
            status: status.as_u16(),
            reason: body.chars().take(REASON_CHARS).collect(),
        });
    }
    Ok(response)
}
