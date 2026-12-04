use std::ffi::c_void;
use std::sync::Arc;

use ffmpeg_next::ffi::{AV_BUFFER_FLAG_READONLY, av_buffer_create};
use ffmpeg_next::{format, frame};
use rollive_media::{Picture, PlaneRows};
use rollive_setup::PlaneShape;

/// The widest SIMD alignment libavcodec may assume for plane pointers and line sizes.
const ALIGN: usize = 64;

/// `picture` as a frame reading its planes where they are; each plane's buffer keeps the
/// picture alive until libav drops its last reference. `None` when a plane is not laid out the
/// way libavcodec expects, so it has to be copied.
pub fn borrowed_frame(
    picture: &Arc<dyn Picture>,
    pixel: format::Pixel,
    shapes: &[PlaneShape],
) -> Option<frame::Video> {
    let planes: Vec<PlaneRows<'_>> = shapes
        .iter()
        .enumerate()
        .map(|(index, shape)| {
            picture
                .plane(index, shape.row_bytes())
                .filter(|plane| fits(plane, *shape))
        })
        .collect::<Option<_>>()?;
    let (width, height) = picture.size();
    let mut video = frame::Video::empty();
    video.set_format(pixel);
    video.set_width(width);
    video.set_height(height);
    for (index, plane) in planes.iter().enumerate() {
        let linesize = i32::try_from(plane.stride).ok()?;
        let owner = Box::into_raw(Box::new(Arc::clone(picture))).cast::<c_void>();
        #[allow(
            unsafe_code,
            reason = "the buffer is read-only and owns a picture handle that outlives every \
                      reference libav takes; the frame frees it when it is dropped"
        )]
        unsafe {
            let data = plane.data.as_ptr().cast_mut();
            let buffer = av_buffer_create(
                data,
                plane.data.len(),
                Some(release),
                owner,
                AV_BUFFER_FLAG_READONLY,
            );
            if buffer.is_null() {
                release(owner, data);
                return None;
            }
            let raw = video.as_mut_ptr();
            (*raw).buf[index] = buffer;
            (*raw).data[index] = data;
            (*raw).linesize[index] = linesize;
        }
    }
    Some(video)
}

fn fits(plane: &PlaneRows<'_>, shape: PlaneShape) -> bool {
    let rows = shape.height as usize;
    plane.stride.is_multiple_of(ALIGN)
        && (plane.data.as_ptr() as usize).is_multiple_of(ALIGN)
        && plane.stride >= shape.row_bytes()
        && plane.data.len() >= plane.stride * rows.saturating_sub(1) + shape.row_bytes()
}

#[allow(
    unsafe_code,
    reason = "`opaque` is the boxed picture handle leaked for this buffer"
)]
pub(super) unsafe extern "C" fn release(opaque: *mut c_void, _data: *mut u8) {
    drop(unsafe { Box::from_raw(opaque.cast::<Arc<dyn Picture>>()) });
}
