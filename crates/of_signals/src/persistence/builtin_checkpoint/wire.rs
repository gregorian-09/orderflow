//! Fixed-size native payloads, exact configuration binding and checked evaluation.
//!
//! Key declarations and helpers are `MAGIC`, `VERSION`, `config_hash`, `encode`, `decode`, plus
//! related private support code. The file is grouped under
//! `crates/of_signals/src/persistence/builtin_checkpoint` beside `independent`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
const MAGIC: &[u8; 8] = b"OFSIGS\0\0";
const VERSION: u16 = 1;

pub(super) fn config_hash(descriptor: &SignalDescriptor, parameters: &[i64]) -> u64 {
    // Diagnostic configuration fingerprint, never an authentication decision.
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in descriptor
        .id
        .bytes()
        .chain(descriptor.version.bytes())
        .chain(parameters.iter().flat_map(|p| p.to_le_bytes()))
    {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
    }
    hash
}

pub(super) fn encode(
    snapshot: &AnalyticsSnapshot,
    parameters: &[i64],
) -> Result<Vec<u8>, BuiltinCheckpointError> {
    let mut out = Vec::new();
    out.try_reserve_exact(11 + parameters.len() * 8 + 64)
        .map_err(|_| BuiltinCheckpointError::AllocationFailed)?;
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.push(parameters.len() as u8);
    for parameter in parameters {
        out.extend_from_slice(&parameter.to_le_bytes());
    }
    for value in [
        snapshot.delta,
        snapshot.cumulative_delta,
        snapshot.buy_volume,
        snapshot.sell_volume,
        snapshot.last_price,
        snapshot.point_of_control,
        snapshot.value_area_low,
        snapshot.value_area_high,
    ] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    Ok(out)
}

pub(super) fn decode(
    payload: &[u8],
    parameters: &[i64],
) -> Result<AnalyticsSnapshot, SignalCheckpointRestoreError> {
    let invalid = SignalCheckpointRestoreError::UnsupportedPayload;
    if payload.len() != 11 + parameters.len() * 8 + 64
        || &payload[..8] != MAGIC
        || payload[8..10] != VERSION.to_le_bytes()
        || payload[10] as usize != parameters.len()
    {
        return Err(invalid);
    }
    let word = |offset: usize| -> Result<i64, SignalCheckpointRestoreError> {
        let bytes = payload
            .get(offset..offset + 8)
            .ok_or(SignalCheckpointRestoreError::UnsupportedPayload)?;
        Ok(i64::from_le_bytes(bytes.try_into().map_err(|_| {
            SignalCheckpointRestoreError::UnsupportedPayload
        })?))
    };
    for (index, parameter) in parameters.iter().enumerate() {
        if word(11 + index * 8)? != *parameter {
            return Err(invalid);
        }
    }
    let start = 11 + parameters.len() * 8;
    Ok(AnalyticsSnapshot {
        delta: word(start)?,
        cumulative_delta: word(start + 8)?,
        buy_volume: word(start + 16)?,
        sell_volume: word(start + 24)?,
        last_price: word(start + 32)?,
        point_of_control: word(start + 40)?,
        value_area_low: word(start + 48)?,
        value_area_high: word(start + 56)?,
    })
}

pub(super) fn validate_analytics(
    id: &str,
    snapshot: &AnalyticsSnapshot,
    parameters: &[i64],
) -> Result<(), BuiltinCheckpointError> {
    if parameters.is_empty() || parameters.len() > 2 || parameters.iter().any(|p| *p < 0) {
        return Err(BuiltinCheckpointError::InvalidState);
    }
    let threshold = parameters[0];
    let valid = match id {
        "delta_momentum_v1" | "cumulative_delta_v1" | "exhaustion_v1" => true,
        "volume_imbalance_v1" => snapshot
            .buy_volume
            .checked_sub(snapshot.sell_volume)
            .is_some(),
        "absorption_v1" => snapshot
            .last_price
            .checked_sub(snapshot.point_of_control)
            .and_then(i64::checked_abs)
            .is_some(),
        "sweep_detection_v1" => {
            let distance = *parameters
                .get(1)
                .ok_or(BuiltinCheckpointError::InvalidState)?;
            if snapshot.delta >= threshold {
                let upper = snapshot
                    .value_area_high
                    .checked_add(distance)
                    .ok_or(BuiltinCheckpointError::InvalidState)?;
                if snapshot.last_price >= upper {
                    return Ok(());
                }
            }
            snapshot.delta > -threshold || snapshot.value_area_low.checked_sub(distance).is_some()
        }
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(BuiltinCheckpointError::InvalidState)
    }
}
