use serde_json::{Value, json};

use super::walkers::fill;

/// Version 14 adds dynamic bitrate to the stream settings, off for existing setups.
pub fn dynamic_bitrate(value: &mut Value) {
    if let Some(stream) = value.get_mut("stream").and_then(Value::as_object_mut) {
        fill(stream, &json!({"dynamicBitrate": false}));
    }
}
