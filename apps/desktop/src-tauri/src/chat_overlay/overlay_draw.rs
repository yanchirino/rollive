use std::sync::Mutex;
use std::time::Instant;

use rollive_scene::{SceneCollection, SourceId, SourceKind};
use tauri::{AppHandle, Emitter, Manager};

use super::featured_queue::FeaturedQueue;
use super::overlay_page::view_script;
use super::overlay_view::OverlayView;
use crate::browser::BrowserHub;
use crate::chat::HistoryState;
use crate::setups::support::SetupState;
use crate::shared::{AppEvent, lock};

pub type FeaturedQueueState = Mutex<FeaturedQueue>;

/// The chat sources as last drawn, to redraw only those whose settings changed.
#[derive(Debug, Default)]
pub struct DrawnOverlays(Mutex<Vec<(SourceId, SourceKind)>>);

/// Redraws every chat and featured-message source of the active setup.
pub fn draw_all(app: &AppHandle) {
    draw(app, overlays(app, None));
}

/// Draws one source, once its page has loaded.
pub fn draw_source(app: &AppHandle, source: SourceId) {
    draw(app, overlays(app, Some(source)));
}

/// Redraws the sources whose settings changed since the last call.
pub fn draw_changed(app: &AppHandle, scenes: &SceneCollection) {
    let now = overlay_sources(scenes);
    let drawn = app.state::<DrawnOverlays>();
    let changed: Vec<(SourceId, SourceKind)> = {
        let mut last = lock(&drawn.0);
        if *last == now {
            return;
        }
        let changed = now.iter().filter(|s| !last.contains(s)).cloned().collect();
        *last = now;
        changed
    };
    draw(app, changed);
}

/// Tells the webview and every featured-message source what the featured queue holds now.
pub fn featured_changed(app: &AppHandle) {
    let duration = lock(&app.state::<SetupState>()).prefs().featured.duration();
    let state = lock(&app.state::<FeaturedQueueState>()).state(Instant::now(), duration);
    let _ = app.emit(AppEvent::FeaturedUpdate.name(), state);
    draw_all(app);
}

fn overlays(app: &AppHandle, only: Option<SourceId>) -> Vec<(SourceId, SourceKind)> {
    lock(&app.state::<SetupState>())
        .active()
        .map_or_else(Vec::new, |setup| overlay_sources(&setup.scenes))
        .into_iter()
        .filter(|(id, _)| only.is_none_or(|only| only == *id))
        .collect()
}

fn overlay_sources(scenes: &SceneCollection) -> Vec<(SourceId, SourceKind)> {
    scenes
        .all_sources()
        .filter(|s| matches!(s.kind, SourceKind::Chat(_) | SourceKind::FeaturedMessage(_)))
        .map(|s| (s.id, s.kind.clone()))
        .collect()
}

fn draw(app: &AppHandle, sources: Vec<(SourceId, SourceKind)>) {
    if sources.is_empty() {
        return;
    }
    let duration = lock(&app.state::<SetupState>()).prefs().featured.duration();
    let messages = lock(&app.state::<HistoryState>()).messages();
    let featured = lock(&app.state::<FeaturedQueueState>()).state(Instant::now(), duration);
    let total_ms = duration.and_then(|d| u64::try_from(d.as_millis()).ok());
    let pages = app.state::<BrowserHub>();
    for (id, kind) in sources {
        let view = match kind {
            SourceKind::Chat(chat) => OverlayView::chat(&chat, &messages),
            SourceKind::FeaturedMessage(settings) => {
                OverlayView::featured(&settings, &featured, total_ms)
            }
            _ => continue,
        };
        pages.run(id, view_script(&view));
    }
}
