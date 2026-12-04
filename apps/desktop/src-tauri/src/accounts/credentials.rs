use rollive_auth::Token;
use rollive_setup::Platform;

use crate::keychain::{Keychain, SecretName};

pub fn account_token(platform: Platform) -> String {
    Keychain.secret(SecretName::AccountToken(platform))
}

pub fn has_account(platform: Platform) -> bool {
    !account_token(platform).is_empty()
}

pub fn refresh_token(platform: Platform) -> String {
    Keychain.secret(SecretName::RefreshToken(platform))
}

/// Keeps the previous refresh token when the provider sends none, as implicit flows never do.
pub fn store_token(platform: Platform, token: &Token) -> Result<(), keyring::Error> {
    Keychain.set_secret(SecretName::AccountToken(platform), &token.access_token)?;
    match &token.refresh_token {
        Some(refresh) => Keychain.set_secret(SecretName::RefreshToken(platform), refresh),
        None => Ok(()),
    }
}

pub fn forget_tokens(platform: Platform) -> Result<(), keyring::Error> {
    Keychain.set_secret(SecretName::AccountToken(platform), "")?;
    Keychain.set_secret(SecretName::RefreshToken(platform), "")
}
