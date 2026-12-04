use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use rollive_media::units::MICROS_PER_MS;

use super::inbox_item::InboxItem;
use super::packet_sink::PacketSink;
use super::pool_event::PoolEvent;
use crate::lock::lock;

#[derive(Debug)]
struct State<M> {
    items: VecDeque<InboxItem<M>>,
    newest_us: i64,
    read: u64,
    /// Entries read when the poster went away; nothing after them is handed to `recv`.
    closed_at: Option<u64>,
    released: bool,
    ended: bool,
    stalled: bool,
}

impl<M> State<M> {
    fn held_us(&self) -> i64 {
        self.items
            .iter()
            .find_map(|item| match item {
                InboxItem::Event(PoolEvent::Packet(packet)) => Some(packet.micros()),
                _ => None,
            })
            .map_or(0, |oldest| self.newest_us.saturating_sub(oldest))
    }

    fn closed(&self) -> bool {
        self.ended || self.closed_at.is_some_and(|at| self.read >= at)
    }
}

/// What an inbox, its poster and the encoders feeding it share.
#[derive(Debug)]
pub struct InboxQueue<M> {
    state: Mutex<State<M>>,
    readable: Condvar,
    writable: Condvar,
    capacity_us: i64,
}

impl<M> InboxQueue<M> {
    pub fn new(capacity_ms: u64) -> Self {
        let capacity_ms = i64::try_from(capacity_ms).unwrap_or(i64::MAX);
        Self {
            state: Mutex::new(State {
                items: VecDeque::new(),
                newest_us: i64::MIN,
                read: 0,
                closed_at: None,
                released: false,
                ended: false,
                stalled: false,
            }),
            readable: Condvar::new(),
            writable: Condvar::new(),
            capacity_us: capacity_ms.saturating_mul(MICROS_PER_MS),
        }
    }

    fn state(&self) -> MutexGuard<'_, State<M>> {
        lock(&self.state)
    }

    pub fn post(&self, message: M) -> Result<(), M> {
        let mut state = self.state();
        if state.ended {
            return Err(message);
        }
        state.items.push_back(InboxItem::Message(message));
        self.readable.notify_one();
        Ok(())
    }

    pub fn close(&self) {
        let mut state = self.state();
        let queued = state.read + state.items.len() as u64;
        state.closed_at.get_or_insert(queued);
        self.readable.notify_all();
    }

    pub fn recv(&self) -> Option<InboxItem<M>> {
        let mut state = self.state();
        loop {
            if state.closed() {
                return None;
            }
            if let Some(item) = state.items.pop_front() {
                state.read += 1;
                if state.items.is_empty() {
                    state.stalled = false;
                }
                self.writable.notify_all();
                return Some(item);
            }
            state = self
                .readable
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    pub fn drain(&self) -> Vec<InboxItem<M>> {
        let mut state = self.state();
        let items: Vec<_> = state.items.drain(..).collect();
        state.read += items.len() as u64;
        state.stalled = false;
        self.writable.notify_all();
        items
    }

    pub fn is_stalled(&self) -> bool {
        self.state().stalled
    }

    pub fn queued_ms(&self) -> u64 {
        u64::try_from(self.state().held_us() / MICROS_PER_MS).unwrap_or(0)
    }

    /// The reader is gone: what is queued is dropped and nothing is taken any more.
    pub fn end(&self) {
        let mut state = self.state();
        state.ended = true;
        state.items.clear();
        self.readable.notify_all();
        self.writable.notify_all();
    }
}

impl<M: Send> PacketSink for InboxQueue<M> {
    fn send(&self, event: PoolEvent) {
        let mut state = self.state();
        if let PoolEvent::Packet(packet) = &event {
            while !state.released && !state.ended && state.held_us() >= self.capacity_us {
                state.stalled = true;
                state = self
                    .writable
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            state.newest_us = state.newest_us.max(packet.micros());
        }
        if state.ended {
            return;
        }
        state.items.push_back(InboxItem::Event(event));
        self.readable.notify_one();
    }

    fn release(&self) {
        self.state().released = true;
        self.writable.notify_all();
    }
}
