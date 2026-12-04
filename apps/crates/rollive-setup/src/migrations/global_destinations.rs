use serde_json::Value;

/// Destinations become app-wide: the setup keeps the ids it streamed to and hands the full
/// entries over for the service to adopt.
pub fn global_destinations(value: &mut Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    let Some(Value::Array(destinations)) = object.remove("destinations") else {
        return;
    };
    let enabled: Vec<Value> = destinations
        .iter()
        .filter(|d| d.get("enabled").and_then(Value::as_bool).unwrap_or(true))
        .filter_map(|d| d.get("id").cloned())
        .collect();
    object.insert("destinations".into(), Value::Array(enabled));
    object.insert("importedDestinations".into(), Value::Array(destinations));
}
