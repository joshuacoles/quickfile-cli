//! Authentication and request signing for the QuickFile API.

use md5::{Digest, Md5};
use uuid::Uuid;

/// Credentials for authenticating with the QuickFile API.
///
/// The API requires three pieces of information:
/// - Account number: Your QuickFile account identifier
/// - API key: A static key from your account settings (kept secret)
/// - Application ID: The ID of your registered application
#[derive(Debug, Clone)]
pub struct Credentials {
    account_number: String,
    api_key: String,
    application_id: String,
}

impl Credentials {
    /// Create new credentials for QuickFile API authentication.
    ///
    /// # Arguments
    ///
    /// * `account_number` - Your QuickFile account number
    /// * `api_key` - Your API key from QuickFile account settings
    /// * `application_id` - Your registered application ID
    pub fn new(
        account_number: impl Into<String>,
        api_key: impl Into<String>,
        application_id: impl Into<String>,
    ) -> Self {
        Self {
            account_number: account_number.into(),
            api_key: api_key.into(),
            application_id: application_id.into(),
        }
    }

    /// Get the account number.
    pub fn account_number(&self) -> &str {
        &self.account_number
    }

    /// Get the application ID.
    pub fn application_id(&self) -> &str {
        &self.application_id
    }

    /// Generate the MD5 signature for a request.
    ///
    /// The signature is: `MD5(account_number + api_key + submission_number)` as lowercase hex.
    pub fn sign(&self, submission_number: &str) -> String {
        let input = format!(
            "{}{}{}",
            self.account_number, self.api_key, submission_number
        );

        let result = {
            let mut hasher = Md5::new();
            hasher.update(input.as_bytes());
            hasher.finalize()
        };

        format!("{:x}", result)
    }

    /// Generate a unique submission number for a request.
    ///
    /// Each API request must have a unique submission number. Reusing a
    /// submission number will result in an error.
    pub fn generate_submission_number() -> String {
        Uuid::new_v4().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sign_produces_lowercase_hex() {
        let creds = Credentials::new("123456", "secret-key", "my-app");
        let signature = creds.sign("sub-123");

        // Verify it's a 32-character lowercase hex string
        assert_eq!(signature.len(), 32);
        assert!(signature.chars().all(|c| c.is_ascii_hexdigit() && !c.is_uppercase()));
    }

    #[test]
    fn test_sign_is_deterministic() {
        let creds = Credentials::new("123456", "secret-key", "my-app");
        let sig1 = creds.sign("sub-123");
        let sig2 = creds.sign("sub-123");
        assert_eq!(sig1, sig2);
    }

    #[test]
    fn test_sign_differs_with_different_submission() {
        let creds = Credentials::new("123456", "secret-key", "my-app");
        let sig1 = creds.sign("sub-123");
        let sig2 = creds.sign("sub-456");
        assert_ne!(sig1, sig2);
    }

    #[test]
    fn test_generate_submission_number_is_unique() {
        let sub1 = Credentials::generate_submission_number();
        let sub2 = Credentials::generate_submission_number();
        assert_ne!(sub1, sub2);
    }
}
