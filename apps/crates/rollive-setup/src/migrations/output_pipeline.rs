use serde_json::{Map, Value};

use crate::encoder::VideoEncoderSettings;

/// The frame rate became a fraction, encoder bitrates moved into each encoder's settings and the
/// replay got its own section. Recordings that had their own bitrate keep it as their own
/// quality; the saved replay length is kept.
pub fn output_pipeline(value: &mut Value) {
    if let Some(video) = value.get_mut("video").and_then(Value::as_object_mut)
        && let Some(fps) = video.remove("fps")
    {
        video.insert("fpsNum".into(), fps);
        video.insert("fpsDen".into(), 1.into());
    }
    if let Some(stream) = value.get_mut("stream").and_then(Value::as_object_mut)
        && let Some(kbps) = stream.remove("videoKbps")
    {
        stream.insert("encoder".into(), encoder_at(&kbps));
    }
    let Some(recording) = value.get_mut("recording").and_then(Value::as_object_mut) else {
        return;
    };
    if let Some(kbps) = recording.remove("videoKbps")
        && !recording.contains_key("quality")
    {
        recording.insert("quality".into(), "own".into());
        recording.insert("encoder".into(), encoder_at(&kbps));
    }
    let enabled = recording.remove("replay").filter(Value::is_boolean);
    let seconds = recording.remove("replaySeconds");
    if enabled.is_some() || seconds.is_some() {
        let mut replay = Map::new();
        if let Some(enabled) = enabled {
            replay.insert("enabled".into(), enabled);
        }
        if let Some(seconds) = seconds {
            replay.insert("seconds".into(), seconds);
        }
        recording.insert("replay".into(), replay.into());
    }
}

fn encoder_at(kbps: &Value) -> Value {
    let kbps = kbps
        .as_u64()
        .and_then(|k| u32::try_from(k).ok())
        .unwrap_or_default();
    serde_json::to_value(VideoEncoderSettings::with_bitrate(kbps)).unwrap_or(Value::Null)
}
