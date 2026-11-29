//! Single-flight HTTP ownership; endpoint/configuration is moved, never shared or cloned.
//!
//! Key declarations and helpers are `Completion`, `PreparedFetch`, `Fetch`, `target`. The file is
//! grouped under `crates/of_adapters/src/venues/binance/snapshot_service` beside `capture`,
//! `contracts`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use super::{BinanceSnapshotError as Error, BinanceSnapshotPolicy};
use crate::transport::{
    HttpEndpoint, HttpError, HttpLimits, HttpMethod, HttpRequest, HttpResponse, HttpTransport,
    TransportCancellation, TransportControl,
};
use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    thread::{self, JoinHandle},
    time::Instant,
};

type Completion = (HttpEndpoint, Result<HttpResponse, HttpError>);
pub(super) struct PreparedFetch {
    request: HttpRequest,
    limits: HttpLimits,
    control: TransportControl,
    cancellation: TransportCancellation,
}
impl PreparedFetch {
    pub fn new(
        symbol: &str,
        policy: BinanceSnapshotPolicy,
        deadline: Instant,
    ) -> Result<Self, Error> {
        let request = HttpRequest::new(HttpMethod::Get, &target(symbol, policy.snapshot_limit))
            .map_err(Error::Http)?;
        let limits = HttpLimits::new(16 * 1024, 128, policy.payload, policy.payload + 65_536)
            .map_err(Error::Http)?;
        let cancellation = TransportCancellation::default();
        let request_deadline = Instant::now()
            .checked_add(policy.request_timeout)
            .ok_or(Error::InvalidConfig)?;
        let control =
            TransportControl::at_deadline(deadline.min(request_deadline), cancellation.clone());
        control.remaining().map_err(|_| Error::TimedOut)?;
        Ok(Self {
            request,
            limits,
            control,
            cancellation,
        })
    }
}
pub(super) struct Fetch {
    pub id: u64,
    cancellation: TransportCancellation,
    receiver: Receiver<Completion>,
    thread: Option<JoinHandle<()>>,
}
impl Fetch {
    pub fn start(id: u64, endpoint: HttpEndpoint, prepared: PreparedFetch) -> Result<Self, Error> {
        let PreparedFetch {
            request,
            limits,
            control,
            cancellation,
        } = prepared;
        let (sender, receiver) = mpsc::sync_channel(1);
        let thread = thread::Builder::new()
            .name("of-binance-snapshot".into())
            .spawn(move || {
                let response = HttpTransport.execute(&endpoint, &request, limits, &control);
                let _ = sender.send((endpoint, response));
            })
            .map_err(|_| Error::Worker)?;
        Ok(Self {
            id,
            cancellation,
            receiver,
            thread: Some(thread),
        })
    }
    pub fn complete(&mut self) -> Result<Option<Completion>, Error> {
        match self.receiver.try_recv() {
            Ok(result) => {
                if self.thread.take().expect("owned worker").join().is_err() {
                    return Err(Error::Worker);
                }
                Ok(Some(result))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(Error::Worker),
        }
    }
    pub fn cancel(mut self) -> Result<HttpEndpoint, Error> {
        self.cancellation.cancel();
        if let Some(thread) = self.thread.take() {
            thread.join().map_err(|_| Error::Worker)?;
        }
        self.receiver
            .try_recv()
            .map(|(endpoint, _)| endpoint)
            .map_err(|_| Error::Worker)
    }
}
impl Drop for Fetch {
    fn drop(&mut self) {
        self.cancellation.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub(super) fn target(symbol: &str, limit: usize) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut target = String::with_capacity(symbol.len() * 3 + 40);
    target.push_str("/api/v3/depth?symbol=");
    for byte in symbol.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            target.push(char::from(byte));
        } else {
            target.push('%');
            target.push(char::from(HEX[usize::from(byte >> 4)]));
            target.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
    target.push_str(&format!("&limit={limit}"));
    target
}
