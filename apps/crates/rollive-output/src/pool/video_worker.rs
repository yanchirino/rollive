use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};

use rollive_media::Picture;

use super::bitrate_target::BitrateTarget;
use super::pool_encoder::PoolEncoder;
use super::worker::Worker;
use crate::encoded_packet::EncodedPacket;
use crate::encoding::{EncoderSettings, VideoEncoder};
use crate::error::OutputError;
use crate::stream_spec::StreamSpec;

/// Frames an encoder may have waiting before new ones are skipped.
const QUEUE: usize = 4;

/// A video encoder fed through a short queue, so a slow encoder skips frames instead of stalling
/// the render.
pub type VideoWorker = Worker<VideoEncoder>;

impl PoolEncoder for VideoEncoder {
    type Settings = EncoderSettings;
    type Input = (Arc<dyn Picture>, i64);
    type Sender = SyncSender<(Arc<dyn Picture>, i64)>;
    type Control = BitrateTarget;

    fn channel() -> (Self::Sender, Receiver<Self::Input>) {
        mpsc::sync_channel(QUEUE)
    }

    fn send(sender: &Self::Sender, input: Self::Input) -> bool {
        !matches!(sender.try_send(input), Err(TrySendError::Full(_)))
    }

    fn open(settings: Self::Settings) -> Result<Self, OutputError> {
        Self::open(&settings)
    }

    fn spec(&self) -> StreamSpec {
        Self::spec(self)
    }

    fn fallback(&self) -> bool {
        Self::fallback(self)
    }

    fn reads_surfaces(&self) -> bool {
        Self::reads_surfaces(self)
    }

    fn apply(&mut self, control: &Self::Control) {
        if let Some(kbps) = control.requested() {
            self.set_bitrate(kbps);
        }
    }

    fn encode(&mut self, (picture, pts): Self::Input) -> Result<Vec<EncodedPacket>, OutputError> {
        Self::encode(self, &picture, pts)
    }

    fn flush(&mut self) -> Result<Vec<EncodedPacket>, OutputError> {
        Self::flush(self)
    }
}
