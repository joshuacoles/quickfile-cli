//! Error types for the QuickFile API client.

use thiserror::Error;

/// The main error type for QuickFile API operations.
#[derive(Debug, Error)]
pub enum Error {
    /// HTTP transport error from reqwest.
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// API returned an error response.
    #[error("API error {code}: {message}")]
    Api {
        /// The error code returned by the API.
        code: String,
        /// The error message returned by the API.
        message: String,
    },

    /// Authentication failed (invalid credentials or signature).
    #[error("Authentication failed: {message}")]
    AuthenticationFailed {
        /// Details about the authentication failure.
        message: String,
    },

    /// Rate limit exceeded (1000 calls/day by default).
    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    /// Duplicate submission number - each request must have a unique submission number.
    #[error("Duplicate submission number: submission numbers must be unique per request")]
    DuplicateSubmission,

    /// JSON serialization/deserialization error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// Invalid parameter provided to a request builder.
    #[error("Invalid parameter: {message}")]
    InvalidParameter {
        /// Description of what was invalid.
        message: String,
    },

    /// IO error (e.g., file write failure).
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type alias for QuickFile operations.
pub type Result<T> = std::result::Result<T, Error>;
