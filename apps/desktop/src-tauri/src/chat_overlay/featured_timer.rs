use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use super::overlay_draw::{FeaturedQueueState, featured_changed};
use crate::setups::support::SetupState;
use crate::shared::lock;

const TICK: Duration = Duration::from_millis(200);

/// Moves the featured queue on when the message on screen has had its time.
pub fn start_featured_timer(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        loop {
            thread::sleep(TICK);
            let duration = lock(&app.state::<SetupState>()).prefs().featured.duration();
            let moved = lock(&app.state::<FeaturedQueueState>()).tick(Instant::now(), duration);
            if moved {
                featured_changed(&app);
            }
        }
    });
}
