use std::sync::mpsc::Receiver;

use crate::encoded_packet::EncodedPacket;
use crate::error::OutputError;
use crate::stream_spec::StreamSpec;

/// An encoder a pool worker runs on its own thread, fed through a channel of its choosing.
pub trait PoolEncoder: Sized {
    type Settings: Send + 'static;
    type Input: Send + 'static;
    type Sender;
    /// Live adjustments an owner can make to the running encoder.
    type Control: Default + Clone + Send + 'static;

    fn channel() -> (Self::Sender, Receiver<Self::Input>);
    /// Queues `input`; false when the encoder is still busy and the input is skipped.
    fn send(sender: &Self::Sender, input: Self::Input) -> bool;
    fn open(settings: Self::Settings) -> Result<Self, OutputError>;
    fn spec(&self) -> StreamSpec;
    fn fallback(&self) -> bool;
    /// Whether it reads pictures from the GPU-shareable surfaces they were drawn into.
    fn reads_surfaces(&self) -> bool {
        false
    }
    /// Picks up changes made through `control` since the last input.
    fn apply(&mut self, control: &Self::Control);
    fn encode(&mut self, input: Self::Input) -> Result<Vec<EncodedPacket>, OutputError>;
    fn flush(&mut self) -> Result<Vec<EncodedPacket>, OutputError>;
}
