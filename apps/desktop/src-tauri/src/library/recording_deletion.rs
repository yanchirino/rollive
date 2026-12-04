/// A recording to delete: its file, or the ISO session folder holding it.
#[derive(Debug, serde::Deserialize)]
pub struct RecordingDeletion {
    pub(super) path: String,
    pub(super) folder: Option<String>,
}
