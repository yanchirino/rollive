use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};

use super::audio_input::AudioInput;
use super::pool_encoder::PoolEncoder;
use super::worker::Worker;
use crate::encoded_packet::EncodedPacket;
use crate::encoding::{AudioEncoder, AudioEncoderSettings};
use crate::error::OutputError;
use crate::stream_spec::StreamSpec;

/// Mixer blocks an encoder may have waiting, about five seconds of 1024-frame ticks at 48 kHz;
/// past that, blocks are skipped and later replaced by silence of the same length.
const QUEUE: usize = 240;

/// An audio encoder of one mixed track on its own thread.
pub type AudioWorker = Worker<AudioEncoder>;

impl PoolEncoder for AudioEncoder {
    type Settings = AudioEncoderSettings;
    type Input = AudioInput;
    type Sender = SyncSender<AudioInput>;
    type Control = ();

    fn channel() -> (Self::Sender, Receiver<Self::Input>) {
        mpsc::sync_channel(QUEUE)
    }

    fn send(sender: &Self::Sender, input: Self::Input) -> bool {
        !matches!(sender.try_send(input), Err(TrySendError::Full(_)))
    }

    fn open(settings: Self::Settings) -> Result<Self, OutputError> {
        Self::open(settings)
    }

    fn spec(&self) -> StreamSpec {
        Self::spec(self)
    }

    fn fallback(&self) -> bool {
        false
    }

    fn apply(&mut self, (): &Self::Control) {}

    fn encode(&mut self, input: Self::Input) -> Result<Vec<EncodedPacket>, OutputError> {
        match input {
            AudioInput::Start(sample) => {
                self.start_at(sample);
                Ok(Vec::new())
            }
            AudioInput::Samples(samples) => Self::encode(self, &samples),
            AudioInput::Silence(values) => Self::encode(self, &vec![0.0; values]),
        }
    }

    fn flush(&mut self) -> Result<Vec<EncodedPacket>, OutputError> {
        Self::flush(self)
    }
}
