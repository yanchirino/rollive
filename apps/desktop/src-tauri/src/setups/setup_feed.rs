use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use arc_swap::{ArcSwap, ArcSwapOption};
use rollive_setup::{AppPrefs, Setup};

use crate::shared::lock;

/// The active setup and the preferences as last published by the setup service, readable from
/// any thread without its lock.
#[derive(Debug, Clone)]
pub struct SetupFeed {
    setup: Arc<ArcSwapOption<Setup>>,
    prefs: Arc<ArcSwap<AppPrefs>>,
    listeners: Arc<Mutex<Vec<Sender<()>>>>,
}

impl SetupFeed {
    pub fn new(setup: Option<Setup>, prefs: AppPrefs) -> Self {
        Self {
            setup: Arc::new(ArcSwapOption::from_pointee(setup)),
            prefs: Arc::new(ArcSwap::from_pointee(prefs)),
            listeners: Arc::default(),
        }
    }

    pub fn setup(&self) -> Option<Arc<Setup>> {
        self.setup.load_full()
    }

    pub fn prefs(&self) -> Arc<AppPrefs> {
        self.prefs.load_full()
    }

    pub fn snapshot(&self) -> (Option<Arc<Setup>>, Arc<AppPrefs>) {
        (self.setup(), self.prefs())
    }

    /// Sends `()` to `listener` after every published change, so a burst of changes may leave
    /// several queued.
    pub fn subscribe(&self, listener: Sender<()>) {
        lock(&self.listeners).push(listener);
    }

    pub(super) fn publish_setup(&self, setup: Option<Arc<Setup>>) {
        self.setup.store(setup);
        self.notify();
    }

    pub(super) fn publish_prefs(&self, prefs: AppPrefs) {
        self.prefs.store(Arc::new(prefs));
        self.notify();
    }

    fn notify(&self) {
        lock(&self.listeners).retain(|listener| listener.send(()).is_ok());
    }
}
