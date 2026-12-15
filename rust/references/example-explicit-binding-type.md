# Make a parsed value's type visible

A parser reads a JSON configuration supplied by the caller. Give the result binding its concrete type and return an error that describes the expected input. This excerpt assumes the package already depends on Serde with derive support and on `serde_json`.

```rust
#[derive(serde::Deserialize)]
pub struct Request {
    pub limit: usize,
}

pub fn parse_request(input: &str) -> Result<Request, String> {
    let request: Request = serde_json::from_str(input)
        .map_err(|error| format!("Expected a JSON request with a nonnegative limit: {error}"))?;
    Ok(request)
}
```

Run formatting and Clippy. Check that a numeric limit returns the parsed request and a missing limit produces the descriptive error.
