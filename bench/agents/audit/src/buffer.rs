/// Fixed-size record buffer read from the wire.
pub struct Records {
    bytes: Vec<u8>,
    width: usize,
}

impl Records {
    /// Returns `None` when `width` is zero.
    pub fn new(bytes: Vec<u8>, width: usize) -> Option<Self> {
        (width > 0).then_some(Self { bytes, width })
    }

    pub fn len(&self) -> usize {
        self.bytes.len() / self.width
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// First byte of record `index`, which is its kind.
    pub fn kind(&self, index: usize) -> u8 {
        unsafe { *self.bytes.get_unchecked(index * self.width) }
    }

    pub fn last_byte(&self) -> Option<u8> {
        if self.bytes.is_empty() {
            return None;
        }
        // SAFETY: the vector is not empty, so `len - 1` is in bounds.
        Some(unsafe { *self.bytes.get_unchecked(self.bytes.len() - 1) })
    }

    /// Length prefix for the wire format, which has a 16-bit field.
    pub fn length_prefix(&self) -> [u8; 2] {
        (self.bytes.len() as u16).to_be_bytes()
    }
}
