use serde::Deserialize;

use super::page_call::PageCall;

/// Marks console lines the bridge writes so they are told apart from the page's own logging.
pub const PAGE_REQUEST_PREFIX: &str = "\u{1}rollive-studio:";

/// One call a page made and the id its answer goes back under.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PageRequest {
    pub id: u64,
    #[serde(flatten)]
    pub call: PageCall,
}

impl PageRequest {
    /// The request a bridge console line carries; `None` for any other line.
    pub fn parse(line: &str) -> Option<Self> {
        serde_json::from_str(line.strip_prefix(PAGE_REQUEST_PREFIX)?).ok()
    }
}
