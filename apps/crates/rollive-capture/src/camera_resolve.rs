use crate::camera_info::CameraInfo;

/// Position of the camera `id` names: its id, or the name or list index older versions saved;
/// empty is the first camera.
pub fn resolve(id: &str, cameras: &[CameraInfo]) -> Option<usize> {
    if id.is_empty() {
        return (!cameras.is_empty()).then_some(0);
    }
    cameras
        .iter()
        .position(|c| c.id == id)
        .or_else(|| cameras.iter().position(|c| c.name == id))
        .or_else(|| id.parse().ok().filter(|index| *index < cameras.len()))
}
