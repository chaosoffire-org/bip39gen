use std::fmt;

/// A 64-byte BIP39 seed.
#[derive(Clone, PartialEq, Eq)]
pub struct Seed([u8; 64]);

impl Seed {
    pub const LEN: usize = 64;

    /// Build a seed from exactly 64 bytes.
    pub fn new(bytes: [u8; Self::LEN]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; Self::LEN] {
        &self.0
    }
}

impl AsRef<[u8]> for Seed {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl fmt::Debug for Seed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Seed")
            .field("len", &Self::LEN)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_exactly_64_bytes() {
        let seed = Seed::new([7; 64]);
        assert_eq!(seed.as_bytes().len(), Seed::LEN);
        assert_eq!(seed.as_bytes()[0], 7);
    }

    #[test]
    fn debug_does_not_expose_bytes() {
        let rendered = format!("{:?}", Seed::new([0xab; 64]));
        assert!(rendered.contains("len: 64"));
        assert!(!rendered.contains("ab"));
    }
}
