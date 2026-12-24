//! Shared primitives for the TeaSup workspace: errors, limits, ids, config loading.

pub mod config;
pub mod error;
pub mod ids;
pub mod limits;

pub use error::{Error, Result};
pub use ids::{DeviceId, RequestId, SessionId};
