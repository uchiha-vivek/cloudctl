//! Resolves runtime configuration from CLI flags and environment variables.
//!
//! Precedence (highest first): explicit CLI flag, then environment
//! variable, then `None`/default. Keeping this resolution in one place
//! means the `cli` crate never reads environment variables directly.

use cloudctl_core::OutputFormat;
use cloudctl_errors::{CloudctlError, CloudctlResult};

/// Environment variables `cloudctl` reads as fallbacks for CLI flags.
const SUBSCRIPTION_ID_ENV_VARS: [&str; 2] = ["CLOUDCTL_SUBSCRIPTION_ID", "AZURE_SUBSCRIPTION_ID"];

/// Fully resolved configuration for a single CLI invocation.
#[derive(Debug, Clone)]
pub struct Config {
    /// Azure subscription ID to operate against.
    pub subscription_id: Option<String>,
    /// Requested output format (defaults to [`OutputFormat::Human`]).
    pub output_format: OutputFormat,
    /// Enable verbose (info-level) logging.
    pub verbose: bool,
    /// Enable debug-level logging.
    pub debug: bool,
    /// Fail the command when discovery could not enumerate every namespace,
    /// instead of reporting partial results.
    pub strict: bool,
}

impl Config {
    /// Resolve configuration from explicit CLI values, falling back to
    /// environment variables where the CLI left a field unset.
    pub fn resolve(
        cli_subscription_id: Option<String>,
        cli_output_format: Option<String>,
        verbose: bool,
        debug: bool,
        strict: bool,
    ) -> CloudctlResult<Self> {
        let subscription_id = cli_subscription_id.or_else(|| {
            SUBSCRIPTION_ID_ENV_VARS
                .iter()
                .find_map(|var| std::env::var(var).ok())
        });

        let output_format = match cli_output_format {
            Some(raw) => raw.parse().map_err(CloudctlError::InvalidInput)?,
            None => OutputFormat::Human,
        };

        Ok(Self {
            subscription_id,
            output_format,
            verbose,
            debug,
            strict,
        })
    }

    /// The subscription ID, or an error describing how to supply one.
    pub fn require_subscription_id(&self) -> CloudctlResult<&str> {
        self.subscription_id.as_deref().ok_or_else(|| {
            CloudctlError::InvalidInput(
                "no subscription ID: pass --subscription or set CLOUDCTL_SUBSCRIPTION_ID"
                    .to_string(),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_value_takes_precedence_over_env() {
        std::env::set_var("CLOUDCTL_SUBSCRIPTION_ID", "from-env");
        let config =
            Config::resolve(Some("from-cli".to_string()), None, false, false, false).unwrap();
        assert_eq!(config.subscription_id.as_deref(), Some("from-cli"));
        std::env::remove_var("CLOUDCTL_SUBSCRIPTION_ID");
    }

    #[test]
    fn invalid_output_format_is_rejected() {
        let err = Config::resolve(None, Some("xml".to_string()), false, false, false).unwrap_err();
        assert!(err.to_string().contains("xml"));
    }
}
