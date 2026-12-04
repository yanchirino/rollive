use ffmpeg_next::{format, frame};
use rollive_media::{Picture, PlaneRows};
use rollive_setup::PlaneShape;

/// Frames kept around before an extra one is no longer worth keeping.
const FRAMES: usize = 4;

/// Frames pictures are copied into when they cannot be handed to libav in place, reused once
/// libav no longer references them.
#[allow(missing_debug_implementations, reason = "libav frames are not Debug")]
pub struct FramePool {
    pixel: format::Pixel,
    size: (u32, u32),
    frames: Vec<frame::Video>,
}

impl FramePool {
    pub fn new(pixel: format::Pixel, size: (u32, u32)) -> Self {
        Self {
            pixel,
            size,
            frames: Vec::with_capacity(FRAMES),
        }
    }

    /// A frame holding a copy of `picture`'s planes, laid out as `shapes`.
    pub fn copy_of(&mut self, picture: &dyn Picture, shapes: &[PlaneShape]) -> &mut frame::Video {
        let copy = self.writable();
        for (index, shape) in shapes.iter().enumerate() {
            let row = shape.row_bytes();
            let Some(PlaneRows { data, stride }) = picture.plane(index, row) else {
                continue;
            };
            let target_stride = copy.stride(index);
            let lines = data.chunks(stride.max(1)).take(shape.height as usize);
            for (line, out) in lines.zip(copy.data_mut(index).chunks_mut(target_stride)) {
                if let (Some(line), Some(out)) = (line.get(..row), out.get_mut(..row)) {
                    out.copy_from_slice(line);
                }
            }
        }
        copy
    }

    /// A frame nothing else references, ready to be written.
    fn writable(&mut self) -> &mut frame::Video {
        let free = self.frames.iter_mut().position(is_writable);
        let index = free.unwrap_or_else(|| {
            let fresh = frame::Video::new(self.pixel, self.size.0, self.size.1);
            if self.frames.len() < FRAMES {
                self.frames.push(fresh);
                self.frames.len() - 1
            } else {
                self.frames[0] = fresh;
                0
            }
        });
        &mut self.frames[index]
    }
}

fn is_writable(video: &mut frame::Video) -> bool {
    #[allow(unsafe_code, reason = "a read of the frame's own reference counts")]
    unsafe {
        ffmpeg_next::ffi::av_frame_is_writable(video.as_mut_ptr()) != 0
    }
}
