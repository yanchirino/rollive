use serde_json::{Value, json};

use super::walkers::sources;

/// Media, slideshow, browser and text sources moved their settings into typed inputs: a media
/// path becomes a local file, slideshow paths and interval become its files and slide time, a
/// browser URL becomes its URL input, and text keeps its size and colour as a font size and a
/// gradient of that one colour. Everything new starts from the defaults.
pub fn content_sources(value: &mut Value) {
    for kind in sources(value).filter_map(Value::as_object_mut) {
        match kind.get("type").and_then(Value::as_str) {
            Some("media") => {
                let path = kind.remove("path").unwrap_or_else(|| "".into());
                kind.insert("input".into(), json!({"type": "localFile", "path": path}));
            }
            Some("slideshow") => {
                if let Some(paths) = kind.remove("paths") {
                    kind.insert("files".into(), paths);
                }
                if let Some(interval) = kind.remove("intervalMs") {
                    kind.insert("slideTimeMs".into(), interval);
                }
            }
            Some("browser") => {
                let url = kind.remove("url").unwrap_or_else(|| "".into());
                kind.insert("input".into(), json!({"type": "url", "url": url}));
            }
            Some("text") => {
                let text = kind.remove("text").unwrap_or_else(|| "".into());
                kind.insert("input".into(), json!({"type": "manual", "text": text}));
                if let Some(size) = kind.remove("size") {
                    kind.insert("font".into(), json!({"size": size}));
                }
                if let Some(rgba) = kind.remove("rgba") {
                    kind.insert("color1".into(), rgba.clone());
                    kind.insert("color2".into(), rgba);
                }
            }
            _ => {}
        }
    }
}
