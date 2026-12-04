use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use rollive_content::load_image;
use rollive_media::{Frame, encoded_alpha};

use super::slide_composer::fit_slide;

/// Slides kept decoded on each side of the current one.
const SLIDE_BUFFER: usize = 5;

/// Decodes and fits slides on its own thread, keeping only those near the current one. A slide
/// that fails to load stays transparent.
#[derive(Debug)]
pub struct SlideLoader {
    count: usize,
    requests: Sender<usize>,
    results: Receiver<(usize, Option<Frame>)>,
    cache: HashMap<usize, Frame>,
    requested: HashSet<usize>,
}

impl SlideLoader {
    pub fn new(files: Vec<PathBuf>, size: (u32, u32)) -> Self {
        let count = files.len();
        let (requests, wanted) = mpsc::channel::<usize>();
        let (done, results) = mpsc::channel();
        thread::spawn(move || {
            for index in wanted {
                let frame =
                    files
                        .get(index)
                        .and_then(|path| load_image(path).ok())
                        .map(|mut image| {
                            encoded_alpha(&mut image.rgba);
                            fit_slide(&image, size)
                        });
                if done.send((index, frame)).is_err() {
                    return;
                }
            }
        });
        Self {
            count,
            requests,
            results,
            cache: HashMap::new(),
            requested: HashSet::new(),
        }
    }

    /// Takes finished slides; `true` when any arrived.
    pub fn receive(&mut self) -> bool {
        let mut arrived = false;
        while let Ok((index, frame)) = self.results.try_recv() {
            if let Some(frame) = frame
                && self.requested.contains(&index)
            {
                self.cache.insert(index, frame);
                arrived = true;
            }
        }
        arrived
    }

    /// Asks for the slides around `current` and `also`, and forgets the others.
    pub fn keep_near(&mut self, current: usize, also: &[usize]) {
        if self.count == 0 {
            return;
        }
        let reach = SLIDE_BUFFER.min(self.count / 2);
        let wanted: HashSet<usize> = (0..=reach)
            .flat_map(|step| {
                [
                    (current + step) % self.count,
                    (current + self.count - step % self.count) % self.count,
                ]
            })
            .chain(also.iter().copied().filter(|i| *i < self.count))
            .collect();
        for index in &wanted {
            if self.requested.insert(*index) {
                let _ = self.requests.send(*index);
            }
        }
        self.requested.retain(|index| wanted.contains(index));
        self.cache.retain(|index, _| wanted.contains(index));
    }

    pub fn slide(&self, index: usize) -> Option<Frame> {
        self.cache.get(&index).cloned()
    }
}
