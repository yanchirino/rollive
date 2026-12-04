use std::net::{TcpStream, ToSocketAddrs};
use std::thread;
use std::time::{Duration, Instant};

use rollive_media::Frame;
use rollive_media::units::{AUDIO_RATE, BITS_PER_BYTE};
use rollive_output::{
    EncoderPool, Inbox, InboxItem, KeyedPicture, LinkOptions, LinkTarget, OutputError,
    OutputRequest, PoolEvent, Streamer,
};
use rollive_render::rgba_to_planes;
use rollive_setup::{ColorSettings, ReconnectSettings, Setup, VideoEncoderSettings, X264Settings};

use super::endpoint::endpoint;
use super::probe_result::ProbeResult;
use crate::encoding::{CHANNELS, audio_settings, video_settings_for};
use crate::streaming::Target;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const BITS_PER_KBIT: u64 = 1000;
/// High enough that the network, not the encoder, is the limit.
const TEST_KBPS: u32 = 20_000;
const TEST_AUDIO_KBPS: u32 = 160;
/// A probe lasts seconds, so a refused first connection is retried as soon as allowed.
const PROBE_RETRY_S: u32 = 1;
/// The probe reads its packets every frame, so a second of slack is plenty.
const PROBE_QUEUE_MS: u64 = 1_000;

/// Streams synthetic noise at the canvas size to every target for `duration` and reports
/// latency and upload.
pub fn measure(
    targets: Vec<Target>,
    setup: &Setup,
    duration: Duration,
) -> Result<Vec<ProbeResult>, OutputError> {
    let latencies: Vec<_> = targets
        .iter()
        .map(|t| latency_ms(t.endpoint.url()))
        .collect();
    let ids: Vec<_> = targets.iter().map(|t| t.id).collect();
    let size = setup.video.base();
    let rate = setup.video.frame_rate();
    let color = ColorSettings::default();
    let encoder = VideoEncoderSettings::X264(X264Settings {
        bitrate_kbps: TEST_KBPS,
        ..X264Settings::default()
    });
    let video = video_settings_for(size, rate, color, &encoder);
    let key = video.picture_key();
    let request = OutputRequest {
        video: Some(video),
        audio: vec![audio_settings(0, TEST_AUDIO_KBPS)],
    };
    let pool = EncoderPool::default();
    let inbox = Inbox::<()>::new(PROBE_QUEUE_MS);
    let subscription = pool.subscribe(&request, &inbox)?;
    let links = targets
        .into_iter()
        .map(|t| LinkTarget {
            endpoint: t.endpoint,
            vod: false,
        })
        .collect();
    let options = LinkOptions {
        reconnect: ReconnectSettings {
            retry_delay_s: PROBE_RETRY_S,
            ..ReconnectSettings::default()
        },
        ..LinkOptions::default()
    };
    let mut streamer = Streamer::start(subscription.specs(), links, options);
    let frame_time = rate.frame_start(1);
    let per_frame = u64::from(AUDIO_RATE) * u64::from(rate.den) / u64::from(rate.num.max(1));
    let samples = usize::try_from(per_frame).unwrap_or(0) * usize::from(CHANNELS);
    let mut frame = Frame {
        width: size.0,
        height: size.1,
        rgba: vec![0; (size.0 * size.1 * 4) as usize],
    };
    let mut seed = 0x9e37_79b9_u32;
    let start = Instant::now();
    while start.elapsed() < duration {
        noise(&mut frame.rgba, &mut seed);
        pool.push_video(KeyedPicture::new(key, rgba_to_planes(&frame, &color)));
        pool.push_audio(&[vec![0.0; samples]]);
        for item in inbox.drain() {
            if let InboxItem::Event(PoolEvent::Packet(packet)) = item {
                streamer.write(packet);
            }
        }
        thread::sleep(frame_time);
    }
    let seconds = start.elapsed().as_secs().max(1);
    let statuses = streamer.statuses();
    streamer.finish();
    drop(subscription);
    Ok(ids
        .into_iter()
        .zip(latencies)
        .zip(statuses)
        .map(|((id, latency_ms), status)| ProbeResult {
            id,
            latency_ms,
            upload_kbps: u32::try_from(status.bytes_sent * BITS_PER_BYTE / BITS_PER_KBIT / seconds)
                .unwrap_or(u32::MAX),
        })
        .collect())
}

fn latency_ms(url: &str) -> Option<u32> {
    let (host, port) = endpoint(url)?;
    let address = (host.as_str(), port).to_socket_addrs().ok()?.next()?;
    let start = Instant::now();
    TcpStream::connect_timeout(&address, CONNECT_TIMEOUT).ok()?;
    u32::try_from(start.elapsed().as_millis()).ok()
}

/// Xorshift noise: incompressible frames make the encoder actually hit the test bitrate.
fn noise(frame: &mut [u8], seed: &mut u32) {
    for chunk in frame.chunks_mut(4) {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 17;
        *seed ^= *seed << 5;
        chunk.copy_from_slice(&seed.to_le_bytes());
    }
}
