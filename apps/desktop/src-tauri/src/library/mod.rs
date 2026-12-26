mod copy_recording;
pub mod operations;
#[cfg(target_os = "macos")]
mod picture_in_picture;
mod recording_deletion;
mod storage;
pub mod support;
mod thumbnails;

pub use copy_recording::copy_recording;
#[cfg(target_os = "macos")]
pub use picture_in_picture::{disable_picture_in_picture, forbid_picture_in_picture};
pub use storage::{StorageInfo, folder_storage, storage_for};
pub use thumbnails::{THUMBNAIL_WIDTH, thumbnail_path};
