use rollive_auth::{Provider, Token, refresh};
use rollive_broadcast::{Api, BroadcastError};
use rollive_setup::Platform;

use super::credentials::{account_token, refresh_token, store_token};

/// Runs `call` against the platform account, renewing an expired token once.
pub fn with_api<T>(
    platform: Platform,
    call: impl Fn(&Api) -> Result<T, BroadcastError>,
) -> Result<T, BroadcastError> {
    let provider = Provider::of(platform).ok_or(BroadcastError::Unsupported)?;
    let client_id = provider.client_id.unwrap_or_default();
    retry_unauthorized(
        &account_token(platform),
        |token| call(&Api::new(platform, client_id, token)?),
        || renew_token(platform),
    )
}

/// Exchanges the stored refresh token for a new access token and keeps both.
pub fn renew_token(platform: Platform) -> Option<Token> {
    let provider = Provider::of(platform)?;
    let token = refresh(&provider, &refresh_token(platform)).ok()?;
    store_token(platform, &token).ok()?;
    Some(token)
}

/// Retries `call` with a renewed token when the first answer is `Unauthorized`.
pub fn retry_unauthorized<T>(
    token: &str,
    call: impl Fn(&str) -> Result<T, BroadcastError>,
    renew: impl FnOnce() -> Option<Token>,
) -> Result<T, BroadcastError> {
    match call(token) {
        Err(BroadcastError::Unauthorized) => {
            let token = renew().ok_or(BroadcastError::Unauthorized)?;
            call(&token.access_token)
        }
        other => other,
    }
}
