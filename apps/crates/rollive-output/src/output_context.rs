#![allow(
    unsafe_code,
    reason = "this libav wrapper always opens a file, even for muxers that do their own I/O"
)]

use std::ffi::CString;
use std::ptr;

use ffmpeg_next::format::context::Output;
use ffmpeg_next::{Error, ffi};

/// An output context for `container` writing to `target`; muxers that do their own I/O (such as
/// WHIP) are left to open it themselves.
pub fn output_context(target: &str, container: &str) -> Result<Output, Error> {
    let target = CString::new(target).map_err(|_| Error::InvalidData)?;
    let container = CString::new(container).map_err(|_| Error::InvalidData)?;
    let mut context = ptr::null_mut();
    // SAFETY: both strings outlive the call and `context` is only used once allocated.
    unsafe {
        let code = ffi::avformat_alloc_output_context2(
            &raw mut context,
            ptr::null_mut(),
            container.as_ptr(),
            target.as_ptr(),
        );
        if code < 0 {
            return Err(Error::from(code));
        }
        let output = Output::wrap(context);
        let own_io = (*(*context).oformat).flags & ffi::AVFMT_NOFILE != 0;
        if !own_io {
            let code = ffi::avio_open(
                &raw mut (*context).pb,
                target.as_ptr(),
                ffi::AVIO_FLAG_WRITE,
            );
            if code < 0 {
                return Err(Error::from(code));
            }
        }
        Ok(output)
    }
}
