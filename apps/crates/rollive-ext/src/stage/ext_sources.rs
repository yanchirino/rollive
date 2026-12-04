use std::collections::HashMap;
use std::time::Duration;

use rollive_media::Frame;
use rollive_scene::{ExtensionConfig, SourceId};

use super::lookup::Lookup;
use super::runner::Runner;
use crate::spec::ExtensionKind;

/// Draws extension sources at the rate their manifests declare.
#[derive(Debug, Default)]
pub struct ExtSources {
    runners: HashMap<SourceId, (String, Runner)>,
}

impl ExtSources {
    /// The pictures due at `now` among `sources`; sources not listed are forgotten.
    pub fn frames<'a>(
        &mut self,
        sources: impl IntoIterator<Item = (SourceId, &'a ExtensionConfig)>,
        lookup: Lookup,
        now: Duration,
    ) -> Vec<(SourceId, Frame)> {
        let mut frames = Vec::new();
        let mut alive = Vec::new();
        for (id, config) in sources {
            alive.push(id);
            let (extension_id, runner) = self.runners.entry(id).or_default();
            if *extension_id != config.extension {
                extension_id.clone_from(&config.extension);
                *runner = Runner::default();
            }
            let Some(extension) = lookup(&config.extension) else {
                continue;
            };
            let ExtensionKind::Source { fps, .. } = extension.manifest().kind else {
                continue;
            };
            let period = Duration::from_secs(1) / fps;
            if runner
                .last
                .is_some_and(|last| now.saturating_sub(last) < period)
            {
                continue;
            }
            runner.last = Some(now);
            if let Some(frame) = runner.run(&extension, |i| i.render(&config.properties, now)) {
                frames.push((id, frame));
            }
        }
        self.runners.retain(|id, _| alive.contains(id));
        frames
    }
}
