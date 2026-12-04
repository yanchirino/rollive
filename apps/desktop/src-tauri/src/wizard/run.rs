use std::time::Duration;

use rollive_output::{LinkEndpoint, OutputError};
use rollive_setup::{Destination, Platform, Setup};
use uuid::Uuid;

use super::bandwidth::measure;
use super::recommend::recommend;
use super::recommendation::Recommendation;
use super::wizard_request::WizardRequest;
use crate::streaming::{Target, stream_targets};

/// Twitch ingests this stream without publishing it.
const TWITCH_TEST: &str = "?bandwidthtest=true";

/// Probes the encoder and, when streaming, every enabled RTMP destination (the bandwidth test
/// streams AAC with B-frames, which WHIP cannot carry), then recommends settings.
pub fn run(
    setup: &Setup,
    streamed: &[Destination],
    request: WizardRequest,
    key_of: impl Fn(Uuid) -> String,
    duration: Duration,
) -> Result<Recommendation, OutputError> {
    let hardware = crate::encoding::commands::video_encoders()
        .iter()
        .any(|id| id.is_hardware());
    let targets = if request.usage.streams() {
        stream_targets(setup, streamed, key_of)
    } else {
        Vec::new()
    };
    let platform_of = |id| {
        streamed
            .iter()
            .find(|d| d.id == id)
            .map_or(Platform::Custom, |d| d.platform)
    };
    let targets: Vec<_> = targets
        .into_iter()
        .filter_map(|target| match &target.endpoint {
            LinkEndpoint::Rtmp(url) => Some(Target {
                endpoint: LinkEndpoint::Rtmp(test_url(platform_of(target.id), url)),
                ..target
            }),
            LinkEndpoint::Srt(_) | LinkEndpoint::Whip(_) => None,
        })
        .collect();
    let probes = if targets.is_empty() {
        Vec::new()
    } else {
        measure(targets, setup, duration)?
    };
    let paired: Vec<_> = probes.into_iter().map(|p| (platform_of(p.id), p)).collect();
    let base = setup.video.base();
    Ok(recommend(request, base, hardware, &paired))
}

/// The URL a bandwidth test streams to.
pub fn test_url(platform: Platform, url: &str) -> String {
    if platform == Platform::Twitch {
        format!("{url}{TWITCH_TEST}")
    } else {
        url.to_string()
    }
}
