use rollive_output::OutputRequest;

/// The encoders the replay reads and how much it keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayJob {
    pub request: OutputRequest,
    pub seconds: u32,
    pub megabytes: u32,
}
