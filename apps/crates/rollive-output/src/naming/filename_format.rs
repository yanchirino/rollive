use chrono::{DateTime, TimeZone};
use rollive_setup::ColorFormat;

use super::filename_context::FilenameContext;

/// Shorthands mapped to `strftime`, then the `strftime` specifiers passed through as they are.
const SPECIFIERS: [(&str, &str); 23] = [
    ("%CCYY", "%Y"),
    ("%YY", "%y"),
    ("%MM", "%m"),
    ("%DD", "%d"),
    ("%hh", "%H"),
    ("%mm", "%M"),
    ("%ss", "%S"),
    ("%%", "%%"),
    ("%a", "%a"),
    ("%A", "%A"),
    ("%b", "%b"),
    ("%B", "%B"),
    ("%d", "%d"),
    ("%H", "%H"),
    ("%I", "%I"),
    ("%m", "%m"),
    ("%M", "%M"),
    ("%p", "%p"),
    ("%S", "%S"),
    ("%y", "%y"),
    ("%Y", "%Y"),
    ("%z", "%z"),
    ("%Z", "%Z"),
];
const FPS: &str = "%FPS";
const CANVAS: &str = "%CRES";
const OUTPUT: &str = "%ORES";
const VIDEO_FORMAT: &str = "%VF";
const UNIX_SECONDS: &str = "%s";
const MAX_LEN: usize = 255;
const SPACE: char = ' ';
const UNDERSCORE: char = '_';

/// Expands `format` at `now`: date and time shorthands, `%FPS`, `%CRES`, `%ORES`, `%VF`, `%s`
/// and plain `strftime` specifiers; any other `%` is dropped. Without `allow_spaces`, spaces
/// become underscores. No extension is added.
pub fn format_filename<Tz: TimeZone>(
    format: &str,
    allow_spaces: bool,
    context: &FilenameContext,
    now: &DateTime<Tz>,
) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let mut out = String::with_capacity(format.len() + 16);
    let mut rest = format;
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some((spec, strftime)) = SPECIFIERS.iter().find(|(s, _)| rest.starts_with(s)) {
            out.push_str(&now.format(strftime).to_string());
            rest = &rest[spec.len()..];
        } else if let Some((spec, value)) = video_specifier(rest, context, now.timestamp()) {
            out.push_str(&value);
            rest = &rest[spec.len()..];
        } else {
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    if !allow_spaces {
        out = out.replace(SPACE, &UNDERSCORE.to_string());
    }
    let mut end = out.len().min(MAX_LEN);
    while !out.is_char_boundary(end) {
        end -= 1;
    }
    out.truncate(end);
    out
}

fn video_specifier(
    rest: &str,
    context: &FilenameContext,
    unix: i64,
) -> Option<(&'static str, String)> {
    let rate = context.rate.sanitized();
    let value = if rest.starts_with(FPS) {
        let fps = if rate.den <= 1 {
            rate.num.to_string()
        } else {
            format!("{:.2}", rate.as_f64())
        };
        (FPS, fps)
    } else if rest.starts_with(CANVAS) {
        (CANVAS, format!("{}x{}", context.base.0, context.base.1))
    } else if rest.starts_with(OUTPUT) {
        (OUTPUT, format!("{}x{}", context.output.0, context.output.1))
    } else if rest.starts_with(VIDEO_FORMAT) {
        (VIDEO_FORMAT, format_name(context.format).to_string())
    } else if rest.starts_with(UNIX_SECONDS) {
        (UNIX_SECONDS, unix.to_string())
    } else {
        return None;
    };
    Some(value)
}

fn format_name(format: ColorFormat) -> &'static str {
    match format {
        ColorFormat::Nv12 => "NV12",
        ColorFormat::I420 => "I420",
        ColorFormat::I444 => "I444",
        ColorFormat::P010 => "P010",
        ColorFormat::I010 => "I010",
        ColorFormat::P216 => "P216",
        ColorFormat::P416 => "P416",
        ColorFormat::Rgb => "BGRA",
    }
}
