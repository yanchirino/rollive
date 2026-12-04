use crate::camera::CameraSession;

/// Whatever keeps a capture alive; dropping it stops the capture.
#[derive(Debug)]
#[allow(
    dead_code,
    reason = "fields are held only so their Drop stops the capture"
)]
pub enum Session {
    Screen(crate::platform::Session),
    Camera(CameraSession),
}
