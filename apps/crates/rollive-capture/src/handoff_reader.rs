use std::sync::mpsc::Receiver;

use rollive_media::AudioBlock;
use rollive_media::units::AUDIO_RATE;

use crate::STEREO;
use crate::audio_reader::AudioReader;

/// Reads a device that may be reopened, each time with a new ring sent through `handoff`; the
/// rest of an abandoned ring belongs to the device that failed and is dropped.
#[derive(Debug)]
pub(crate) struct HandoffReader {
    reader: Option<AudioReader>,
    handoff: Receiver<AudioReader>,
}

impl HandoffReader {
    pub(crate) fn new(handoff: Receiver<AudioReader>) -> Self {
        Self {
            reader: None,
            handoff,
        }
    }

    pub(crate) fn drain(&mut self) -> AudioBlock {
        if let Some(latest) = self.handoff.try_iter().last() {
            self.reader = Some(latest);
        }
        self.reader.as_mut().map_or_else(
            || AudioBlock {
                samples: Vec::new(),
                channels: STEREO,
                sample_rate: AUDIO_RATE,
            },
            AudioReader::drain,
        )
    }
}
