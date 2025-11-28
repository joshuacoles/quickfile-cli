# Code Review

## Findings

1. **High – Monetary values are stored as `f64` and lose precision**  
   `src/types/bank.rs:63-84` declares `Transaction.amount` and `Transaction.balance` as `f64` even though the crate already depends on `rust_decimal` and uses it for balances elsewhere. Parsing bank-statement amounts into binary floats introduces rounding error (e.g. `0.1 + 0.2 != 0.3`), so downstream consumers and the CLI output can no longer reconcile values exactly with QuickFile. For accounting data this is a correctness bug rather than a cosmetic issue. Prefer `Decimal` for both fields (and update serialization accordingly) so you can maintain exact currency values end-to-end.

2. **Medium – CLI truncation is not UTF‑8 safe and can panic**  
   `src/cli.rs:373-379` slices strings with `&s[..max_len - 3]` after comparing `s.len()` to `max_len`. `String::len()` returns bytes, so any multi-byte character near the cut point will cause a panic (“byte index is not a char boundary”). Real account names/reference text regularly contain symbols such as “£” or emoji, so the CLI can crash just by printing them. Use character-aware truncation (e.g. `unicode-segmentation`’s `graphemes()` or `s.chars().take(n)`) before appending “…”.

3. **Medium – HTTP error statuses are swallowed before callers see them**  
   In `src/client.rs:115-160` the client sends the request and immediately calls `response.text().await?` without first checking `response.status()`. When QuickFile (or an upstream proxy) returns a 4xx/5xx, `reqwest` still yields `Ok(Response)` and the code then tries to deserialize the HTML/JSON error page into a `MethodResponse`, ultimately bubbling up as `Error::Json("expected value …")`. The original HTTP status and body are lost, making operational debugging very hard. Call `.error_for_status()?` (or at least inspect `status.is_success()` and map failures to `Error::Http` with the status code/body) before attempting to parse the payload.

## Testing

- Not run (static review only)
