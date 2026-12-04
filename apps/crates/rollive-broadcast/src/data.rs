use serde::Deserialize;

use crate::error::BroadcastError;

/// A platform listing; Twitch and Kick name the array `data`, YouTube names it `items`.
#[derive(Debug, Deserialize)]
pub struct Data<T> {
    #[serde(default = "Vec::new", alias = "items")]
    pub data: Vec<T>,
}

impl<T> Data<T> {
    pub fn first(self, what: &'static str) -> Result<T, BroadcastError> {
        self.data
            .into_iter()
            .next()
            .ok_or(BroadcastError::Missing(what))
    }
}
