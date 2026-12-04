use rollive_output::{DropThresholds, LinkOptions};
use rollive_setup::StreamSettings;

pub fn link_options(stream: &StreamSettings) -> LinkOptions {
    LinkOptions {
        thresholds: DropThresholds {
            bframes_ms: stream.drop_threshold_ms,
            pframes_ms: stream.pframe_drop_threshold_ms,
        },
        reconnect: stream.reconnect,
        delay: stream.delay,
    }
}
