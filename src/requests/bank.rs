//! Request builders for Bank API endpoints.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;

use crate::types::common::{AccountOrderBy, AccountType, OrderDirection, TransactionOrderBy, TransactionType};

/// Parameters for Bank_GetAccounts.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct GetAccountsParams {
    /// Search parameters wrapper.
    pub search_parameters: GetAccountsSearchParams,
}

/// Inner search parameters for Bank_GetAccounts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct GetAccountsSearchParams {
    /// How to order the results (required).
    pub order_results_by: AccountOrderBy,
    /// Filter by account types (required).
    pub account_types: AccountTypes,
    /// Whether to include hidden accounts (as string "true"/"false").
    #[serde(serialize_with = "serialize_bool_as_string")]
    pub show_hidden: bool,
    /// Whether to include Open Banking consent information (as string "true"/"false").
    #[serde(serialize_with = "serialize_bool_as_string")]
    pub get_open_banking_consents: bool,
}

impl Default for GetAccountsSearchParams {
    fn default() -> Self {
        Self {
            order_results_by: AccountOrderBy::Position,
            account_types: AccountTypes {
                account_type: vec![
                    AccountType::Current,
                    AccountType::CreditCard,
                    AccountType::BuildingSoc,
                    AccountType::Loan,
                    AccountType::Merchant,
                    AccountType::Equity,
                    AccountType::Petty,
                    AccountType::Reserve,
                ],
            },
            show_hidden: false,
            get_open_banking_consents: false,
        }
    }
}

fn serialize_bool_as_string<S>(value: &bool, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(if *value { "true" } else { "false" })
}

/// Wrapper for account types array in requests.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AccountTypes {
    /// List of account types to filter by.
    pub account_type: Vec<AccountType>,
}

impl GetAccountsParams {
    /// Create a new builder for GetAccountsParams.
    pub fn builder() -> GetAccountsParamsBuilder {
        GetAccountsParamsBuilder::default()
    }
}

/// Builder for GetAccountsParams.
#[derive(Debug, Default)]
pub struct GetAccountsParamsBuilder {
    order_by: Option<AccountOrderBy>,
    account_types: Option<Vec<AccountType>>,
    show_hidden: Option<bool>,
    get_open_banking_consents: Option<bool>,
}

impl GetAccountsParamsBuilder {
    /// Set the ordering for results.
    pub fn order_by(mut self, order: AccountOrderBy) -> Self {
        self.order_by = Some(order);
        self
    }

    /// Filter by specific account types.
    pub fn account_types(mut self, types: Vec<AccountType>) -> Self {
        self.account_types = Some(types);
        self
    }

    /// Include hidden accounts in results.
    pub fn show_hidden(mut self, show: bool) -> Self {
        self.show_hidden = Some(show);
        self
    }

    /// Include Open Banking consent information.
    pub fn with_open_banking_consents(mut self, include: bool) -> Self {
        self.get_open_banking_consents = Some(include);
        self
    }

    /// Build the parameters.
    pub fn build(self) -> GetAccountsParams {
        let default = GetAccountsSearchParams::default();
        GetAccountsParams {
            search_parameters: GetAccountsSearchParams {
                order_results_by: self.order_by.unwrap_or(default.order_results_by),
                account_types: self.account_types.map(|types| AccountTypes {
                    account_type: types,
                }).unwrap_or(default.account_types),
                show_hidden: self.show_hidden.unwrap_or(default.show_hidden),
                get_open_banking_consents: self.get_open_banking_consents.unwrap_or(default.get_open_banking_consents),
            },
        }
    }
}

/// Parameters for Bank_GetAccountBalances.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct GetAccountBalancesParams {
    /// Query option - either search parameters or nominal codes.
    #[serde(flatten)]
    pub query: BalanceQuery,
}

/// Query type for account balances - either by search params or specific nominal codes.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum BalanceQuery {
    /// Search by parameters (same as GetAccounts).
    Search(GetAccountsParams),
    /// Query specific accounts by nominal code.
    NominalCodes(NominalCodesQuery),
}

/// Query by specific nominal codes.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct NominalCodesQuery {
    /// List of nominal codes to query.
    pub nominal_codes: NominalCodesList,
}

/// Wrapper for nominal codes array.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct NominalCodesList {
    /// The nominal codes.
    pub nominal_code: Vec<u32>,
}

impl GetAccountBalancesParams {
    /// Create parameters to query balances by nominal codes.
    pub fn by_nominal_codes(codes: Vec<u32>) -> Self {
        Self {
            query: BalanceQuery::NominalCodes(NominalCodesQuery {
                nominal_codes: NominalCodesList { nominal_code: codes },
            }),
        }
    }

    /// Create parameters to query balances using search filters.
    pub fn by_search(params: GetAccountsParams) -> Self {
        Self {
            query: BalanceQuery::Search(params),
        }
    }
}

/// Parameters for Bank_Search (transaction search).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SearchParams {
    /// Search parameters.
    pub search_parameters: SearchParameters,
}

