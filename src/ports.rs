use crate::model::{Chain, Entropy, Seed};
use anyhow::Result;

/// A source of raw entropy bytes.
pub trait EntropySource {
    fn fill(&self, output: &mut [u8]) -> Result<()>;
}

/// A deterministic key-derivation function.
pub trait KeyDerivation {
    fn derive(&self, input: &[u8], output: &mut [u8]) -> Result<()>;

    /// Optional salt bytes for derivation traces.
    fn salt(&self, _input: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

/// The KDF roles required by the mnemonic generator.
///
/// The set is assembled by the composition root and injected into the service.
pub trait KdfService {
    /// Passphrase and hybrid derivation (slow, salted).
    fn password(&self) -> &dyn KeyDerivation;

    /// RNG entropy mixing (fast, no salt).
    fn rng(&self) -> &dyn KeyDerivation;
}

/// The BIP39 side of the domain: entropy-to-phrase and phrase-to-seed.
pub trait MnemonicCodec {
    fn encode(&self, entropy: &Entropy) -> Result<String>;
    fn seed(&self, phrase: &str, passphrase: &str) -> Result<Seed>;
}

/// A chain-specific address derivation strategy.
pub trait AddressScheme {
    fn chain(&self) -> Chain;
    fn derive(&self, seed: &Seed) -> Result<String>;
}
