//! Pagination support for iterating over large result sets.

use crate::client::QuickFileClient;
use crate::error::Result;
use crate::requests::SearchParams;
use crate::types::bank::Transaction;

/// An iterator over transaction search results that handles pagination automatically.
///
/// This provides a convenient way to iterate over all transactions matching a search
/// query without manually handling pagination.
///
/// # Example
///
/// ```no_run
/// # use quickfile::{Credentials, QuickFileClient, requests::SearchParams};
/// # async fn example() -> Result<(), quickfile::Error> {
/// # let client = QuickFileClient::new(Credentials::new("", "", ""));
/// let params = SearchParams::builder()
///     .nominal_code(1200)
///     .page_size(100)
///     .build();
///
/// let mut stream = client.transactions(params);
///
/// while let Some(transactions) = stream.next_page().await? {
///     for txn in transactions {
///         println!("{}: {} - {}", txn.transaction_date, txn.reference.unwrap_or_default(), txn.amount);
///     }
/// }
/// # Ok(())
/// # }
/// ```
pub struct TransactionStream<'a> {
    client: &'a QuickFileClient,
    params: SearchParams,
    current_offset: u32,
    exhausted: bool,
}

impl<'a> TransactionStream<'a> {
    /// Create a new transaction stream.
    pub(crate) fn new(client: &'a QuickFileClient, params: SearchParams) -> Self {
        let current_offset = params.offset();
        Self {
            client,
            params,
            current_offset,
            exhausted: false,
        }
    }

    /// Fetch the next page of transactions.
    ///
    /// Returns `Ok(Some(transactions))` if there are more results,
    /// `Ok(None)` if all results have been fetched, or `Err(_)` on error.
    pub async fn next_page(&mut self) -> Result<Option<Vec<Transaction>>> {
        if self.exhausted {
            return Ok(None);
        }

        let params = self.params.with_offset(self.current_offset);
        let page = self.client.search_transactions(params).await?;

        if page.transactions.is_empty() {
            self.exhausted = true;
            return Ok(None);
        }

        self.current_offset += page.transactions.len() as u32;

        if !page.has_more {
            self.exhausted = true;
        }

        Ok(Some(page.transactions))
    }

    /// Fetch all remaining transactions at once.
    ///
    /// This will make multiple API calls if necessary to fetch all matching transactions.
    /// Be mindful of API rate limits when using this method.
    pub async fn collect_all(&mut self) -> Result<Vec<Transaction>> {
        let mut all_transactions = Vec::new();

        while let Some(page) = self.next_page().await? {
            all_transactions.extend(page);
        }

        Ok(all_transactions)
    }

    /// Get the current offset position.
    pub fn current_offset(&self) -> u32 {
        self.current_offset
    }

    /// Check if all results have been fetched.
    pub fn is_exhausted(&self) -> bool {
        self.exhausted
    }
}

impl QuickFileClient {
    /// Create a paginated transaction stream.
    ///
    /// This returns an iterator-like object that fetches pages of transactions
    /// as needed, handling pagination automatically.
    ///
    /// # Arguments
    ///
    /// * `params` - Search parameters for filtering transactions.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use quickfile::{Credentials, QuickFileClient, requests::SearchParams};
    /// # async fn example() -> Result<(), quickfile::Error> {
    /// # let client = QuickFileClient::new(Credentials::new("", "", ""));
    /// let params = SearchParams::builder()
    ///     .nominal_code(1200)
    ///     .page_size(50)
    ///     .build();
    ///
    /// // Fetch all transactions at once
    /// let all_txns = client.transactions(params.clone()).collect_all().await?;
    ///
    /// // Or iterate page by page
    /// let mut stream = client.transactions(params);
    /// while let Some(page) = stream.next_page().await? {
    ///     println!("Got {} transactions", page.len());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn transactions(&self, params: SearchParams) -> TransactionStream<'_> {
        TransactionStream::new(self, params)
    }
}
