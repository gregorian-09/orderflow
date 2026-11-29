//! Bounded little-endian fields for the runtime-owned schema, independent of serde.
//!
//! Key declarations and helpers are `Field`, `Key`, `Writer`, `Reader`. The file is grouped under
//! `crates/of_runtime/src/persistence/domain_checkpoint` beside `contracts`, `domain_wire`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

#[cfg(test)]
#[path = "testing/codec.rs"]
mod tests;
use super::contracts::*;
use sha2::{Digest, Sha256};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap},
    hash::Hash,
    mem::size_of,
};

pub(super) trait Field: Sized {
    const MIN: usize;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError>;
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError>;
}
pub(super) trait Key: Field {
    const IS_SYMBOL: bool;
    fn compare(&self, other: &Self) -> Ordering;
}
pub(super) struct Writer {
    pub(super) bytes: Vec<u8>,
    pub(super) limits: RuntimeCheckpointLimits,
    pub(super) rows: usize,
    size: usize,
    hash: Option<Sha256>,
}
impl Writer {
    pub(super) fn new(limits: RuntimeCheckpointLimits) -> Self {
        Self {
            bytes: Vec::new(),
            limits,
            rows: 0,
            size: 0,
            hash: None,
        }
    }
    pub(super) fn hashing(limits: RuntimeCheckpointLimits) -> Self {
        Self {
            hash: Some(Sha256::new()),
            ..Self::new(limits)
        }
    }
    pub(super) fn finish_hash(self) -> Result<([u8; 32], usize), RuntimeRestoreError> {
        Ok((
            self.hash
                .ok_or(RuntimeRestoreError::InvalidState)?
                .finalize()
                .into(),
            self.size,
        ))
    }
    pub(super) fn put(&mut self, bytes: &[u8]) -> Result<(), RuntimeRestoreError> {
        let len = self
            .size
            .checked_add(bytes.len())
            .ok_or(RuntimeRestoreError::Capacity)?;
        if len > self.limits.bytes {
            return Err(RuntimeRestoreError::Capacity);
        }
        self.size = len;
        if let Some(hash) = &mut self.hash {
            hash.update(bytes);
            return Ok(());
        }
        self.bytes
            .try_reserve(bytes.len())
            .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }
    fn count(&mut self, count: usize) -> Result<(), RuntimeRestoreError> {
        if self.hash.is_none() {
            self.rows = self
                .rows
                .checked_add(count)
                .ok_or(RuntimeRestoreError::Capacity)?;
            if self.rows > self.limits.rows {
                return Err(RuntimeRestoreError::Capacity);
            }
        }
        u32::try_from(count)
            .map_err(|_| RuntimeRestoreError::Capacity)?
            .write(self)
    }
    pub(super) fn blob(&mut self, bytes: &[u8]) -> Result<(), RuntimeRestoreError> {
        u32::try_from(bytes.len())
            .map_err(|_| RuntimeRestoreError::Capacity)?
            .write(self)?;
        self.put(bytes)
    }
}
pub(super) struct Reader<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) at: usize,
    pub(super) limits: RuntimeCheckpointLimits,
    pub(super) budget: of_core::AnalyticsOwnerStateBudget,
    pub(super) module_id: &'static str,
}
impl<'a> Reader<'a> {
    pub(super) fn new(
        bytes: &'a [u8],
        limits: RuntimeCheckpointLimits,
        module_id: &'static str,
    ) -> Result<Self, RuntimeRestoreError> {
        let native_limits =
            of_core::AnalyticsOwnerStateLimits::new(limits.bytes, limits.rows, limits.heap)
                .map_err(|_| RuntimeRestoreError::Capacity)?;
        Ok(Self {
            bytes,
            at: 0,
            limits,
            budget: of_core::AnalyticsOwnerStateBudget::new(native_limits),
            module_id,
        })
    }
    pub(super) fn take<const N: usize>(&mut self) -> Result<[u8; N], RuntimeRestoreError> {
        let end = self
            .at
            .checked_add(N)
            .ok_or(RuntimeRestoreError::InvalidState)?;
        let raw = self
            .bytes
            .get(self.at..end)
            .ok_or(RuntimeRestoreError::InvalidState)?;
        self.at = end;
        raw.try_into()
            .map_err(|_| RuntimeRestoreError::InvalidState)
    }
    pub(super) fn claim(&mut self, rows: usize, heap: usize) -> Result<(), RuntimeRestoreError> {
        self.budget
            .try_charge(rows, heap)
            .map_err(|_| RuntimeRestoreError::Capacity)
    }

