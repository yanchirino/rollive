use crate::biquad::Biquad;

/// Adds even harmonics of the highs: the band above `frequency` is full-wave rectified (which
/// doubles its frequencies at a level proportional to the input) and high-passed again to drop
/// the DC and low products before mixing.
#[derive(Debug, Clone)]
pub struct Exciter {
    band: Biquad,
    clean: Biquad,
    amount: f32,
}

impl Exciter {
    pub fn new(frequency: f32, amount: f32, rate: u32) -> Self {
        Self {
            band: Biquad::high_pass(frequency, rate),
            clean: Biquad::high_pass(frequency, rate),
            amount: amount.clamp(0.0, 1.0),
        }
    }

    pub fn process(&mut self, stereo: &mut [f32]) {
        for frame in stereo.as_chunks_mut::<2>().0 {
            for (channel, sample) in frame.iter_mut().enumerate() {
                let band = self.band.tick(channel, *sample);
                let harmonics = self.clean.tick(channel, band.abs());
                *sample += self.amount * harmonics;
            }
        }
    }
}
