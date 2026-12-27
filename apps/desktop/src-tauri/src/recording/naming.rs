use chrono::{DateTime, Local};
use rollive_output::{FilenameContext, format_filename};
use rollive_setup::{OutputCanvas, Setup};

use super::target::filename_context;

const VERTICAL_SUFFIX: &str = "-vertical";

/// How recording files are named: the user's format, whether spaces stay, and the video facts
/// the format can print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming {
    pub format: String,
    pub allow_spaces: bool,
    pub context: FilenameContext,
    pub suffix: &'static str,
}

impl Naming {
    pub fn of(setup: &Setup) -> Self {
        Self {
            format: setup.recording.filename_format.clone(),
            allow_spaces: setup.recording.allow_spaces,
            context: filename_context(setup),
            suffix: "",
        }
    }

    /// The names of the vertical files, which sit next to the main ones.
    pub fn of_vertical(setup: &Setup) -> Self {
        let size = setup.output_size(OutputCanvas::Vertical);
        let main = Self::of(setup);
        Self {
            context: FilenameContext {
                base: size,
                output: size,
                ..main.context
            },
            suffix: VERTICAL_SUFFIX,
            ..main
        }
    }

    pub fn at(&self, when: &DateTime<Local>) -> String {
        let name = format_filename(&self.format, self.allow_spaces, &self.context, when);
        format!("{name}{}", self.suffix)
    }

    /// A name for each part, taken when the part opens.
    pub fn namer(&self) -> Box<dyn FnMut() -> String + Send> {
        let naming = self.clone();
        Box::new(move || naming.at(&Local::now()))
    }
}
