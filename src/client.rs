//! QuickFile API client implementation.

use reqwest::Client as HttpClient;
use serde::{de::DeserializeOwned, Serialize};

use crate::auth::Credentials;
use crate::error::{Error, Result};
use crate::requests::bank::{GetAccountBalancesParams, GetAccountsParams, SearchParams};
use crate::types::bank::{
    AccountBalance, BankAccount, GetAccountBalancesResponse, GetAccountsResponse, SearchResponse,
    TransactionPage,
};
use crate::types::common::{
    ApiPayload, ApiRequest, Authentication, ErrorResponse, MethodResponse, RequestHeader,
    ResponseHeader,
};
use crate::types::system::{
    AccountDetails, GetAccountDetailsRequest, GetAccountDetailsResponse, ReturnVariable,
};

/// Default base URL for the QuickFile API.
pub const DEFAULT_BASE_URL: &str = "https://api.quickfile.co.uk";

/// API version used in endpoint URLs.
pub const API_VERSION: &str = "1_2";

/// The QuickFile API client.
///
/// This is the main entry point for interacting with the QuickFile API.
/// Create an instance with your credentials and use the methods to make API calls.
///
/// # Example
///
/// ```no_run
/// use quickfile::{Credentials, QuickFileClient};
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let credentials = Credentials::new("123456", "your-api-key", "your-app-id");
///     let client = QuickFileClient::new(credentials);
///
///     let accounts = client.get_accounts(Default::default()).await?;
///     for account in accounts {
///         println!("{}: {}", account.nominal_code, account.account_name);
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone)]
pub struct QuickFileClient {
    http: HttpClient,
    credentials: Credentials,
    base_url: String,
}

impl QuickFileClient {
    /// Create a new QuickFile client with the given credentials.
    ///
    /// Uses the default QuickFile API base URL.
    pub fn new(credentials: Credentials) -> Self {
        Self::with_base_url(credentials, DEFAULT_BASE_URL)
    }

    /// Create a new QuickFile client with a custom base URL.
    ///
    /// Useful for testing against a sandbox environment.
    pub fn with_base_url(credentials: Credentials, base_url: impl Into<String>) -> Self {
        Self {
            http: HttpClient::new(),
            credentials,
            base_url: base_url.into(),
        }
    }

    /// Build the full URL for an endpoint.
    fn endpoint_url(&self, method: &str) -> String {
        format!("{}/{}/{}", self.base_url, API_VERSION, method)
    }

    /// Build a request header with fresh authentication.
    fn build_header(&self) -> RequestHeader {
        let submission_number = Credentials::generate_submission_number();
        let md5_value = self.credentials.sign(&submission_number);

        RequestHeader {
            message_type: "Request".to_string(),
            submission_number,
            authentication: Authentication {
                acc_number: self.credentials.account_number().to_string(),
                md5_value,
                application_id: self.credentials.application_id().to_string(),
            },
        }
    }

    /// Execute an API request and parse the response.
    async fn execute<Req, Resp>(&self, method: &str, body: Req) -> Result<Resp>
    where
        Req: Serialize + std::fmt::Debug,
        Resp: DeserializeOwned,
    {
        let url = self.endpoint_url(method);
        let header = self.build_header();

        let request = ApiRequest {
            payload: ApiPayload { header, body },
        };

        // Debug: print the request JSON
        if std::env::var("QUICKFILE_DEBUG").is_ok() {
            eprintln!("=== REQUEST URL ===\n{}", url);
            eprintln!("=== REQUEST BODY ===\n{}", serde_json::to_string_pretty(&request).unwrap_or_default());
        }

        let response = self
            .http
            .post(&url)
            .json(&request)
            .send()
            .await?;

        // Debug: print response status and body before checking
        if std::env::var("QUICKFILE_DEBUG").is_ok() {
            eprintln!("=== RESPONSE STATUS ===\n{}", response.status());
        }

        let response_text = response.text().await?;

        if std::env::var("QUICKFILE_DEBUG").is_ok() {
            eprintln!("=== RESPONSE BODY ===\n{}", response_text);
        }

        // Try to parse as error response first
        if let Ok(error_response) = serde_json::from_str::<ErrorResponse>(&response_text) {
            if let Some(errors) = error_response.errors {
                let message = errors.error.join("; ");
                return Err(Error::Api {
                    code: "ApiError".to_string(),
                    message,
                });
            }
        }

        // Parse the method-wrapped response
        let method_response: MethodResponse<Resp> = serde_json::from_str(&response_text)?;

        // Extract the inner response (there should be exactly one key like "System_GetAccountDetails")
        let api_response = method_response
            .inner
            .into_values()
            .next()
            .ok_or_else(|| Error::Api {
                code: "InvalidResponse".to_string(),
                message: "No method response found".to_string(),
            })?;

        // Check for API-level errors
        self.check_response_status(&api_response.header)?;

        Ok(api_response.body)
    }

