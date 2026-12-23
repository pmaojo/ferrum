use std::io;
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

#[derive(Debug, PartialEq)]
pub struct Line {
    pub account: u64,
    pub cents: i64,
}

/// Parse an uploaded statement: one `account,cents` pair per line.
pub fn parse(text: &str) -> Vec<Line> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (account, cents) = l.split_once(',').unwrap();
            Line { account: account.trim().parse().unwrap(), cents: cents.trim().parse().unwrap() }
        })
        .collect()
}

/// Read a statement from the upload directory. `name` comes from the client.
pub async fn load(uploads: &Path, name: &str) -> io::Result<Vec<Line>> {
    let path: PathBuf = uploads.join(name);
    let text = std::fs::read_to_string(path)?;
    Ok(parse(&text))
}

/// Append to the audit trail, which must record every import.
pub async fn record(trail: &Path, entry: &str) -> io::Result<()> {
    let mut file = tokio::fs::OpenOptions::new().create(true).append(true).open(trail).await?;
    let _ = file.write_all(entry.as_bytes()).await;
    let _ = file.write_all(b"\n").await;
    file.flush().await
}
