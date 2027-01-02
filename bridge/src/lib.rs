// SPDX-License-Identifier: MIT OR Apache-2.0
//! Safe storage, recurrence mapping, and App Contract v1 JSON engine for Beonux Calendar.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod contract;
pub mod encode;
pub mod json;
pub mod nlp;
pub mod protocol;
pub mod repeat;
pub mod store;
pub mod templates;

pub use contract::manifest_json;
pub use protocol::{dispatch, list_events, serve};
pub use repeat::parse_minute;
pub use store::Store;
