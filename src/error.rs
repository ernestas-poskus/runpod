//! Error types for the RunPod SDK.

use crate::builder::RunpodBuilderError;

/// Error type for RunPod API operations.
///
/// This enum represents all possible errors that can occur when using the RunPod SDK,
/// from HTTP transport errors to API-specific failures and configuration issues.
///
/// # Examples
///
/// Handling different error types:
///
/// ```no_run
/// # use runpod_sdk::{Error, Result, RunpodClient};
/// # use runpod_sdk::service::PodsService;
/// # async fn example() -> Result<()> {
/// let client: RunpodClient = RunpodClient::from_env()?;
///
/// match client.list_pods(Default::default()).await {
///     Ok(page) => println!("Found {} pods", page.pods.len()),
///     Err(Error::Http(e)) => println!("Network error: {}", e),
///     Err(Error::Config(e)) => println!("Configuration error: {}", e),
///     Err(e) => println!("Other error: {}", e),
/// }
/// # Ok(())
/// # }
/// ```
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// HTTP transport error from the underlying HTTP client.
    ///
    /// This includes network connectivity issues, DNS resolution failures,
    /// timeout errors, and other transport-layer problems.
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// JSON serialization/deserialization error.
    ///
    /// This occurs when the SDK fails to parse API responses or serialize
    /// request payloads to/from JSON.
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// The API answered with a non-2xx status.
    ///
    /// `problem` is the API's problem document (`application/problem+json`).
    /// When the body is not one, `problem.detail` holds the raw body text.
    #[error("API error {status}: {} {}", problem.title, problem.detail)]
    Api {
        /// HTTP status code.
        status: u16,
        /// The problem document returned by the API.
        problem: crate::model::ErrorResponse,
    },

    /// The API answered with a 2xx status this SDK version does not expect.
    #[error("Unexpected HTTP status {0}")]
    UnexpectedStatus(u16),

    /// Configuration error.
    ///
    /// This occurs when configuration parameters are invalid or when using
    /// the configuration builder and validation fails during the build process.
    #[error("Configuration error: {0}")]
    Config(#[from] RunpodBuilderError),

    /// Job operation error.
    ///
    /// This occurs when attempting to perform operations on a job that is in an invalid state.
    #[cfg(feature = "serverless")]
    #[cfg_attr(docsrs, doc(cfg(feature = "serverless")))]
    #[error("Job error: {0}")]
    Job(String),
}

/// Result type for RunPod API operations.
///
/// This is a convenience type alias for `std::result::Result<T, Error>` that is used
/// throughout the RunPod SDK. All SDK methods that can fail return this Result type.
pub type Result<T, E = Error> = std::result::Result<T, E>;
