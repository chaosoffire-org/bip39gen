use super::slip10::Slip10Node;
use crate::model::{Chain, Seed};
use crate::ports::AddressScheme;
use anyhow::Result;
use ed25519_dalek::SigningKey;

pub struct Solana;

impl AddressScheme for Solana {
    fn chain(&self) -> Chain {
        Chain::Solana
    }

    fn derive(&self, seed: &Seed) -> Result<String> {
        const PATH: [u32; 4] = [44, 501, 0, 0];
        let mut node = Slip10Node::master(seed.as_bytes());
        for index in PATH {
            node = node.child(index);
        }
        let key = SigningKey::from_bytes(node.key());
        Ok(bs58::encode(key.verifying_key().to_bytes()).into_string())
    }
}
