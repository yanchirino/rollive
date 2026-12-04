use rollive_setup::FrameRate;

/// The fastest the preview renders while nothing is sent out.
pub const IDLE_RATE: FrameRate = FrameRate::new(30, 1);

/// The rate the render loop ticks at: the canvas rate, capped at `IDLE_RATE` while idle.
pub fn tick_rate(canvas: FrameRate, idle: bool) -> FrameRate {
    if idle && canvas.as_f64() > IDLE_RATE.as_f64() {
        IDLE_RATE
    } else {
        canvas
    }
}
