use rollive_media::{Frame, bgra_to_rgba};

#[test]
fn swaps_channels_and_drops_row_padding() {
    let src = [
        1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 9, 10, 11, 12, 13, 14, 15, 16, 0, 0,
    ];
    let frame = bgra_to_rgba(&src, 2, 2, 10);
    assert_eq!(
        frame.rgba,
        [3, 2, 1, 4, 7, 6, 5, 8, 11, 10, 9, 12, 15, 14, 13, 16]
    );
    assert_eq!((frame.width, frame.height), (2, 2));
}

#[test]
fn solid_is_one_pixel() {
    assert_eq!(Frame::solid(0x1122_33ff).rgba, [0x11, 0x22, 0x33, 0xff]);
}
