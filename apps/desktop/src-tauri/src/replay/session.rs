use std::sync::mpsc::{self, Receiver, Sender};

use rollive_output::{EncoderPool, OutputError, PoolEvent, ReplayBuffer, ReplaySnapshot};

use super::replay_job::ReplayJob;
use crate::shared::{PoolTask, PoolWorker};

type Reply = Sender<ReplaySnapshot>;

/// A replay buffer on its own thread reading shared-encoder packets.
#[derive(Debug)]
pub struct Session {
    worker: PoolWorker<Reply, ()>,
}

impl PoolTask for ReplayBuffer {
    type Message = Reply;

    fn event(&mut self, event: PoolEvent) -> Result<(), OutputError> {
        if let PoolEvent::Packet(packet) = event {
            self.push(packet);
        }
        Ok(())
    }

    fn message(&mut self, reply: Reply) {
        let _ = reply.send(self.snapshot());
    }
}

impl Session {
    pub fn start(pool: &EncoderPool, job: &ReplayJob) -> Result<Self, OutputError> {
        let (seconds, megabytes) = (job.seconds, job.megabytes);
        let worker = PoolWorker::spawn(pool, &job.request, move |feed| {
            let specs = feed.subscription().specs().to_vec();
            let mut buffer = ReplayBuffer::new(specs, seconds, megabytes);
            let _ = feed.drive(&mut buffer);
            drop(feed);
        })?;
        Ok(Self { worker })
    }

    /// Asks the buffer's thread for a copy of what it holds; the answer comes on the receiver.
    pub fn snapshot(&self) -> Result<Receiver<ReplaySnapshot>, String> {
        let (reply, answer) = mpsc::channel();
        self.worker.send(reply).map_err(|e| e.to_string())?;
        Ok(answer)
    }

    /// Waits for the buffer to leave its encoders, so a stopped replay frees them at once.
    pub fn finish(self) {
        let _ = self.worker.finish();
    }
}
