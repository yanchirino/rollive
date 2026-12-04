#![cfg(target_os = "macos")]

use objc2_core_video::{
    CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType,
    CVPixelBufferGetWidth,
};
use rollive_media::{PixelBufferPool, SurfaceFormat};

const SIZE: (u32, u32) = (100, 50);
const LIMIT: usize = 16;
const ROW_ALIGNMENT: usize = 64;

#[test]
fn buffers_have_the_pool_size_format_and_aligned_rows() {
    for format in [SurfaceFormat::Nv12, SurfaceFormat::P010] {
        let pool = PixelBufferPool::new(SIZE, format).expect("pool");
        let buffer = pool.buffer().expect("free buffer");
        let pixels = buffer.pixel_buffer();
        assert_eq!(CVPixelBufferGetPixelFormatType(pixels), format.code());
        assert_eq!(CVPixelBufferGetWidth(pixels), SIZE.0 as usize);
        assert_eq!(CVPixelBufferGetHeight(pixels), SIZE.1 as usize);
        for plane in 0..2 {
            let stride = CVPixelBufferGetBytesPerRowOfPlane(pixels, plane);
            assert!(stride.is_multiple_of(ROW_ALIGNMENT));
        }
    }
}

#[test]
fn held_buffers_run_out_and_come_back_once_released() {
    let pool = PixelBufferPool::new(SIZE, SurfaceFormat::Nv12).expect("pool");
    let held: Vec<_> = std::iter::from_fn(|| pool.buffer())
        .take(LIMIT + 1)
        .collect();
    assert_eq!(held.len(), LIMIT);
    drop(held);
    assert!(pool.buffer().is_some());
}
