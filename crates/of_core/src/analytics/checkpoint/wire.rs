//! Version-one little-endian state encoding with bounds checked before allocation.
//!
//! Key declarations and helpers are `MAGIC`, `MAX_REPLAY_WINDOWS`, `Reader`, `validate_tickbar`,
//! `validate_tick_time`, plus related private support code. The file is grouped under
//! `crates/of_core/src/analytics/checkpoint` beside `contracts`, `validation`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;

const MAGIC: &[u8; 8] = b"OFACST\0\0";

const MAX_REPLAY_WINDOWS: u64 = 1_048_576;

struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}
impl Reader<'_> {
    fn read<const N: usize>(&mut self) -> Result<[u8; N], AnalyticsStateError> {
        let end = self
            .position
            .checked_add(N)
            .ok_or(AnalyticsStateError::InvalidState)?;
        let value = self
            .bytes
            .get(self.position..end)
            .ok_or(AnalyticsStateError::InvalidState)?;
        self.position = end;
        value
            .try_into()
            .map_err(|_| AnalyticsStateError::InvalidState)
    }
    fn i64(&mut self) -> Result<i64, AnalyticsStateError> {
        Ok(i64::from_le_bytes(self.read()?))
    }
    fn u64(&mut self) -> Result<u64, AnalyticsStateError> {
        Ok(u64::from_le_bytes(self.read()?))
    }
    fn rows(&mut self, max: usize, width: usize) -> Result<usize, AnalyticsStateError> {
        let count = u32::from_le_bytes(self.read()?) as usize;
        if count > max {
            return Err(AnalyticsStateError::Capacity);
        }
        if count
            .checked_mul(width)
            .is_none_or(|size| size > self.bytes.len() - self.position)
        {
            return Err(AnalyticsStateError::InvalidState);
        }
        Ok(count)
    }
    fn samples(&mut self, max: usize) -> Result<Vec<RecentTradeSample>, AnalyticsStateError> {
        let count = self.rows(max, 24)?;
        let mut samples = Vec::new();
        samples
            .try_reserve_exact(count)
            .map_err(|_| AnalyticsStateError::AllocationFailed)?;
        for _ in 0..count {
            samples.push(RecentTradeSample {
                price: self.i64()?,
                size: self.i64()?,
                ts_exchange_ns: self.u64()?,
            });
        }
        Ok(samples)
    }
}

pub(super) fn validate_tickbar(tickbar: &TickbarState) -> Result<(), AnalyticsStateError> {
    if tickbar.interval_ns <= 0 {
        return Err(AnalyticsStateError::InvalidState);
    }
    let origin = tickbar.ticks.first().map_or(Ok(0), |tick| {
        replay_origin(tick.ts_exchange_ns as i64, tickbar.interval_ns)
    })?;
    let mut last = None;
    let mut bucket = None;
    let mut volume = 0i64;
    let mut numerator = 0i64;
    for tick in &tickbar.ticks {
        // Match the existing tickbar integer-to-timestamp conversion exactly.
        let timestamp = tick.ts_exchange_ns as i64;
        if last.is_some_and(|last| timestamp < last) {
            return Err(AnalyticsStateError::InvalidState);
        }
        validate_tick_time(timestamp, tickbar.interval_ns, origin)?;
        let current_bucket = timestamp.max(0) / tickbar.interval_ns;
        if bucket != Some(current_bucket) {
            volume = 0;
            numerator = 0;
            bucket = Some(current_bucket);
        }
        // Reproduce Tick::from_trade conversion before checking upstream i64 arithmetic.
        let price = (tick.price as f64) as i64;
        let size = (tick.size as f64) as i64;
        volume = volume
            .checked_add(size)
            .ok_or(AnalyticsStateError::InvalidState)?;
        let value = price
            .checked_mul(size)
            .ok_or(AnalyticsStateError::InvalidState)?;
        numerator = numerator
            .checked_add(value)
            .ok_or(AnalyticsStateError::InvalidState)?;
        last = Some(timestamp);
    }
    Ok(())
}

