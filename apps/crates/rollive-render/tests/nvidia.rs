use rollive_render::nvidia_video_available;

#[test]
fn nvidia_video_effects_are_only_found_on_windows() {
    let found = nvidia_video_available();
    assert!(cfg!(windows) || !found);
}
