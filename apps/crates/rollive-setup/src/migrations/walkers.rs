use serde_json::{Map, Value};

pub fn sources(value: &mut Value) -> impl Iterator<Item = &mut Value> {
    value
        .pointer_mut("/scenes/sources")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(|source| source.get_mut("kind"))
}

pub fn filters(value: &mut Value) -> impl Iterator<Item = &mut Map<String, Value>> {
    value
        .pointer_mut("/scenes/sources")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(|source| source.get_mut("filters").and_then(Value::as_array_mut))
        .flatten()
        .filter_map(|filter| filter.get_mut("kind").and_then(Value::as_object_mut))
}

pub fn scene_items(value: &mut Value) -> impl Iterator<Item = &mut Value> {
    value
        .pointer_mut("/scenes/scenes")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(|scene| scene.get_mut("items").and_then(Value::as_array_mut))
        .flatten()
}

pub fn fill(kind: &mut Map<String, Value>, defaults: &Value) {
    for (key, value) in defaults.as_object().into_iter().flatten() {
        kind.entry(key).or_insert_with(|| value.clone());
    }
}

pub fn parse<T: serde::de::DeserializeOwned>(value: Option<&Value>) -> Option<T> {
    value.and_then(|v| serde_json::from_value(v.clone()).ok())
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "callers round first and saved values are far inside i64"
)]
pub fn whole(rounded: f64) -> Value {
    (rounded as i64).into()
}
