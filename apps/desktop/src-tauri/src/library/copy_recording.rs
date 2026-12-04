use std::fs;
use std::io;
use std::path::Path;

/// Copies a recording file, or an ISO session folder with everything inside it, to `to`.
pub fn copy_recording(from: &Path, to: &Path) -> io::Result<()> {
    if !from.is_dir() {
        return fs::copy(from, to).map(|_| ());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        copy_recording(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}
