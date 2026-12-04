use std::time::{Duration, Instant};

use rollive_scene::{
    MediaCommand, MediaState, SlideMode, SlidePlayback, SlideTransition, SlideshowBehavior,
    SlideshowSettings,
};

use super::slide_view::SlideView;

/// The slide timing and navigation of one slideshow, kept apart from its pictures.
#[derive(Debug, Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent playback flags that combine freely, as the reference keeps them"
)]
pub struct SlideshowState {
    count: usize,
    transition: SlideTransition,
    transition_ms: u32,
    cycle_ms: u64,
    playback: SlidePlayback,
    hide_when_done: bool,
    behavior: SlideshowBehavior,
    current: usize,
    from: Option<usize>,
    to: Option<usize>,
    started: Instant,
    duration: Duration,
    elapsed_ms: u64,
    last_tick: Instant,
    manual: bool,
    paused: bool,
    stopped: bool,
    restart_on_activate: bool,
    cut_next: bool,
    paused_while_inactive: bool,
    state: MediaState,
    seed: u64,
}

impl SlideshowState {
    /// A slideshow over `count` slides, showing its first one.
    pub fn new(settings: &SlideshowSettings, count: usize, now: Instant) -> Self {
        let mut state = Self {
            count,
            transition: settings.transition,
            transition_ms: settings.transition_ms,
            cycle_ms: u64::from(settings.cycle_ms()),
            playback: settings.playback,
            hide_when_done: settings.hide_when_done,
            behavior: settings.behavior,
            current: 0,
            from: None,
            to: None,
            started: now,
            duration: Duration::ZERO,
            elapsed_ms: 0,
            last_tick: now,
            manual: settings.mode == SlideMode::Manual,
            paused: false,
            stopped: false,
            restart_on_activate: false,
            cut_next: false,
            paused_while_inactive: false,
            state: MediaState::Stopped,
            seed: seed(),
        };
        state.restart_slides();
        if count > 0 {
            state.change(false, now);
            state.state = if state.manual {
                MediaState::Paused
            } else {
                MediaState::Playing
            };
        }
        state
    }

    pub fn state(&self) -> MediaState {
        self.state
    }

