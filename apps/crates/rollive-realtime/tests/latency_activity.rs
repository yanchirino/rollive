use rollive_realtime::LatencyActivity;

#[test]
fn follows_whether_outputs_are_active() {
    let mut activity = LatencyActivity::default();
    assert!(!activity.is_active());
    activity.set_active(true);
    activity.set_active(true);
    assert!(activity.is_active());
    activity.set_active(false);
    assert!(!activity.is_active());
    activity.set_active(true);
    drop(activity);
}
