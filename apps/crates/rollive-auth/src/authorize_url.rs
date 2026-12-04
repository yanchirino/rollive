use url::Url;

use crate::auth_error::AuthError;
use crate::pkce::Pkce;
use crate::provider::Provider;

/// The page the system browser opens to ask the user for consent.
pub fn authorize_url(
    provider: &Provider,
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    pkce: &Pkce,
) -> Result<Url, AuthError> {
    let mut url = Url::parse(provider.authorize)?;
    {
        let mut query = url.query_pairs_mut();
        query
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("scope", provider.scopes)
            .append_pair("state", state);
        if provider.token.is_some() {
            query
                .append_pair("response_type", "code")
                .append_pair("code_challenge", &pkce.challenge)
                .append_pair("code_challenge_method", "S256");
        } else {
            query.append_pair("response_type", "token");
        }
    }
    Ok(url)
}
