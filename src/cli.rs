//! Command-line interface for the QuickFile API client.

use chrono::NaiveDate;
use clap::{Parser, Subcommand};
use tabled::{Table, Tabled};

use crate::auth::Credentials;
use crate::client::QuickFileClient;
use crate::error::Result;
use crate::requests::bank::{GetAccountBalancesParams, GetAccountsParams, SearchParams};
use crate::types::common::{AccountType, TransactionType};

/// Display row for bank accounts table.
#[derive(Tabled)]
struct AccountRow {
    #[tabled(rename = "Code")]
    code: u32,
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Type")]
    account_type: String,
}

/// Display row for account balances table.
#[derive(Tabled)]
struct BalanceRow {
    #[tabled(rename = "Code")]
    code: u32,
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Balance")]
    balance: String,
}

/// Display row for transactions table.
#[derive(Tabled)]
struct TransactionRow {
    #[tabled(rename = "Date")]
    date: String,
    #[tabled(rename = "Reference")]
    reference: String,
    #[tabled(rename = "Amount")]
    amount: String,
    #[tabled(rename = "Status")]
    status: String,
}

/// QuickFile API command-line client.
///
/// A tool for extracting bank account and transaction data from QuickFile.
#[derive(Debug, Parser)]
#[command(name = "quickfile-cli")]
#[command(author, version, about)]
pub struct Cli {
    /// QuickFile account number
    #[arg(long, env = "QUICKFILE_ACCOUNT")]
    pub account: String,

    /// QuickFile API key
    #[arg(long, env = "QUICKFILE_API_KEY")]
    pub api_key: String,

    /// QuickFile application ID
    #[arg(long, env = "QUICKFILE_APP_ID")]
    pub app_id: String,

    /// Output format
    #[arg(long, default_value = "table")]
    pub output: OutputFormat,

    #[command(subcommand)]
    pub command: Commands,
}

/// Output format for CLI results.
#[derive(Debug, Clone, Copy, Default, clap::ValueEnum)]
pub enum OutputFormat {
    /// Human-readable table format
    #[default]
    Table,
    /// JSON format for scripting
    Json,
}

/// Available CLI commands.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// List bank accounts
    Accounts {
        /// Filter by account type (can be specified multiple times)
        #[arg(long, short = 't')]
        account_type: Vec<AccountTypeArg>,

        /// Include hidden accounts
        #[arg(long)]
        show_hidden: bool,

        /// Include Open Banking consent information
        #[arg(long)]
        open_banking: bool,
    },

    /// Get account balances
    Balances {
        /// Nominal codes to query (if not specified, returns all)
        #[arg(long, short = 'n')]
        nominal_code: Vec<u32>,
    },

    /// Search bank transactions
    Transactions {
        /// Bank account nominal code (required)
        #[arg(long, short = 'n')]
        nominal_code: u32,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<NaiveDate>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<NaiveDate>,

        /// Filter by transaction type
        #[arg(long, short = 't')]
        transaction_type: Option<TransactionTypeArg>,

        /// Search by reference
        #[arg(long)]
        reference: Option<String>,

        /// Maximum number of results
        #[arg(long, default_value = "100")]
        limit: u32,
    },

    /// Get account details and verify authentication
    AccountInfo,
}

/// Account type argument wrapper for CLI parsing.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum AccountTypeArg {
    Current,
    Petty,
    BuildingSoc,
    Loan,
    Merchant,
    Equity,
    CreditCard,
    Reserve,
}

impl From<AccountTypeArg> for AccountType {
    fn from(arg: AccountTypeArg) -> Self {
        match arg {
            AccountTypeArg::Current => AccountType::Current,
            AccountTypeArg::Petty => AccountType::Petty,
            AccountTypeArg::BuildingSoc => AccountType::BuildingSoc,
            AccountTypeArg::Loan => AccountType::Loan,
            AccountTypeArg::Merchant => AccountType::Merchant,
            AccountTypeArg::Equity => AccountType::Equity,
            AccountTypeArg::CreditCard => AccountType::CreditCard,
            AccountTypeArg::Reserve => AccountType::Reserve,
        }
    }
}

/// Transaction type argument wrapper for CLI parsing.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum TransactionTypeArg {
    Credits,
    Debits,
}

impl From<TransactionTypeArg> for TransactionType {
    fn from(arg: TransactionTypeArg) -> Self {
        match arg {
            TransactionTypeArg::Credits => TransactionType::Credits,
            TransactionTypeArg::Debits => TransactionType::Debits,
        }
    }
}

impl Cli {
    /// Build credentials from CLI arguments.
    pub fn credentials(&self) -> Credentials {
        Credentials::new(&self.account, &self.api_key, &self.app_id)
    }

    /// Execute the CLI command.
    pub async fn run(&self) -> Result<()> {
        let client = QuickFileClient::new(self.credentials());

        match &self.command {
            Commands::Accounts {
                account_type,
                show_hidden,
                open_banking,
            } => {
                self.run_accounts(&client, account_type, *show_hidden, *open_banking)
                    .await
            }

            Commands::Balances { nominal_code } => {
                self.run_balances(&client, nominal_code).await
            }

            Commands::Transactions {
                nominal_code,
                from,
                to,
                transaction_type,
                reference,
                limit,
            } => {
                self.run_transactions(
                    &client,
                    *nominal_code,
                    *from,
                    *to,
                    *transaction_type,
                    reference.as_deref(),
                    *limit,
                )
                .await
            }

            Commands::AccountInfo => self.run_account_info(&client).await,
        }
    }

