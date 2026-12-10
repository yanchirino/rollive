use keyring::{Entry, Error};
use uuid::Uuid;

use super::Secret;
use super::secret_name::SecretName;

const SERVICE: &str = "rollive";

/// Secrets in the OS credential store.
#[derive(Debug, Clone, Copy, Default)]
pub struct Keychain;

impl Keychain {
    pub fn key(self, id: Uuid) -> String {
        self.secret(SecretName::StreamKey(id))
    }

    pub fn set_key(self, id: Uuid, key: &str) -> Result<(), Error> {
        self.set_secret(SecretName::StreamKey(id), key)
    }

    pub fn secret(self, name: SecretName) -> String {
        Entry::new(SERVICE, &name.to_string())
            .and_then(|entry| entry.get_password())
            .unwrap_or_default()
    }

    /// An empty value removes the entry.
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
