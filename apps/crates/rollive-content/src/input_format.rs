#![allow(
    unsafe_code,
    reason = "looking a demuxer up by name has no safe binding in this libav wrapper"
)]

use std::ffi::CString;

use ffmpeg_next::ffi;
use ffmpeg_next::format::format::Input;

/// The demuxer called `name`, when libav has it.
pub fn find_input_format(name: &str) -> Option<Input> {
    let name = CString::new(name).ok()?;
    // SAFETY: libav returns a static demuxer description or null.
    let found = unsafe { ffi::av_find_input_format(name.as_ptr()) };
    // SAFETY: demuxer descriptions live for the whole process.
    (!found.is_null()).then(|| unsafe { Input::wrap(found.cast_mut()) })
}