/// The actual search parameters for Bank_Search.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SearchParameters {
    /// Number of records to return (max 200).
    pub return_count: u32,
    /// Offset for pagination.
    pub offset: u32,
    /// How to order results (required).
    pub order_results_by: TransactionOrderBy,
    /// Order direction (required).
    pub order_direction: OrderDirection,
    /// Bank account nominal code (1200-1299).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nominal_code: Option<u32>,
    /// Search by reference (partial match).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Search by notes (partial match).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Start date for date range filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_date: Option<NaiveDate>,
    /// End date for date range filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_date: Option<NaiveDate>,
    /// Minimum amount (use negative for debits).
    #[serde(skip_serializing_if = "Option::is_none", with = "crate::requests::decimal_option")]
    pub amount_from: Option<Decimal>,
    /// Maximum amount (use negative for debits).
    #[serde(skip_serializing_if = "Option::is_none", with = "crate::requests::decimal_option")]
    pub amount_to: Option<Decimal>,
    /// Filter by transaction type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<TransactionType>,
}

impl Default for SearchParameters {
    fn default() -> Self {
        Self {
            return_count: 200,
            offset: 0,
            order_results_by: TransactionOrderBy::TransactionDate,
            order_direction: OrderDirection::Desc,
            nominal_code: None,
            reference: None,
            notes: None,
            from_date: None,
            to_date: None,
            amount_from: None,
            amount_to: None,
            transaction_type: None,
        }
    }
}

impl SearchParams {
    /// Create a new builder for SearchParams.
    pub fn builder() -> SearchParamsBuilder {
        SearchParamsBuilder::default()
    }

    /// Get the page size (return count).
    pub fn page_size(&self) -> u32 {
        self.search_parameters.return_count
    }

    /// Get the current offset.
    pub fn offset(&self) -> u32 {
        self.search_parameters.offset
    }

    /// Create a copy with a new offset for pagination.
    pub fn with_offset(&self, offset: u32) -> Self {
        let mut clone = self.clone();
        clone.search_parameters.offset = offset;
        clone
    }
}

/// Builder for SearchParams.
#[derive(Debug, Default)]
pub struct SearchParamsBuilder {
    return_count: Option<u32>,
    offset: Option<u32>,
    order_by: Option<TransactionOrderBy>,
    order_direction: Option<OrderDirection>,
    nominal_code: Option<u32>,
    reference: Option<String>,
    notes: Option<String>,
    from_date: Option<NaiveDate>,
    to_date: Option<NaiveDate>,
    amount_from: Option<Decimal>,
    amount_to: Option<Decimal>,
    transaction_type: Option<TransactionType>,
}

impl SearchParamsBuilder {
    /// Set the page size (max 200).
    pub fn page_size(mut self, size: u32) -> Self {
        self.return_count = Some(size.min(200));
        self
    }

    /// Set the offset for pagination.
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Set the ordering field.
    pub fn order_by(mut self, order: TransactionOrderBy) -> Self {
        self.order_by = Some(order);
        self
    }

    /// Set the order direction.
    pub fn order_direction(mut self, direction: OrderDirection) -> Self {
        self.order_direction = Some(direction);
        self
    }

    /// Filter by bank account nominal code.
    pub fn nominal_code(mut self, code: u32) -> Self {
        self.nominal_code = Some(code);
        self
    }

    /// Filter by reference (partial match).
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Filter by notes (partial match).
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// Set the date range filter.
    pub fn date_range(mut self, from: NaiveDate, to: NaiveDate) -> Self {
        self.from_date = Some(from);
        self.to_date = Some(to);
        self
    }

    /// Set the from date filter.
    pub fn from_date(mut self, date: NaiveDate) -> Self {
        self.from_date = Some(date);
        self
    }

    /// Set the to date filter.
    pub fn to_date(mut self, date: NaiveDate) -> Self {
        self.to_date = Some(date);
        self
    }

    /// Set the amount range filter.
    pub fn amount_range(mut self, from: Decimal, to: Decimal) -> Self {
        self.amount_from = Some(from);
        self.amount_to = Some(to);
        self
    }

    /// Filter by transaction type (credits or debits).
    pub fn transaction_type(mut self, t: TransactionType) -> Self {
        self.transaction_type = Some(t);
        self
    }

    /// Build the parameters.
    pub fn build(self) -> SearchParams {
        let default = SearchParameters::default();
        SearchParams {
            search_parameters: SearchParameters {
                return_count: self.return_count.unwrap_or(default.return_count),
                offset: self.offset.unwrap_or(default.offset),
                order_results_by: self.order_by.unwrap_or(default.order_results_by),
                order_direction: self.order_direction.unwrap_or(default.order_direction),
                nominal_code: self.nominal_code,
                reference: self.reference,
                notes: self.notes,
                from_date: self.from_date,
                to_date: self.to_date,
                amount_from: self.amount_from,
                amount_to: self.amount_to,
                transaction_type: self.transaction_type,
            },
        }
    }
}
