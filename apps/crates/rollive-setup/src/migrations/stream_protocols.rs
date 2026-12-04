use serde_json::{Value, json};

use crate::stream::StreamProtocol;

/// Custom destinations used to carry their transport only in the server's URL scheme.
pub fn stream_protocols(value: &mut Value) {
    let destinations = value
        .get_mut("destinations")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object_mut);
    for destination in destinations {
        if destination.contains_key("protocol") {
            continue;
        }
        let server = destination.get("server").and_then(Value::as_str);
        let protocol = server
            .and_then(StreamProtocol::from_url)
            .unwrap_or_default();
        destination.insert("protocol".into(), json!(protocol));
    }
}
