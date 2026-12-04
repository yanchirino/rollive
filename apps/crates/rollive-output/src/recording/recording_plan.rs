use std::path::PathBuf;

use rollive_setup::RecordingContainer;

use crate::writer::SplitPolicy;

/// Where and how a recording writes its parts. `titles` names the audio tracks in order and
/// `comment` tags every file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingPlan {
    pub dir: PathBuf,
    pub container: RecordingContainer,
    pub split: SplitPolicy,
    pub titles: Vec<String>,
    pub comment: Option<String>,
    pub allow_spaces: bool,
}
