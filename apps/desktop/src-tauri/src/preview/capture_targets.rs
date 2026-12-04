use rollive_capture::{ScreenOptions, VideoTarget};
use rollive_scene::{SceneCollection, SourceId, SourceKind};
use rollive_setup::FrameRate;

/// Live capture for every screen, window and camera source of the setup, shown or not: opening
/// a device takes up to two seconds, so captures stay open across scene changes. Screen captures
/// run at the canvas frame rate.
pub fn capture_targets(
    collection: &SceneCollection,
    rate: FrameRate,
) -> Vec<(SourceId, VideoTarget)> {
    let screen = |show_cursor: bool, hide_rollive: bool| ScreenOptions {
        show_cursor,
        hide_rollive,
        frame_rate: (rate.num, rate.den),
        hdr: false,
    };
    collection
        .sources
        .iter()
        .filter_map(|source| {
            let target = match &source.kind {
                SourceKind::Display {
                    display_id,
                    show_cursor,
                    hide_rollive,
                } => VideoTarget::Display {
                    id: display_id.clone(),
                    options: screen(*show_cursor, *hide_rollive),
                },
                SourceKind::Window {
                    window_id,
                    show_cursor,
                    ..
                } => VideoTarget::Window {
                    id: window_id.clone(),
                    options: screen(*show_cursor, false),
                },
                SourceKind::Game { window_id } => VideoTarget::Window {
                    id: window_id.clone(),
                    options: screen(true, false),
                },
                SourceKind::Application {
                    display_id,
                    bundle_id,
                    show_cursor,
                    ..
                } => VideoTarget::Application {
                    display: display_id.clone(),
                    bundle_id: bundle_id.clone(),
                    options: screen(*show_cursor, false),
                },
                SourceKind::Camera {
                    device_id,
                    format,
                    buffering,
                } => VideoTarget::Camera {
                    id: device_id.clone(),
                    format: *format,
                    buffering: *buffering,
                },
                _ => return None,
            };
            Some((source.id, target))
        })
        .collect()
}
