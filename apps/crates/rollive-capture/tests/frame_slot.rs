use rollive_capture::FrameSlot;
use rollive_media::Frame;

#[test]
fn keeps_only_the_latest_frame() {
    let slot = FrameSlot::default();
    assert_eq!(slot.take(), None);
    slot.put(Frame::solid(1).into());
    slot.clone().put(Frame::solid(2).into());
    assert_eq!(slot.take(), Some(Frame::solid(2).into()));
    assert_eq!(slot.take(), None);
}

#[test]
fn cameras_resolve_by_id_then_old_names_and_indices_and_default() {
    use rollive_capture::{CameraInfo, resolve_camera};

    let camera = |id: &str, name: &str| CameraInfo {
        id: id.into(),
        name: name.into(),
    };
    let names = [camera("0x14", "FaceTime"), camera("0x22", "LifeCam")];
    assert_eq!(resolve_camera("0x22", &names), Some(1));
    assert_eq!(resolve_camera("LifeCam", &names), Some(1));
    assert_eq!(resolve_camera("", &names), Some(0));
    assert_eq!(resolve_camera("1", &names), Some(1));
    assert_eq!(resolve_camera("7", &names), None);
    assert_eq!(resolve_camera("Gone", &names), None);
    assert_eq!(resolve_camera("", &[]), None);
}

#[test]
fn camera_modes_go_from_the_most_pixels_and_fps_down() {
    use rollive_capture::{CameraMode, best_first};

    let mode = |width, height, fps| CameraMode { width, height, fps };
    let ordered = best_first(vec![
        mode(1920, 1080, 30),
        mode(1920, 1440, 30),
        mode(1920, 1440, 60),
        mode(1920, 1080, 30),
        mode(640, 480, 60),
    ]);
    assert_eq!(
        ordered,
        [
            mode(1920, 1440, 60),
            mode(1920, 1440, 30),
            mode(1920, 1080, 30),
            mode(640, 480, 60)
        ]
    );
}

#[test]
fn the_slot_carries_why_the_capture_stopped() {
    use rollive_capture::CaptureFailure;

    let slot = FrameSlot::default();
    assert_eq!(slot.failure(), None);
    slot.clone().fail(CaptureFailure::Disconnected);
    assert_eq!(slot.failure(), Some(CaptureFailure::Disconnected));
}
