/// What the system reports about the camera extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionApproval {
    Missing,
    AwaitingApproval,
    Enabled,
}
