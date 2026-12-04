use rollive_setup::StreamProtocol;

use crate::encoding::AudioCodec;
use crate::link::Link;
use crate::link_options::LinkOptions;
use crate::link_status::LinkStatus;
use crate::link_target::LinkTarget;
use crate::stream_spec::{StreamSpec, has_video};
use crate::timeline::Rebaser;
use crate::track::Track;
use crate::track_packet::TrackPacket;

/// The AAC track the VOD encoder arrives on, after the program audio.
pub(crate) const VOD_TRACK: Track = Track::Audio(1);

/// Shared-encoder packets fanned out to every destination on one timeline. Each destination gets
/// the video plus the audio its transport carries (Opus over WHIP, AAC otherwise); only those
/// that take the VOD track get its stream.
#[derive(Debug)]
pub struct Streamer {
    rebaser: Rebaser,
    specs: Vec<StreamSpec>,
    options: LinkOptions,
    links: Vec<Link>,
}

impl Streamer {
    pub fn start(specs: &[StreamSpec], targets: Vec<LinkTarget>, options: LinkOptions) -> Self {
        let has_video = has_video(specs);
        let mut streamer = Self {
            rebaser: Rebaser::new(has_video),
            specs: specs.to_vec(),
            options,
            links: Vec::new(),
        };
        for target in targets {
            streamer.add(target);
        }
        streamer
    }

    /// Opens one more link on the running timeline; its video starts at the next keyframe.
    pub fn add(&mut self, target: LinkTarget) {
        let specs = self
            .specs
            .iter()
            .filter(|s| carries(&target, s))
            .cloned()
            .collect();
        self.links
            .push(Link::open(target.endpoint, specs, self.options));
    }

    /// Closes the link at `index` (in the order they were added) without touching the others.
    pub fn remove(&mut self, index: usize) {
        if index < self.links.len() {
            self.links.remove(index).close();
        }
    }

    pub fn elapsed_ms(&self) -> i64 {
        self.rebaser.elapsed_ms()
    }

    pub fn write(&mut self, packet: TrackPacket) {
        for packet in self.rebaser.rebase(packet) {
            for link in &self.links {
                link.send(&packet);
            }
        }
    }

    pub fn statuses(&self) -> Vec<LinkStatus> {
        self.links.iter().map(Link::status).collect()
    }

    pub fn finish(self) {
        self.links.into_iter().for_each(Link::close);
    }
}

fn carries(target: &LinkTarget, spec: &StreamSpec) -> bool {
    if spec.track == Track::Video {
        return true;
    }
    let codec = match target.endpoint.protocol() {
        StreamProtocol::Whip => AudioCodec::Opus,
        StreamProtocol::Rtmp | StreamProtocol::Srt => AudioCodec::Aac,
    };
    let vod_only = codec == AudioCodec::Aac && spec.track == VOD_TRACK;
    spec.parameters.id() == codec.id() && (target.vod || !vod_only)
}
