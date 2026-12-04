use reqwest::Method;
use reqwest::StatusCode;
use reqwest::blocking::{Client, RequestBuilder, Response};
use serde::de::DeserializeOwned;

use crate::error::BroadcastError;

const CLIENT_ID: &str = "Client-Id";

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

    pub fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, BroadcastError> {
        Ok(send(self.request(Method::GET, path).query(query))?.json()?)
    }
}

pub fn send(request: RequestBuilder) -> Result<Response, BroadcastError> {
    let response = request.send()?;
    if response.status() == StatusCode::UNAUTHORIZED {
        return Err(BroadcastError::Unauthorized);
    }
    Ok(response.error_for_status()?)
}
