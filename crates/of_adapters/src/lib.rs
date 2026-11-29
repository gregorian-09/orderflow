//! Market-data adapter contracts, transports, protocol codecs, and venue bridges.
//!
//! The crate separates provider-neutral adapter interfaces and status models from reusable TCP/TLS,
//! UDP, HTTP, WebSocket, capture, and wire-protocol modules. Venue modules compose those building
//! blocks into source-specific state machines that yield [`RawEvent`] values to the runtime. The
//! root re-exports the stable adapter surface; transport and venue internals remain grouped by
//! responsibility so callers can use the contract without depending on a particular provider
//! implementation.

#![doc = include_str!("../README.md")]

pub(crate) use of_core::{BookUpdate, SymbolId, TradePrint};
pub(crate) use std::error::Error;
pub(crate) use std::fmt;
#[cfg(any(feature = "binance", feature = "cqg", feature = "rithmic"))]
pub(crate) use std::{env, path::Path};

#[cfg(any(feature = "binance", feature = "nasdaq_itch"))]
#[path = "safety/source_readiness.rs"]
mod source_readiness;

// Files are grouped by responsibility; explicit paths preserve the established
// module hierarchy, public imports, and crate-internal visibility boundaries.
#[path = "protocols/binary.rs"]
mod binary;
#[path = "capture/capture_container.rs"]
mod capture_container;
#[path = "venues/cme/cme_buffered.rs"]
mod cme_buffered;
#[path = "venues/cme/cme_channel.rs"]
mod cme_channel;
#[path = "venues/cme/cme_identity.rs"]
mod cme_identity;
#[path = "venues/cme/cme_incremental.rs"]
mod cme_incremental;
#[path = "venues/cme/cme_instrument_definition.rs"]
mod cme_instrument_definition;
#[path = "venues/cme/cme_instrument_sequence.rs"]
mod cme_instrument_sequence;
#[path = "venues/cme/cme_match_event/mod.rs"]
mod cme_match_event;
#[path = "venues/cme/cme_mbo.rs"]
mod cme_mbo;
#[path = "venues/cme/cme_mbp.rs"]
mod cme_mbp;
#[path = "venues/cme/cme_mdp.rs"]
mod cme_mdp;
#[path = "venues/cme/cme_mdp_profile.rs"]
mod cme_mdp_profile;
#[path = "venues/cme/cme_recovery.rs"]
mod cme_recovery;
#[path = "venues/cme/cme_recovery_session.rs"]
mod cme_recovery_session;
#[path = "venues/cme/cme_recovery_snapshot.rs"]
mod cme_recovery_snapshot;
#[path = "venues/cme/cme_runtime.rs"]
mod cme_runtime;
#[path = "venues/cme/cme_runtime_adapter.rs"]
mod cme_runtime_adapter;
#[path = "venues/cme/cme_wire.rs"]
mod cme_wire;
#[path = "contracts/adapter_config.rs"]
mod config;
#[path = "contracts/adapter_contract.rs"]
mod contract;
#[path = "protocols/datagram.rs"]
mod datagram;
#[path = "capture/datagram_capture.rs"]
mod datagram_capture;
#[path = "capture/datagram_replay.rs"]
mod datagram_replay;
#[path = "contracts/adapter_discovery.rs"]
mod discovery;
#[path = "contracts/adapter_factory.rs"]
mod factory;
#[path = "protocols/framing.rs"]
mod framing;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch.rs"]
pub mod itch;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_bridge/mod.rs"]
mod itch_bridge;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_buffered_recovery/mod.rs"]
mod itch_buffered_recovery;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_directory.rs"]
pub mod itch_directory;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_glimpse.rs"]
pub mod itch_glimpse;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_glimpse_snapshot.rs"]
mod itch_glimpse_snapshot;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_metadata.rs"]
mod itch_metadata;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_moldupd64.rs"]
pub mod itch_moldupd64;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_mwcb_state.rs"]
mod itch_mwcb_state;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_order_book.rs"]
pub mod itch_order_book;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_projection.rs"]
pub mod itch_projection;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_recovery.rs"]
pub mod itch_recovery;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_reg_sho.rs"]
mod itch_reg_sho;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_service/mod.rs"]
mod itch_service;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_soupbintcp.rs"]
pub mod itch_soupbintcp;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_system_event.rs"]
mod itch_system_event;
#[cfg(feature = "nasdaq_itch")]
#[path = "venues/nasdaq/itch_trading_action.rs"]
mod itch_trading_action;
#[path = "protocols/message_policy.rs"]
mod message_policy;
#[path = "contracts/adapter_mock.rs"]
mod mock;
#[cfg(feature = "moldupd64")]
#[path = "protocols/moldupd64.rs"]
pub mod moldupd64;
#[path = "contracts/normalization.rs"]
mod normalization;
#[path = "profiles/profile.rs"]
mod profile;
#[cfg(test)]
#[path = "profiles/profile_conformance_matrix.rs"]
mod profile_conformance_matrix;
#[path = "recovery/recovery.rs"]
mod recovery;
#[path = "recovery/recovery_deadline.rs"]
mod recovery_deadline;
#[path = "capture/replay_transcript.rs"]
mod replay_transcript;
#[path = "recovery/rest_snapshot.rs"]
mod rest_snapshot;
#[path = "protocols/sbe.rs"]
mod sbe;
#[path = "protocols/sbe_group.rs"]
mod sbe_group;
#[path = "protocols/sbe_variable.rs"]
mod sbe_variable;
/// Typed composition of bounded transport and venue protocol policy.
pub mod sdk;
#[path = "recovery/sequence.rs"]
mod sequence;
#[cfg(feature = "soupbintcp")]
#[path = "protocols/soupbintcp.rs"]
pub mod soupbintcp;
#[path = "contracts/adapter_status.rs"]
mod status;
#[path = "capture/stream_capture.rs"]
mod stream_capture;
#[path = "capture/stream_replay.rs"]
mod stream_replay;
#[path = "capture/timed_datagram_replay.rs"]
mod timed_datagram_replay;
#[path = "capture/timed_stream_replay.rs"]
mod timed_stream_replay;
/// Reusable bounded socket backends with shared deadlines and cancellation.
pub mod transport;
#[path = "capture/websocket_capture.rs"]
mod websocket_capture;
#[path = "websocket/websocket_close.rs"]
mod websocket_close;
#[path = "websocket/websocket_policy.rs"]
mod websocket_policy;
#[path = "capture/websocket_replay.rs"]
mod websocket_replay;
#[path = "capture/websocket_session_capture.rs"]
mod websocket_session_capture;
#[path = "capture/websocket_session_replay.rs"]
mod websocket_session_replay;
#[path = "profiles/wire_profile.rs"]
mod wire_profile;
#[path = "profiles/wire_profile_conformance.rs"]
mod wire_profile_conformance;

