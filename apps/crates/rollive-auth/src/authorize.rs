use uuid::Uuid;

use crate::auth_error::AuthError;
use crate::authorize_url::authorize_url;
use crate::loopback::{CALLBACK_PORT, Loopback};
use crate::pkce::Pkce;
use crate::provider::Provider;
use crate::token::Token;

/// Runs the whole loopback flow: `open` shows the consent page, then the redirect is awaited
/// and, for code flows, exchanged for a token.
pub fn authorize(provider: &Provider, open: impl FnOnce(&str)) -> Result<Token, AuthError> {
    let client_id = provider.client_id.ok_or(AuthError::NotConfigured)?;
    let loopback = Loopback::bind(CALLBACK_PORT)?;
    let redirect_uri = loopback.redirect_uri()?;
    let state = Uuid::new_v4().to_string();
    let pkce = Pkce::new();
    open(authorize_url(provider, client_id, &redirect_uri, &state, &pkce)?.as_str());
    let callback = loopback.wait(&state)?;
    if let Some(access_token) = callback.access_token {
        return Ok(Token {
            access_token,
            refresh_token: None,
        });
    }
    let (Some(code), Some(endpoint)) = (callback.code, provider.token) else {
        return Err(AuthError::Denied);
    };
    exchange(
        provider,
        endpoint,
        vec![
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("client_id", client_id),
            ("code_verifier", pkce.verifier.as_str()),
        ],
    )
}

/// Trades a refresh token for a new access token. Providers that rotate refresh tokens return
/// the new one; otherwise the old one stays valid and is kept.
pub fn refresh(provider: &Provider, refresh_token: &str) -> Result<Token, AuthError> {
    let (Some(client_id), Some(endpoint)) = (provider.client_id, provider.token) else {
        return Err(AuthError::Denied);
    };
    let mut token = exchange(
        provider,
        endpoint,
        vec![
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", client_id),
        ],
    )?;
    token
        .refresh_token
        .get_or_insert_with(|| refresh_token.to_string());
    Ok(token)
}

fn exchange(
    provider: &Provider,
    endpoint: &str,
    mut form: Vec<(&str, &str)>,
) -> Result<Token, AuthError> {
    if let Some(secret) = provider.client_secret {
        form.push(("client_secret", secret));
    }
    Ok(reqwest::blocking::Client::new()
        .post(endpoint)
        .form(&form)
        .send()?
        .error_for_status()?
        .json()?)
}
