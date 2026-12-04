use std::path::Path;

use rollive_desktop::library::{THUMBNAIL_WIDTH, copy_recording, storage_for, thumbnail_path};

#[test]
fn storage_uses_the_deepest_mount() {
    let disks = [
        (Path::new("/"), 10, 100),
        (Path::new("/Volumes/Data"), 5, 50),
    ];
    let info = storage_for(Path::new("/Volumes/Data/Movies/Rollive"), &disks);
    assert_eq!((info.free_bytes, info.total_bytes), (5, 50));
    assert_eq!(storage_for(Path::new("/Users/x"), &disks).total_bytes, 100);
    assert_eq!(storage_for(Path::new("relative"), &disks).total_bytes, 0);
}

#[test]
fn thumbnail_cache_key_changes_with_the_file() {
    let a = thumbnail_path(Path::new("/c"), "/r/a.mp4", 1);
    assert_eq!(a, thumbnail_path(Path::new("/c"), "/r/a.mp4", 1));
    assert_ne!(a, thumbnail_path(Path::new("/c"), "/r/a.mp4", 2));
    assert_eq!(a.extension().unwrap(), "png");
    assert_eq!(THUMBNAIL_WIDTH, 320);
}

#[test]
fn exporting_a_session_folder_copies_everything_inside() {
    let dir = tempfile::tempdir().unwrap();
    let session = dir.path().join("session");
    std::fs::create_dir_all(session.join("iso")).unwrap();
    std::fs::write(session.join("program.mkv"), b"program").unwrap();
    std::fs::write(session.join("iso").join("camera.mkv"), b"camera").unwrap();
    let exported = dir.path().join("exported");
    copy_recording(&session, &exported).unwrap();
    assert_eq!(
        std::fs::read(exported.join("program.mkv")).unwrap(),
        b"program"
    );
    assert_eq!(
        std::fs::read(exported.join("iso").join("camera.mkv")).unwrap(),
        b"camera"
    );
}

#[test]
fn exporting_a_file_copies_it() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("take.mp4");
    std::fs::write(&file, b"take").unwrap();
    let exported = dir.path().join("copy.mp4");
    copy_recording(&file, &exported).unwrap();
    assert_eq!(std::fs::read(exported).unwrap(), b"take");
}
