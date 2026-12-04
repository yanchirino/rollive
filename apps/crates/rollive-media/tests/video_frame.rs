use rollive_media::{Frame, FramePixels, NV12_TO_RGB, PixelFormat, VideoFrame, chroma_size, f16};

fn frame(width: u32, height: u32, format: PixelFormat, bytes: Vec<u8>) -> VideoFrame {
    VideoFrame {
        width,
        height,
        format,
        pixels: FramePixels::Memory(bytes),
    }
}

#[test]
fn formats_know_their_size() {
    assert_eq!(PixelFormat::Rgba8.byte_len(3, 2), 24);
    assert_eq!(PixelFormat::Bgra8.byte_len(3, 2), 24);
    assert_eq!(PixelFormat::Rgba16Float.byte_len(3, 2), 48);
    assert_eq!(PixelFormat::Nv12.byte_len(3, 3), 9 + 2 * 4);
    assert_eq!(chroma_size(5, 4), (3, 2));
}

#[test]
fn rgba_pictures_become_frames_without_a_copy_and_back() {
    let picture = Frame::solid(0x1122_33ff);
    let frame = VideoFrame::from(picture.clone());
    assert_eq!(frame.format, PixelFormat::Rgba8);
    assert!(!frame.holds_surface());
    assert_eq!(frame.detached().as_ref(), Some(&frame));
    assert_eq!(frame.to_rgba(), Some(picture));
}

#[test]
fn bgra_swaps_into_rgba() {
    let rgba = frame(1, 1, PixelFormat::Bgra8, vec![3, 2, 1, 4]).to_rgba();
    assert_eq!(rgba.map(|f| f.rgba), Some(vec![1, 2, 3, 4]));
}

#[test]
fn nv12_converts_with_bt709_video_range() {
    let pixel = |y, cb, cr| {
        let mut bytes = vec![y; 4];
        bytes.extend([cb, cr]);
        frame(2, 2, PixelFormat::Nv12, bytes)
            .to_rgba()
            .unwrap()
            .rgba[..4]
            .to_vec()
    };
    assert_eq!(pixel(16, 128, 128), [0, 0, 0, 255]);
    assert_eq!(pixel(235, 128, 128), [255, 255, 255, 255]);
    let red = pixel(63, 102, 240);
    assert!(red[0] >= 253 && red[1] <= 2 && red[2] <= 2);
    assert!((NV12_TO_RGB[0][0] - 255.0 / 219.0).abs() < 1e-6);
}

#[test]
fn half_floats_encode_to_srgb_and_clip_above_white() {
    let bytes = [0.5, 0.0, 2.0, 1.0]
        .into_iter()
        .flat_map(|v| f16::from_f32(v).to_le_bytes())
        .collect();
    let rgba = frame(1, 1, PixelFormat::Rgba16Float, bytes).to_rgba();
    assert_eq!(rgba.map(|f| f.rgba), Some(vec![188, 0, 255, 255]));
}

#[test]
fn frames_shorter_than_their_size_do_not_convert() {
    assert_eq!(frame(2, 2, PixelFormat::Nv12, vec![0; 3]).to_rgba(), None);
}
