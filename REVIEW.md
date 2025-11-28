# Code Review

## Findings

3. **Medium – HTTP error statuses are swallowed before callers see them**  
   In `src/client.rs:115-160` the client sends the request and immediately calls `response.text().await?` without first checking `response.status()`. When QuickFile (or an upstream proxy) returns a 4xx/5xx, `reqwest` still yields `Ok(Response)` and the code then tries to deserialize the HTML/JSON error page into a `MethodResponse`, ultimately bubbling up as `Error::Json("expected value …")`. The original HTTP status and body are lost, making operational debugging very hard. Call `.error_for_status()?` (or at least inspect `status.is_success()` and map failures to `Error::Http` with the status code/body) before attempting to parse the payload.

## Testing

- Not run (static review only)