    fn count<T: Field>(&mut self) -> Result<usize, RuntimeRestoreError> {
        let count = u32::read(self)? as usize;
        if count
            .checked_mul(T::MIN)
            .is_none_or(|n| n > self.bytes.len() - self.at)
        {
            return Err(RuntimeRestoreError::InvalidState);
        }
        let heap = count
            .checked_mul(size_of::<T>())
            .ok_or(RuntimeRestoreError::Capacity)?;
        self.claim(count, heap)?;
        Ok(count)
    }
    pub(super) fn blob(&mut self) -> Result<&'a [u8], RuntimeRestoreError> {
        let len = u32::read(self)? as usize;
        let end = self
            .at
            .checked_add(len)
            .ok_or(RuntimeRestoreError::InvalidState)?;
        let raw = self
            .bytes
            .get(self.at..end)
            .ok_or(RuntimeRestoreError::InvalidState)?;
        self.at = end;
        Ok(raw)
    }
    fn text(&mut self, max: usize) -> Result<String, RuntimeRestoreError> {
        let raw = self.blob()?;
        if raw.len() > max {
            return Err(RuntimeRestoreError::Capacity);
        }
        let text = std::str::from_utf8(raw).map_err(|_| RuntimeRestoreError::InvalidState)?;
        self.claim(0, raw.len())?;
        let mut value = String::new();
        value
            .try_reserve_exact(raw.len())
            .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
        value.push_str(text);
        Ok(value)
    }
    pub(super) fn owner_limits(
        &self,
    ) -> Result<of_core::AnalyticsOwnerStateLimits, RuntimeRestoreError> {
        of_core::AnalyticsOwnerStateLimits::new(
            self.limits.bytes,
            self.limits.rows,
            self.limits.heap,
        )
        .map_err(|_| RuntimeRestoreError::Capacity)
    }
}
macro_rules! number {
    ($($t:ty),+) => {$(
        impl Field for $t {
            const MIN: usize = size_of::<Self>();

            fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
                out.put(&self.to_le_bytes())
            }

            fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
                Ok(Self::from_le_bytes(input.take()?))
            }
        }
    )+};
}
number!(u8, u16, u32, u64, i64);
impl Field for f64 {
    const MIN: usize = 8;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        self.to_bits().write(out)
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        Ok(Self::from_bits(u64::read(input)?))
    }
}
impl Field for bool {
    const MIN: usize = 1;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        u8::from(*self).write(out)
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        match u8::read(input)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(RuntimeRestoreError::InvalidState),
        }
    }
}
impl<T: Field> Field for Option<T> {
    const MIN: usize = 1;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        self.is_some().write(out)?;
        if let Some(v) = self {
            v.write(out)?;
        }
        Ok(())
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        if bool::read(input)? {
            Ok(Some(T::read(input)?))
        } else {
            Ok(None)
        }
    }
}
impl Field for String {
    const MIN: usize = 4;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        out.blob(self.as_bytes())
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        input.text(input.limits.bytes)
    }
}
impl<T: Field> Field for Vec<T> {
    const MIN: usize = 4;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        out.count(self.len())?;
        for v in self {
            v.write(out)?;
        }
        Ok(())
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        let count = input.count::<T>()?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(count)
            .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
        for _ in 0..count {
            values.push(T::read(input)?);
        }
        Ok(values)
    }
}
impl<K: Key + Eq + Hash, V: Field> Field for HashMap<K, V> {
    const MIN: usize = 4;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        if K::IS_SYMBOL && self.len() > out.limits.symbols {
            return Err(RuntimeRestoreError::Capacity);
        }
        out.count(self.len())?;
        let scratch = self
            .len()
            .checked_mul(size_of::<(&K, &V)>())
            .ok_or(RuntimeRestoreError::Capacity)?;
        if scratch > out.limits.heap {
            return Err(RuntimeRestoreError::Capacity);
        }
        let mut ordered = Vec::new();
        ordered
            .try_reserve_exact(self.len())
            .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
        ordered.extend(self.iter());
        ordered.sort_unstable_by(|a, b| a.0.compare(b.0));
        for (k, v) in ordered {
            k.write(out)?;
            v.write(out)?;
        }
        Ok(())
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        let count = u32::read(input)? as usize;
        if K::IS_SYMBOL && count > input.limits.symbols {
            return Err(RuntimeRestoreError::Capacity);
        }
        if count
            .checked_mul(K::MIN + V::MIN)
            .is_none_or(|n| n > input.bytes.len() - input.at)
        {
            return Err(RuntimeRestoreError::InvalidState);
        }
        input.claim(
            count,
            count
                .checked_mul(size_of::<(K, V)>().max(1) * 5)
                .and_then(|n| n.checked_add(64))
                .ok_or(RuntimeRestoreError::Capacity)?,
        )?;
        let mut values = HashMap::new();
        values
            .try_reserve(count)
            .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
        let mut pending: Option<(K, V)> = None;
        for _ in 0..count {
            let key = K::read(input)?;
            if pending
                .as_ref()
                .is_some_and(|(k, _)| k.compare(&key) != Ordering::Less)
            {
                return Err(RuntimeRestoreError::InvalidState);
            }
            let value = V::read(input)?;
            // Move the previous key/value into the map only after comparing it;
            // no fallible-to-recover String Clone is needed for canonical order.
            if let Some((previous, value)) = pending.take() {
                values.insert(previous, value);
            }
            pending = Some((key, value));
        }
        if let Some((key, value)) = pending {
            values.insert(key, value);
        }
        Ok(values)
    }
}
impl Field for of_core::SymbolId {
    const MIN: usize = 8;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        if self.venue.is_empty()
            || self.symbol.is_empty()
            || self.venue.len() > 256
            || self.symbol.len() > 256
        {
            return Err(RuntimeRestoreError::Identity);
        }
        self.venue.write(out)?;
        self.symbol.write(out)
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        let venue = input.text(256)?;
        let symbol = input.text(256)?;
        if venue.is_empty() || symbol.is_empty() || venue.len() > 256 || symbol.len() > 256 {
            return Err(RuntimeRestoreError::Identity);
        }
        Ok(Self { venue, symbol })
    }
}
impl Key for of_core::SymbolId {
    const IS_SYMBOL: bool = true;
    fn compare(&self, other: &Self) -> Ordering {
        self.venue
            .cmp(&other.venue)
            .then_with(|| self.symbol.cmp(&other.symbol))
    }
}
impl Key for u16 {
    const IS_SYMBOL: bool = false;
    fn compare(&self, other: &Self) -> Ordering {
        self.cmp(other)
    }
}
impl<V: Field> Field for BTreeMap<u16, V> {
    const MIN: usize = 4;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        out.count(self.len())?;
        for (k, v) in self {
            k.write(out)?;
            v.write(out)?;
        }
        Ok(())
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        let count = u32::read(input)? as usize;
        if count
            .checked_mul(2 + V::MIN)
            .is_none_or(|n| n > input.bytes.len() - input.at)
        {
            return Err(RuntimeRestoreError::InvalidState);
        }
        let row = size_of::<V>()
            .checked_add(size_of::<u16>())
            .and_then(|n| n.checked_mul(4))
            .and_then(|n| n.checked_add(64))
            .ok_or(RuntimeRestoreError::Capacity)?;
        let root = if count == 0 {
            0
        } else {
            size_of::<V>()
                .checked_mul(16)
                .and_then(|n| n.checked_add(1024))
                .ok_or(RuntimeRestoreError::Capacity)?
        };
        input.claim(
            count,
            count
                .checked_mul(row)
                .and_then(|n| n.checked_add(root))
                .ok_or(RuntimeRestoreError::Capacity)?,
        )?;
        let mut values = BTreeMap::new();
        let mut last = None;
        for _ in 0..count {
            let key = u16::read(input)?;
            if last.is_some_and(|last| key <= last) {
                return Err(RuntimeRestoreError::InvalidState);
            }
            last = Some(key);
            values.insert(key, V::read(input)?);
        }
        Ok(values)
    }
}
