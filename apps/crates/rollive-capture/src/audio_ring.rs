use rtrb::RingBuffer;

use crate::STEREO;
use crate::audio_reader::AudioReader;
use crate::audio_writer::AudioWriter;

/// A lock-free stereo hand-off between one audio callback and one other thread, holding up to
/// `seconds` of audio at `sample_rate`.
pub fn audio_ring(sample_rate: u32, seconds: u32) -> (AudioWriter, AudioReader) {
    let capacity = sample_rate as usize * usize::from(STEREO) * seconds as usize;
    let (producer, consumer) = RingBuffer::new(capacity);
    (
        AudioWriter::new(producer),
        AudioReader::new(consumer, sample_rate),
    )
}
