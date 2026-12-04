use rollive_scene::{OPAQUE_BLACK, OPAQUE_WHITE};
use serde_json::{Value, json};

use super::walkers::{fill, filters, whole};

const GREEN: u64 = 0x00ff_00ff;
const BLUE: u64 = 0x0000_ffff;
const RED: u64 = 0xff00_00ff;
const MAGENTA: u64 = 0xff00_ffff;
const MAX_RENDER_DELAY_MS: f64 = 500.0;

/// Video filters moved to the reference semantics: saturation became an offset from neutral,
/// the luma key's single smoothing feeds both edges, keys name their backdrop, crops and delays
/// count whole pixels and milliseconds, and new settings start neutral. Masks keep stretching,
/// as every saved mask did.
pub fn video_filters(value: &mut Value) {
    let key_adjust = json!({"opacity": 1.0, "contrast": 0.0, "brightness": 0.0, "gamma": 0.0});
    for kind in filters(value) {
        match kind.get("type").and_then(Value::as_str) {
            Some("colorCorrection") => {
                let saturation = kind
                    .get("saturation")
                    .and_then(Value::as_f64)
                    .unwrap_or(1.0);
                kind.insert("saturation".into(), (saturation - 1.0).into());
                fill(
                    kind,
                    &json!({"hueShift": 0.0, "multiply": OPAQUE_WHITE, "add": OPAQUE_BLACK}),
                );
            }
            Some(filter @ ("chromaKey" | "colorKey")) => {
                let red_named = filter == "colorKey";
                let key = kind.remove("key").and_then(|k| k.as_u64()).unwrap_or(GREEN);
                kind.insert("color".into(), key_color(key, red_named));
                fill(kind, &json!({"adjust": key_adjust}));
            }
            Some("lumaKey") => {
                let smooth = kind.remove("smoothness").unwrap_or_else(|| 0.0.into());
                kind.insert("minSmooth".into(), smooth.clone());
                kind.insert("maxSmooth".into(), smooth);
            }
            Some("lut") => fill(kind, &json!({"passthroughAlpha": false})),
            Some("cropPad") => {
                for edge in ["left", "top", "right", "bottom"] {
                    let pixels = kind
                        .get(edge)
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0)
                        .round();
                    kind.insert(edge.into(), whole(pixels));
                }
                fill(kind, &json!({"relative": true, "width": 0, "height": 0}));
            }
            Some("imageMask") => fill(
                kind,
                &json!({"color": OPAQUE_WHITE, "opacity": 1.0, "stretch": true}),
            ),
            Some("scroll") => fill(
                kind,
                &json!({"looping": true, "limitWidth": false, "width": 100,
                        "limitHeight": false, "height": 100}),
            ),
            Some("renderDelay") => {
                let ms = kind.get("ms").and_then(Value::as_f64).unwrap_or(0.0);
                kind.insert(
                    "ms".into(),
                    whole(ms.round().clamp(0.0, MAX_RENDER_DELAY_MS)),
                );
            }
            _ => {}
        }
    }
}

/// Chroma key offers no named red, so a red chroma backdrop stays a custom colour.
fn key_color(rgba: u64, red_named: bool) -> Value {
    match rgba {
        GREEN => "green".into(),
        BLUE => "blue".into(),
        RED if red_named => "red".into(),
        MAGENTA => "magenta".into(),
        custom => json!({ "custom": custom }),
    }
}
