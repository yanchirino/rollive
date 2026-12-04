use std::collections::HashMap;

use serde_json::{Map, Value, json};

use super::walkers::{fill, scene_items};

const DEFAULT_COLOR_SIZE: (u64, u64) = (1920, 1080);

/// Items moved to one layout matrix: the box keeps its alignment as `boundsAlign`, `(x, y)`
/// becomes the top-left anchor, a rotated box turns around its centre as it always did, Fill
/// keeps cropping and boxed items drop the scale they ignored. Colours and nested scenes always
/// stretched over their box, and nested scenes lost their rotation, crop and flips. What needs the
/// source's size (crops in box pixels, rotation without a box) waits as `pending`.
pub fn item_layout(value: &mut Value) {
    let mut kinds = HashMap::new();
    for source in value
        .pointer_mut("/scenes/sources")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        let id = source.get("id").cloned().unwrap_or(Value::Null).to_string();
        let Some(kind) = source.get_mut("kind").and_then(Value::as_object_mut) else {
            continue;
        };
        let name = kind
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if name == "color" {
            fill(
                kind,
                &json!({"width": DEFAULT_COLOR_SIZE.0, "height": DEFAULT_COLOR_SIZE.1}),
            );
        }
        kinds.insert(id, name);
    }
    for item in scene_items(value) {
        let source = item
            .get("source")
            .cloned()
            .unwrap_or(Value::Null)
            .to_string();
        let kind = kinds.get(&source).map_or("", String::as_str);
        if let Some(t) = item.get_mut("transform").and_then(Value::as_object_mut) {
            item_transform(t, kind);
        }
    }
}

fn item_transform(t: &mut Map<String, Value>, kind: &str) {
    let number =
        |t: &Map<String, Value>, key: &str| t.get(key).and_then(Value::as_f64).unwrap_or(0.0);
    let align =
        |t: &mut Map<String, Value>, key: &str| t.remove(key).unwrap_or_else(|| "center".into());
    let bounds_align = json!({"x": align(t, "alignX"), "y": align(t, "alignY")});
    t.insert("boundsAlign".into(), bounds_align);
    t.insert("posAlign".into(), json!({"x": "start", "y": "start"}));
    let in_source = t
        .remove("cropInSourcePixels")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    fill(
        t,
        &json!({"bounds": "fit", "flipX": false, "flipY": false, "scaleX": 1.0, "scaleY": 1.0}),
    );
    let nested = kind == "scene";
    if nested || kind == "color" {
        t.insert("bounds".into(), "stretch".into());
    }
    if nested {
        t.insert("rotation".into(), 0.0.into());
        t.insert("flipX".into(), false.into());
        t.insert("flipY".into(), false.into());
    }
    let bounds = t
        .get("bounds")
        .and_then(Value::as_str)
        .unwrap_or("fit")
        .to_owned();
    let boxed = bounds != "none";
    t.insert("cropToBounds".into(), (bounds == "fill").into());
    if boxed {
        t.insert("scaleX".into(), 1.0.into());
        t.insert("scaleY".into(), 1.0.into());
    }
    let cropped = ["left", "top", "right", "bottom"]
        .iter()
        .filter_map(|edge| t.get("crop")?.get(edge)?.as_f64())
        .any(|v| v.abs() > f64::EPSILON);
    let crop_in_box = cropped && !in_source && !nested && kind != "color";
    if cropped && !in_source && !crop_in_box {
        t.insert(
            "crop".into(),
            json!({"left": 0.0, "top": 0.0, "right": 0.0, "bottom": 0.0}),
        );
    }
    let rotated = number(t, "rotation").abs() > f64::EPSILON;
    if rotated && boxed {
        let center = (
            number(t, "x") + number(t, "width") / 2.0,
            number(t, "y") + number(t, "height") / 2.0,
        );
        t.insert("posAlign".into(), json!({"x": "center", "y": "center"}));
        t.insert("x".into(), center.0.into());
        t.insert("y".into(), center.1.into());
    }
    let rotated_around_center = rotated && !boxed;
    let pending = (crop_in_box || rotated_around_center)
        .then(|| json!({"cropInBox": crop_in_box, "rotatedAroundCenter": rotated_around_center}));
    t.insert("pending".into(), pending.unwrap_or(Value::Null));
}
