//! Platform APIs a broadcaster's account offers: identity, stream key, title and category.

mod account;
mod api;
mod data;
mod error;
pub mod kick;
mod session;
pub mod twitch;
pub mod youtube;

pub use account::Account;
pub use api::Api;
pub use data::Data;
pub use error::BroadcastError;
pub use session::{Session, send};
