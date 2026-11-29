//! Private schema-one field codecs; no serde contract is added to live owners.
//!
//! Key declarations and helpers are `Field`, `Encoder`, `Decoder`. The file is grouped under
//! `crates/of_core/src/analytics/owner_state` beside `configuration`, `contracts`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use std::{collections::HashMap, hash::Hash, mem::size_of};

pub(crate) trait Field: Sized {
    const MIN_BYTES: usize;
    fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError>;
    fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError>;
}

pub(crate) struct Encoder {
    pub(crate) bytes: Vec<u8>,
    pub(crate) size: usize,
    pub(crate) measuring: bool,
    pub(crate) budget: AnalyticsOwnerStateBudget,
}
impl Encoder {
    pub(crate) fn put(&mut self, bytes: &[u8]) -> Result<(), AnalyticsOwnerStateError> {
        let next = self
            .size
            .checked_add(bytes.len())
            .ok_or(AnalyticsOwnerStateError::Capacity)?;
        if next > self.budget.limits.bytes {
            return Err(AnalyticsOwnerStateError::Capacity);
        }
        if !self.measuring {
            self.bytes.extend_from_slice(bytes);
        }
        self.size = next;
        Ok(())
    }
}
pub(crate) struct Decoder<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) position: usize,
    pub(crate) budget: AnalyticsOwnerStateBudget,
}
impl Decoder<'_> {
    pub(crate) fn take<const N: usize>(&mut self) -> Result<[u8; N], AnalyticsOwnerStateError> {
        let end = self
            .position
            .checked_add(N)
            .ok_or(AnalyticsOwnerStateError::InvalidFormat)?;
        let bytes = self
            .bytes
            .get(self.position..end)
            .ok_or(AnalyticsOwnerStateError::InvalidFormat)?;
        self.position = end;
        bytes
            .try_into()
            .map_err(|_| AnalyticsOwnerStateError::InvalidFormat)
    }
    pub(crate) fn value<T: Field>(&mut self) -> Result<T, AnalyticsOwnerStateError> {
        T::decode(self)
    }
    fn count<T: Field>(&mut self) -> Result<usize, AnalyticsOwnerStateError> {
        let count = u32::decode(self)? as usize;
        self.budget.claim_items(count)?;
        if count
            .checked_mul(T::MIN_BYTES)
            .is_none_or(|size| size > self.bytes.len() - self.position)
        {
            return Err(AnalyticsOwnerStateError::InvalidFormat);
        }
        Ok(count)
    }
}

