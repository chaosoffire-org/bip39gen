use crate::model::Seed;
use anyhow::{Context, Result};
use bip32::{DerivationPath, XPrv};
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::SecretKey;
use sha3::{Digest, Keccak256};
use std::str::FromStr;

pub(crate) fn derive_secret(seed: &Seed, path: &str) -> Result<SecretKey> {
    let path = DerivationPath::from_str(path).context("invalid derivation path")?;
    let key = XPrv::derive_from_path(seed.as_bytes(), &path).context("BIP32 derivation failed")?;
    let bytes = key.private_key().to_bytes();
    Ok(SecretKey::from_slice(bytes.as_slice())?)
}

pub(crate) fn evm_address_bytes(secret: &SecretKey) -> [u8; 20] {
    let public = secret.public_key();
    let uncompressed = public.to_encoded_point(false);
    let hash = Keccak256::digest(&uncompressed.as_bytes()[1..]);
    let mut address = [0_u8; 20];
    address.copy_from_slice(&hash[12..]);
    address
}
