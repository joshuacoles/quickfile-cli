//! Common types shared across API endpoints.

use serde::{Deserialize, Serialize};

/// Bank account type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountType {
    /// Current/checking account.
    Current,
    /// Petty cash account.
    Petty,
    /// Building society account.
    #[serde(rename = "BUILDINGSOC")]
    BuildingSoc,
    /// Loan account.
    Loan,
    /// Merchant account.
    Merchant,
    /// Equity account.
    Equity,
    /// Credit card account.
    #[serde(rename = "CREDITCARD")]
    CreditCard,
    /// Reserve account.
    Reserve,
}

/// Order direction for search results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrderDirection {
    /// Ascending order.
    #[default]
    Asc,
    /// Descending order.
    Desc,
}

/// How to order bank account results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AccountOrderBy {
    /// Order by nominal code.
    #[default]
    NominalCode,
    /// Order by position/display order.
    Position,
}

/// How to order transaction search results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TransactionOrderBy {
    /// Order by transaction date.
    #[default]
    TransactionDate,
    /// Order by amount.
    Amount,
}

/// Transaction type filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionType {
    /// Only credit transactions (money in).
    Credits,
    /// Only debit transactions (money out).
    Debits,
}

/// Request header sent with every API call.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RequestHeader {
    /// Always "Request" for outgoing messages.
    pub message_type: String,
    /// Unique identifier for this request.
    pub submission_number: String,
    /// Authentication details (includes ApplicationID).
    pub authentication: Authentication,
}

/// Authentication block in request header.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Authentication {
    /// QuickFile account number.
    pub acc_number: String,
    /// MD5 signature of account number + API key + submission number.
    #[serde(rename = "MD5Value")]
    pub md5_value: String,
    /// Application identifier.
    #[serde(rename = "ApplicationID")]
    pub application_id: String,
}

/// Response header from API calls.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ResponseHeader {
    /// Always "Response" for incoming messages.
    pub message_type: String,
    /// Echo of the submission number.
    #[serde(default)]
    pub submission_number: Option<String>,
    /// Response status (not always present in successful responses).
    #[serde(default)]
    pub status: Option<ResponseStatus>,
}

/// Status block in response header.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ResponseStatus {
    /// Status code - "OK" for success.
    pub status_code: String,
    /// Human-readable status message.
    #[serde(default)]
    pub status_message: Option<String>,
}

impl ResponseStatus {
    /// Check if the response indicates success.
    pub fn is_ok(&self) -> bool {
        self.status_code == "OK"
    }
}

/// Wrapper for the full API request envelope.
#[derive(Debug, Clone, Serialize)]
pub struct ApiRequest<B> {
    /// The request payload containing header and body.
    pub payload: ApiPayload<B>,
}

/// The payload section of a request.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct ApiPayload<B> {
    /// Request header with authentication.
    pub header: RequestHeader,
    /// Request body (endpoint-specific).
    pub body: B,
}

/// Wrapper for the full API response envelope.
/// Note: The actual response is wrapped in a method-specific key like "System_GetAccountDetails"
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ApiResponse<B> {
    /// Response header with status.
    pub header: ResponseHeader,
    /// Response body (endpoint-specific).
    pub body: B,
}

/// Generic wrapper to extract the inner response regardless of method name.
#[derive(Debug, Clone, Deserialize)]
pub struct MethodResponse<B> {
    /// The inner response (we'll extract this dynamically).
    #[serde(flatten)]
    pub inner: std::collections::HashMap<String, ApiResponse<B>>,
}

/// Error response from the API.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ErrorResponse {
    /// Error details.
    pub errors: Option<ErrorDetails>,
}

/// Error details container.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ErrorDetails {
    /// List of error messages.
    pub error: Vec<String>,
}
