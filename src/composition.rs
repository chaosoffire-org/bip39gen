//! Composition root for the standard production stack.

use crate::adapters::{all_schemes, Argon2idKdf, Bip39English, OsEntropy, Sha256Kdf};
use crate::kdf::KdfSet;
use crate::services::{AddressDeriver, MnemonicGenerator};

impl MnemonicGenerator<OsEntropy, KdfSet, Bip39English> {
    /// OS entropy, Argon2id for deterministic modes, SHA-256 for RNG, and BIP39 English.
    pub fn system() -> Self {
        Self::new(OsEntropy, KdfSet::new(Argon2idKdf, Sha256Kdf), Bip39English)
    }
}

impl Default for MnemonicGenerator<OsEntropy, KdfSet, Bip39English> {
    fn default() -> Self {
        Self::system()
    }
}

impl AddressDeriver<Bip39English> {
    /// BIP39 English with all built-in address schemes.
    pub fn all() -> Self {
        Self::from_boxed(Bip39English, all_schemes())
    }
}

impl Default for AddressDeriver<Bip39English> {
    fn default() -> Self {
        Self::all()
    }
}
