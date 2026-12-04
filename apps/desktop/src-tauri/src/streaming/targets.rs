use std::time::Duration;

use rollive_output::{LinkEndpoint, SrtEndpoint, WhipEndpoint};
use rollive_setup::{Destination, Platform, Setup, SrtSettings, StreamProtocol};
use uuid::Uuid;

use super::target::Target;
use crate::encoding::has_vod;

/// The streamed destinations with their secret from `secret_of`; Twitch ones carry the VOD track
/// when it is on.
pub fn stream_targets(
    setup: &Setup,
    streamed: &[Destination],
    secret_of: impl Fn(Uuid) -> String,
) -> Vec<Target> {
    let vod = has_vod(setup, streamed);
    streamed
        .iter()
        .map(|d| Target {
            id: d.id,
            endpoint: endpoint(d, secret_of(d.id)),
            vod: vod && d.platform == Platform::Twitch,
        })
        .collect()
}

fn endpoint(destination: &Destination, secret: String) -> LinkEndpoint {
    match destination.protocol() {
        StreamProtocol::Rtmp => LinkEndpoint::Rtmp(destination.url(&secret)),
        StreamProtocol::Srt => LinkEndpoint::Srt(SrtEndpoint {
            url: destination.url(&secret),
            stream_id: destination.srt.stream_id.clone(),
            passphrase: secret,
            latency: Duration::from_millis(u64::from(destination.srt.latency_ms.clamp(
                *SrtSettings::LATENCY_RANGE_MS.start(),
                *SrtSettings::LATENCY_RANGE_MS.end(),
            ))),
        }),
        StreamProtocol::Whip => LinkEndpoint::Whip(WhipEndpoint {
            url: destination.url(&secret),
            token: secret,
        }),
    }
}