    async fn run_accounts(
        &self,
        client: &QuickFileClient,
        account_types: &[AccountTypeArg],
        show_hidden: bool,
        open_banking: bool,
    ) -> Result<()> {
        let mut builder = GetAccountsParams::builder()
            .show_hidden(show_hidden)
            .with_open_banking_consents(open_banking);

        if !account_types.is_empty() {
            let types: Vec<AccountType> = account_types.iter().map(|&t| t.into()).collect();
            builder = builder.account_types(types);
        }

        let accounts = client.get_accounts(builder.build()).await?;

        match self.output {
            OutputFormat::Json => {
                println!("{}", serde_json::to_string_pretty(&accounts)?);
            }
            OutputFormat::Table => {
                let rows: Vec<AccountRow> = accounts
                    .iter()
                    .map(|a| AccountRow {
                        code: a.nominal_code,
                        name: a.name.clone(),
                        account_type: format!("{:?}", a.bank_type),
                    })
                    .collect();
                println!("{}", Table::new(rows));
            }
        }

        Ok(())
    }

    async fn run_balances(&self, client: &QuickFileClient, nominal_codes: &[u32]) -> Result<()> {
        use std::collections::HashMap;

        // Always fetch accounts to get names
        let accounts = client.get_accounts(Default::default()).await?;
        let account_names: HashMap<u32, &str> = accounts
            .iter()
            .map(|a| (a.nominal_code, a.name.as_str()))
            .collect();

        // If no nominal codes specified, use all accounts
        let codes = if nominal_codes.is_empty() {
            accounts.iter().map(|a| a.nominal_code).collect()
        } else {
            nominal_codes.to_vec()
        };

        let params = GetAccountBalancesParams::by_nominal_codes(codes);
        let balances = client.get_account_balances(params).await?;

        match self.output {
            OutputFormat::Json => {
                println!("{}", serde_json::to_string_pretty(&balances)?);
            }
            OutputFormat::Table => {
                let rows: Vec<BalanceRow> = balances
                    .iter()
                    .map(|b| BalanceRow {
                        code: b.nominal_code,
                        name: account_names
                            .get(&b.nominal_code)
                            .copied()
                            .unwrap_or("-")
                            .to_string(),
                        balance: b.amount.to_string(),
                    })
                    .collect();
                println!("{}", Table::new(rows));
            }
        }

        Ok(())
    }

    async fn run_transactions(
        &self,
        client: &QuickFileClient,
        nominal_code: u32,
        from: Option<NaiveDate>,
        to: Option<NaiveDate>,
        transaction_type: Option<TransactionTypeArg>,
        reference: Option<&str>,
        limit: u32,
    ) -> Result<()> {
        let mut builder = SearchParams::builder()
            .nominal_code(nominal_code)
            .page_size(limit.min(200));

        if let Some(from_date) = from {
            builder = builder.from_date(from_date);
        }
        if let Some(to_date) = to {
            builder = builder.to_date(to_date);
        }
        if let Some(t) = transaction_type {
            builder = builder.transaction_type(t.into());
        }
        if let Some(ref_str) = reference {
            builder = builder.reference(ref_str);
        }

        let params = builder.build();
        let mut all_transactions = Vec::new();
        let mut stream = client.transactions(params);

        while let Some(page) = stream.next_page().await? {
            all_transactions.extend(page);
            if all_transactions.len() >= limit as usize {
                all_transactions.truncate(limit as usize);
                break;
            }
        }

        match self.output {
            OutputFormat::Json => {
                println!("{}", serde_json::to_string_pretty(&all_transactions)?);
            }
            OutputFormat::Table => {
                let rows: Vec<TransactionRow> = all_transactions
                    .iter()
                    .map(|t| TransactionRow {
                        date: t
                            .transaction_date
                            .split('T')
                            .next()
                            .unwrap_or(&t.transaction_date)
                            .to_string(),
                        reference: t.reference.as_deref().unwrap_or("-").to_string(),
                        amount: format!("{:.2}", t.amount),
                        status: t.tag_status.as_deref().unwrap_or("-").to_string(),
                    })
                    .collect();
                println!("{}", Table::new(rows));
            }
        }

        Ok(())
    }

    async fn run_account_info(&self, client: &QuickFileClient) -> Result<()> {
        let details = client.verify_auth().await?;

        match self.output {
            OutputFormat::Json => {
                println!("{}", serde_json::to_string_pretty(&details)?);
            }
            OutputFormat::Table => {
                println!("Account Details");
                println!("{}", "-".repeat(40));
                if let Some(name) = &details.company_name {
                    println!("Company Name:  {}", name);
                }
                if let Some(currency) = &details.base_currency {
                    println!("Base Currency: {}", currency);
                }
                if let Some(vat) = &details.vat_reg_number {
                    println!("VAT Number:    {}", vat);
                }
                if let Some(limit) = details.daily_api_limit {
                    println!("API Limit:     {} calls/day", limit);
                }
            }
        }

        Ok(())
    }
}
