use crate::ports::KeyDerivation;
use anyhow::{anyhow, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use sha2::{Digest, Sha256};

pub const ARGON2_MEMORY_KIB: u32 = 64 * 1024;
pub const ARGON2_PASSES: u32 = 3;
pub const ARGON2_LANES: u32 = 1;

/// Argon2id with fixed parameters, salt = SHA-256(input).
#[derive(Clone, Copy, Debug, Default)]
pub struct Argon2idKdf;

impl KeyDerivation for Argon2idKdf {
    fn derive(&self, input: &[u8], output: &mut [u8]) -> Result<()> {
        let salt = Sha256::digest(input);
        let params = Params::new(
            ARGON2_MEMORY_KIB,
            ARGON2_PASSES,
            ARGON2_LANES,
            Some(output.len()),
        )
        .map_err(|error| anyhow!("invalid Argon2id parameters: {error}"))?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        argon2
            .hash_password_into(input, salt.as_slice(), output)
            .map_err(|error| anyhow!("Argon2id derivation failed: {error}"))
    }

    fn salt(&self, input: &[u8]) -> Option<Vec<u8>> {
        Some(Sha256::digest(input).to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_requested_lengths_deterministically() {
        let kdf = Argon2idKdf;
        let mut first = [0_u8; 16];
        let mut second = [0_u8; 16];
        kdf.derive(b"hello", &mut first).unwrap();
        kdf.derive(b"hello", &mut second).unwrap();
        assert_eq!(first, second);

        let mut long = [0_u8; 32];
        kdf.derive(b"hello", &mut long).unwrap();
        assert_eq!(long.len(), 32);

        let mut other = [0_u8; 16];
        kdf.derive(b"hello!", &mut other).unwrap();
        assert_ne!(first, other);
    }

    #[test]
    fn salt_is_sha256_bytes() {
        assert_eq!(
            hex::encode(Argon2idKdf.salt(b"test").unwrap()),
            "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
        );
    }
}
