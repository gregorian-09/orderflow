#![doc = include_str!("../README.md")]

pub(crate) use of_core::{BookUpdate, SymbolId, TradePrint};
pub(crate) use std::error::Error;
pub(crate) use std::fmt;
#[cfg(any(feature = "binance", feature = "cqg", feature = "rithmic"))]
pub(crate) use std::{env, path::Path};

#[path = "binary.rs"]
mod binary;
mod capture_container;
mod cme_buffered;
#[path = "cme_channel.rs"]
mod cme_channel;
#[path = "cme_identity.rs"]
mod cme_identity;
#[path = "cme_incremental.rs"]
mod cme_incremental;
#[path = "cme_instrument_definition.rs"]
mod cme_instrument_definition;
#[path = "cme_instrument_sequence.rs"]
mod cme_instrument_sequence;
#[path = "cme_mbp.rs"]
mod cme_mbp;
#[path = "cme_mdp.rs"]
mod cme_mdp;
#[path = "cme_mdp_profile.rs"]
mod cme_mdp_profile;
#[path = "cme_recovery.rs"]
mod cme_recovery;
#[path = "cme_recovery_session.rs"]
mod cme_recovery_session;
mod cme_wire;
#[path = "adapter_config.rs"]
mod config;
#[path = "adapter_contract.rs"]
mod contract;
#[path = "datagram.rs"]
mod datagram;
mod datagram_capture;
mod datagram_replay;
#[path = "adapter_discovery.rs"]
mod discovery;
#[path = "adapter_factory.rs"]
mod factory;
#[path = "framing.rs"]
mod framing;
#[cfg(feature = "nasdaq_itch")]
pub mod itch;
#[cfg(feature = "nasdaq_itch")]
mod itch_buffered_recovery;
#[cfg(feature = "nasdaq_itch")]
pub mod itch_directory;
#[cfg(feature = "nasdaq_itch")]
pub mod itch_glimpse;
#[cfg(feature = "nasdaq_itch")]
mod itch_glimpse_snapshot;
#[cfg(feature = "nasdaq_itch")]
mod itch_metadata;
#[cfg(feature = "nasdaq_itch")]
pub mod itch_moldupd64;
#[cfg(feature = "nasdaq_itch")]
mod itch_mwcb_state;
#[cfg(feature = "nasdaq_itch")]
pub mod itch_order_book;
#[cfg(feature = "nasdaq_itch")]
pub mod itch_projection;
#[cfg(feature = "nasdaq_itch")]
pub mod itch_recovery;
#[cfg(feature = "nasdaq_itch")]
mod itch_reg_sho;
#[cfg(feature = "nasdaq_itch")]
pub mod itch_soupbintcp;
#[cfg(feature = "nasdaq_itch")]
mod itch_system_event;
#[cfg(feature = "nasdaq_itch")]
mod itch_trading_action;
#[path = "message_policy.rs"]
mod message_policy;
#[path = "adapter_mock.rs"]
mod mock;
#[cfg(feature = "moldupd64")]
pub mod moldupd64;
#[path = "normalization.rs"]
mod normalization;
#[path = "profile.rs"]
mod profile;
#[cfg(test)]
mod profile_conformance_matrix;
#[path = "recovery.rs"]
mod recovery;
mod recovery_deadline;
#[path = "replay_transcript.rs"]
mod replay_transcript;
#[path = "rest_snapshot.rs"]
mod rest_snapshot;
#[path = "sbe.rs"]
mod sbe;
#[path = "sbe_group.rs"]
mod sbe_group;
#[path = "sbe_variable.rs"]
mod sbe_variable;
/// Typed composition of bounded transport and venue protocol policy.
pub mod sdk;
#[path = "sequence.rs"]
mod sequence;
#[cfg(feature = "soupbintcp")]
pub mod soupbintcp;
#[path = "adapter_status.rs"]
mod status;
mod stream_capture;
mod stream_replay;
mod timed_datagram_replay;
mod timed_stream_replay;
/// Reusable bounded socket backends with shared deadlines and cancellation.
pub mod transport;
mod websocket_capture;
mod websocket_close;
#[path = "websocket_policy.rs"]
mod websocket_policy;
mod websocket_replay;
mod websocket_session_capture;
mod websocket_session_replay;
#[path = "wire_profile.rs"]
mod wire_profile;
#[path = "wire_profile_conformance.rs"]
mod wire_profile_conformance;

#[cfg(any(feature = "binance", feature = "cqg", feature = "rithmic"))]
mod websocket;
pub use binary::*;
pub use capture_container::CaptureContainerError;
pub use cme_buffered::*;
pub use cme_channel::*;
pub use cme_identity::*;
pub use cme_incremental::*;
pub use cme_instrument_definition::*;
pub use cme_instrument_sequence::*;
pub use cme_mbp::*;
pub use cme_mdp::*;
pub use cme_mdp_profile::*;
pub use cme_recovery::*;
pub use cme_recovery_session::*;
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
pub mod rithmic;

#[cfg(feature = "cqg")]
/// CQG adapter implementation (feature-gated).
pub mod cqg;

#[cfg(feature = "binance")]
/// Binance adapter implementation (feature-gated).
pub mod binance;

#[cfg(test)]
mod cme_conformance;

include!("adapter_tests.rs");