pub(super) fn validate_tick_time(
    timestamp: i64,
    interval: i64,
    origin: i32,
) -> Result<(), AnalyticsStateError> {
    if interval <= 0 {
        return Err(AnalyticsStateError::InvalidState);
    }
    if timestamp >= 0 {
        let bucket = i128::from(timestamp) / i128::from(interval);
        if (bucket + 1) * i128::from(interval) > i128::from(i64::MAX) {
            return Err(AnalyticsStateError::InvalidState);
        }
        let distance = i128::from(timestamp) - i128::from(origin) * 1_000_000_000;
        if distance < 0 {
            return Err(AnalyticsStateError::InvalidState);
        }
        if distance / i128::from(interval) > i128::from(MAX_REPLAY_WINDOWS) {
            return Err(AnalyticsStateError::Capacity);
        }
    }
    Ok(())
}

// Shift only empty leading windows. A whole-second offset that is also an exact
// interval multiple preserves the zero-anchored bar grid and all emitted bars.
pub(super) fn replay_origin(timestamp: i64, interval: i64) -> Result<i32, AnalyticsStateError> {
    if interval <= 0 {
        return Err(AnalyticsStateError::InvalidState);
    }
    if timestamp < 0 {
        return Ok(0);
    }
    let mut left = interval as u64;
    let mut right = 1_000_000_000u64;
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    let cycle = i128::from(interval) / i128::from(left) * 1_000_000_000;
    let representable = i128::from(i32::MAX) * 1_000_000_000;
    let shifted = (i128::from(timestamp).min(representable) / cycle) * cycle;
    Ok((shifted / 1_000_000_000) as i32)
}

#[cfg(feature = "tickbar")]
pub(super) fn tickbar_for_replay(
    interval: i64,
    first_timestamp: i64,
) -> Result<tickbar::TickAggregator, AnalyticsStateError> {
    let origin = replay_origin(first_timestamp, interval)?;
    validate_tick_time(first_timestamp, interval, origin)?;
    tickbar::TickAggregator::builder()
        .interval(std::time::Duration::from_nanos(interval as u64))
        .align_to_exchange(origin)
        // Replay work may traverse empty windows, but retained bar storage must
        // stay bounded by recorded ticks rather than by elapsed wall time.
        .fill_gaps(false)
        .build()
        .map_err(|_| AnalyticsStateError::InvalidState)
}

