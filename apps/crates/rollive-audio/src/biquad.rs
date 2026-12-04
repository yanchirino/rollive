use std::f32::consts::{FRAC_1_SQRT_2, PI};

/// Highest usable corner as a share of Nyquist; the formulas break down at Nyquist itself.
const MAX_NYQUIST_SHARE: f32 = 0.95;
const SHELF_SLOPE_ALPHA: f32 = std::f32::consts::SQRT_2;

/// Second-order filter (RBJ cookbook) with independent state per stereo channel.
#[derive(Debug, Clone)]
pub struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    state: [[f32; 4]; 2],
}

struct Shape {
    cos: f32,
    alpha: f32,
}

fn shape(frequency: f32, q: f32, rate: u32) -> Shape {
    #[allow(
        clippy::cast_precision_loss,
        reason = "sample rates are far below 2^24"
    )]
    let rate = rate as f32;
    let frequency = frequency.clamp(1.0, rate / 2.0 * MAX_NYQUIST_SHARE);
    let w0 = 2.0 * PI * frequency / rate;
    Shape {
        cos: w0.cos(),
        alpha: w0.sin() / (2.0 * q),
    }
}

fn amplitude(db: f32) -> f32 {
    10_f32.powf(db / 40.0)
}

impl Biquad {
    fn normalized(b: [f32; 3], a: [f32; 3]) -> Self {
        Self {
            b: [b[0] / a[0], b[1] / a[0], b[2] / a[0]],
            a: [a[1] / a[0], a[2] / a[0]],
            state: [[0.0; 4]; 2],
        }
    }

    pub fn high_pass(frequency: f32, rate: u32) -> Self {
        let Shape { cos, alpha } = shape(frequency, FRAC_1_SQRT_2, rate);
        let edge = f32::midpoint(1.0, cos);
        Self::normalized(
            [edge, -(1.0 + cos), edge],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    pub fn low_pass(frequency: f32, rate: u32) -> Self {
        let Shape { cos, alpha } = shape(frequency, FRAC_1_SQRT_2, rate);
        let edge = (1.0 - cos) / 2.0;
        Self::normalized(
            [edge, 1.0 - cos, edge],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    pub fn peaking(frequency: f32, q: f32, db: f32, rate: u32) -> Self {
        let Shape { cos, alpha } = shape(frequency, q, rate);
        let a = amplitude(db);
        Self::normalized(
            [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
            [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a],
        )
    }

    pub fn low_shelf(frequency: f32, db: f32, rate: u32) -> Self {
        let Shape { cos, alpha } = shape(frequency, SHELF_SLOPE_ALPHA, rate);
        let a = amplitude(db);
        let k = 2.0 * a.sqrt() * alpha;
        Self::normalized(
            [
                a * ((a + 1.0) - (a - 1.0) * cos + k),
                2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
                a * ((a + 1.0) - (a - 1.0) * cos - k),
            ],
            [
                (a + 1.0) + (a - 1.0) * cos + k,
                -2.0 * ((a - 1.0) + (a + 1.0) * cos),
                (a + 1.0) + (a - 1.0) * cos - k,
            ],
        )
    }

    pub fn high_shelf(frequency: f32, db: f32, rate: u32) -> Self {
        let Shape { cos, alpha } = shape(frequency, SHELF_SLOPE_ALPHA, rate);
        let a = amplitude(db);
        let k = 2.0 * a.sqrt() * alpha;
        Self::normalized(
            [
                a * ((a + 1.0) + (a - 1.0) * cos + k),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
                a * ((a + 1.0) + (a - 1.0) * cos - k),
            ],
            [
                (a + 1.0) - (a - 1.0) * cos + k,
                2.0 * ((a - 1.0) - (a + 1.0) * cos),
                (a + 1.0) - (a - 1.0) * cos - k,
            ],
        )
    }

    pub fn tick(&mut self, channel: usize, x: f32) -> f32 {
        let [x1, x2, y1, y2] = self.state[channel];
        let y = self.b[0] * x + self.b[1] * x1 + self.b[2] * x2 - self.a[0] * y1 - self.a[1] * y2;
        self.state[channel] = [x, x1, y, y1];
        y
    }

    /// Filters interleaved stereo in place.
    pub fn process(&mut self, stereo: &mut [f32]) {
        for frame in stereo.as_chunks_mut::<2>().0 {
            frame[0] = self.tick(0, frame[0]);
            frame[1] = self.tick(1, frame[1]);
        }
    }
}
