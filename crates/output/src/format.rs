//! Generic JSON/YAML encoding shared by every renderer in this crate.

use cloudctl_errors::{CloudctlError, CloudctlResult, SerializationError};
use serde::Serialize;

/// Pretty-print `value` as JSON.
pub fn to_json<T: Serialize>(value: &T) -> CloudctlResult<String> {
    serde_json::to_string_pretty(value)
        .map_err(|e| CloudctlError::Serialization(SerializationError::Json(e.to_string())))
}

/// Serialize `value` as YAML.
pub fn to_yaml<T: Serialize>(value: &T) -> CloudctlResult<String> {
    serde_yaml::to_string(value)
        .map_err(|e| CloudctlError::Serialization(SerializationError::Yaml(e.to_string())))
}
