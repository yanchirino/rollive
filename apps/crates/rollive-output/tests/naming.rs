use chrono::{FixedOffset, TimeZone};
use rollive_output::{FilenameContext, format_filename};
use rollive_setup::{ColorFormat, DEFAULT_FILENAME_FORMAT, FrameRate};

fn context(rate: FrameRate) -> FilenameContext {
    FilenameContext {
        rate,
        base: (2560, 1440),
        output: (1920, 1080),
        format: ColorFormat::P010,
    }
}

fn name(format: &str, spaces: bool, rate: FrameRate) -> String {
    let at = FixedOffset::east_opt(3600)
        .unwrap()
        .with_ymd_and_hms(2026, 3, 7, 9, 5, 4)
        .unwrap();
    format_filename(format, spaces, &context(rate), &at)
}

#[test]
fn the_default_format_is_date_and_time() {
    let rate = FrameRate::new(30, 1);
    assert_eq!(
        name(DEFAULT_FILENAME_FORMAT, true, rate),
        "2026-03-07 09-05-04"
    );
    assert_eq!(
        name(DEFAULT_FILENAME_FORMAT, false, rate),
        "2026-03-07_09-05-04"
    );
}

#[test]
fn every_specifier_expands() {
    let rate = FrameRate::new(30, 1);
    let cases = [
        ("%CCYY", "2026"),
        ("%YY", "26"),
        ("%MM", "03"),
        ("%DD", "07"),
        ("%hh", "09"),
        ("%mm", "05"),
        ("%ss", "04"),
        ("%%", "%"),
        ("%a", "Sat"),
        ("%A", "Saturday"),
        ("%b", "Mar"),
        ("%B", "March"),
        ("%d", "07"),
        ("%H", "09"),
        ("%I", "09"),
        ("%m", "03"),
        ("%M", "05"),
        ("%p", "AM"),
        ("%S", "04"),
        ("%y", "26"),
        ("%Y", "2026"),
        ("%z", "+0100"),
        ("%FPS", "30"),
        ("%CRES", "2560x1440"),
        ("%ORES", "1920x1080"),
        ("%VF", "P010"),
        ("%s", "1772870704"),
        ("%q", "q"),
    ];
    for (format, expected) in cases {
        assert_eq!(name(format, true, rate), expected, "{format}");
    }
    assert_ne!(name("%Z", true, rate), "");
    assert_eq!(name("%FPS", true, FrameRate::new(30_000, 1001)), "29.97");
    assert_eq!(name(&"a".repeat(300), true, rate).len(), 255);
}
