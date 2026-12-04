use rollive_capture::{
    ResizeTracker, WindowInfo, minimum_frame_interval, window_list, window_pixels,
};

#[test]
fn window_pixels_follow_the_frame_info() {
    assert_eq!(window_pixels((800.0, 600.0), 1.0, 2.0), (1600, 1200));
    assert_eq!(window_pixels((800.0, 600.0), 2.0, 2.0), (800, 600));
    assert_eq!(window_pixels((800.0, 600.0), 0.0, 1.0), (800, 600));
    assert_eq!(window_pixels((0.0, f64::NAN), 1.0, 1.0), (1, 1));
}

#[test]
fn the_tracker_reports_only_real_size_changes() {
    let mut tracker = ResizeTracker::new((1920, 1080));
    assert_eq!(tracker.observe((1920, 1080)), None);
    assert_eq!(tracker.observe((1280, 720)), Some((1280, 720)));
    assert_eq!(tracker.observe((1280, 720)), None);
}

#[test]
fn capture_runs_at_nine_tenths_of_the_canvas_frame_interval() {
    assert_eq!(minimum_frame_interval((60, 1)), (9, 600));
    assert_eq!(minimum_frame_interval((30_000, 1001)), (9009, 300_000));
    assert_eq!(minimum_frame_interval((0, 0)), (9, 10));
}

#[test]
fn windows_are_sorted_by_app_then_title_and_untitled_ones_are_optional() {
    let window = |app: &str, title: &str| WindowInfo {
        id: format!("{app}{title}"),
        title: title.into(),
        app: app.into(),
    };
    let raw = vec![
        window("safari", "b"),
        window("Finder", ""),
        window("Safari", "A"),
        window("finder", "Descargas"),
    ];
    let titles: Vec<String> = window_list(raw.clone(), false)
        .into_iter()
        .map(|w| format!("{}/{}", w.app, w.title))
        .collect();
    assert_eq!(titles, ["finder/Descargas", "Safari/A", "safari/b"]);
    assert_eq!(window_list(raw, true).len(), 4);
}

#[test]
fn screen_captures_show_the_cursor_hide_rollive_and_stay_sdr_by_default() {
    let options = rollive_capture::ScreenOptions::default();
    assert!(options.show_cursor && options.hide_rollive && !options.hdr);
    assert_eq!(options.frame_rate, (60, 1));
}
