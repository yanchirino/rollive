use ffmpeg_next::Dictionary;
use ffmpeg_next::format::context::StreamIo;

use super::connect_error::ConnectError;
use super::link_endpoint::LinkEndpoint;
use super::srt_pipe::{SRT_PAYLOAD, SrtPipe};
use crate::error::OutputError;
use crate::libav_formats::{FLV, MPEG_TS, WHIP};
use crate::muxer::Muxer;
use crate::stream_spec::StreamSpec;

const IO_TIMEOUT: (&str, &str) = ("rw_timeout", "5000000");
const AUTHORIZATION: &str = "authorization";

/// Opens the muxer that writes `specs` to `endpoint`.
pub(crate) fn connect(
    endpoint: &LinkEndpoint,
    specs: &[StreamSpec],
) -> Result<Muxer, ConnectError> {
    if !endpoint.protocol().accepts(endpoint.url()) {
        return Err(ConnectError::Permanent);
    }
    let mut options = Dictionary::new();
    let opened = match endpoint {
        LinkEndpoint::Rtmp(url) => {
            options.set(IO_TIMEOUT.0, IO_TIMEOUT.1);
            Muxer::open(url, FLV, specs, options, None)
        }
        LinkEndpoint::Whip(whip) => {
            if !whip.token.is_empty() {
                options.set(AUTHORIZATION, &whip.token);
            }
            Muxer::open(&whip.url, WHIP, specs, options, None)
        }
        LinkEndpoint::Srt(srt) => {
            let pipe = SrtPipe::connect(srt)?;
            let io = StreamIo::from_write_with_capacity(pipe, SRT_PAYLOAD)
                .map_err(|_| ConnectError::Transient)?;
            Muxer::open_stream(io, MPEG_TS, specs, options)
        }
    };
    opened.map_err(|error| match error {
        OutputError::Ffmpeg(
            ffmpeg_next::Error::ProtocolNotFound | ffmpeg_next::Error::MuxerNotFound,
        ) => ConnectError::Permanent,
        _ => ConnectError::Transient,
    })
}