macro_rules! integer {
    ($($type:ty),+) => {$(impl Field for $type {
        const MIN_BYTES: usize = size_of::<Self>();
        fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> { out.put(&self.to_le_bytes()) }
        fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> { Ok(Self::from_le_bytes(input.take()?)) }
    })+};
}
integer!(i8, u8, u16, u32, u64, i64);
impl Field for usize {
    const MIN_BYTES: usize = 8;
    fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> {
        u64::try_from(*self)
            .map_err(|_| AnalyticsOwnerStateError::Capacity)?
            .encode(out)
    }
    fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> {
        Self::try_from(u64::decode(input)?).map_err(|_| AnalyticsOwnerStateError::InvalidState)
    }
}
impl Field for f64 {
    const MIN_BYTES: usize = 8;
    fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> {
        self.to_bits().encode(out)
    }
    fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> {
        Ok(Self::from_bits(u64::decode(input)?))
    }
}
impl Field for bool {
    const MIN_BYTES: usize = 1;
    fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> {
        u8::from(*self).encode(out)
    }
    fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> {
        match u8::decode(input)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(AnalyticsOwnerStateError::InvalidFormat),
        }
    }
}
impl<T: Field> Field for Option<T> {
    const MIN_BYTES: usize = 1;
    fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> {
        self.is_some().encode(out)?;
        if let Some(value) = self {
            value.encode(out)?;
        }
        Ok(())
    }
    fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> {
        if bool::decode(input)? {
            Ok(Some(T::decode(input)?))
        } else {
            Ok(None)
        }
    }
}
impl<T: Field> Field for Vec<T> {
    const MIN_BYTES: usize = 4;
    fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> {
        out.budget.claim_items(self.len())?;
        u32::try_from(self.len())
            .map_err(|_| AnalyticsOwnerStateError::Capacity)?
            .encode(out)?;
        for value in self {
            value.encode(out)?;
        }
        Ok(())
    }
    fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> {
        let count = input.count::<T>()?;
        input.budget.claim_heap(
            count
                .checked_mul(size_of::<T>())
                .ok_or(AnalyticsOwnerStateError::Capacity)?,
        )?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(count)
            .map_err(|_| AnalyticsOwnerStateError::AllocationFailed)?;
        for _ in 0..count {
            values.push(T::decode(input)?);
        }
        Ok(values)
    }
}
impl<K: Field + Ord + Eq + Hash, V: Field> Field for HashMap<K, V> {
    const MIN_BYTES: usize = 4;
    fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> {
        out.budget.claim_items(self.len())?;
        out.budget.claim_heap(
            self.len()
                .checked_mul(size_of::<(&K, &V)>())
                .ok_or(AnalyticsOwnerStateError::Capacity)?,
        )?;
        u32::try_from(self.len())
            .map_err(|_| AnalyticsOwnerStateError::Capacity)?
            .encode(out)?;
        if out.measuring {
            for (key, value) in self {
                key.encode(out)?;
                value.encode(out)?;
            }
        } else {
            let mut ordered = Vec::new();
            ordered
                .try_reserve_exact(self.len())
                .map_err(|_| AnalyticsOwnerStateError::AllocationFailed)?;
            ordered.extend(self.iter());
            ordered.sort_unstable_by(|left, right| left.0.cmp(right.0));
            for (key, value) in ordered {
                key.encode(out)?;
                value.encode(out)?;
            }
        }
        Ok(())
    }
    fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> {
        let ordered = Vec::<(K, V)>::decode(input)?;
        let storage = ordered
            .len()
            .checked_mul(size_of::<(K, V)>().max(1))
            .and_then(|n| n.checked_mul(4))
            .and_then(|n| n.checked_add(64))
            .ok_or(AnalyticsOwnerStateError::Capacity)?;
        if !ordered.is_empty() {
            input.budget.claim_heap(storage)?;
        }
        if ordered.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
            return Err(AnalyticsOwnerStateError::InvalidFormat);
        }
        let mut values = HashMap::new();
        values
            .try_reserve(ordered.len())
            .map_err(|_| AnalyticsOwnerStateError::AllocationFailed)?;
        values.extend(ordered);
        Ok(values)
    }
}

macro_rules! tuple {
    ($($type:ident:$index:tt),+) => {impl<$($type: Field),+> Field for ($($type,)+) {
        const MIN_BYTES: usize = 0 $(+ $type::MIN_BYTES)+;
        fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> { $(self.$index.encode(out)?;)+ Ok(()) }
        fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> { Ok(($($type::decode(input)?,)+)) }
    }};
}
tuple!(A:0, B:1);
tuple!(A:0, B:1, C:2);
tuple!(A:0, B:1, C:2, D:3);

macro_rules! enumeration {
    ($type:ty, $($variant:path => $tag:literal),+ $(,)?) => {
        impl Field for $type {
            const MIN_BYTES: usize = 1;
            fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> {
                let tag: u8 = match self { $($variant => $tag,)+ }; tag.encode(out)
            }
            fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> {
                match u8::decode(input)? { $($tag => Ok($variant),)+ _ => Err(AnalyticsOwnerStateError::InvalidFormat) }
            }
        }
    };
}
enumeration!(crate::Side, crate::Side::Bid => 0, crate::Side::Ask => 1);
enumeration!(crate::BookAction, crate::BookAction::Upsert => 0, crate::BookAction::Delete => 1);
enumeration!(crate::ClassificationVote, crate::ClassificationVote::Buy => 0, crate::ClassificationVote::Sell => 1, crate::ClassificationVote::Neutral => 2);
impl Field for [crate::ClassificationVote; 3] {
    const MIN_BYTES: usize = 3;
    fn encode(&self, out: &mut Encoder) -> Result<(), AnalyticsOwnerStateError> {
        for vote in self {
            vote.encode(out)?;
        }
        Ok(())
    }
    fn decode(input: &mut Decoder<'_>) -> Result<Self, AnalyticsOwnerStateError> {
        Ok([input.value()?, input.value()?, input.value()?])
    }
}

#[cfg(test)]
#[path = "testing/codec.rs"]
mod tests;
