//! Advanced market microstructure analytics for Orderflow.
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use std::error::Error;
use std::fmt;

use of_core::{BookLevel, Side};

#[path = "context/cross_asset.rs"]
mod cross_asset;
#[path = "liquidity/depth.rs"]
mod depth;
#[path = "context/derivatives.rs"]
mod derivatives;
#[path = "contracts/error.rs"]
mod error;
#[path = "contracts/features.rs"]
mod features;
#[path = "liquidity/impact.rs"]
mod impact;
#[path = "liquidity/liquidity.rs"]
mod liquidity;
#[path = "market/market_quality.rs"]
mod market_quality;
#[path = "context/patterns.rs"]
mod patterns;
#[path = "contracts/quality.rs"]
mod quality;
#[path = "liquidity/queue.rs"]
mod queue;
#[path = "context/regime.rs"]
mod regime;
#[path = "liquidity/resiliency.rs"]
mod resiliency;
#[path = "context/route.rs"]
mod route;
#[path = "support/support.rs"]
mod support;
#[path = "market/toxicity.rs"]
mod toxicity;
#[path = "market/volatility.rs"]
mod volatility;

pub use cross_asset::*;
pub use depth::*;
pub use derivatives::*;
pub use error::*;
pub use features::*;
pub use impact::*;
pub use liquidity::*;
pub use market_quality::*;
pub use patterns::*;
pub use quality::*;
pub use queue::*;
pub use regime::*;
pub use resiliency::*;
pub use route::*;
pub(crate) use support::*;
pub use toxicity::*;
pub use volatility::*;

include!("testing/tests.rs");
