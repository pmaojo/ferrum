use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
#[derive(Debug)]
pub enum Error { Io(io::Error), Corrupt, NotANumber, Overflow, Stopped }
impl std::fmt::Display for Error { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") } }
impl std::error::Error for Error {}
impl From<io::Error> for Error { fn from(e: io::Error) -> Self { Error::Io(e) } }
struct Inner { path: PathBuf, file: File, map: HashMap<String, String> }
#[derive(Clone)]
pub struct Store(Arc<Mutex<Inner>>);
// One line per entry: escaped key, tab, escaped value; or "-" + escaped key.
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t") }
fn unesc(s: &str) -> Result<String, Error> {
    let mut o = String::new(); let mut c = s.chars();
    while let Some(x) = c.next() { o.push(if x == '\\' { match c.next() { Some('\\') => '\\', Some('n') => '\n', Some('t') => '\t', _ => return Err(Error::Corrupt) } } else { x }) }
    Ok(o)
}
fn put(k: &str, v: &str) -> String { format!("+{}\t{}\n", esc(k), esc(v)) }
fn lock(m: &Mutex<Inner>) -> MutexGuard<'_, Inner> { m.lock().unwrap_or_else(|e| e.into_inner()) }
impl Inner {
    fn append(&mut self, line: &str) -> Result<(), Error> {
        let len = self.file.metadata()?.len();
        if let Err(e) = self.file.write_all(line.as_bytes()).and_then(|()| self.file.sync_data()) { let _ = self.file.set_len(len); return Err(e.into()); }
        Ok(())
    }
}
impl Store {
    async fn run<T: Send + 'static>(&self, f: impl FnOnce(&mut Inner) -> Result<T, Error> + Send + 'static) -> Result<T, Error> {
        let s = self.0.clone();
        tokio::task::spawn_blocking(move || f(&mut lock(&s))).await.map_err(|_| Error::Stopped)?
    }
    pub async fn open(path: impl AsRef<Path>) -> Result<Store, Error> {
        let path = path.as_ref().to_owned();
        tokio::task::spawn_blocking(move || {
            let mut file = OpenOptions::new().read(true).append(true).create(true).open(&path)?;
            let mut b = Vec::new(); file.read_to_end(&mut b)?;
            let end = b.iter().rposition(|x| *x == b'\n').map_or(0, |i| i + 1);
            let mut map = HashMap::new();
            for l in std::str::from_utf8(&b[..end]).map_err(|_| Error::Corrupt)?.split_terminator('\n') {
                if let Some(r) = l.strip_prefix('+') { let (k, v) = r.split_once('\t').ok_or(Error::Corrupt)?; map.insert(unesc(k)?, unesc(v)?); }
                else if let Some(k) = l.strip_prefix('-') { map.remove(&unesc(k)?); } else { return Err(Error::Corrupt) }
            }
            if end < b.len() { file.set_len(end as u64)?; }
            Ok(Store(Arc::new(Mutex::new(Inner { path, file, map }))))
        }).await.map_err(|_| Error::Stopped)?
    }
    pub async fn get(&self, key: &str) -> Option<String> { let k = key.to_owned(); self.run(move |i| Ok(i.map.get(&k).cloned())).await.ok().flatten() }
    pub async fn set(&self, key: &str, value: &str) -> Result<(), Error> { let (k, v) = (key.to_owned(), value.to_owned()); self.run(move |i| { i.append(&put(&k, &v))?; i.map.insert(k, v); Ok(()) }).await }
    pub async fn delete(&self, key: &str) -> Result<bool, Error> { let k = key.to_owned(); self.run(move |i| { if !i.map.contains_key(&k) { return Ok(false) } i.append(&format!("-{}\n", esc(&k)))?; i.map.remove(&k); Ok(true) }).await }
    pub async fn increment(&self, key: &str, delta: i64) -> Result<i64, Error> { let k = key.to_owned(); self.run(move |i| { let old = match i.map.get(&k) { Some(v) => v.parse().map_err(|_| Error::NotANumber)?, None => 0i64 }; let n = old.checked_add(delta).ok_or(Error::Overflow)?; i.append(&put(&k, &n.to_string()))?; i.map.insert(k, n.to_string()); Ok(n) }).await }
    pub async fn compact(&self) -> Result<(), Error> { self.run(|i| { let mut tmp = i.path.clone().into_os_string(); tmp.push(".tmp"); let mut f = File::create(&tmp)?; for (k, v) in &i.map { f.write_all(put(k, v).as_bytes())?; } f.sync_all()?; std::fs::rename(&tmp, &i.path)?; i.file = OpenOptions::new().append(true).open(&i.path)?; Ok(()) }).await }
    pub async fn len(&self) -> usize { self.run(|i| Ok(i.map.len())).await.unwrap_or(0) }
    pub async fn is_empty(&self) -> bool { self.len().await == 0 }
}
