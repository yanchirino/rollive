use rollive_media::units::AUDIO_RATE;

use crate::STEREO;
use crate::audio_buffer::AudioBuffer;
use crate::audio_stream::{AudioStream, Keep};
use crate::error::CaptureError;
use crate::session::Session;

const BUFFER_SECONDS: u32 = 1;

/// Captures what the computer plays, or only `app`'s sound when given (by application name).
pub fn start_system_audio(app: Option<&str>) -> Result<AudioStream, CaptureError> {
    let buffer = AudioBuffer::new(STEREO, AUDIO_RATE, BUFFER_SECONDS);
    let session = crate::platform::start_system_audio(app, buffer.clone())?;
    Ok(AudioStream::new(
        buffer,
        Keep::Session(Session::Screen(session)),
    ))
}
