use ffmpeg_next::codec;

use crate::hybrid_mp4::to_length_prefixed;
use crate::nal_priority::length_prefixed_units;

const NAL_TYPE: u8 = 0x1F;
const H264_SPS: u8 = 7;
/// Bytes from an SPS NAL header to its `level_idc`: past `profile_idc` and the constraint flags.
const LEVEL_OFFSET: usize = 3;

/// Whether packets of an encoder that opened with `new` stream headers decode under the `old`
/// ones receivers already hold: identical, or H.264 parameter sets that differ only in a level
/// no higher than the old one, which leaves how the stream parses unchanged.
pub fn headers_fit(codec: codec::Id, old: &[u8], new: &[u8]) -> bool {
    if old == new {
        return true;
    }
    if codec != codec::Id::H264 {
        return false;
    }
    let (old, new) = (to_length_prefixed(old), to_length_prefixed(new));
    let old: Vec<&[u8]> = length_prefixed_units(&old).collect();
    let new: Vec<&[u8]> = length_prefixed_units(&new).collect();
    !old.is_empty() && old.len() == new.len() && old.iter().zip(&new).all(|(o, n)| unit_fits(o, n))
}

fn unit_fits(old: &[u8], new: &[u8]) -> bool {
    if old == new {
        return true;
    }
    let is_sps = old
        .first()
        .is_some_and(|header| header & NAL_TYPE == H264_SPS);
    let lower_level = matches!(
        (old.get(LEVEL_OFFSET), new.get(LEVEL_OFFSET)),
        (Some(was), Some(now)) if now <= was
    );
    is_sps
        && lower_level
        && old.len() == new.len()
        && old
            .iter()
            .zip(new)
            .enumerate()
            .all(|(index, (was, now))| index == LEVEL_OFFSET || was == now)
}
