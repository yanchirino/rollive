use rollive_scene::BrowserSettings;

/// What the page of one browser source must do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserAction {
    Open(BrowserSettings),
    Close,
    /// Loads the page again, skipping the cache.
    Reload,
}
