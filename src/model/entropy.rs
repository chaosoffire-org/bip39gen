use crate::model::WordCount;
use anyhow::Result;
use std::fmt;

/// Validated BIP39 entropy: exactly 16 bytes (12 words) or 32 bytes (24 words).
#[derive(Clone, PartialEq, Eq)]
pub struct Entropy(Vec<u8>);

impl Entropy {
    /// Validate and build BIP39 entropy.
    pub fn new(bytes: Vec<u8>) -> Result<Self> {
        WordCount::from_entropy_len(bytes.len())?;
        Ok(Self(bytes))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn word_count(&self) -> WordCount {
        WordCount::from_entropy_len(self.0.len()).expect("entropy length was validated")
    }

    pub fn to_hex(&self) -> String {
        hex::encode(&self.0)
    }
}

impl fmt::Debug for Entropy {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Entropy")
            .field("len", &self.0.len())
            .finish_non_exhaustive()
    }
}

impl AsRef<[u8]> for Entropy {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl TryFrom<Vec<u8>> for Entropy {
    type Error = anyhow::Error;

    fn try_from(bytes: Vec<u8>) -> Result<Self> {
        Self::new(bytes)
    }
}

impl TryFrom<&[u8]> for Entropy {
    type Error = anyhow::Error;

    fn try_from(bytes: &[u8]) -> Result<Self> {
        Self::new(bytes.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_bip39_lengths() {
        assert_eq!(
            Entropy::new(vec![0; 16]).unwrap().word_count(),
            WordCount::Twelve
        );
        assert_eq!(
            Entropy::new(vec![0; 32]).unwrap().word_count(),
            WordCount::TwentyFour
        );
        for len in [0, 1, 15, 17, 20, 31, 33] {
            assert!(
                Entropy::new(vec![0; len]).is_err(),
                "length {len} should fail"
            );
        }
    }

    #[test]
    fn debug_does_not_expose_bytes() {
        let rendered = format!("{:?}", Entropy::new(vec![0xab; 16]).unwrap());
        assert!(rendered.contains("len: 16"));
        assert!(!rendered.contains("ab"));
    }
}
