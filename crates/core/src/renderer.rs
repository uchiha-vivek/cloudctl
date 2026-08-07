//! Output rendering abstraction.

use cloudctl_errors::CloudctlResult;
use serde::Serialize;

/// The output formats every `cloudctl` command supports via `--output`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Colorized, human-oriented tables/text (the default).
    Human,
    /// Machine-readable JSON.
    Json,
    /// Machine-readable YAML.
    Yaml,
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "human" | "table" => Ok(OutputFormat::Human),
            "json" => Ok(OutputFormat::Json),
            "yaml" | "yml" => Ok(OutputFormat::Yaml),
            other => Err(format!("unknown output format: {other}")),
        }
    }
}

/// Renders a value of type `T` in a given [`OutputFormat`].
///
/// `cloudctl-output` provides one implementation per domain type
/// (resources, diff results, graphs) because human-readable rendering
/// needs type-specific column layouts; JSON/YAML rendering is generic.
pub trait Renderer<T: Serialize> {
    /// Render `value` using `format`.
    fn render(&self, format: OutputFormat, value: &T) -> CloudctlResult<String>;
}
