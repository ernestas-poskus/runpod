//! Types for the serverless Batch Jobs API (`/v2/{endpoint_id}/batch`).
//!
//! See <https://docs.runpod.io/serverless/batch-jobs>.

use serde::{Deserialize, Serialize};
#[cfg(feature = "strum")]
use strum::{Display, EnumString};

/// Lifecycle status of a batch.
///
/// `Draft` → `Finalized` → `Completed` | `Failed` | `Cancelled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "strum", derive(Display, EnumString))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "strum", strum(serialize_all = "SCREAMING_SNAKE_CASE"))]
pub enum BatchStatus {
    /// Accepting requests; a draft batch never runs.
    Draft,
    /// Locked and runnable (shown as "Running" in the console).
    Finalized,
    /// All requests have completed or failed.
    Completed,
    /// The batch hit its failure limit or all workers were unhealthy.
    Failed,
    /// The batch was cancelled.
    Cancelled,
}

impl BatchStatus {
    /// Returns true for terminal states (completed, failed, cancelled).
    pub fn is_final(&self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

/// Reason a batch failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "strum", derive(Display, EnumString))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "strum", strum(serialize_all = "SCREAMING_SNAKE_CASE"))]
pub enum BatchFailureCode {
    /// Failed requests exceeded max(10, 2% of the batch, rounded up).
    RequestFailureLimit,
    /// Every worker serving the batch became unhealthy.
    AllBatchWorkersUnhealthy,
}

/// Status of an individual request within a batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "strum", derive(Display, EnumString))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "strum", strum(serialize_all = "SCREAMING_SNAKE_CASE"))]
pub enum BatchRequestStatus {
    /// The request completed.
    Completed,
    /// The request failed.
    Failed,
}

/// A single request to include in a batch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchRequestInput {
    /// Input payload passed to the worker handler.
    pub input: serde_json::Value,
}

impl BatchRequestInput {
    /// Creates a batch request from any serializable input.
    pub fn new<I: Serialize>(input: &I) -> crate::Result<Self> {
        Ok(Self {
            input: serde_json::to_value(input)?,
        })
    }
}

impl From<serde_json::Value> for BatchRequestInput {
    fn from(input: serde_json::Value) -> Self {
        Self { input }
    }
}

/// Body of the append-requests call.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AppendRequestsBody<'a> {
    pub requests: &'a [BatchRequestInput],
}

/// Response from creating a batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchCreated {
    /// Batch identifier.
    pub id: String,
    /// Initial status (`DRAFT`).
    pub status: BatchStatus,
}

/// Batch summary with request counts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchSummary {
    /// Batch identifier.
    pub id: String,
    /// Owning endpoint ID.
    #[serde(default)]
    pub endpoint_id: Option<String>,
    /// Current status.
    pub status: BatchStatus,
    /// Total requests in the batch.
    #[serde(default)]
    pub request_total: u64,
    /// Requests currently running.
    #[serde(default)]
    pub request_in_progress: u64,
    /// Requests completed.
    #[serde(default)]
    pub request_completed: u64,
    /// Requests failed.
    #[serde(default)]
    pub request_failed: u64,
    /// Creation time (Unix milliseconds).
    #[serde(default)]
    pub created_at: Option<u64>,
    /// Display name.
    #[serde(default)]
    pub name: Option<String>,
    /// Failure reason (failed batches only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure_code: Option<BatchFailureCode>,
    /// Failure time in Unix milliseconds (failed batches only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_at: Option<u64>,
    /// Unhealthy worker IDs (with `ALL_BATCH_WORKERS_UNHEALTHY`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_worker_ids: Option<Vec<String>>,
}

/// Result of a single request within a batch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchRequestResult {
    /// Request identifier.
    pub id: String,
    /// Request status.
    pub status: BatchRequestStatus,
    /// Output (completed requests).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<serde_json::Value>,
    /// Error (failed requests).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<serde_json::Value>,
    /// Time spent queued, in milliseconds.
    #[serde(default)]
    pub delay_time: Option<u64>,
    /// Execution time, in milliseconds.
    #[serde(default)]
    pub execution_time: Option<u64>,
}

/// One page of batch request results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchRequestsPage {
    /// Results in this page.
    pub requests: Vec<BatchRequestResult>,
    /// Total number of results.
    #[serde(default)]
    pub total: u64,
    /// Offset of this page.
    #[serde(default)]
    pub offset: u64,
    /// Page size used.
    #[serde(default)]
    pub limit: u64,
    /// Whether more pages remain.
    #[serde(default)]
    pub has_more: bool,
}

/// Response from listing batches.
///
/// The docs do not specify the envelope; both a bare array and an object
/// with a `batches` array are accepted.
#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum BatchListResponse {
    Bare(Vec<BatchSummary>),
    Wrapped { batches: Vec<BatchSummary> },
}

impl BatchListResponse {
    pub(crate) fn into_vec(self) -> Vec<BatchSummary> {
        match self {
            Self::Bare(v) | Self::Wrapped { batches: v } => v,
        }
    }
}
