use std::sync::{Arc, Mutex};

use rollive_output::{
    EncoderPool, LinkOptions, LinkStatus, LinkTarget, OutputError, OutputRequest, PoolEvent,
    Streamer,
};
use rollive_setup::OutputCanvas;
use uuid::Uuid;

use super::destination_link::DestinationLink;
use super::dynamic_bitrate::DynamicBitrate;
use super::target::Target;
use crate::shared::{PoolTask, PoolWorker, lock};

/// Links to open or close while the stream runs.
#[derive(Debug)]
enum Change {
    Add(LinkTarget),
    Remove(usize),
}

/// A streamer on its own thread reading shared-encoder packets.
#[derive(Debug)]
pub struct Session {
    worker: PoolWorker<Change, ()>,
    ids: Vec<Uuid>,
    links: Arc<Mutex<Vec<LinkStatus>>>,
}

struct Streaming {
    streamer: Streamer,
    links: Arc<Mutex<Vec<LinkStatus>>>,
    dynamic: Option<DynamicBitrate>,
}

impl PoolTask for Streaming {
    type Message = Change;

    fn event(&mut self, event: PoolEvent) -> Result<(), OutputError> {
        match event {
            PoolEvent::Packet(packet) => self.streamer.write(packet),
            PoolEvent::Error(error) => tracing::error!(%error, "streaming encoder stopped"),
        }
        let statuses = self.streamer.statuses();
        if let Some(dynamic) = self.dynamic.as_mut() {
            dynamic.follow(&statuses);
        }
        *lock(&self.links) = statuses;
        Ok(())
    }

    fn message(&mut self, change: Change) {
        match change {
            Change::Add(target) => self.streamer.add(target),
            Change::Remove(index) => self.streamer.remove(index),
        }
    }
}

impl Session {
    pub fn start(
        pool: &EncoderPool,
        request: &OutputRequest,
        targets: Vec<Target>,
        options: LinkOptions,
    ) -> Result<Self, OutputError> {
        let ids = targets.iter().map(|t| t.id).collect();
        let targets = targets.into_iter().map(link_target).collect();
        let links = Arc::new(Mutex::new(Vec::new()));
        let shared = Arc::clone(&links);
        let configured = request
            .video
            .as_ref()
            .and_then(|video| video.encoder.bitrate_kbps());
        let worker = PoolWorker::spawn(pool, request, move |feed| {
            let subscription = feed.subscription();
            let streamer = Streamer::start(subscription.specs(), targets, options);
            let dynamic = subscription
                .bitrate()
                .zip(configured)
                .map(|(target, kbps)| DynamicBitrate::new(target.clone(), kbps));
            let mut task = Streaming {
                streamer,
                links: shared,
                dynamic,
            };
            let _ = feed.drive(&mut task);
            feed.leave();
            task.streamer.finish();
        })?;
        Ok(Self { worker, ids, links })
    }

    pub fn is_idle(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn fallback(&self) -> bool {
        self.worker.fallback()
    }

    pub fn links(&self, canvas: OutputCanvas) -> Vec<DestinationLink> {
        let links = lock(&self.links);
        self.ids
            .iter()
            .zip(links.iter())
            .map(|(id, link)| DestinationLink {
                id: *id,
                vertical: canvas == OutputCanvas::Vertical,
                link: link.clone(),
            })
            .collect()
    }

    /// Opens links for targets not streaming yet and closes those no longer wanted.
    pub fn sync(&mut self, targets: Vec<Target>) {
        for index in (0..self.ids.len()).rev() {
            if !targets.iter().any(|t| t.id == self.ids[index]) {
                self.ids.remove(index);
                let _ = self.worker.send(Change::Remove(index));
            }
        }
        for target in targets {
            if !self.ids.contains(&target.id) {
                self.ids.push(target.id);
                let _ = self.worker.send(Change::Add(link_target(target)));
            }
        }
    }

    pub fn finish(self) {
        let _ = self.worker.finish();
    }
}

fn link_target(target: Target) -> LinkTarget {
    LinkTarget {
        endpoint: target.endpoint,
        vod: target.vod,
    }
}
