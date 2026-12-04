use chrono::{DateTime, Local};
use rollive_output::{FilenameContext, format_filename};
use rollive_setup::Setup;

use super::target::filename_context;

/// How recording files are named: the user's format, whether spaces stay, and the video facts
/// the format can print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming {
    pub format: String,
    pub allow_spaces: bool,
    pub context: FilenameContext,
}

impl Naming {
    pub fn of(setup: &Setup) -> Self {
        Self {
            format: setup.recording.filename_format.clone(),
            allow_spaces: setup.recording.allow_spaces,
            context: filename_context(setup),
        }
    }

    pub fn at(&self, when: &DateTime<Local>) -> String {
        format_filename(&self.format, self.allow_spaces, &self.context, when)
    }

    /// A name for each part, taken when the part opens.
    pub fn namer(&self) -> Box<dyn FnMut() -> String + Send> {
        let naming = self.clone();
        Box::new(move || naming.at(&Local::now()))
    }
}
