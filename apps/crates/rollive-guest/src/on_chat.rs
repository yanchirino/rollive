use std::sync::Arc;

use crate::chat_line::ChatLine;

/// Called for every message an admitted guest writes.
pub type OnChat = Arc<dyn Fn(&ChatLine) + Send + Sync>;
