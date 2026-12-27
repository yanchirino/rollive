#[cfg(target_os = "macos")]
use std::collections::{BTreeMap, BTreeSet};
#[cfg(target_os = "macos")]
use std::sync::{Mutex, MutexGuard, PoisonError};

use keyring::{Entry, Error};
use uuid::Uuid;

use super::Secret;
use super::secret_name::SecretName;

/// Debug builds are signed differently, so sharing the entry would make macOS ask on every switch.
const SERVICE: &str = if cfg!(debug_assertions) {
    "rollive-dev"
} else {
    "rollive"
};
#[cfg(target_os = "macos")]
const VAULT: &str = "vault";

/// Secrets in the OS credential store. On macOS they share one entry as a JSON map, read once per
/// run, because macOS asks for access per entry; Windows caps an entry at 2560 bytes and never
/// asks, so elsewhere each secret keeps its own entry.
#[derive(Debug, Clone, Copy, Default)]
pub struct Keychain;

#[cfg(target_os = "macos")]
#[derive(Default)]
struct Vault {
    loaded: bool,
    secrets: BTreeMap<String, String>,
    /// Names already looked up among the one-entry-per-secret items older versions wrote.
    checked_legacy: BTreeSet<String>,
}

#[cfg(target_os = "macos")]
static STATE: Mutex<Vault> = Mutex::new(Vault {
    loaded: false,
    secrets: BTreeMap::new(),
    checked_legacy: BTreeSet::new(),
});

#[cfg(target_os = "macos")]
fn vault() -> MutexGuard<'static, Vault> {
    let mut vault = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    if !vault.loaded {
        vault.loaded = true;
        vault.secrets = Entry::new(SERVICE, VAULT)
            .and_then(|entry| entry.get_password())
            .ok()
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
    }
    vault
}

#[cfg(target_os = "macos")]
fn save(secrets: &BTreeMap<String, String>) -> Result<(), Error> {
    let json = serde_json::to_string(secrets).map_err(|e| Error::PlatformFailure(e.into()))?;
    Entry::new(SERVICE, VAULT)?.set_password(&json)
}

#[cfg(target_os = "macos")]
/// Moves a secret an older version stored in its own entry into the vault.
fn take_legacy(vault: &mut Vault, name: &str) -> Option<String> {
    if !vault.checked_legacy.insert(name.to_owned()) {
        return None;
    }
    let entry = Entry::new(SERVICE, name).ok()?;
    let value = entry.get_password().ok().filter(|v| !v.is_empty())?;
    vault.secrets.insert(name.to_owned(), value.clone());
    if save(&vault.secrets).is_ok() {
        let _ = entry.delete_credential();
    }
    Some(value)
}

impl Keychain {
    pub fn key(self, id: Uuid) -> String {
        self.secret(SecretName::StreamKey(id))
    }

    pub fn set_key(self, id: Uuid, key: &str) -> Result<(), Error> {
        self.set_secret(SecretName::StreamKey(id), key)
    }

    #[cfg(target_os = "macos")]
    pub fn secret(self, name: SecretName) -> String {
        let name = name.to_string();
        let mut vault = vault();
        if let Some(value) = vault.secrets.get(&name) {
            return value.clone();
        }
        take_legacy(&mut vault, &name).unwrap_or_default()
    }

    /// An empty value removes the secret.
    #[cfg(target_os = "macos")]
    pub fn set_secret(self, name: SecretName, value: &str) -> Result<(), Error> {
        let name = name.to_string();
        let mut vault = vault();
        if vault.checked_legacy.insert(name.clone()) && value.is_empty() {
            let _ = Entry::new(SERVICE, &name).and_then(|entry| entry.delete_credential());
        }
        let previous = if value.is_empty() {
            vault.secrets.remove(&name)
        } else {
            vault.secrets.insert(name.clone(), value.to_owned())
        };
        if previous.as_deref() == Some(value) || (previous.is_none() && value.is_empty()) {
            return Ok(());
        }
        save(&vault.secrets)
    }

    #[cfg(not(target_os = "macos"))]
    pub fn secret(self, name: SecretName) -> String {
        Entry::new(SERVICE, &name.to_string())
            .and_then(|entry| entry.get_password())
            .unwrap_or_default()
    }

    /// An empty value removes the entry.
    #[cfg(not(target_os = "macos"))]
    pub fn set_secret(self, name: SecretName, value: &str) -> Result<(), Error> {
        let entry = Entry::new(SERVICE, &name.to_string())?;
        if value.is_empty() {
            match entry.delete_credential() {
                Err(Error::NoEntry) | Ok(()) => Ok(()),
                Err(error) => Err(error),
            }
        } else {
            entry.set_password(value)
        }
    }

    pub fn status(self, name: SecretName) -> Secret {
        Secret::Configured(!self.secret(name).is_empty())
    }

    /// Saves a new value; a bare status leaves the stored one untouched.
    pub fn store(self, name: SecretName, secret: &Secret) -> Result<(), Error> {
        match secret {
            Secret::Configured(_) => Ok(()),
            Secret::Value(value) => self.set_secret(name, value),
        }
    }
}
