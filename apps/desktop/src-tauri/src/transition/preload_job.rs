use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use rollive_scene::StingerSettings;

use super::preloaded_clip::{PRELOAD_BUDGET_BYTES, PreloadedClip};

/// A stinger's clip and separate matte, decoded into memory.
#[derive(Debug, Clone)]
pub struct Preloaded {
    pub clip: Arc<PreloadedClip>,
    pub matte: Option<Arc<PreloadedClip>>,
}

/// Decodes a stinger into memory on its own thread; `None` arrives when it does not fit the
/// budget. Dropping the job abandons the decoding.
#[derive(Debug)]
pub struct PreloadJob {
    result: Option<Receiver<Option<Preloaded>>>,
    done: Option<Preloaded>,
    stop: Arc<AtomicBool>,
}

fn decode(settings: &StingerSettings, stop: &AtomicBool) -> Option<Preloaded> {
    let clip = PreloadedClip::decode(&settings.media(&settings.path), PRELOAD_BUDGET_BYTES, stop)?;
    let matte = match settings.separate_matte() {
        Some(path) => {
            let left = PRELOAD_BUDGET_BYTES.saturating_sub(clip.bytes());
            Some(Arc::new(PreloadedClip::decode(
                &settings.media(path),
                left,
                stop,
            )?))
        }
        None => None,
    };
    Some(Preloaded {
        clip: Arc::new(clip),
        matte,
    })
}

impl PreloadJob {
    pub fn spawn(settings: StingerSettings) -> Self {
        let (send, result) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        thread::spawn(move || {
            let _ = send.send(decode(&settings, &stopped));
        });
        Self {
            result: Some(result),
            done: None,
            stop,
        }
    }

    /// The decoded stinger, once it is ready.
    pub fn ready(&mut self) -> Option<Preloaded> {
        if let Some(result) = &self.result {
            match result.try_recv() {
                Ok(done) => self.finish(done),
                Err(TryRecvError::Disconnected) => self.finish(None),
                Err(TryRecvError::Empty) => {}
            }
        }
        self.done.clone()
    }

    fn finish(&mut self, done: Option<Preloaded>) {
        self.result = None;
        self.done = done;
    }
}

impl Drop for PreloadJob {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
