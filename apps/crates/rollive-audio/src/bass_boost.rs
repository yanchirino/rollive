use crate::biquad::Biquad;
use crate::dynamics::{Curve, Dynamics};

/// How the low band is squashed before it is mixed back.
#[derive(Debug, Clone, Copy)]
pub struct Squash {
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
}

/// Low band, compressed hard and mixed back under the original for steady low-end weight.
#[derive(Debug, Clone)]
pub struct BassBoost {
    band: Biquad,
    squash: Dynamics,
    amount: f32,
}

impl BassBoost {
    pub fn new(frequency: f32, amount: f32, squash: Squash, rate: u32) -> Self {
        let curve = Curve::Compress {
            threshold_db: squash.threshold_db,
            ratio: squash.ratio,
        };
        Self {
            band: Biquad::low_pass(frequency, rate),
            squash: Dynamics::new(
                curve,
                squash.attack_ms,
                squash.release_ms,
                squash.makeup_db,
                rate,
            ),
            amount: amount.clamp(0.0, 1.0),
        }
    }

    pub fn process(&mut self, stereo: &mut [f32]) {
        let mut low = stereo.to_vec();
        self.band.process(&mut low);
        self.squash.process(&mut low);
        for (sample, low) in stereo.iter_mut().zip(low) {
            *sample += self.amount * low;
        }
    }
}