    pub fn current(&self) -> usize {
        self.current
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn is_manual(&self) -> bool {
        self.manual
    }

    /// What to draw at `now`.
    pub fn view(&self, now: Instant) -> SlideView {
        SlideView {
            from: self.from,
            to: self.to,
            progress: self.progress(now),
        }
    }

    /// Advances the slides on their own when automatic.
    pub fn tick(&mut self, now: Instant) {
        let elapsed = now.saturating_duration_since(self.last_tick);
        self.last_tick = now;
        if self.restart_on_activate && self.cut_next {
            self.elapsed_ms = 0;
            self.restart_slides();
            self.change(false, now);
            self.restart_on_activate = false;
            self.cut_next = false;
            self.stopped = false;
            return;
        }
        if self.paused_while_inactive || self.manual || self.stopped || self.paused {
            return;
        }
        if self.count == 0 {
            if self.to.is_some() {
                self.change(true, now);
            }
            return;
        }
        self.elapsed_ms += u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
        if self.elapsed_ms > self.cycle_ms {
            self.elapsed_ms -= self.cycle_ms;
            let once = self.playback == SlidePlayback::Once;
            if once && self.current == self.count - 1 {
                self.change(self.hide_when_done, now);
                return;
            }
            self.next(now);
        }
    }

    pub fn command(&mut self, command: MediaCommand, now: Instant) {
        match command {
            MediaCommand::Play => self.play_pause(false, now),
            MediaCommand::Pause => self.play_pause(true, now),
            MediaCommand::PlayPause => self.play_pause(!self.paused, now),
            MediaCommand::Restart => {
                self.restart_slides();
                self.elapsed_ms = 0;
                self.stopped = false;
                self.paused = false;
                self.change(false, now);
                self.state = MediaState::Playing;
            }
            MediaCommand::Stop => {
                self.restart_slides();
                self.elapsed_ms = 0;
                self.stopped = true;
                self.paused = false;
                self.change(true, now);
                self.state = MediaState::Stopped;
            }
            MediaCommand::Next => self.next(now),
            MediaCommand::Previous => self.previous(now),
            MediaCommand::Seek { .. } => {}
        }
    }

    pub fn activate(&mut self) {
        match self.behavior {
            SlideshowBehavior::StopRestart => {
                self.restart_on_activate = true;
                self.cut_next = true;
                self.state = MediaState::Playing;
            }
            SlideshowBehavior::PauseUnpause => {
                self.paused_while_inactive = false;
                self.state = MediaState::Playing;
            }
            SlideshowBehavior::AlwaysPlay => {}
        }
    }

    pub fn deactivate(&mut self) {
        if self.behavior == SlideshowBehavior::PauseUnpause {
            self.paused_while_inactive = true;
            self.state = MediaState::Paused;
        }
    }

    fn play_pause(&mut self, pause: bool, now: Instant) {
        if self.stopped {
            self.stopped = false;
            self.paused = false;
            self.change(false, now);
        } else {
            self.paused = pause;
            self.manual = pause;
        }
        self.state = if pause {
            MediaState::Paused
        } else {
            MediaState::Playing
        };
    }

    fn next(&mut self, now: Instant) {
        if self.count == 0 || self.progress(now) < 1.0 {
            return;
        }
        self.current = if self.playback == SlidePlayback::Random {
            self.random_other()
        } else {
            (self.current + 1) % self.count
        };
        self.change(false, now);
    }

    fn previous(&mut self, now: Instant) {
        if self.count == 0 || self.progress(now) < 1.0 {
            return;
        }
        self.current = if self.playback == SlidePlayback::Random {
            self.random_other()
        } else {
            self.current.checked_sub(1).unwrap_or(self.count - 1)
        };
        self.change(false, now);
    }

    fn restart_slides(&mut self) {
        self.current = if self.playback == SlidePlayback::Random && self.count > 0 {
            self.random_below(self.count)
        } else {
            0
        };
    }

    /// Moves to the current slide, or to nothing when `to_nothing` or there are no slides,
    /// which ends the slideshow.
    fn change(&mut self, to_nothing: bool, now: Instant) {
        let shown = self.shown(now);
        let has_slides = self.count > 0;
        if has_slides && self.cut_next {
            self.to = Some(self.current);
            self.from = None;
            self.duration = Duration::ZERO;
        } else if has_slides && !to_nothing {
            self.start_transition(shown, Some(self.current), now);
        } else {
            self.start_transition(shown, None, now);
            self.state = MediaState::Ended;
        }
    }

    fn start_transition(&mut self, from: Option<usize>, to: Option<usize>, now: Instant) {
        self.from = from;
        self.to = to;
        self.started = now;
        self.duration = if self.transition == SlideTransition::Cut {
            Duration::ZERO
        } else {
            Duration::from_millis(u64::from(self.transition_ms))
        };
    }

    /// The slide fully on screen at `now`, the target once its transition is done.
    fn shown(&self, now: Instant) -> Option<usize> {
        if self.progress(now) >= 1.0 {
            self.to
        } else {
            self.from
        }
    }

    fn progress(&self, now: Instant) -> f32 {
        if self.duration.is_zero() {
            return 1.0;
        }
        (now.saturating_duration_since(self.started).as_secs_f32() / self.duration.as_secs_f32())
            .min(1.0)
    }

    fn random_other(&mut self) -> usize {
        if self.count < 2 {
            return self.current;
        }
        loop {
            let next = self.random_below(self.count);
            if next != self.current {
                return next;
            }
        }
    }

    fn random_below(&mut self, bound: usize) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        usize::try_from(self.seed % bound as u64).unwrap_or(0)
    }
}

/// Any odd value keeps the generator from sticking at zero.
fn seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    u64::from(nanos) | 1
}
