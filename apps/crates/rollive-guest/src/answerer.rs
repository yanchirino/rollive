use std::sync::Arc;

use uuid::Uuid;

/// Turns a guest's SDP offer into the studio's answer.
pub type Answerer = Arc<dyn Fn(Uuid, &str) -> Result<String, String> + Send + Sync>;
