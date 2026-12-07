use super::encoding::base58check;
use super::secp256k1;
use crate::model::{Chain, Seed};
use crate::ports::AddressScheme;
use anyhow::Result;

pub struct Tron;

impl AddressScheme for Tron {
    fn chain(&self) -> Chain {
        Chain::Tron
    }

    fn derive(&self, seed: &Seed) -> Result<String> {
        const PATH: &str = "m/44'/195'/0'/0/0";
        let secret = secp256k1::derive_secret(seed, PATH)?;
        Ok(base58check(0x41, &secp256k1::evm_address_bytes(&secret)))
    }
}
