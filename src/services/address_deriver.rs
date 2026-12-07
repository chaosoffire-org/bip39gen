use crate::model::AddressSet;
use crate::ports::{AddressScheme, MnemonicCodec};
use anyhow::Result;

/// Derives addresses from a mnemonic using an injected codec and scheme catalog.
pub struct AddressDeriver<C> {
    codec: C,
    schemes: Vec<Box<dyn AddressScheme>>,
}

impl<C: MnemonicCodec> AddressDeriver<C> {
    /// Inject the mnemonic codec and address scheme catalog.
    pub fn new<S>(codec: C, schemes: impl IntoIterator<Item = S>) -> Self
    where
        S: AddressScheme + 'static,
    {
        Self::from_boxed(
            codec,
            schemes
                .into_iter()
                .map(|scheme| Box::new(scheme) as Box<dyn AddressScheme>)
                .collect(),
        )
    }

    pub(crate) fn from_boxed(codec: C, schemes: Vec<Box<dyn AddressScheme>>) -> Self {
        Self { codec, schemes }
    }

    /// Derive the first address for every injected scheme.
    pub fn derive(&self, phrase: &str) -> Result<AddressSet> {
        self.derive_with_passphrase(phrase, "")
    }

    /// Derive with a BIP39 passphrase.
    pub fn derive_with_passphrase(&self, phrase: &str, passphrase: &str) -> Result<AddressSet> {
        let seed = self.codec.seed(phrase, passphrase)?;
        let mut addresses = Vec::with_capacity(self.schemes.len());
        for scheme in &self.schemes {
            addresses.push((scheme.chain(), scheme.derive(&seed)?));
        }
        Ok(AddressSet::new(addresses))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Chain, Entropy, Seed};
    use anyhow::Result;

    const ZERO_12: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

    struct FixedCodec;

    impl MnemonicCodec for FixedCodec {
        fn encode(&self, _entropy: &Entropy) -> Result<String> {
            Ok(String::new())
        }

        fn seed(&self, _phrase: &str, _passphrase: &str) -> Result<Seed> {
            Ok(Seed::new([0; Seed::LEN]))
        }
    }

    struct FixedScheme;

    impl AddressScheme for FixedScheme {
        fn chain(&self) -> Chain {
            Chain::Bitcoin
        }

        fn derive(&self, _seed: &Seed) -> Result<String> {
            Ok("injected".to_string())
        }
    }

    #[test]
    fn first_addresses_match_known_vectors() {
        let addresses = AddressDeriver::all().derive(ZERO_12).unwrap();
        assert_eq!(
            addresses.get(Chain::Bitcoin),
            Some("1LqBGSKuX5yYUonjxT5qGfpUsXKYYWeabA")
        );
        assert_eq!(
            addresses.get(Chain::Ethereum),
            Some("0x9858EfFD232B4033E47d90003D41EC34EcaEda94")
        );
        assert_eq!(
            addresses.get(Chain::Solana),
            Some("HAgk14JpMQLgt6rVgv7cBQFJWFto5Dqxi472uT3DKpqk")
        );
        assert_eq!(
            addresses.get(Chain::Tron),
            Some("TUEZSdKsoDHQMeZwihtdoBiN46zxhGWYdH")
        );
    }

    #[test]
    fn passphrase_changes_addresses() {
        let deriver = AddressDeriver::all();
        let plain = deriver.derive(ZERO_12).unwrap();
        let passphrased = deriver.derive_with_passphrase(ZERO_12, "TREZOR").unwrap();
        assert_ne!(plain.get(Chain::Bitcoin), passphrased.get(Chain::Bitcoin));
    }

    #[test]
    fn rejects_invalid_mnemonic() {
        assert!(AddressDeriver::all().derive("not a mnemonic").is_err());
    }

    #[test]
    fn injected_codec_and_scheme_are_used() {
        let deriver = AddressDeriver::new(FixedCodec, [FixedScheme]);
        let addresses = deriver.derive("ignored").unwrap();
        assert_eq!(addresses.get(Chain::Bitcoin), Some("injected"));
        assert_eq!(addresses.len(), 1);
    }
}
