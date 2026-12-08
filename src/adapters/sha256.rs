use crate::ports::KeyDerivation;
use anyhow::{bail, Result};
use sha2::{Digest, Sha256};

/// A fast SHA-256 KDF for RNG paths that already have OS entropy.
///
/// This is not a password KDF and must not be used for passphrase-derived
/// entropy where a memory-hard function is required.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sha256Kdf;

impl KeyDerivation for Sha256Kdf {
    fn derive(&self, input: &[u8], output: &mut [u8]) -> Result<()> {
        if output.len() > 32 {
            bail!("SHA-256 KDF supports at most 32 bytes of output");
        }
        let digest = Sha256::digest(input);
        output.copy_from_slice(&digest[..output.len()]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_16_and_32_bytes() {
        let kdf = Sha256Kdf;
        let mut short = [0_u8; 16];
        let mut long = [0_u8; 32];
        kdf.derive(b"input", &mut short).unwrap();
        kdf.derive(b"input", &mut long).unwrap();
        assert_eq!(short, Sha256::digest(b"input")[..16]);
        assert_eq!(long, Sha256::digest(b"input")[..]);
    }

    #[test]
    fn rejects_output_larger_than_sha256() {
        let mut output = [0_u8; 33];
        assert!(Sha256Kdf.derive(b"input", &mut output).is_err());
    }
}
