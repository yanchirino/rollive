use rollive_media::units::MS_PER_SECOND;
use rollive_setup::ReconnectSettings;

use crate::link_state::LinkState;

const MAX_DELAY_MS: u64 = 15 * 60 * MS_PER_SECOND;
const BASE_GROWTH: f64 = 1.5;
const GROWTH_JITTER: f64 = 0.05;

/// Backoff for one destination: the first wait is the configured delay, each following one
/// grows by a factor fixed per destination (1.5 plus up to 0.05 of jitter) up to 15 minutes,
/// and running out of retries fails the destination. Time is passed in so it tests without
/// sleeping.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reconnect {
    settings: ReconnectSettings,
    growth: f64,
    state: LinkState,
    attempt: u32,
    wait_ms: u64,
    retry_at_ms: u64,
}

impl Reconnect {
    /// `jitter` in 0…1 picks the growth factor.
    pub fn new(settings: ReconnectSettings, jitter: f64) -> Self {
        Self {
            settings,
            growth: BASE_GROWTH + jitter.clamp(0.0, 1.0) * GROWTH_JITTER,
            state: LinkState::Connecting,
            attempt: 0,
            wait_ms: 0,
            retry_at_ms: 0,
        }
    }

    pub fn with_random_jitter(settings: ReconnectSettings) -> Self {
        Self::new(settings, fastrand::f64())
    }

    pub fn growth(&self) -> f64 {
        self.growth
    }

    pub fn state(&self) -> LinkState {
        self.state
    }

    pub fn attempt(&self) -> u32 {
        self.attempt
    }

    pub fn reconnecting(&self) -> bool {
        self.state == LinkState::Reconnecting
    }

    /// Wait before the current retry.
    pub fn wait_ms(&self) -> u64 {
        self.wait_ms
    }

    pub fn connected(&mut self) {
        self.state = LinkState::Live;
        self.attempt = 0;
    }

    pub fn dropped(&mut self, now_ms: u64) {
        if !self.settings.enabled || self.attempt >= self.settings.max_retries {
            self.state = LinkState::Failed;
            return;
        }
        self.attempt += 1;
        self.state = LinkState::Reconnecting;
        self.wait_ms = delay_ms(self.settings, self.growth, self.attempt);
        self.retry_at_ms = now_ms + self.wait_ms;
    }

    pub fn give_up(&mut self) {
        self.state = LinkState::Failed;
    }

    pub fn should_retry(&self, now_ms: u64) -> bool {
        match self.state {
            LinkState::Connecting => true,
            LinkState::Reconnecting => now_ms >= self.retry_at_ms,
            LinkState::Live | LinkState::Failed => false,
        }
    }
}

/// Wait before retry `attempt` (from 1): each step truncates to whole milliseconds as it grows.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "waits stay far below 2^52 ms and are capped at 15 minutes"
)]
pub fn delay_ms(settings: ReconnectSettings, growth: f64, attempt: u32) -> u64 {
    let mut wait = u64::from(settings.retry_delay_s) * MS_PER_SECOND;
    for _ in 1..attempt {
        wait = ((wait as f64 * growth) as u64).min(MAX_DELAY_MS);
    }
    wait.min(MAX_DELAY_MS)
}
