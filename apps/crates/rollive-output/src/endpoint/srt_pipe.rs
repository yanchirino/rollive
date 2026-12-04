use std::io::{self, Write};
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use srt_tokio::SrtSocket;
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};

use super::connect_error::ConnectError;
use super::srt_endpoint::SrtEndpoint;

/// Seven 188-byte transport stream packets: the live-mode payload every SRT peer accepts.
pub(crate) const SRT_PAYLOAD: usize = 7 * 188;
const KEY_SIZE: u16 = 16;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(1);
const STATS_INTERVAL: Duration = Duration::from_millis(200);
const CONGESTED_POLL: Duration = Duration::from_millis(10);
const CONGESTION_HOLD: Duration = Duration::from_secs(1);
const PAYLOADS_IN_FLIGHT: usize = 4;

/// The SRT caller behind an in-memory MPEG-TS muxer. Writes block while the network cannot keep
/// up, so the link's own queue backs up and its priority dropping applies exactly as for the
/// other transports.
pub(crate) struct SrtPipe {
    payloads: Option<mpsc::Sender<Bytes>>,
    worker: Option<JoinHandle<()>>,
}

impl SrtPipe {
    pub fn connect(endpoint: &SrtEndpoint) -> Result<Self, ConnectError> {
        if !endpoint.is_valid() {
            return Err(ConnectError::Permanent);
        }
        let (payloads, pending) = mpsc::channel(PAYLOADS_IN_FLIGHT);
        let (ready, connected) = std::sync::mpsc::channel();
        let endpoint = endpoint.clone();
        let worker = thread::spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                let _ = ready.send(false);
                return;
            };
            runtime.block_on(async move {
                let socket = timeout(CONNECT_TIMEOUT, call(&endpoint)).await;
                let Ok(Ok(socket)) = socket else {
                    let _ = ready.send(false);
                    return;
                };
                let _ = ready.send(true);
                pump(socket, pending).await;
            });
        });
        let pipe = Self {
            payloads: Some(payloads),
            worker: Some(worker),
        };
        match connected.recv() {
            Ok(true) => Ok(pipe),
            _ => Err(ConnectError::Transient),
        }
    }
}

impl Write for SrtPipe {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let sent = self
            .payloads
            .as_ref()
            .is_some_and(|payloads| payloads.blocking_send(Bytes::copy_from_slice(buf)).is_ok());
        if sent {
            Ok(buf.len())
        } else {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for SrtPipe {
    fn drop(&mut self) {
        drop(self.payloads.take());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

async fn call(endpoint: &SrtEndpoint) -> io::Result<SrtSocket> {
    let address = endpoint.address().ok_or(io::ErrorKind::InvalidInput)?;
    let remote: SocketAddr = tokio::net::lookup_host(address)
        .await?
        .next()
        .ok_or(io::ErrorKind::AddrNotAvailable)?;
    let mut builder = SrtSocket::builder()
        .latency(endpoint.latency)
        .set(|options| options.session.statistics_interval = STATS_INTERVAL);
    if endpoint.encrypted() {
        builder = builder.encryption(KEY_SIZE, endpoint.passphrase.clone());
    }
    let stream_id = Some(endpoint.stream_id.as_str()).filter(|id| !id.is_empty());
    builder.call(remote, stream_id).await
}

/// Forwards payloads until the muxer side closes or the peer goes away. Once the sender drops
/// packets that missed the latency window, sending pauses for `CONGESTION_HOLD` after the last
/// such drop, and for as long as the peer has acknowledged nothing since: releasing into a peer
/// that is not reading would only hand the backlog to the sender's blind drops instead of the
/// link's priority dropping.
async fn pump(mut socket: SrtSocket, mut pending: mpsc::Receiver<Bytes>) {
    let congested = Arc::new(AtomicBool::new(false));
    let mut statistics = socket.statistics().clone();
    let shared = Arc::clone(&congested);
    let watcher = tokio::spawn(async move {
        let mut dropped = 0;
        let mut last_drop: Option<(Instant, u64)> = None;
        while let Some(stats) = statistics.next().await {
            if stats.tx_dropped_data > dropped {
                last_drop = Some((Instant::now(), stats.rx_ack));
            }
            dropped = stats.tx_dropped_data;
            let holding = last_drop
                .is_some_and(|(at, acks)| at.elapsed() < CONGESTION_HOLD || stats.rx_ack == acks);
            shared.store(holding, Ordering::Relaxed);
        }
    });
    'forward: loop {
        tokio::select! {
            payload = pending.recv() => {
                let Some(payload) = payload else { break };
                while congested.load(Ordering::Relaxed) {
                    tokio::select! {
                        () = sleep(CONGESTED_POLL) => {}
                        incoming = socket.next() => {
                            if !matches!(incoming, Some(Ok(_))) {
                                break 'forward;
                            }
                        }
                    }
                }
                if socket.send((Instant::now(), payload)).await.is_err() {
                    break;
                }
            }
            incoming = socket.next() => {
                if !matches!(incoming, Some(Ok(_))) {
                    break;
                }
            }
        }
    }
    watcher.abort();
    let _ = timeout(CLOSE_TIMEOUT, socket.close()).await;
}
