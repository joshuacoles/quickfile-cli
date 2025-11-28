//! Type definitions for the QuickFile API.

pub mod bank;
pub mod common;
pub mod system;

// Re-export commonly used types at the module level
pub use bank::{
    AccountBalance, BankAccount, GetAccountBalancesResponse, GetAccountsResponse,
    OpenBankingConsent, RecordSetInfo, SearchResponse, Transaction, TransactionPage,
};
pub use common::{
    AccountOrderBy, AccountType, ApiPayload, ApiRequest, ApiResponse, Authentication,
    ErrorDetails, ErrorResponse, MethodResponse, OrderDirection, RequestHeader, ResponseHeader,
    ResponseStatus, TransactionOrderBy, TransactionType,
};
pub use system::{AccountDetails, GetAccountDetailsResponse, ReturnVariable};