#[cfg(any(feature = "binance", feature = "cqg", feature = "rithmic"))]
#[path = "websocket/websocket.rs"]
mod websocket;
pub use binary::*;
pub use capture_container::CaptureContainerError;
pub use cme_buffered::*;
pub use cme_channel::*;
pub use cme_identity::*;
pub use cme_incremental::*;
pub use cme_instrument_definition::*;
pub use cme_instrument_sequence::*;
pub use cme_match_event::*;
pub use cme_mbo::*;
pub use cme_mbp::*;
pub use cme_mdp::*;
pub use cme_mdp_profile::*;
pub use cme_recovery::*;
pub use cme_recovery_session::*;
pub use cme_recovery_snapshot::*;
pub use cme_runtime::*;
pub use cme_runtime_adapter::*;
pub use cme_wire::*;
pub use config::*;
pub use contract::*;
pub use datagram::*;
pub use datagram_capture::*;
pub use datagram_replay::*;
pub use discovery::*;
pub use factory::*;
pub use framing::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_bridge::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_buffered_recovery::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_directory::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_glimpse::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_glimpse_snapshot::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_metadata::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_moldupd64::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_mwcb_state::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_order_book::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_projection::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_recovery::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_reg_sho::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_service::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_soupbintcp::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_system_event::*;
#[cfg(feature = "nasdaq_itch")]
pub use itch_trading_action::*;
pub use message_policy::*;
pub use mock::*;
pub use normalization::*;
pub use profile::*;
pub use recovery::*;
pub use recovery_deadline::*;
pub use replay_transcript::*;
pub use rest_snapshot::*;
pub use sbe::*;
pub use sbe_group::*;
pub use sbe_variable::*;
pub use sequence::*;
pub use status::*;
pub use stream_capture::*;
pub use stream_replay::*;
pub use timed_datagram_replay::*;
pub use timed_stream_replay::*;
#[cfg(any(feature = "binance", feature = "rithmic"))]
pub(crate) use websocket::TextWebSocket;
#[cfg(feature = "cqg")]
pub(crate) use websocket::{
    BinaryWebSocket, INBOUND_QUEUE_CAPACITY, MAX_OUTBOUND_MESSAGE_BYTES, OUTBOUND_QUEUE_CAPACITY,
};
pub use websocket_capture::*;
pub use websocket_close::*;
pub use websocket_policy::*;
pub use websocket_replay::*;
pub use websocket_session_capture::*;
pub use websocket_session_replay::*;
pub use wire_profile::*;
pub use wire_profile_conformance::*;

#[cfg(feature = "rithmic")]
/// Rithmic adapter implementation (feature-gated).
#[path = "venues/rithmic.rs"]
pub mod rithmic;

#[cfg(feature = "cqg")]
/// CQG adapter implementation (feature-gated).
#[path = "venues/cqg/mod.rs"]
pub mod cqg;

#[cfg(feature = "binance")]
/// Binance adapter implementation (feature-gated).
#[path = "venues/binance/mod.rs"]
pub mod binance;

#[cfg(test)]
#[path = "venues/cme/cme_conformance.rs"]
mod cme_conformance;

include!("testing/adapter_tests.rs");
