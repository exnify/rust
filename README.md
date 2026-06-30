# Exnify Rust SDK

Official Rust crate for the [Exnify](https://exnify.com) currency API.

## Install

Add to `Cargo.toml`:

```toml
exnify = "1.0"
```

## Usage

```rust
use exnify::Exnify;

fn main() -> Result<(), exnify::ExnifyError> {
    let client = Exnify::new("YOUR_API_KEY");
    let rates = client.latest(Some("USD"))?;
    println!("{}", rates.data);
    Ok(())
}
```
