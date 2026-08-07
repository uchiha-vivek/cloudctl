//! Raw, `serde`-only Azure Resource Manager JSON shapes.
//!
//! These structs mirror ARM's wire format exactly (including its
//! `PascalCase`/mixed-case field names via `#[serde(rename = ...)]`) and
//! are never exposed outside this crate. [`crate::mapping`] converts them
//! into [`cloudctl_models`] types.

pub mod common;
pub mod compute;
pub mod identity;
pub mod network;