impl AnalyticsAccumulatorState {
    /// Encodes schema one deterministically without draining any live accumulator.
    /// Profile rows are price-sorted; native integers retain their exact bit widths.
    /// This is an integrity-neutral payload; durable stores must verify their own
    /// checksum, identity and WAL anchor before handing it to a runtime restore.
    ///
    /// # Errors
    /// Returns reservation/count overflow or bounded tickbar replay failure.
    pub fn to_bytes(&self) -> Result<Vec<u8>, AnalyticsStateError> {
        if let Some(tickbar) = &self.tickbar {
            validate_tickbar(tickbar)?;
        }
        let ticks = self.tickbar.as_ref().map_or(0, |t| t.ticks.len());
        let size = 163usize
            .checked_add(
                self.profile
                    .len()
                    .checked_mul(16)
                    .ok_or(AnalyticsStateError::Capacity)?,
            )
            .and_then(|size| size.checked_add(self.recent.len().checked_mul(24)?))
            .and_then(|size| size.checked_add(ticks.checked_mul(24)?))
            .and_then(|size| size.checked_add(if self.tickbar.is_some() { 12 } else { 0 }))
            .ok_or(AnalyticsStateError::Capacity)?;
        let mut out = Vec::new();
        out.try_reserve_exact(size)
            .map_err(|_| AnalyticsStateError::AllocationFailed)?;
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&ANALYTICS_STATE_SCHEMA_VERSION.to_le_bytes());
        out.push(u8::from(self.tickbar.is_some()));
        let s = &self.snapshot;
        for value in [
            s.delta,
            s.cumulative_delta,
            s.buy_volume,
            s.sell_volume,
            s.last_price,
            s.point_of_control,
            s.value_area_low,
            s.value_area_high,
        ] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        out.extend_from_slice(&self.trade_count.to_le_bytes());
        out.extend_from_slice(&self.turnover.to_le_bytes());
        let c = &self.candle;
        for value in [c.open, c.high, c.low, c.close] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        for value in [c.trade_count, c.first_ts_exchange_ns, c.last_ts_exchange_ns] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        let count = u32::try_from(self.profile.len()).map_err(|_| AnalyticsStateError::Capacity)?;
        out.extend_from_slice(&count.to_le_bytes());
        for &(price, volume) in &self.profile {
            out.extend_from_slice(&price.to_le_bytes());
            out.extend_from_slice(&volume.to_le_bytes());
        }
        encode_samples(&mut out, &self.recent)?;
        if let Some(tickbar) = &self.tickbar {
            out.extend_from_slice(&tickbar.interval_ns.to_le_bytes());
            encode_samples(&mut out, &tickbar.ticks)?;
        }
        Ok(out)
    }

    /// Decodes a complete versioned state payload under explicit allocation bounds.
    /// Unknown versions, trailing bytes, duplicate/unordered profile prices,
    /// invalid counts and inconsistent native candle/history counts are rejected.
    /// Active tickbar payloads can be inspected on builds without that feature;
    /// constructing an accumulator from them still requires feature support.
    ///
    /// # Errors
    /// Returns schema, malformed-state, capacity or reservation failures. Input
    /// is borrowed, never consumed or mutated, including at every truncated prefix.
    pub fn from_bytes(
        bytes: &[u8],
        limits: AnalyticsStateLimits,
    ) -> Result<Self, AnalyticsStateError> {
        let max_size =
            183 + limits.profile_levels * 16 + MAX_SESSION_TRADES * 24 + limits.tickbar_ticks * 24;
        if bytes.len() > max_size {
            return Err(AnalyticsStateError::Capacity);
        }
        let mut reader = Reader { bytes, position: 0 };
        if &reader.read::<8>()? != MAGIC {
            return Err(AnalyticsStateError::InvalidState);
        }
        if u16::from_le_bytes(reader.read()?) != ANALYTICS_STATE_SCHEMA_VERSION {
            return Err(AnalyticsStateError::UnsupportedVersion);
        }
        let flags = reader.read::<1>()?[0];
        if flags > 1 {
            return Err(AnalyticsStateError::InvalidState);
        }
        let snapshot = AnalyticsSnapshot {
            delta: reader.i64()?,
            cumulative_delta: reader.i64()?,
            buy_volume: reader.i64()?,
            sell_volume: reader.i64()?,
            last_price: reader.i64()?,
            point_of_control: reader.i64()?,
            value_area_low: reader.i64()?,
            value_area_high: reader.i64()?,
        };
        let trade_count = reader.u64()?;
        let turnover = i128::from_le_bytes(reader.read()?);
        let candle = SessionCandleSnapshot {
            open: reader.i64()?,
            high: reader.i64()?,
            low: reader.i64()?,
            close: reader.i64()?,
            trade_count: reader.u64()?,
            first_ts_exchange_ns: reader.u64()?,
            last_ts_exchange_ns: reader.u64()?,
        };
        let count = reader.rows(limits.profile_levels, 16)?;
        let mut profile = Vec::new();
        profile
            .try_reserve_exact(count)
            .map_err(|_| AnalyticsStateError::AllocationFailed)?;
        for _ in 0..count {
            let row = (reader.i64()?, reader.i64()?);
            if profile
                .last()
                .is_some_and(|prior: &(i64, i64)| prior.0 >= row.0)
            {
                return Err(AnalyticsStateError::InvalidState);
            }
            profile.push(row);
        }
        let recent = reader.samples(MAX_SESSION_TRADES)?;
        if candle.trade_count != trade_count || recent.len() as u64 > trade_count {
            return Err(AnalyticsStateError::InvalidState);
        }
        let tickbar = if flags == 1 {
            let state = TickbarState {
                interval_ns: reader.i64()?,
                ticks: reader.samples(limits.tickbar_ticks)?,
            };
            validate_tickbar(&state)?;
            Some(state)
        } else {
            None
        };
        if reader.position != bytes.len() {
            return Err(AnalyticsStateError::InvalidState);
        }
        let state = Self {
            snapshot,
            profile,
            trade_count,
            turnover,
            candle,
            recent,
            tickbar,
        };
        validation::validate_native(&state)?;
        Ok(state)
    }
}

fn encode_samples(
    out: &mut Vec<u8>,
    samples: &[RecentTradeSample],
) -> Result<(), AnalyticsStateError> {
    let count = u32::try_from(samples.len()).map_err(|_| AnalyticsStateError::Capacity)?;
    out.extend_from_slice(&count.to_le_bytes());
    for sample in samples {
        out.extend_from_slice(&sample.price.to_le_bytes());
        out.extend_from_slice(&sample.size.to_le_bytes());
        out.extend_from_slice(&sample.ts_exchange_ns.to_le_bytes());
    }
    Ok(())
}
