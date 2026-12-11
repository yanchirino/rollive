use std::path::{Path, PathBuf};

use rollive_scene::{BrowserInput, BrowserSettings, PagePermission, SourceKind};

use crate::browser::{PAGE_REQUEST_PREFIX, PageCall};

const PAGE: &str = include_str!("overlay_page.html");
const FILE_NAME: &str = "chat-overlay.html";
const READY_PLACEHOLDER: &str = "READY_LINE";
/// The function the page draws an `OverlayView` with.
pub const OVERLAY_FUNCTION: &str = "rolliveOverlay";

/// Writes the page chat sources load into `dir` and returns where it is.
pub fn write_overlay_page(dir: &Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(FILE_NAME);
    std::fs::write(&path, overlay_page())?;
    Ok(path)
}

/// The page, telling the studio when it is ready for its first view.
pub fn overlay_page() -> String {
    let request = serde_json::json!({ "id": 0, "call": PageCall::OVERLAY_READY });
    let line = serde_json::Value::from(format!("{PAGE_REQUEST_PREFIX}{request}"));
    PAGE.replace(READY_PLACEHOLDER, &line.to_string())
}

/// How a chat or featured-message source's page opens; `None` for every other kind. Only the
/// size reopens the page: style changes arrive as new views.
pub fn overlay_browser(kind: &SourceKind, page: &Path) -> Option<BrowserSettings> {
    let (width, height) = match kind {
        SourceKind::Chat(chat) => (chat.width, chat.height),
        SourceKind::FeaturedMessage(featured) => (featured.width, featured.height),
        _ => return None,
    };
    Some(BrowserSettings {
        input: BrowserInput::LocalFile {
            path: page.to_string_lossy().into_owned(),
        },
        width,
        height,
        page_permissions: PagePermission::None,
        ..BrowserSettings::default()
    })
}

/// The script that draws `view` on an open overlay page.
pub fn view_script(view: &impl serde::Serialize) -> String {
    let view = serde_json::to_string(view).unwrap_or_else(|_| "null".into());
    format!("window.{OVERLAY_FUNCTION}&&window.{OVERLAY_FUNCTION}({view});")
}
