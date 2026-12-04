#![allow(
    unsafe_code,
    reason = "the scaler's colour space setter has no safe binding"
)]

use ffmpeg_next::ffi;
use ffmpeg_next::software::scaling;
use ffmpeg_next::util::color;

const UNITY: i32 = 1 << 16;
const FULL: i32 = 1;

/// Makes `scaler` read YUV with `space`'s coefficients at the given range and write full-range
/// RGB; the scaler would otherwise assume BT.601 at partial range for every file.
pub fn set_color_details(scaler: &mut scaling::Context, space: color::Space, full_range: bool) {
    let coefficients = match space {
        color::Space::BT709 => ffi::SWS_CS_ITU709,
        color::Space::BT2020NCL | color::Space::BT2020CL => ffi::SWS_CS_BT2020,
        _ => ffi::SWS_CS_DEFAULT,
    };
    // SAFETY: the scaler is valid and the coefficient tables are static.
    unsafe {
        let table = ffi::sws_getCoefficients(coefficients);
        ffi::sws_setColorspaceDetails(
            scaler.as_mut_ptr(),
            table,
            i32::from(full_range),
            table,
            FULL,
            0,
            UNITY,
            UNITY,
        );
    }
}
