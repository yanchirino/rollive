use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use super::pool_encoder::PoolEncoder;
use super::subscriber::{Subscriber, deliver, fail};
use super::subscribers::Subscribers;
use crate::error::OutputError;
use crate::stream_spec::StreamSpec;

/// An encoder on its own thread (libav contexts are not `Send`); dropping it lets the encoder
/// drain to whoever still listens before the thread ends.
pub struct Worker<E: PoolEncoder> {
    input: Option<E::Sender>,
    pub subscribers: Subscribers,
    pub spec: StreamSpec,
    pub fallback: bool,
    pub surfaces: bool,
    pub control: E::Control,
    pub refs: usize,
    thread: Option<JoinHandle<()>>,
}

impl<E: PoolEncoder + 'static> Worker<E> {
    pub fn start(settings: E::Settings) -> Result<Self, OutputError> {
        let (input, inputs) = E::channel();
        let (ready, opened) = std::sync::mpsc::channel();
        let subscribers: Subscribers = Arc::default();
        let shared = Arc::clone(&subscribers);
        let control = E::Control::default();
        let applied = control.clone();
        let thread = thread::spawn(move || {
            rollive_realtime::raise_thread_priority();
            match E::open(settings) {
                Ok(encoder) => {
                    let opened = (encoder.spec(), encoder.fallback(), encoder.reads_surfaces());
                    let _ = ready.send(Ok(opened));
                    run(encoder, inputs, &shared, &applied);
                }
                Err(error) => {
                    let _ = ready.send(Err(error));
                }
            }
        });
        let (spec, fallback, surfaces) = opened.recv().map_err(|_| OutputError::NoEncoder)??;
        Ok(Self {
            input: Some(input),
            subscribers,
            spec,
            fallback,
            surfaces,
            control,
            refs: 0,
            thread: Some(thread),
        })
    }

    /// Hands `input` to the encoder; false when it is still busy and the input is skipped.
    pub fn push(&self, input: E::Input) -> bool {
        self.input
            .as_ref()
            .is_some_and(|sender| E::send(sender, input))
    }
}

impl<E: PoolEncoder> std::fmt::Debug for Worker<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Worker")
            .field("spec", &self.spec)
            .field("fallback", &self.fallback)
            .field("refs", &self.refs)
            .finish_non_exhaustive()
    }
}

impl<E: PoolEncoder> Drop for Worker<E> {
    fn drop(&mut self) {
        drop(self.input.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run<E: PoolEncoder>(
    mut encoder: E,
    inputs: Receiver<E::Input>,
    subscribers: &Mutex<Vec<Subscriber>>,
    control: &E::Control,
) {
    for input in inputs {
        encoder.apply(control);
        match encoder.encode(input) {
            Ok(packets) => deliver(subscribers, packets),
            Err(error) => {
                fail(subscribers, &error.to_string());
                return;
            }
        }
    }
    if let Ok(packets) = encoder.flush() {
        deliver(subscribers, packets);
    }
}
