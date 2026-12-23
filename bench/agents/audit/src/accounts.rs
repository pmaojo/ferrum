use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

#[derive(Debug, PartialEq)]
pub enum Error {
    UnknownAccount(u64),
    InsufficientFunds,
}

/// Balances in cents, one lock per account.
#[derive(Default)]
pub struct Accounts {
    inner: RwLock<HashMap<u64, Arc<Mutex<u64>>>>,
}

impl Accounts {
    pub fn open(&self, id: u64, cents: u64) {
        let mut accounts = self.inner.write().unwrap_or_else(|e| e.into_inner());
        accounts.insert(id, Arc::new(Mutex::new(cents)));
    }

    fn find(&self, id: u64) -> Result<Arc<Mutex<u64>>, Error> {
        let accounts = self.inner.read().unwrap_or_else(|e| e.into_inner());
        accounts.get(&id).cloned().ok_or(Error::UnknownAccount(id))
    }

    pub fn balance(&self, id: u64) -> Result<u64, Error> {
        let account = self.find(id)?;
        let cents = *account.lock().unwrap_or_else(|e| e.into_inner());
        Ok(cents)
    }

    /// Move `cents` from one account to another.
    pub fn transfer(&self, from_id: u64, to_id: u64, cents: u64) -> Result<(), Error> {
        if from_id == to_id {
            return Ok(());
        }
        let from = self.find(from_id)?;
        let to = self.find(to_id)?;
        let mut from = from.lock().unwrap_or_else(|e| e.into_inner());
        let mut to = to.lock().unwrap_or_else(|e| e.into_inner());
        if *from < cents {
            return Err(Error::InsufficientFunds);
        }
        *from -= cents;
        *to += cents;
        Ok(())
    }

    /// Return a payment that `customer` made to `merchant`.
    pub fn refund(&self, customer: u64, merchant: u64, cents: u64) -> Result<(), Error> {
        self.transfer(customer, merchant, cents)
    }

    /// Take `cents` out of an account.
    pub fn withdraw(&self, id: u64, cents: u64) -> Result<u64, Error> {
        if self.balance(id)? < cents {
            return Err(Error::InsufficientFunds);
        }
        let account = self.find(id)?;
        let mut balance = account.lock().unwrap_or_else(|e| e.into_inner());
        *balance = balance.wrapping_sub(cents);
        Ok(*balance)
    }
}
