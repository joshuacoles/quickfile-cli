# Code Review

## Findings
1. **HTTP error statuses are swallowed by JSON parsing** (`src/client.rs:115-128`). The HTTP client reads the body and immediately tries to deserialize it without calling `error_for_status()`. Any HTTP-level failure (DNS issues, TLS errors, 4xx/5xx responses, etc.) will therefore surface as `Error::Json` or the generic API error instead of preserving the original status code and message, which makes diagnosing connectivity/auth issues very difficult. Call `.error_for_status()?` (or inspect `Response::status()` and return an `Error::Http` that includes it) before consuming the body so we never mis-report transport failures as deserialization bugs.

2. **`SearchParamsBuilder` produces requests that the API rejects** (`src/requests/bank.rs:344-362`). `Bank_Search` requires a `NominalCode`, but `build()` happily returns a `SearchParams` with `nominal_code = None` whenever the caller forgets to set it. That only fails later when QuickFile responds with a validation error, and the library cannot point the user to the missing field. Consider returning a `Result<SearchParams>` and validating required fields (at minimum `nominal_code`, optionally a positive `return_count`) so problems are caught before the request leaves the process.

3. **`quickfile-cli export` ignores hidden accounts even when the user targets them explicitly** (`src/cli.rs:470-479`, `src/requests/bank.rs:24-44`). The export flow always seeds `accounts_to_export` from `client.get_accounts(Default::default())`, whose default search parameters set `show_hidden = false`. If a hidden bank account is specified via `--nominal-code`, it never appears in `accounts_to_export`, so the command silently skips it and the user cannot export that account’s transactions. Either honour a `--show-hidden` flag for export/balance commands or force the metadata fetch to call `.show_hidden(true)` when the user passes explicit nominal codes.

4. **`--limit 0` on `quickfile-cli transactions` yields an invalid API call** (`src/cli.rs:368-405`). The page size is derived with `.page_size(limit.min(200))`, so `limit = 0` sends `ReturnCount = 0`. The backend rejects that request, but the error is opaque to the user. Clamp the limit to at least 1 (and document the acceptable range) before building the search parameters.

## Testing
- `cargo check`
