use std::path::Path;

use rollive_scene::BrowserInput;

/// The address a browser source loads: its URL, or its local file as a `file://` URL.
pub fn page_url(input: &BrowserInput) -> String {
    match input {
        BrowserInput::Url { url } => url.clone(),
        BrowserInput::LocalFile { path } => {
            url::Url::from_file_path(Path::new(path)).map_or_else(|()| path.clone(), String::from)
        }
    }
}
