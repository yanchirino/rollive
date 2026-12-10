use std::collections::HashMap;

use ffmpeg_next::format::context::StreamIo;
use ffmpeg_next::{Dictionary, Rational, encoder, format};

use crate::error::OutputError;
use crate::marker::Marker;
use crate::output_context::output_context;
use crate::remux::COMMENT_KEY;
use crate::stream_spec::StreamSpec;
use crate::track::Track;
use crate::track_packet::TrackPacket;

/// MP4 keeps per-track names only in the handler box.
const TITLE_KEY: &str = "handler_name";
const MILLISECONDS: Rational = Rational(1, 1000);

/// One container output (file or network) fed with encoded packets.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub(crate) struct Muxer {
    output: format::context::Output,
    streams: HashMap<Track, usize>,
}

impl Muxer {
    pub fn open(
        target: &str,
        container: &str,
        specs: &[StreamSpec],
        options: Dictionary,
        comment: Option<&str>,
    ) -> Result<Self, OutputError> {
        let mut output = output_context(target, container)?;
        if let Some(comment) = comment {
            let mut metadata = Dictionary::new();
            metadata.set(COMMENT_KEY, comment);
            output.set_metadata(metadata);
        }
        Self::start(output, specs, options)
    }

    /// A muxer writing through `io` instead of a libav protocol.
    pub fn open_stream(
        io: StreamIo,
        container: &str,
        specs: &[StreamSpec],
        options: Dictionary,
    ) -> Result<Self, OutputError> {
        let output = format::output_to_stream(io, None, Some(container))?;
        Self::start(output, specs, options)
    }

    fn start(
        mut output: format::context::Output,
        specs: &[StreamSpec],
        options: Dictionary,
    ) -> Result<Self, OutputError> {
        let mut streams = HashMap::new();
        for spec in specs {
            let index = output.nb_streams() as usize;
            let mut stream = output.add_stream(encoder::find(spec.parameters.id()))?;
            stream.set_parameters(spec.parameters.clone());
            stream.set_time_base(spec.time_base);
            if spec.track == Track::Video {
                // Ingest servers read the frame rate from the header, not from timestamps.
                stream.set_avg_frame_rate(spec.time_base.invert());
            }
            if let Some(title) = &spec.title {
                let mut metadata = Dictionary::new();
                metadata.set(TITLE_KEY, title);
                stream.set_metadata(metadata);
            }
            streams.insert(spec.track, index);
        }
        output.write_header_with(options)?;
        Ok(Self { output, streams })
    }

    pub fn write(&mut self, labelled: &TrackPacket) -> Result<(), OutputError> {
        let Some(&index) = self.streams.get(&labelled.track) else {
            return Ok(());
        };
        let encoded = &labelled.packet;
        let target = self
            .output
            .stream(index)
            .map_or(encoded.time_base, |s| s.time_base());
        let mut packet = encoded.share();
        packet.set_stream(index);
        packet.rescale_ts(encoded.time_base, target);
        packet.write_interleaved(&mut self.output)?;
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), OutputError> {
        self.output.write_trailer()?;
        Ok(())
    }

    /// Closes the output after adding `markers` as chapters, each lasting until the next.
    pub fn finish_with_chapters(
        mut self,
        markers: &[Marker],
        duration_ms: i64,
    ) -> Result<(), OutputError> {
        for (id, marker) in markers.iter().enumerate() {
            let end = markers
                .get(id + 1)
                .map_or(duration_ms, |next| next.at_ms)
                .max(marker.at_ms);
            let id = i64::try_from(id).unwrap_or(i64::MAX);
            self.output
                .add_chapter(id, MILLISECONDS, marker.at_ms, end, &marker.title)?;
        }
        self.finish()
    }
}
