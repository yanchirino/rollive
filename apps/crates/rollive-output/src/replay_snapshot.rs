use std::path::{Path, PathBuf};

use rollive_setup::RecordingContainer;

use crate::error::OutputError;
use crate::replay_buffer::REPLAY_TAG;
use crate::stream_spec::StreamSpec;
use crate::timeline::Rebaser;
use crate::track_packet::TrackPacket;
use crate::writer::InProgressFile;

/// The packets a replay buffer held at one instant, writable away from the buffer's thread.
#[derive(Debug)]
pub struct ReplaySnapshot {
    pub(crate) specs: Vec<StreamSpec>,
    pub(crate) packets: Vec<TrackPacket>,
    pub(crate) has_video: bool,
}

impl ReplaySnapshot {
    /// Writes the packets as `name` (made unique) in `dir`, tagged as a replay.
    pub fn save(
        self,
        dir: &Path,
        name: &str,
        container: RecordingContainer,
        allow_spaces: bool,
    ) -> Result<PathBuf, OutputError> {
        if self.packets.is_empty() {
            return Err(OutputError::NothingToSave);
        }
        let mut file = InProgressFile::create(
            dir,
            name,
            container,
            allow_spaces,
            &self.specs,
            Some(REPLAY_TAG),
        )?;
        let mut rebaser = Rebaser::new(self.has_video);
        for packet in self.packets {
            for shifted in rebaser.rebase(packet) {
                file.write(&shifted)?;
            }
        }
        file.finish(&[], rebaser.elapsed_ms())
    }
}
