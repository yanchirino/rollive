use serde_json::Value;

use super::audio_engine::audio_engine;
use super::content_sources::content_sources;
use super::dynamic_bitrate::dynamic_bitrate;
use super::game_capture_to_window::game_capture_to_window;
use super::global_destinations::global_destinations;
use super::guest_slots::guest_slots;
use super::item_layout::item_layout;
use super::move_and_monitor::move_and_monitor;
use super::output_pipeline::output_pipeline;
use super::stream_protocols::stream_protocols;
use super::studio_workflow::studio_workflow;
use super::uncropped_canvas_boxes::uncropped_canvas_boxes;
use super::video_filters::video_filters;
use super::video_frame_rate::video_frame_rate;

/// One step per format version: `STEPS[n]` turns version `n + 1` into `n + 2`. Each change that
/// alters the saved format appends exactly one step, in the order the changes land.
const STEPS: &[fn(&mut Value)] = &[
    game_capture_to_window,
    audio_engine,
    video_filters,
    item_layout,
    output_pipeline,
    content_sources,
    studio_workflow,
    stream_protocols,
    guest_slots,
    global_destinations,
    video_frame_rate,
    move_and_monitor,
    dynamic_bitrate,
    uncropped_canvas_boxes,
];

/// The format version the steps lead to.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a handful of steps, far below u32::MAX"
)]
pub const LATEST: u32 = 1 + STEPS.len() as u32;

/// Brings a saved setup of `version` up to `LATEST`.
pub fn migrate(value: &mut Value, version: u32) {
    for step in STEPS.iter().skip(version.saturating_sub(1) as usize) {
        step(value);
    }
    if let Some(object) = value.as_object_mut() {
        object.insert("version".into(), LATEST.into());
    }
}
