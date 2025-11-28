//! System-related types for account information and verification.

use serde::{Deserialize, Serialize};

/// Variables that can be requested from System_GetAccountDetails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReturnVariable {
    /// Company/business name.
    CompanyName,
    /// Companies House registration number.
    CompanyNumber,
    /// Custom client domain.
    ClientDomain,
    /// Type of business (e.g., Sole Trader, Limited Company).
    BusinessType,
    /// Business address.
    Address,
    /// Country ISO code.
    CountryIso,
    /// Base currency for the account.
    BaseCurrency,
    /// Telephone number.
    Tel,
    /// Website URL.
    Web,
    /// VAT registration number.
    VatRegNumber,
    /// Financial year end date.
    YearEndDate,
    /// Daily API data transfer limit.
    DailyDataTransferLimit,
    /// List of team members.
    TeamMembers,
    /// Backup schedule configuration.
    BackupSchedule,
}

/// Request body for System_GetAccountDetails.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct GetAccountDetailsRequest {
    /// Account details containing the account number and return variables.
    pub account_details: AccountDetailsQuery,
}

/// Account details query containing account number and return variables.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AccountDetailsQuery {
    /// The account number to query (must match authenticated account).
    pub account_number: String,
    /// Variables to return in the response.
    pub return_variables: ReturnVariables,
}

/// Wrapper for the return variables array.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct ReturnVariables {
    /// List of variables to return.
    pub variable: Vec<ReturnVariable>,
}

/// Response body for System_GetAccountDetails.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct GetAccountDetailsResponse {
    /// The account details.
    pub account_details: AccountDetailsData,
}

/// Account details data from the response.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AccountDetailsData {
    /// Account number.
    #[serde(default)]
    pub account_number: Option<String>,
    /// Company/business name.
    #[serde(default)]
    pub company_name: Option<String>,
    /// Companies House registration number.
    #[serde(default)]
    pub company_number: Option<String>,
    /// Custom client domain.
    #[serde(default)]
    pub client_domain: Option<String>,
    /// Type of business.
    #[serde(default)]
    pub business_type: Option<String>,
    /// Business address.
    #[serde(default)]
    pub address: Option<Address>,
    /// Country ISO code.
    #[serde(default)]
    pub country_iso: Option<String>,
    /// Base currency for the account.
    #[serde(default)]
    pub base_currency: Option<String>,
    /// Telephone number.
    #[serde(default)]
    pub tel: Option<String>,
    /// Website URL.
    #[serde(default)]
    pub web: Option<String>,
    /// VAT registration number.
    #[serde(default)]
    pub vat_reg_number: Option<String>,
    /// Financial year end date.
    #[serde(default)]
    pub year_end_date: Option<String>,
    /// Daily API data transfer limit.
    #[serde(default)]
    pub daily_data_transfer_limit: Option<u32>,
}

/// Business address details.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Address {
    /// First line of address.
    #[serde(default)]
    pub address_1: Option<String>,
    /// Second line of address.
    #[serde(default)]
    pub address_2: Option<String>,
    /// Town/city.
    #[serde(default)]
    pub town: Option<String>,
    /// County/region.
    #[serde(default)]
    pub county: Option<String>,
    /// Postal/ZIP code.
    #[serde(default)]
    pub postcode: Option<String>,
    /// Country.
    #[serde(default)]
    pub country: Option<String>,
}

/// Account details retrieved from the API.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct AccountDetails {
    /// Company/business name.
    pub company_name: Option<String>,
    /// Companies House registration number.
    pub company_number: Option<String>,
    /// Type of business.
    pub business_type: Option<String>,
    /// Base currency for the account.
    pub base_currency: Option<String>,
    /// VAT registration number.
    pub vat_reg_number: Option<String>,
    /// Daily API call limit.
    pub daily_api_limit: Option<u32>,
}

impl From<GetAccountDetailsResponse> for AccountDetails {
    fn from(resp: GetAccountDetailsResponse) -> Self {
        let data = resp.account_details;
        Self {
            company_name: data.company_name,
            company_number: data.company_number,
            business_type: data.business_type,
            base_currency: data.base_currency,
            vat_reg_number: data.vat_reg_number,
            daily_api_limit: data.daily_data_transfer_limit,
        }
    }
}
