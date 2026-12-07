use crate::model::{Entropy, Seed};
use crate::ports::MnemonicCodec;
use anyhow::{anyhow, Result};
use bip39::{Language, Mnemonic};

/// BIP39 English codec.
///
/// When the `unicode-normalization` feature is disabled, [`MnemonicCodec::seed`]
/// expects an already NFKD-normalized passphrase. The WASM build opts out of
/// the normalization tables to keep the browser bundle small; the browser UI
/// only derives addresses with an empty passphrase.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bip39English;

impl MnemonicCodec for Bip39English {
    fn encode(&self, entropy: &Entropy) -> Result<String> {
        Mnemonic::from_entropy_in(Language::English, entropy.as_bytes())
            .map(|mnemonic| mnemonic.to_string())
            .map_err(|error| anyhow!("failed to build BIP39 mnemonic from entropy: {error}"))
    }

    fn seed(&self, phrase: &str, passphrase: &str) -> Result<Seed> {
        let mnemonic = Mnemonic::parse_in_normalized(Language::English, phrase)
            .map_err(|error| anyhow!("invalid BIP39 mnemonic: {error}"))?;

        #[cfg(feature = "unicode-normalization")]
        let seed = mnemonic.to_seed(passphrase);
        #[cfg(not(feature = "unicode-normalization"))]
        let seed = mnemonic.to_seed_normalized(passphrase);

        Ok(Seed::new(seed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZERO_12: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    const ZERO_24: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";

    #[test]
    fn encodes_zero_entropy_vectors() {
        let codec = Bip39English;
        assert_eq!(
            codec.encode(&Entropy::new(vec![0; 16]).unwrap()).unwrap(),
            ZERO_12
        );
        assert_eq!(
            codec.encode(&Entropy::new(vec![0; 32]).unwrap()).unwrap(),
            ZERO_24
        );
    }

    #[test]
    fn seed_is_deterministic_and_passphrase_sensitive() {
        let codec = Bip39English;
        let first = codec.seed(ZERO_12, "").unwrap();
        let second = codec.seed(ZERO_12, "").unwrap();
        let with_passphrase = codec.seed(ZERO_12, "TREZOR").unwrap();
        assert_eq!(first, second);
        assert_ne!(first, with_passphrase);
    }

    #[test]
    fn rejects_invalid_phrase() {
        assert!(Bip39English.seed("not a mnemonic", "").is_err());
    }
}
