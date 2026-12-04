mod support;

use rollive_media::{FramePixels, PixelFormat, VideoFrame, f16};
use rollive_render::{Canvas, Compositor, Gpu, ItemFades, compose};
use rollive_scene::{SceneCollection, SourceId, SourceKind};
use support::pixel;

const SIZE: (u32, u32) = (64, 32);
const RED: [u8; 4] = [255, 0, 0, 255];

fn scene_with_source() -> (SceneCollection, SourceId) {
    let mut scenes = SceneCollection::new("A");
    let id = scenes
        .add_source(scenes.program, "cam", SourceKind::color())
        .unwrap();
    (scenes, id)
}

fn shown(frame: &VideoFrame) -> [u8; 4] {
    let (scenes, id) = scene_with_source();
    let mut c = Compositor::new(Gpu::headless().expect("gpu available"), SIZE);
    c.set_frame(id, frame);
    assert_eq!(c.source_sizes(), [(id, SIZE)]);
    let draws = compose(&scenes, scenes.program, SIZE, &ItemFades::default()).draws;
    c.render(Canvas::Program, &draws);
    pixel(&mut c, Canvas::Program, 10, 10)
}

fn filled(format: PixelFormat, texel: &[u8]) -> VideoFrame {
    VideoFrame {
        width: SIZE.0,
        height: SIZE.1,
        format,
        pixels: FramePixels::Memory(texel.repeat((SIZE.0 * SIZE.1) as usize)),
    }
}

fn nv12(y: u8, cb: u8, cr: u8) -> VideoFrame {
    let pixels = (SIZE.0 * SIZE.1) as usize;
    let mut bytes = vec![y; pixels];
    bytes.extend([cb, cr].repeat(pixels / 4));
    VideoFrame {
        width: SIZE.0,
        height: SIZE.1,
        format: PixelFormat::Nv12,
        pixels: FramePixels::Memory(bytes),
    }
}

fn near(actual: [u8; 4], expected: [u8; 4]) -> bool {
    actual.iter().zip(expected).all(|(a, e)| a.abs_diff(e) <= 2)
}

#[test]
fn bgra_frames_show_their_colour_without_a_cpu_swizzle() {
    assert_eq!(shown(&filled(PixelFormat::Bgra8, &[0, 0, 255, 255])), RED);
}

#[test]
fn rgba_frames_take_the_plain_upload() {
    assert_eq!(shown(&filled(PixelFormat::Rgba8, &RED)), RED);
}

#[test]
fn nv12_frames_convert_on_the_gpu_with_the_video_range_matrix() {
    assert!(near(shown(&nv12(63, 102, 240)), RED));
    assert!(near(shown(&nv12(235, 128, 128)), [255, 255, 255, 255]));
    assert!(near(shown(&nv12(16, 128, 128)), [0, 0, 0, 255]));
}

#[test]
fn half_float_frames_keep_linear_light() {
    let texel = |v: f32| f16::from_f32(v).to_le_bytes();
    let half: Vec<u8> = [0.5, 0.0, 1.0, 1.0].into_iter().flat_map(texel).collect();
    assert!(near(
        shown(&filled(PixelFormat::Rgba16Float, &half)),
        [188, 0, 255, 255]
    ));
}

#[test]
fn short_frames_leave_the_picture_empty() {
    let mut frame = filled(PixelFormat::Bgra8, &[0, 0, 255, 255]);
    frame.pixels = FramePixels::Memory(vec![0; 4]);
    assert_eq!(shown(&frame), [0, 0, 0, 255]);
}

#[test]
fn a_new_format_replaces_the_source_texture() {
    let (scenes, id) = scene_with_source();
    let mut c = Compositor::new(Gpu::headless().expect("gpu available"), SIZE);
    c.set_frame(id, &filled(PixelFormat::Rgba8, &[0, 0, 255, 255]));
    c.set_frame(id, &nv12(63, 102, 240));
    let draws = compose(&scenes, scenes.program, SIZE, &ItemFades::default()).draws;
    c.render(Canvas::Program, &draws);
    assert!(near(pixel(&mut c, Canvas::Program, 3, 3), RED));
    c.retain_sources(&[]);
    c.clear_source(id);
    assert_eq!(c.source_sizes(), []);
}

#[cfg(target_os = "macos")]
mod iosurface {
    #![allow(unsafe_code)]

    use std::ptr::NonNull;

