/// Why a running capture stopped delivering frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureFailure {
    /// The system ended the capture; it stays stopped until the user restarts it.
    Stopped(String),
    /// The device went away; opening it again succeeds once it is back.
    Disconnected,
}
