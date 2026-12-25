//! Wrapper for error from trace, logs and metrics part of open telemetry.

use std::{fmt, result::Result, time::Duration};

/// Trait for errors returned by exporters
pub trait ExportError: std::error::Error + Send + Sync + 'static {
    /// The name of exporter that returned this error
    fn exporter_name(&self) -> &'static str;
}

#[derive(Debug)]
/// Errors that can occur during SDK operations export(), force_flush() and shutdown().
pub enum OTelSdkError {
    /// Shutdown has already been invoked.
    ///
    /// While shutdown is idempotent and calling it multiple times has no
    /// impact, this error suggests that another part of the application is
    /// invoking `shutdown` earlier than intended. Users should review their
    /// code to identify unintended or duplicate shutdown calls and ensure it is
    /// only triggered once at the correct place.
    AlreadyShutdown,

    /// Operation timed out before completing.
    ///
    /// This does not necessarily indicate a failure—operation may still be
    /// complete. If this occurs frequently, consider increasing the timeout
    /// duration to allow more time for completion.
    Timeout(Duration),

    /// Operation failed due to an internal error.
    ///
    /// The error message is intended for logging purposes only and should not
    /// be used to make programmatic decisions. It is implementation-specific
    /// and subject to change without notice. Consumers of this error should not
    /// rely on its content beyond logging.
    InternalFailure(String),
}

impl fmt::Display for OTelSdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OTelSdkError::AlreadyShutdown => write!(f, "Shutdown already invoked"),
            OTelSdkError::Timeout(duration) => {
                write!(f, "Operation timed out after {duration:?}")
            }
            OTelSdkError::InternalFailure(reason) => write!(f, "Operation failed: {reason}"),
        }
    }
}

impl std::error::Error for OTelSdkError {}

#[cfg(any(feature = "testing", test))]
impl<T> From<std::sync::PoisonError<T>> for OTelSdkError {
    fn from(err: std::sync::PoisonError<T>) -> Self {
        OTelSdkError::InternalFailure(format!("Mutex poison error: {err}"))
    }
}

/// A specialized `Result` type for Shutdown operations.
pub type OTelSdkResult = Result<(), OTelSdkError>;

#[derive(Debug)]
#[non_exhaustive]
/// Errors that can occur while building a provider.
pub enum ProviderBuildError {
    /// Provider configuration is invalid and should be corrected by the user.
    ///
    /// The error message identifies the invalid setting and is intended for
    /// diagnostics. It should not be used for programmatic decisions.
    InvalidConfiguration(String),
}

#[cfg(any(feature = "trace", feature = "metrics", feature = "logs"))]
impl ProviderBuildError {
    /// `component` exports from its own thread, but its exporter needs an async
    /// runtime.
    pub(crate) fn async_runtime_required(component: &str) -> Self {
        ProviderBuildError::InvalidConfiguration(format!(
            "{component} exports from a dedicated thread without an async runtime, but its exporter requires one; use an exporter with a blocking client, such as `reqwest::blocking::Client`, or the async-runtime variant of {component}"
        ))
    }
}

impl fmt::Display for ProviderBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProviderBuildError::InvalidConfiguration(reason) => {
                write!(f, "invalid provider configuration: {reason}")
            }
        }
    }
}

impl std::error::Error for ProviderBuildError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_matches_variants() {
        assert_eq!(
            OTelSdkError::AlreadyShutdown.to_string(),
            "Shutdown already invoked"
        );
        assert_eq!(
            OTelSdkError::Timeout(Duration::from_secs(5)).to_string(),
            "Operation timed out after 5s"
        );
        assert_eq!(
            OTelSdkError::InternalFailure("db unreachable".into()).to_string(),
            "Operation failed: db unreachable"
        );
    }
}
