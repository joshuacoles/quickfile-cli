//! Bank account and transaction types.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::common::AccountType;

/// A bank account in QuickFile.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BankAccount {
    /// Internal bank ID.
    pub bank_id: u32,
    /// Display name of the account.
    pub name: String,
    /// The nominal code for this account (e.g., 1200-1299).
    pub nominal_code: u32,
    /// Type of bank account.
    pub bank_type: AccountType,
    /// Whether this is the default account.
    #[serde(default)]
    pub is_default_account: bool,
    /// Logo path for the bank.
    #[serde(default)]
    pub logo_path: Option<String>,
    /// Whether the account is hidden from default views.
    #[serde(default)]
    pub is_hidden: bool,
    /// Currency code (e.g., "GBP") - if available.
    #[serde(default)]
    pub currency: Option<String>,
    /// Open Banking consent information, if available.
    #[serde(default)]
    pub open_banking_consent: Option<OpenBankingConsent>,
}

/// Open Banking consent status for an account.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct OpenBankingConsent {
    /// The institution/bank name.
    #[serde(default)]
    pub institution_name: Option<String>,
    /// Current consent status.
    #[serde(default)]
    pub status: Option<String>,
    /// When the consent expires.
    #[serde(default)]
    pub expiry_date: Option<String>,
}

/// Balance information for a bank account.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AccountBalance {
    /// The nominal code for this account.
    pub nominal_code: u32,
    /// Account display name.
    #[serde(default)]
    pub account_name: Option<String>,
    /// Current balance (positive = credit, negative = debit).
    #[serde(with = "rust_decimal::serde::str")]
    pub balance: Decimal,
    /// Currency code.
    #[serde(default)]
    pub currency: Option<String>,
}

/// A bank transaction from the statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Transaction {
    /// Unique transaction identifier.
    pub transaction_id: u64,
    /// Date of the transaction.
    pub transaction_date: String,
    /// Transaction reference/description from the bank.
    #[serde(default)]
    pub reference: Option<String>,
    /// Additional notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// Transaction amount (positive = credit/money in, negative = debit/money out).
    pub amount: f64,
    /// Running balance after this transaction.
    #[serde(default)]
    pub balance: Option<f64>,
    /// Tag status (e.g., "tagged", "untagged").
    #[serde(default)]
    pub tag_status: Option<String>,
}

/// Response body for Bank_GetAccounts.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct GetAccountsResponse {
    /// List of bank accounts.
    #[serde(default)]
    pub bank_accounts: Vec<BankAccount>,
}

/// Response body for Bank_GetAccountBalances.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct GetAccountBalancesResponse {
    /// List of account balances.
    #[serde(default)]
    pub balances: Vec<AccountBalance>,
}

/// Response body for Bank_Search.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SearchResponse {
    /// Metadata about the search results.
    #[serde(default)]
    pub meta_data: Option<SearchMetaData>,
    /// Transactions matching the search criteria.
    #[serde(default)]
    pub transactions: Option<TransactionsWrapper>,
}

/// Wrapper for the Transaction array.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TransactionsWrapper {
    /// The transaction list.
    #[serde(default)]
    pub transaction: Vec<Transaction>,
}

/// Metadata from Bank_Search response.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SearchMetaData {
    /// Total records found.
    #[serde(default)]
    pub recordset_count: Option<u32>,
    /// Records returned.
    #[serde(default)]
    pub return_count: Option<u32>,
    /// Bank account name.
    #[serde(default)]
    pub bank_name: Option<String>,
    /// Bank account type.
    #[serde(default)]
    pub bank_type: Option<String>,
    /// Bank account number.
    #[serde(default)]
    pub account_no: Option<String>,
    /// Sort code.
    #[serde(default)]
    pub sort_code: Option<String>,
    /// Currency code.
    #[serde(default)]
    pub currency: Option<String>,
    /// Current balance.
    #[serde(default)]
    pub current_balance: Option<f64>,
}

/// Pagination metadata for search results.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct RecordSetInfo {
    /// Total number of records matching the query.
    #[serde(default)]
    pub total_records: Option<u32>,
    /// Number of records returned in this response.
    #[serde(default)]
    pub return_count: Option<u32>,
    /// Offset used in this request.
    #[serde(default)]
    pub offset: Option<u32>,
}

/// A page of transaction results with pagination info.
#[derive(Debug, Clone)]
pub struct TransactionPage {
    /// Transactions in this page.
    pub transactions: Vec<Transaction>,
    /// Total number of records (if provided by the API).
    pub total_count: Option<u32>,
    /// Current offset.
    pub offset: u32,
    /// Whether there are more pages available.
    pub has_more: bool,
}

impl TransactionPage {
    /// Create a TransactionPage from the API response.
    pub fn from_response(response: SearchResponse, offset: u32, page_size: u32) -> Self {
        let total_count = response
            .meta_data
            .as_ref()
            .and_then(|r| r.recordset_count);

        let transactions = response
            .transactions
            .map(|t| t.transaction)
            .unwrap_or_default();

        let returned = transactions.len() as u32;
        let has_more = returned >= page_size;

        Self {
            transactions,
            total_count,
            offset,
            has_more,
        }
    }
}
