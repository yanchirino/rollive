use rollive_audio::FADER_FLOOR_DB;
use rollive_capture::{AudioDirection, DEFAULT_DEVICE};
use rollive_scene::{FilterKind, SourceId};
use rollive_setup::Setup;

use super::input_target::InputTarget;
use super::meter::input_targets;
use super::on_air::on_air;

/// Where monitored audio would be heard twice: a capture of the device monitoring plays on feeds
/// these tracks, so monitored sources (other than those captures) must stay off them. `tracks`
/// is for the global monitor; `filters` holds, per source with active monitor filters, the
/// tracks fed by captures of those filters' devices.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MonitorEcho {
    pub tracks: u8,
    pub filters: Vec<(SourceId, u8)>,
    pub captures: Vec<SourceId>,
}

fn device_of(id: &str) -> &str {
    if id.is_empty() { DEFAULT_DEVICE } else { id }
}

/// System sound captures on macOS leave out Rollive's own audio, so only device captures echo
/// there; elsewhere a capture of everything the computer plays hears the default output too.
fn captures(target: &InputTarget, monitor: &str) -> bool {
    match target {
        InputTarget::Device {
            direction: AudioDirection::Output,
            id,
            ..
        } => device_of(id) == monitor,
        InputTarget::System(None) => !cfg!(target_os = "macos") && monitor == DEFAULT_DEVICE,
        InputTarget::Device { .. } | InputTarget::System(Some(_)) => false,
    }
}

/// Devices the source's enabled monitor filters play on.
fn filter_devices(setup: &Setup, id: SourceId) -> impl Iterator<Item = &str> {
    let filters = setup.scenes.source(id).map_or(&[][..], |s| &s.filters);
    filters
        .iter()
        .filter(|f| f.enabled)
        .filter_map(|f| match &f.kind {
            FilterKind::Monitor { device, .. } => Some(device_of(device)),
            _ => None,
        })
}

pub fn monitor_echo(setup: &Setup, monitor_device: &str) -> MonitorEcho {
    let monitor = device_of(monitor_device);
    let mut echo = MonitorEcho::default();
    let heard: Vec<SourceId> = on_air(setup, None).into_iter().map(|(id, _)| id).collect();
    let tapped: Vec<(SourceId, &str)> = heard
        .iter()
        .flat_map(|id| filter_devices(setup, *id).map(|device| (*id, device)))
        .collect();
    for (id, target) in input_targets(setup, &heard) {
        let audio = setup.audio.source(id);
        let audible = !audio.muted && audio.volume_db > FADER_FLOOR_DB;
        if !audible || !audio.monitoring.in_output() {
            continue;
        }
        let global = captures(&target, monitor);
        if global {
            echo.tracks |= audio.tracks;
        }
        let mut echoed = global;
        for (source, _) in tapped.iter().filter(|(_, d)| captures(&target, d)) {
            echoed = true;
            match echo.filters.iter_mut().find(|(s, _)| s == source) {
                Some((_, tracks)) => *tracks |= audio.tracks,
                None => echo.filters.push((*source, audio.tracks)),
            }
        }
        if echoed {
            echo.captures.push(id);
        }
    }
    echo
}

impl MonitorEcho {
    /// Whether `source` may feed `track` given whether the global monitor plays it.
    pub fn allows(&self, source: SourceId, monitored: bool, track: usize) -> bool {
        let global = if monitored { self.tracks } else { 0 };
        let filtered = self
            .filters
            .iter()
            .find(|(s, _)| *s == source)
            .map_or(0, |(_, tracks)| *tracks);
        (global | filtered) & (1 << track) == 0 || self.captures.contains(&source)
    }
}
