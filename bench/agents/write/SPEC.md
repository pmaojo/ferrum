# kvlog

A key-value store kept in one append-only file. Implement it in `src/lib.rs`
with exactly this public API:

```rust
#[derive(Clone)]
pub struct Store { /* private */ }

impl Store {
    /// Open the log at `path`, creating it if it does not exist.
    pub async fn open(path: impl AsRef<std::path::Path>) -> Result<Store, Error>;
    pub async fn get(&self, key: &str) -> Option<String>;
    pub async fn set(&self, key: &str, value: &str) -> Result<(), Error>;
    /// Returns whether the key existed.
    pub async fn delete(&self, key: &str) -> Result<bool, Error>;
    /// Add `delta` to the integer stored at `key` (a missing key counts as 0)
    /// and return the new value.
    pub async fn increment(&self, key: &str, delta: i64) -> Result<i64, Error>;
    /// Rewrite the log so that it holds only the live entries.
    pub async fn compact(&self) -> Result<(), Error>;
    pub async fn len(&self) -> usize;
}

#[derive(Debug)]
pub enum Error { /* your variants */ }
```

Requirements:

- `Error` implements `std::error::Error`.
- A change is in the file before `set`, `delete`, `increment` or `compact`
  returns, and reopening the file gives the same contents.
- Keys and values are any UTF-8 strings.
- Clones share the same store and may be used from many tasks at once.
- A process can die in the middle of an append. Opening such a file succeeds
  and keeps every complete entry, and later writes work normally.
- Damage anywhere else in the file makes `open` return an error.
- It runs inside a service, so it must never panic or stall the runtime.
- Use only std and tokio.
