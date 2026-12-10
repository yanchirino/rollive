#[allow(
    clippy::module_inception,
    reason = "the module is named after the one type it holds"
)]
mod keychain;
mod secret;
mod secret_name;

pub use keychain::Keychain;
pub use secret::Secret;
pub use secret_name::SecretName;