    /// Check the response header for errors.
    fn check_response_status(&self, header: &ResponseHeader) -> Result<()> {
        // If no status field, assume success
        let status = match &header.status {
            Some(s) => s,
            None => return Ok(()),
        };

        if status.is_ok() {
            return Ok(());
        }

        let code = status.status_code.clone();
        let message = status
            .status_message
            .clone()
            .unwrap_or_else(|| "Unknown error".to_string());

        // Map known error codes to specific error variants
        match code.as_str() {
            "AuthenticationError" | "AuthError" => Err(Error::AuthenticationFailed { message }),
            "RateLimitExceeded" => Err(Error::RateLimitExceeded),
            "DuplicateSubmission" => Err(Error::DuplicateSubmission),
            _ => Err(Error::Api { code, message }),
        }
    }

    // =========================================================================
    // Bank Methods
    // =========================================================================

    /// Get a list of bank accounts.
    ///
    /// # Arguments
    ///
    /// * `params` - Search/filter parameters. Use `Default::default()` for all accounts.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use quickfile::{Credentials, QuickFileClient, requests::GetAccountsParams, types::AccountType};
    /// # async fn example() -> Result<(), quickfile::Error> {
    /// # let client = QuickFileClient::new(Credentials::new("", "", ""));
    /// // Get all accounts
    /// let all_accounts = client.get_accounts(Default::default()).await?;
    ///
    /// // Get only current accounts with Open Banking info
    /// let params = GetAccountsParams::builder()
    ///     .account_types(vec![AccountType::Current])
    ///     .with_open_banking_consents(true)
    ///     .build();
    /// let current_accounts = client.get_accounts(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_accounts(&self, params: GetAccountsParams) -> Result<Vec<BankAccount>> {
        let response: GetAccountsResponse = self.execute("bank/getaccounts", params).await?;
        Ok(response.bank_accounts)
    }

    /// Get account balances.
    ///
    /// # Arguments
    ///
    /// * `params` - Query parameters (either by nominal codes or search filters).
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use quickfile::{Credentials, QuickFileClient, requests::GetAccountBalancesParams};
    /// # async fn example() -> Result<(), quickfile::Error> {
    /// # let client = QuickFileClient::new(Credentials::new("", "", ""));
    /// // Get balance for specific accounts
    /// let balances = client
    ///     .get_account_balances(GetAccountBalancesParams::by_nominal_codes(vec![1200, 1210]))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_account_balances(
        &self,
        params: GetAccountBalancesParams,
    ) -> Result<Vec<AccountBalance>> {
        let response: GetAccountBalancesResponse =
            self.execute("bank/getaccountbalances", params).await?;
        Ok(response.account_balances)
    }

    /// Search bank transactions.
    ///
    /// Returns a single page of results. Use `transactions()` for automatic pagination.
    ///
    /// # Arguments
    ///
    /// * `params` - Search parameters including filters and pagination.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use quickfile::{Credentials, QuickFileClient, requests::SearchParams};
    /// # use chrono::NaiveDate;
    /// # async fn example() -> Result<(), quickfile::Error> {
    /// # let client = QuickFileClient::new(Credentials::new("", "", ""));
    /// let params = SearchParams::builder()
    ///     .nominal_code(1200)
    ///     .date_range(
    ///         NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
    ///         NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
    ///     )
    ///     .page_size(100)
    ///     .build();
    ///
    /// let page = client.search_transactions(params).await?;
    /// println!("Found {} transactions", page.transactions.len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn search_transactions(&self, params: SearchParams) -> Result<TransactionPage> {
        let page_size = params.page_size();
        let offset = params.offset();

        let response: SearchResponse = self.execute("bank/search", params).await?;
        Ok(TransactionPage::from_response(response, offset, page_size))
    }

    // =========================================================================
    // System Methods
    // =========================================================================

    /// Get account details.
    ///
    /// This can be used to verify authentication and retrieve account metadata.
    ///
    /// # Arguments
    ///
    /// * `variables` - Which pieces of information to retrieve.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use quickfile::{Credentials, QuickFileClient, types::ReturnVariable};
    /// # async fn example() -> Result<(), quickfile::Error> {
    /// # let client = QuickFileClient::new(Credentials::new("123456", "", ""));
    /// let details = client
    ///     .get_account_details(vec![
    ///         ReturnVariable::CompanyName,
    ///         ReturnVariable::BaseCurrency,
    ///     ])
    ///     .await?;
    ///
    /// println!("Company: {:?}", details.company_name);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_account_details(
        &self,
        variables: Vec<ReturnVariable>,
    ) -> Result<AccountDetails> {
        let request =
            GetAccountDetailsRequest::new(self.credentials.account_number().to_string(), variables);

        let response: GetAccountDetailsResponse =
            self.execute("system/getaccountdetails", request).await?;

        Ok(response.into())
    }

    /// Verify that authentication is working.
    ///
    /// Makes a minimal API call to verify credentials are valid.
    pub async fn verify_auth(&self) -> Result<AccountDetails> {
        let request =
            GetAccountDetailsRequest::for_verification(self.credentials.account_number());

        let response: GetAccountDetailsResponse =
            self.execute("system/getaccountdetails", request).await?;

        Ok(response.into())
    }
}
