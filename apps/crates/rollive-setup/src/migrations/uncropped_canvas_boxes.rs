use serde_json::Value;

/// Rounding and small edits still leave a box that was meant to be the whole canvas.
const WHOLE_CANVAS: f64 = 0.95;
const DEFAULT_CANVAS: (f64, f64) = (1920.0, 1080.0);

/// Boxes as large as their canvas stop cutting their source: the canvas already hides what falls
/// outside, so the framing stays and moving the item shows the rest of its picture. Smaller boxes
/// keep their cut, which is what the scene shows.
pub fn uncropped_canvas_boxes(value: &mut Value) {
    let size = |value: &Value, width: &str, height: &str| {
        let side = |path: &str| value.pointer(path).and_then(Value::as_f64);
        side(width).zip(side(height))
    };
    let main = size(value, "/video/baseWidth", "/video/baseHeight").unwrap_or(DEFAULT_CANVAS);
    let vertical = size(value, "/scenes/vertical/width", "/scenes/vertical/height").unwrap_or(main);
    let scenes = value
        .pointer_mut("/scenes/scenes")
        .and_then(Value::as_array_mut);
    for scene in scenes.into_iter().flatten() {
        let kind = scene.get("kind").and_then(Value::as_str);
        let canvas = match kind {
            Some("group") => continue,
            Some("vertical") => vertical,
            _ => main,
        };
        let items = scene.get_mut("items").and_then(Value::as_array_mut);
        for item in items.into_iter().flatten() {
            let Some(transform) = item.get_mut("transform") else {
                continue;
            };
            let whole = size(transform, "/width", "/height").is_some_and(|(width, height)| {
                width >= canvas.0 * WHOLE_CANVAS && height >= canvas.1 * WHOLE_CANVAS
            });
            if whole {
                transform["cropToBounds"] = false.into();
            }
        }
    }
}
