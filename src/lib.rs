//! # QuickFile API Client
//!
//! A Rust client library for the [QuickFile](https://www.quickfile.co.uk/) accounting API.
//!
//! This crate provides an idiomatic Rust interface to the QuickFile API, focusing on
//! bank account and transaction data extraction via OpenBanking integration.
//!
//! ## Features
//!
//! - Async-first design using `tokio` and `reqwest`
//! - Strong typing with `serde` for all API requests and responses
//! - Precise decimal arithmetic with `rust_decimal` for financial data
//! - Builder patterns for complex requests
//! - Automatic pagination for transaction searches
//!
//! ## Quick Start
//!
//! ```no_run
//! use quickfile::{Credentials, QuickFileClient, requests::SearchParams};
//! use chrono::NaiveDate;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Create credentials
//!     let credentials = Credentials::new(
//!         "your-account-number",
//!         "your-api-key",
//!         "your-application-id",
//!     );
//!
//!     // Create the client
//!     let client = QuickFileClient::new(credentials);
//!
//!     // Verify authentication works
//!     let details = client.verify_auth().await?;
//!     println!("Connected to: {:?}", details.company_name);
//!
//!     // Get all bank accounts
//!     let accounts = client.get_accounts(Default::default()).await?;
//!     for account in &accounts {
//!         println!("{}: {}", account.nominal_code, account.account_name);
//!     }
//!
//!     // Search transactions
//!     let params = SearchParams::builder()
//!         .nominal_code(1200)
//!         .date_range(
//!             NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
//!             NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
//!         )
//!         .build();
//!
//!     let mut stream = client.transactions(params);
//!     while let Some(transactions) = stream.next_page().await? {
//!         for txn in transactions {
//!             println!("{}: {:?} - {}", txn.transaction_date, txn.reference, txn.amount);
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ## API Endpoints
//!
//! This client currently supports the following QuickFile API endpoints:
//!
//! ### Bank Methods
//! - `Bank_GetAccounts` - List bank accounts
//! - `Bank_GetAccountBalances` - Get account balances
//! - `Bank_Search` - Search bank transactions
//!
//! ### System Methods
//! - `System_GetAccountDetails` - Get account information and verify authentication

mod auth;
mod client;
mod error;
mod pagination;
pub mod requests;
pub mod types;

// Re-export main types at crate root for convenience
pub use auth::Credentials;
pub use client::{QuickFileClient, DEFAULT_BASE_URL};
pub use error::{Error, Result};
pub use pagination::TransactionStream;
