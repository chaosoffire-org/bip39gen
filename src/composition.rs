//! Composition root for the standard production stack.

use crate::adapters::{all_schemes, Argon2idKdf, Bip39English, OsEntropy};
use crate::services::{AddressDeriver, MnemonicGenerator};

impl MnemonicGenerator<OsEntropy, Argon2idKdf, Bip39English> {
    /// OS entropy, Argon2id, and BIP39 English.
    pub fn system() -> Self {
        Self::new(OsEntropy, Argon2idKdf, Bip39English)
    }
}

impl Default for MnemonicGenerator<OsEntropy, Argon2idKdf, Bip39English> {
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
