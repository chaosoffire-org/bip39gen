use super::encoding::base58check;
use super::secp256k1;
use crate::model::{Chain, Seed};
use crate::ports::AddressScheme;
use anyhow::Result;
use k256::elliptic_curve::sec1::ToEncodedPoint;
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

pub struct Bitcoin;

impl AddressScheme for Bitcoin {
    fn chain(&self) -> Chain {
        Chain::Bitcoin
    }

    fn derive(&self, seed: &Seed) -> Result<String> {
        const PATH: &str = "m/44'/0'/0'/0/0";
        let secret = secp256k1::derive_secret(seed, PATH)?;
        let public = secret.public_key();
        let compressed = public.to_encoded_point(true);
        let sha = Sha256::digest(compressed.as_bytes());
        let hash = Ripemd160::digest(sha);
        Ok(base58check(0x00, &hash))
    }
}
