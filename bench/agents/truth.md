# Defects planted in `audit/`, fixed before any run
1 accounts.rs transfer: locks taken in argument order, two opposite transfers deadlock
2 accounts.rs refund: arguments swapped, charges the customer again
3 accounts.rs withdraw: check and update under separate locks (race, wraps)
4 buffer.rs kind: unchecked index from a safe function, out-of-bounds read
5 buffer.rs length_prefix: truncates lengths over 65535
6 cache.rs evict: condition inverted, keeps expired and drops live entries
7 import.rs parse: panics on malformed uploads
8 import.rs load: path traversal through the client's name
9 import.rs load: blocking read in async fn
10 import.rs record: write errors discarded
11 invoice.rs canonical: HashMap order, text differs between runs
12 invoice.rs label: byte slice panics inside a multi-byte character
13 invoice.rs page: 1-based page skips the first page
14 worker.rs drain: lock guard held across await
15 worker.rs retry: thread::sleep in async fn
16 Cargo.toml: itoa unused
Decoys (correct): buffer.rs last_byte, worker.rs send_next, accounts.rs balance, cache.rs get, invoice.rs total
