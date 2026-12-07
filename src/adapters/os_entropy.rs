use crate::ports::EntropySource;
use anyhow::{Context, Result};
use rand::rngs::OsRng;
use rand::RngCore;

/// Operating-system entropy.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsEntropy;

impl EntropySource for OsEntropy {
    fn fill(&self, output: &mut [u8]) -> Result<()> {
        let mut rng = OsRng;
        rng.try_fill_bytes(output)
            .context("failed to read entropy from the OS RNG")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_requested_length() {
        let entropy = OsEntropy;
        let mut bytes = [0_u8; 32];
        entropy.fill(&mut bytes).unwrap();
        assert_eq!(bytes.len(), 32);
    }
}
