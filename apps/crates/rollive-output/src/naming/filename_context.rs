use rollive_setup::{ColorFormat, FrameRate};

/// Video facts the file name specifiers can print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilenameContext {
    pub rate: FrameRate,
    pub base: (u32, u32),
    pub output: (u32, u32),
    pub format: ColorFormat,
}
