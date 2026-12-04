use std::path::{Path, PathBuf};

const IMAGE_EXTENSIONS: [&str; 7] = ["bmp", "tga", "png", "jpeg", "jpg", "gif", "webp"];

/// The images `entries` stand for, in order: a folder brings every image directly inside it,
/// sorted by name, and empty entries are skipped.
pub fn slide_files(entries: &[String]) -> Vec<PathBuf> {
    entries
        .iter()
        .filter(|entry| !entry.is_empty())
        .flat_map(|entry| {
            let path = Path::new(entry);
            if path.is_dir() {
                let mut images: Vec<PathBuf> = std::fs::read_dir(path)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_file() && is_image(p))
                    .collect();
                images.sort();
                images
            } else {
                vec![path.to_path_buf()]
            }
        })
        .collect()
}

fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}
