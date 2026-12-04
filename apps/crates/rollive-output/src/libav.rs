use crate::error::OutputError;

/// Initialises libav with its console output kept to errors.
pub(crate) fn init_libav() -> Result<(), OutputError> {
    ffmpeg_next::init()?;
    ffmpeg_next::util::log::set_level(ffmpeg_next::util::log::Level::Error);
    Ok(())
}
