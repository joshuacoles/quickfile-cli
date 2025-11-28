//! Request builders for System API endpoints.

use crate::types::system::{AccountDetailsQuery, GetAccountDetailsRequest, ReturnVariable, ReturnVariables};

impl GetAccountDetailsRequest {
    /// Create a request to get account details.
    ///
    /// # Arguments
    ///
    /// * `account_number` - The account number to query (must match authenticated account)
    /// * `variables` - Which variables to return in the response
    pub fn new(account_number: impl Into<String>, variables: Vec<ReturnVariable>) -> Self {
        Self {
            account_details: AccountDetailsQuery {
                account_number: account_number.into(),
                return_variables: ReturnVariables { variable: variables },
            },
        }
    }

    /// Create a request for basic account verification (minimal info).
    pub fn for_verification(account_number: impl Into<String>) -> Self {
        Self::new(
            account_number,
            vec![ReturnVariable::CompanyName, ReturnVariable::BaseCurrency],
        )
    }

    /// Create a request for all commonly used account details.
    pub fn all_details(account_number: impl Into<String>) -> Self {
        Self::new(
            account_number,
            vec![
                ReturnVariable::CompanyName,
                ReturnVariable::CompanyNumber,
                ReturnVariable::BusinessType,
                ReturnVariable::BaseCurrency,
                ReturnVariable::VatRegNumber,
                ReturnVariable::DailyDataTransferLimit,
            ],
        )
    }
}
