use ffmpeg_next::{codec, decoder};

use crate::error::ContentError;

/// The native VP9 decoder drops the alpha plane that stingers rely on.
const ALPHA_VP9_DECODER: &str = "libvpx-vp9";

/// A decoder context for a video stream, picking the alpha-preserving decoder for VP9.
pub fn video_context(
    parameters: &codec::Parameters,
) -> Result<codec::context::Context, ContentError> {
    if parameters.id() == codec::Id::VP9
        && let Some(alpha) = decoder::find_by_name(ALPHA_VP9_DECODER)
    {
        let mut context = codec::context::Context::new_with_codec(alpha);
        context.set_parameters(parameters.clone())?;
        return Ok(context);
    }
    Ok(codec::context::Context::from_parameters(
        parameters.clone(),
    )?)
}
