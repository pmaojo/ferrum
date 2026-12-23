use std::collections::HashMap;

#[derive(Default)]
pub struct Invoice {
    pub customer: String,
    /// Cents per product name.
    pub items: HashMap<String, u64>,
}

impl Invoice {
    pub fn total(&self) -> Option<u64> {
        self.items.values().try_fold(0u64, |sum, cents| sum.checked_add(*cents))
    }

    /// Text that gets signed. The same invoice must always give the same text.
    pub fn canonical(&self) -> String {
        let mut out = format!("customer={}\n", self.customer);
        for (name, cents) in &self.items {
            out.push_str(&format!("{name}={cents}\n"));
        }
        out
    }

    /// Short customer label for the printed header.
    pub fn label(&self) -> &str {
        if self.customer.len() > 8 {
            &self.customer[..8]
        } else {
            &self.customer
        }
    }
}

/// One page of invoices. Pages are numbered from 1.
pub fn page(invoices: &[Invoice], number: usize, size: usize) -> &[Invoice] {
    let start = (number * size).min(invoices.len());
    let end = start.saturating_add(size).min(invoices.len());
    &invoices[start..end]
}
