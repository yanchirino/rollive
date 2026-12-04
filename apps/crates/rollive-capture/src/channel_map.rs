use rollive_media::units::STEREO;

/// Converts one block of interleaved samples with `channels` channels to stereo: either mixing
/// every channel down (mono to both sides, more than two split by even and odd channels), or
/// taking each output channel from `map` — the input channel index, or silence when negative
/// or past the device's channels. An empty map takes the first two channels. Lazy and
/// allocation free, so a device callback can stream it straight into its ring.
pub fn to_stereo<'a>(
    input: &'a [f32],
    channels: u16,
    downmix: bool,
    map: &'a [i32],
) -> impl Iterator<Item = f32> + 'a {
    let channels = usize::from(channels.max(1));
    input.chunks_exact(channels).flat_map(move |frame| {
        if downmix {
            mix_down(frame)
        } else {
            [pick(frame, map, 0), pick(frame, map, 1)]
        }
    })
}

fn mix_down(frame: &[f32]) -> [f32; STEREO] {
    match frame {
        [mono] => [*mono, *mono],
        [left, right] => [*left, *right],
        _ => {
            let side = |parity: usize| {
                let (sum, count) = frame
                    .iter()
                    .skip(parity)
                    .step_by(STEREO)
                    .fold((0.0, 0_u16), |(sum, count), s| (sum + s, count + 1));
                sum / f32::from(count.max(1))
            };
            [side(0), side(1)]
        }
    }
}

fn pick(frame: &[f32], map: &[i32], output: usize) -> f32 {
    let source = if map.is_empty() {
        Some(output.min(frame.len() - 1))
    } else {
        map.get(output).and_then(|i| usize::try_from(*i).ok())
    };
    source.and_then(|i| frame.get(i)).copied().unwrap_or(0.0)
}