    use objc2_core_foundation::{CFDictionary, CFGetRetainCount, CFRetained, CFString, CFType};
    use objc2_core_video::{
        CVPixelBuffer, CVPixelBufferCreate, CVPixelBufferGetBaseAddressOfPlane,
        CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetPlaneCount,
        CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
        kCVPixelBufferIOSurfacePropertiesKey, kCVPixelFormatType_32BGRA,
        kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, kCVReturnSuccess,
    };
    use rollive_media::{PixelFormat, pixel_buffer_frame};
    use rollive_render::{Compositor, Gpu};

    use super::{RED, SIZE, near, scene_with_source, shown};

    /// An IOSurface-backed buffer of `format` whose every row of plane `i` repeats `texels[i]`.
    fn surface_buffer(format: u32, texels: &[&[u8]]) -> CFRetained<CVPixelBuffer> {
        let properties = CFDictionary::<CFString, CFType>::empty();
        let key = unsafe { kCVPixelBufferIOSurfacePropertiesKey };
        let attributes = CFDictionary::<CFString, CFType>::from_slices(&[key], &[&properties]);
        let mut out = std::ptr::null_mut();
        let created = unsafe {
            CVPixelBufferCreate(
                None,
                SIZE.0 as usize,
                SIZE.1 as usize,
                format,
                Some(attributes.as_opaque()),
                NonNull::from(&mut out),
            )
        };
        assert_eq!(created, kCVReturnSuccess);
        let buffer = unsafe { CFRetained::from_raw(NonNull::new(out).unwrap()) };
        let flags = CVPixelBufferLockFlags::empty();
        assert_eq!(
            unsafe { CVPixelBufferLockBaseAddress(&buffer, flags) },
            kCVReturnSuccess
        );
        let planes = CVPixelBufferGetPlaneCount(&buffer).max(1);
        for (plane, texel) in texels.iter().enumerate().take(planes) {
            let base = CVPixelBufferGetBaseAddressOfPlane(&buffer, plane).cast::<u8>();
            let base = if base.is_null() {
                objc2_core_video::CVPixelBufferGetBaseAddress(&buffer).cast::<u8>()
            } else {
                base
            };
            let stride = match CVPixelBufferGetBytesPerRowOfPlane(&buffer, plane) {
                0 => objc2_core_video::CVPixelBufferGetBytesPerRow(&buffer),
                stride => stride,
            };
            let rows = if plane == 0 { SIZE.1 } else { SIZE.1 / 2 };
            let bytes = unsafe { std::slice::from_raw_parts_mut(base, stride * rows as usize) };
            for row in bytes.chunks_mut(stride) {
                for (byte, value) in row.iter_mut().zip(texel.iter().cycle()) {
                    *byte = *value;
                }
            }
        }
        unsafe { CVPixelBufferUnlockBaseAddress(&buffer, flags) };
        buffer
    }

    #[test]
    fn bgra_surfaces_are_sampled_in_place() {
        let buffer = surface_buffer(kCVPixelFormatType_32BGRA, &[&[0, 0, 255, 255]]);
        let frame = pixel_buffer_frame(&buffer).expect("readable format");
        assert!(frame.holds_surface());
        assert_eq!(frame.format, PixelFormat::Bgra8);
        assert_eq!(shown(&frame), RED);
        let copy = frame.detached().expect("readable surface");
        assert!(!copy.holds_surface());
        assert_eq!(copy.to_rgba().unwrap().rgba[..4], RED);
    }

    #[test]
    fn nv12_surfaces_convert_from_both_planes() {
        let buffer = surface_buffer(
            kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
            &[&[63], &[102, 240]],
        );
        let frame = pixel_buffer_frame(&buffer).expect("readable format");
        assert_eq!(frame.format, PixelFormat::Nv12);
        assert!(near(shown(&frame), RED));
        assert_eq!(
            frame.bytes().unwrap().len(),
            PixelFormat::Nv12.byte_len(SIZE.0, SIZE.1)
        );
    }

    #[test]
    fn the_surface_stays_retained_until_the_gpu_is_done() {
        let buffer = surface_buffer(kCVPixelFormatType_32BGRA, &[&[0, 0, 255, 255]]);
        let retains = || CFGetRetainCount(Some(&buffer));
        let alone = retains();
        let (_, id) = scene_with_source();
        let mut c = Compositor::new(Gpu::headless().expect("gpu available"), SIZE);
        let frame = pixel_buffer_frame(&buffer).expect("readable format");
        c.set_frame(id, &frame);
        drop(frame);
        assert!(retains() > alone);
        c.end_frame();
        c.gpu()
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
        assert_eq!(retains(), alone);
    }
}
