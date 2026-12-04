use ffmpeg_next::codec;

use crate::hybrid_mp4::{LENGTH_BYTES, to_length_prefixed};

const H264_SLICE: u8 = 1;
const H264_SLICE_IDR: u8 = 5;
const HEVC_IRAP_FIRST: u8 = 16;
const HEVC_IRAP_LAST: u8 = 23;
const HEVC_SUBLAYER_NON_REFERENCE_LAST: u8 = 15;

/// How much the decoder needs a video packet: congested streams drop the lowest first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum NalPriority {
    #[default]
    Disposable,
    Low,
    High,
    Highest,
}

impl NalPriority {
    /// Highest priority among the NAL units of one H.264 or HEVC access unit, in Annex B or
    /// length-prefixed form. Other codecs have no NAL header: keyframes rank highest, the rest
    /// high, so a P-frame drop never takes a keyframe.
    pub fn of(codec: codec::Id, data: &[u8], key: bool) -> Self {
        let rank = match codec {
            codec::Id::H264 => h264_rank,
            codec::Id::HEVC => hevc_rank,
            _ => return if key { Self::Highest } else { Self::High },
        };
        length_prefixed_units(&to_length_prefixed(data))
            .filter_map(|nal| nal.first().copied())
            .map(rank)
            .max()
            .unwrap_or(if key { Self::Highest } else { Self::High })
    }

    fn from_level(level: u8) -> Self {
        match level {
            0 => Self::Disposable,
            1 => Self::Low,
            2 => Self::High,
            _ => Self::Highest,
        }
    }
}

/// H.264 `nal_ref_idc`, with slices normalised: `VideoToolbox` marks its slices lower than
/// streaming expects, so IDR slices rank highest and reference slices high, as in the RTMP output.
fn h264_rank(header: u8) -> NalPriority {
    let level = NalPriority::from_level(header >> 5);
    match header & 0x1F {
        H264_SLICE_IDR => NalPriority::Highest,
        H264_SLICE if level != NalPriority::Disposable => NalPriority::High,
        _ => level,
    }
}

fn hevc_rank(header: u8) -> NalPriority {
    let kind = (header & 0x7F) >> 1;
    if (HEVC_IRAP_FIRST..=HEVC_IRAP_LAST).contains(&kind) {
        NalPriority::Highest
    } else if kind <= HEVC_SUBLAYER_NON_REFERENCE_LAST && kind % 2 == 1 {
        NalPriority::High
    } else {
        NalPriority::Disposable
    }
}

pub(crate) fn length_prefixed_units(data: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut rest = data;
    std::iter::from_fn(move || {
        let (prefix, tail) = rest.split_at_checked(LENGTH_BYTES)?;
        let length = usize::try_from(u32::from_be_bytes(prefix.try_into().ok()?)).ok()?;
        let (unit, next) = tail.split_at_checked(length)?;
        rest = next;
        Some(unit)
    })
}
