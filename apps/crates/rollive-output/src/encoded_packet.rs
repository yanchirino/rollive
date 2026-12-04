#![allow(
    unsafe_code,
    reason = "ffmpeg-next only clones packets deeply; sharing the payload needs av_packet_ref"
)]

use ffmpeg_next::packet::{Mut, Ref};
use ffmpeg_next::{Packet, Rational, ffi};
use rollive_media::units::MICROS_PER_SECOND;

use crate::nal_priority::NalPriority;

/// A compressed packet with the time base its timestamps are expressed in. Shared read-only
/// between outputs; whoever needs other timestamps takes a [`Self::shifted`] reference.
pub struct EncodedPacket {
    pub packet: Packet,
    pub time_base: Rational,
    pub priority: NalPriority,
}

impl std::fmt::Debug for EncodedPacket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncodedPacket")
            .field("pts", &self.packet.pts())
            .finish_non_exhaustive()
    }
}

impl EncodedPacket {
    pub fn is_key(&self) -> bool {
        self.packet.is_key()
    }

    pub fn pts(&self) -> Option<i64> {
        self.packet.pts()
    }

    pub fn dts(&self) -> Option<i64> {
        self.packet.dts()
    }

    pub fn size(&self) -> usize {
        self.packet.size()
    }

    pub fn data(&self) -> Option<&[u8]> {
        self.packet.data()
    }

    /// Decode time (presentation time when missing) in microseconds.
    pub fn micros(&self) -> i64 {
        let ticks = self.dts().or(self.pts()).unwrap_or(0);
        let base = self.time_base;
        let micros =
            i128::from(ticks) * i128::from(base.numerator()) * i128::from(MICROS_PER_SECOND)
                / i128::from(base.denominator().max(1));
        i64::try_from(micros).unwrap_or(i64::MAX)
    }

    /// `micros` expressed in this packet's time base.
    pub(crate) fn ticks(&self, micros: i64) -> i64 {
        let base = self.time_base;
        let ticks = i128::from(micros) * i128::from(base.denominator())
            / (i128::from(base.numerator().max(1)) * i128::from(MICROS_PER_SECOND));
        i64::try_from(ticks).unwrap_or(0)
    }

    /// A new reference to the same payload, which stays shared and untouched.
    pub(crate) fn share(&self) -> Packet {
        let mut shared = Packet::empty();
        // SAFETY: both packets are valid for the call; `av_packet_ref` only adds a reference to
        // the source buffer and copies its properties into the blank destination.
        unsafe {
            ffi::av_packet_ref(shared.as_mut_ptr(), self.packet.as_ptr());
        }
        shared
    }

    /// The same payload with its timestamps moved `ticks` earlier.
    pub(crate) fn shifted(&self, ticks: i64) -> Self {
        let mut packet = self.share();
        packet.set_dts(self.dts().map(|t| t - ticks));
        packet.set_pts(self.pts().map(|t| t - ticks));
        Self {
            packet,
            time_base: self.time_base,
            priority: self.priority,
        }
    }
}
