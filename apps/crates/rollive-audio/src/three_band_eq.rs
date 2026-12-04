use std::f32::consts::PI;

use crate::decibels::db_to_amplitude;

const LOW_HZ: f32 = 800.0;
const HIGH_HZ: f32 = 5000.0;
/// Keeps the one-pole chains out of denormal territory on silence.
const EPSILON: f32 = 1.0 / 4_294_967_295.0;

#[derive(Debug, Clone, Copy, Default)]
struct Bands {
    low: [f32; 4],
    high: [f32; 4],
    history: [f32; 3],
}

/// Three-band EQ split by two four-pole low-pass chains at 800 Hz and 5 kHz; the mid band is
/// what remains, so flat gains return the input delayed by three samples.
#[derive(Debug, Clone)]
pub struct ThreeBandEq {
    low_coefficient: f32,
    high_coefficient: f32,
    gains: [f32; 3],
    channels: [Bands; 2],
}

impl ThreeBandEq {
    #[allow(
        clippy::cast_precision_loss,
        reason = "sample rates are far below 2^24"
    )]
    pub fn new(low_db: f32, mid_db: f32, high_db: f32, rate: u32) -> Self {
        let coefficient = |hz: f32| 2.0 * (PI * hz / rate as f32).sin();
        Self {
            low_coefficient: coefficient(LOW_HZ),
            high_coefficient: coefficient(HIGH_HZ),
            gains: [low_db, mid_db, high_db].map(|db| db_to_amplitude(db.clamp(-20.0, 20.0))),
            channels: [Bands::default(); 2],
        }
    }

    pub fn process(&mut self, stereo: &mut [f32]) {
        for frame in stereo.as_chunks_mut::<2>().0 {
            for (sample, bands) in frame.iter_mut().zip(&mut self.channels) {
                let low = chain(&mut bands.low, self.low_coefficient, *sample);
                let high_pass = chain(&mut bands.high, self.high_coefficient, *sample);
                let delayed = bands.history[2];
                let high = delayed - high_pass;
                let mid = delayed - (high + low);
                bands.history = [*sample, bands.history[0], bands.history[1]];
                *sample = low * self.gains[0] + mid * self.gains[1] + high * self.gains[2];
            }
        }
    }
}

fn chain(poles: &mut [f32; 4], coefficient: f32, input: f32) -> f32 {
    poles[0] += coefficient * (input - poles[0]) + EPSILON;
    for i in 1..4 {
        poles[i] += coefficient * (poles[i - 1] - poles[i]);
    }
    poles[3]
}
