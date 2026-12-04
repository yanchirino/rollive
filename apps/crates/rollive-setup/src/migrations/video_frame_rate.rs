use serde_json::{Value, json};

/// The frame rate's two parts moved into one fraction.
pub fn video_frame_rate(value: &mut Value) {
    let Some(video) = value.get_mut("video").and_then(Value::as_object_mut) else {
        return;
    };
    let num = video.remove("fpsNum");
    let den = video.remove("fpsDen");
    if num.is_some() || den.is_some() {
        let one = || Value::from(1);
        let rate = json!({"num": num.unwrap_or_else(one), "den": den.unwrap_or_else(one)});
        video.insert("frameRate".into(), rate);
    }
}
