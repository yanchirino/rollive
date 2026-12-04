use rollive_broadcast::BroadcastError;
use rollive_setup::Destination;

use super::credentials::has_account;
use super::platform_api::with_api;
use crate::keychain::Keychain;

/// Re-reads each streamed account's key, keeping the stored one when the platform cannot answer.
pub fn refresh_keys(streamed: &[Destination]) {
    for destination in streamed.iter().filter(|d| has_account(d.platform)) {
        match with_api(destination.platform, rollive_broadcast::Api::account) {
            Ok(account) if !account.key.is_empty() => {
                let _ = Keychain.set_key(destination.id, &account.key);
            }
            Ok(_) | Err(BroadcastError::Unsupported) => {}
            Err(error) => tracing::warn!(%error, "stream key not refreshed"),
        }
    }
}
