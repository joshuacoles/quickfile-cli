//! Request parameter types and builders for QuickFile API endpoints.

pub mod bank;
pub mod system;

// Re-export commonly used request types
pub use bank::{
    GetAccountBalancesParams, GetAccountsParams, GetAccountsParamsBuilder, SearchParams,
    SearchParamsBuilder,
};

/// Custom serialization for Option<Decimal> that serializes as a string.
pub(crate) mod decimal_option {
    use rust_decimal::Decimal;
    use serde::{self, Serializer};

    pub fn serialize<S>(value: &Option<Decimal>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match value {
            Some(d) => serializer.serialize_str(&d.to_string()),
            None => serializer.serialize_none(),
        }
    }
}
