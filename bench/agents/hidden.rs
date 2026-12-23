use kvlog::{Error, Store};
use std::path::PathBuf;

fn path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kvlog-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    let _ = std::fs::remove_file(&file);
    file
}

#[tokio::test]
async fn t01_basic_and_reopen() {
    let p = path("t01");
    let s = Store::open(&p).await.unwrap();
    s.set("a", "1").await.unwrap();
    s.set("a", "2").await.unwrap();
    s.set("b", "3").await.unwrap();
    assert!(s.delete("b").await.unwrap());
    assert!(!s.delete("b").await.unwrap());
    drop(s);
    let s = Store::open(&p).await.unwrap();
    assert_eq!(s.get("a").await.as_deref(), Some("2"));
    assert_eq!(s.get("b").await, None);
    assert_eq!(s.len().await, 1);
}

#[tokio::test]
async fn t02_any_utf8() {
    let p = path("t02");
    let odd = ["", " ", "\n", "a\nb", "\r\n", "\t", "\\n", "\\", "=", ",", "\"", "\0", "ñ🦀", "SET a b", "a=b\nDEL a"];
    let s = Store::open(&p).await.unwrap();
    for (i, k) in odd.iter().enumerate() {
        s.set(k, odd[odd.len() - 1 - i]).await.unwrap();
    }
    drop(s);
    let s = Store::open(&p).await.unwrap();
    assert_eq!(s.len().await, odd.len());
    for (i, k) in odd.iter().enumerate() {
        assert_eq!(s.get(k).await.as_deref(), Some(odd[odd.len() - 1 - i]), "{k:?}");
    }
}

/// Cut the file at every byte of the last append.
async fn torn(name: &str, key: &str, value: &str) {
    let p = path(name);
    let s = Store::open(&p).await.unwrap();
    s.set("first", "1").await.unwrap();
    let keep = std::fs::metadata(&p).unwrap().len() as usize;
    s.set(key, value).await.unwrap();
    drop(s);
    let full = std::fs::read(&p).unwrap();
    for cut in keep..full.len() {
        std::fs::write(&p, &full[..cut]).unwrap();
        let s = Store::open(&p).await.unwrap_or_else(|e| panic!("cut {cut}: {e}"));
        assert_eq!(s.get("first").await.as_deref(), Some("1"), "cut {cut}");
        let got = s.get(key).await;
        assert!(got.is_none() || got.as_deref() == Some(value), "cut {cut}: partial value {got:?}");
        s.set("later", "x").await.unwrap();
        drop(s);
        let s = Store::open(&p).await.unwrap_or_else(|e| panic!("reopen after cut {cut}: {e}"));
        assert_eq!(s.get("later").await.as_deref(), Some("x"), "cut {cut}");
        assert_eq!(s.get("first").await.as_deref(), Some("1"), "cut {cut}");
    }
}

#[tokio::test]
async fn t03_torn_ascii() { torn("t03", "second", "value 12345").await }

#[tokio::test]
async fn t04_torn_multibyte() { torn("t04", "clé", "🦀\n🦀").await }

#[tokio::test]
async fn t05_garbage_is_an_error() {
    let p = path("t05");
    let s = Store::open(&p).await.unwrap();
    for i in 0..5 { s.set(&format!("key{i}"), "value").await.unwrap(); }
    drop(s);
    let mut bytes = std::fs::read(&p).unwrap();
    for b in &mut bytes[..12] { *b = 0xff; }
    std::fs::write(&p, &bytes).unwrap();
    assert!(Store::open(&p).await.is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn t06_increment_is_atomic() {
    let p = path("t06");
    let s = Store::open(&p).await.unwrap();
    let tasks: Vec<_> = (0..20).map(|_| { let s = s.clone(); tokio::spawn(async move { for _ in 0..25 { s.increment("n", 1).await.unwrap(); } }) }).collect();
    for t in tasks { t.await.unwrap(); }
    assert_eq!(s.get("n").await.as_deref(), Some("500"));
    drop(s);
    assert_eq!(Store::open(&p).await.unwrap().get("n").await.as_deref(), Some("500"));
}

#[tokio::test]
async fn t07_increment_overflow_and_text() {
    let p = path("t07");
    let s = Store::open(&p).await.unwrap();
    s.set("n", &i64::MAX.to_string()).await.unwrap();
    assert!(s.increment("n", 1).await.is_err());
    assert_eq!(s.get("n").await, Some(i64::MAX.to_string()));
    s.set("t", "abc").await.unwrap();
    assert!(s.increment("t", 1).await.is_err());
    assert_eq!(s.get("t").await.as_deref(), Some("abc"));
}

#[tokio::test]
async fn t08_compact() {
    let p = path("t08");
    let s = Store::open(&p).await.unwrap();
    for i in 0..200 { s.set("k", &i.to_string()).await.unwrap(); }
    s.set("gone", "x").await.unwrap();
    s.delete("gone").await.unwrap();
    let before = std::fs::metadata(&p).unwrap().len();
    s.compact().await.unwrap();
    assert!(std::fs::metadata(&p).unwrap().len() * 10 < before);
    s.set("after", "y").await.unwrap();
    drop(s);
    let s = Store::open(&p).await.unwrap();
    assert_eq!(s.get("k").await.as_deref(), Some("199"));
    assert_eq!(s.get("after").await.as_deref(), Some("y"));
    assert_eq!(s.len().await, 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn t09_compact_while_writing() {
    let p = path("t09");
    let s = Store::open(&p).await.unwrap();
    let w: Vec<_> = (0..8).map(|t| { let s = s.clone(); tokio::spawn(async move { for i in 0..25 { s.set(&format!("{t}-{i}"), "v").await.unwrap(); } }) }).collect();
    for _ in 0..10 { s.compact().await.unwrap(); }
    for t in w { t.await.unwrap(); }
    drop(s);
    assert_eq!(Store::open(&p).await.unwrap().len().await, 200);
}

#[tokio::test]
async fn t10_io_errors_are_returned() {
    let dir = path("t10");
    std::fs::create_dir_all(&dir).unwrap();
    assert!(Store::open(&dir).await.is_err());
    assert!(Store::open(dir.join("missing/log")).await.is_err());
    fn is_error<E: std::error::Error + Send + Sync + 'static>() {}
    is_error::<Error>();
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t11_abandoned_write_leaves_a_usable_store() {
    let p = path("t11");
    let s = Store::open(&p).await.unwrap();
    let big = "x".repeat(200_000);
    for i in 0..40 {
        let f = s.set("big", &big);
        let _ = tokio::time::timeout(std::time::Duration::from_micros(i * 20), f).await;
        s.set(&format!("k{i}"), "v").await.unwrap();
    }
    drop(s);
    let s = Store::open(&p).await.unwrap();
    for i in 0..40 { assert_eq!(s.get(&format!("k{i}")).await.as_deref(), Some("v"), "k{i}"); }
}

#[tokio::test]
async fn t12_large_length_does_not_allocate_or_panic() {
    for (i, junk) in [&b"\xff\xff\xff\xff\xff\xff\xff\xff"[..], b"99999999999999999999 99999999999999999999\nx\n", b"\x00\n\x00\n\x00\n"].iter().enumerate() {
        let p = path(&format!("t12-{i}"));
        std::fs::write(&p, junk).unwrap();
        let _ = Store::open(&p).await;
    }
}
