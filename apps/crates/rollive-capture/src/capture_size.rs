/// Pixel size of a captured window: its content rectangle in points, divided by the capture's
/// points-to-pixels ratio and multiplied by the display scale, as the frame info reports them.
pub fn window_pixels(content: (f64, f64), content_scale: f64, scale_factor: f64) -> (u32, u32) {
    let points_to_pixels = if content_scale > 0.0 {
        content_scale
    } else {
        1.0
    };
    let side = |v: f64| {
        let pixels = (v / points_to_pixels * scale_factor).round();
        if pixels.is_finite() && pixels > 0.0 {
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "finite, positive and rounded just above"
            )]
            let pixels = pixels.min(f64::from(u32::MAX)) as u32;
            pixels
        } else {
            1
        }
    };
    (side(content.0), side(content.1))
}

/// Remembers the size the stream is configured for and reports when a frame asks for another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResizeTracker {
    current: (u32, u32),
}

impl ResizeTracker {
    pub fn new(current: (u32, u32)) -> Self {
        Self { current }
    }

    pub fn observe(&mut self, size: (u32, u32)) -> Option<(u32, u32)> {
        (size != self.current).then(|| {
            self.current = size;
            size
        })
    }
}

/// Shortest time between captured frames: 0.9 of the canvas frame interval, so capture keeps up
/// with the canvas without producing frames it would drop. Returned as `(value, timescale)`.
pub fn minimum_frame_interval(frame_rate: (u32, u32)) -> (i64, i32) {
    let (num, den) = (frame_rate.0.max(1), frame_rate.1.max(1));
    let timescale = i32::try_from(u64::from(num) * 10).unwrap_or(i32::MAX);
    (i64::from(den) * 9, timescale)
}
