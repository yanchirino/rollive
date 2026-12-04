use rollive_media::units::STEREO;

use crate::decibels::{SILENCE_DB, amplitude_to_db};

/// Points read between two samples by the true-peak detector, so it sees five per sample.
const TRUE_PEAK_STEPS: [f32; 4] = [0.2, 0.4, 0.6, 0.8];

/// Peak and RMS per stereo channel of a block, in dBFS, floored at [`SILENCE_DB`] for display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Level {
    pub peak_db: [f32; STEREO],
    pub rms_db: [f32; STEREO],
}

impl Level {
    /// `true_peak` also reads between samples, catching peaks a sample-exact reading misses.
    pub fn measure(stereo: &[f32], true_peak: bool) -> Self {
        let mut peak_db = [SILENCE_DB; STEREO];
        let mut rms_db = [SILENCE_DB; STEREO];
        for channel in 0..STEREO {
            let samples: Vec<f32> = stereo
                .iter()
                .skip(channel)
                .step_by(STEREO)
                .copied()
                .collect();
            if samples.is_empty() {
                continue;
            }
            let peak = if true_peak {
                true_peak_of(&samples)
            } else {
                sample_peak(&samples)
            };
            #[allow(
                clippy::cast_precision_loss,
                reason = "blocks are far below 2^24 samples"
            )]
            let mean_square = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
            peak_db[channel] = amplitude_to_db(peak).max(SILENCE_DB);
            rms_db[channel] = amplitude_to_db(mean_square.sqrt()).max(SILENCE_DB);
        }
        Self { peak_db, rms_db }
    }
}

/// Loudest absolute sample of each channel, linear.
pub fn channel_peaks(stereo: &[f32]) -> [f32; STEREO] {
    let mut peaks = [0.0_f32; STEREO];
    for frame in stereo.as_chunks::<STEREO>().0 {
        for (peak, sample) in peaks.iter_mut().zip(frame) {
            *peak = peak.max(sample.abs());
        }
    }
    peaks
}

fn sample_peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |m, s| m.max(s.abs()))
}

/// Catmull-Rom interpolation between each pair of samples.
fn true_peak_of(samples: &[f32]) -> f32 {
    let at = |i: isize| {
        let last = samples.len() - 1;
        samples[i
            .clamp(0, isize::try_from(last).unwrap_or(isize::MAX))
            .cast_unsigned()]
    };
    let mut peak = sample_peak(samples);
    for i in 0..samples.len().saturating_sub(1) {
        let i = isize::try_from(i).unwrap_or(isize::MAX);
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for t in TRUE_PEAK_STEPS {
            let value = 0.5
                * (2.0 * p1
                    + (p2 - p0) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
                    + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t);
            peak = peak.max(value.abs());
        }
    }
    peak
}
