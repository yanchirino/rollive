use serde::Serialize;

/// Where the virtual camera stands, in the order a user gets it working.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum VirtualCameraState {
    /// This platform has no camera extension.
    Unavailable,
    /// The build carries no Apple Developer signature, which the system demands to install the
    /// camera extension.
    RequiresSigning,
    NotInstalled,
    /// Installed but waiting for the user in System Settings.
    AwaitingApproval,
    Ready,
    Active,
}
