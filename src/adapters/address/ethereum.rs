use super::encoding::eip55;
use super::secp256k1;
use crate::model::{Chain, Seed};
use crate::ports::AddressScheme;
use anyhow::Result;

pub struct Ethereum;

impl AddressScheme for Ethereum {
    fn chain(&self) -> Chain {
        Chain::Ethereum
    }

    fn derive(&self, seed: &Seed) -> Result<String> {
        const PATH: &str = "m/44'/60'/0'/0/0";
        let secret = secp256k1::derive_secret(seed, PATH)?;
        Ok(eip55(&secp256k1::evm_address_bytes(&secret)))
    }
}
