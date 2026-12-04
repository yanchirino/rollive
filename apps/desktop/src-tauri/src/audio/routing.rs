use rollive_scene::SourceId;
use rollive_setup::AudioSettings;

use super::monitor_echo::MonitorEcho;

pub fn on_monitor(audio: &AudioSettings, source: SourceId) -> bool {
    audio.source(source).monitoring.monitored()
}

/// Whether output `track` carries `source`, kept off the tracks where the monitor would echo it.
pub fn on_output_track(
    audio: &AudioSettings,
    echo: &MonitorEcho,
    source: SourceId,
    track: usize,
) -> bool {
    let settings = audio.source(source);
    settings.monitoring.in_output()
        && settings.on_track(track)
        && echo.allows(source, settings.monitoring.monitored(), track)
}
