//! Snapshot acceptance, complete replay and server-directed retry policy.
//!
//! Key declarations and helpers are `retry_after`. The file is grouped under
//! `crates/of_adapters/src/venues/binance/snapshot_service` beside `capture`, `contracts`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::transport::HttpResponse;
use BinanceSnapshotError as Error;
use BinanceSnapshotState as State;

impl BinanceSnapshotAdapter {
    pub(super) fn replay(&mut self, index: usize) {
        self.slots[index].needs_replay = false;
        let slot = &self.slots[index];
        let Some(snapshot) = &slot.snapshot else {
            return;
        };
        let mut messages = Vec::new();
        if messages.try_reserve_exact(self.records.len()).is_err() {
            self.fail_symbol(index, Error::Capacity);
            return;
        }
        messages.extend(
            self.records
                .iter()
                .filter(|record| record.id == slot.id)
                .map(|record| BinanceDepthReplayMessage::new(&record.payload, record.received)),
        );
        let result = self.inner.install_depth_replay_before(
            &slot.symbol,
            &snapshot.payload,
            snapshot.received,
            &messages,
            Some(slot.deadline),
        );
        match result {
            Ok(true) => {
                self.clear_capture(index);
                self.slots[index].state = State::Ready;
                self.slots[index].last_error = None;
                self.slots[index].last_attempt_error = None;
            }
            Ok(false) => self.slots[index].state = State::AwaitingBridge,
            Err(BinanceDepthError::EventCapacity) if !self.inner.queue.is_empty() => {
                self.slots[index].needs_replay = true;
                self.slots[index].last_error = Some(Error::Depth(BinanceDepthError::EventCapacity));
            }
            Err(BinanceDepthError::SequenceGap | BinanceDepthError::StaleSnapshot) => {
                self.retry(
                    index,
                    Error::Depth(BinanceDepthError::StaleSnapshot),
                    self.policy.retry_delay,
                );
            }
            Err(BinanceDepthError::RecoveryDeadline) => self.fail_symbol(index, Error::TimedOut),
            Err(error) => self.fail_symbol(index, Error::Depth(error)),
        }
    }

    pub(super) fn accept_snapshot(&mut self, index: usize, payload: &str, received: u64) {
        let sequence = match depth::snapshot(payload, self.policy.payload) {
            Ok(snapshot) => snapshot.sequence,
            Err(error) => {
                self.fail_symbol(index, Error::Depth(error));
                return;
            }
        };
        if self.slots[index]
            .first
            .is_some_and(|first| sequence < first)
        {
            self.retry(
                index,
                Error::Depth(BinanceDepthError::StaleSnapshot),
                self.policy.retry_delay,
            );
            return;
        }
        self.release_snapshot(index);
        if payload.len() > self.policy.bytes - self.bytes {
            self.fail_symbol(index, Error::Capacity);
            return;
        }
        let payload = match copy_text(payload) {
            Ok(payload) => payload,
            Err(error) => {
                self.fail_symbol(index, error);
                return;
            }
        };
        self.bytes += payload.len();
        self.slots[index].snapshot = Some(StoredSnapshot { payload, received });
        self.slots[index].state = State::AwaitingBridge;
        self.slots[index].needs_replay = true;
    }

    pub(super) fn http_response(&mut self, index: usize, response: HttpResponse) {
        if response.status() == 200 {
            match std::str::from_utf8(response.body()) {
                Ok(payload) => self.accept_snapshot(index, payload, BinanceAdapter::now_ns()),
                Err(_) => self.fail_symbol(index, Error::Depth(BinanceDepthError::InvalidPayload)),
            }
            return;
        }
        let status = response.status();
        if matches!(status, 418 | 429) || (500..=599).contains(&status) {
            let headers: Vec<_> = response
                .headers()
                .iter()
                .filter(|field| field.name() == "retry-after")
                .collect();
            let delay = match headers.as_slice() {
                [] if status != 418 && status != 429 => Ok(self.policy.retry_delay),
                [header] => {
                    retry_after(header.value()).map(|delay| delay.max(self.policy.retry_delay))
                }
                _ => Err(Error::RetryAfter),
            };
            match delay {
                Ok(delay) => {
                    // Binance rate limits are IP-wide; even another symbol must
                    // not issue REST requests during the server's backoff window.
                    if let Some(until) = Instant::now().checked_add(delay) {
                        self.rest_not_before =
                            Some(self.rest_not_before.map_or(until, |old| old.max(until)));
                        self.retry(index, Error::HttpStatus(status), delay);
                    } else {
                        self.rest_blocked = true;
                        self.fail_symbol(index, Error::RetryAfter);
                    }
                }
                Err(error) => {
                    self.rest_blocked = true;
                    self.fail_symbol(index, error);
                }
            }
        } else {
            self.fail_symbol(index, Error::HttpStatus(status));
        }
    }

    pub(super) fn retry(&mut self, index: usize, error: Error, delay: Duration) {
        self.slots[index].last_attempt_error = Some(error);
        self.release_snapshot(index);
        self.slots[index].needs_replay = false;
        if self.slots[index].attempts >= self.policy.attempts {
            self.fail_symbol(index, Error::AttemptsExhausted);
            return;
        }
        let Some(next) = Instant::now()
            .checked_add(delay)
            .filter(|next| *next < self.slots[index].deadline)
        else {
            self.fail_symbol(index, Error::RetryAfter);
            return;
        };
        self.slots[index].state = State::Retrying;
        self.slots[index].next_attempt = next;
        self.slots[index].last_error = Some(error);
    }
}

pub(super) fn retry_after(value: &[u8]) -> Result<Duration, Error> {
    if value.is_empty() || !value.iter().all(u8::is_ascii_digit) {
        return Err(Error::RetryAfter);
    }
    let seconds = value
        .iter()
        .try_fold(0u64, |number, digit| {
            number
                .checked_mul(10)
                .and_then(|number| number.checked_add(u64::from(digit - b'0')))
        })
        .filter(|seconds| *seconds <= 300)
        .ok_or(Error::RetryAfter)?;
    Ok(Duration::from_secs(seconds))
}
