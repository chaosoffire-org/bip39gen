use hmac::{Hmac, Mac};
use sha2::Sha512;

pub(crate) struct Slip10Node {
    key: [u8; 32],
    chain_code: [u8; 32],
}

impl Slip10Node {
    pub(crate) fn master(seed: &[u8]) -> Self {
        let mut mac = Hmac::<Sha512>::new_from_slice(b"ed25519 seed").expect("HMAC key");
        mac.update(seed);
        Self::from_output(mac.finalize().into_bytes().as_slice())
    }

    pub(crate) fn child(&self, index: u32) -> Self {
        let mut mac = Hmac::<Sha512>::new_from_slice(&self.chain_code).expect("HMAC key");
        mac.update(&[0_u8]);
        mac.update(&self.key);
        mac.update(&(index | 0x8000_0000).to_be_bytes());
        Self::from_output(mac.finalize().into_bytes().as_slice())
    }

    pub(crate) fn key(&self) -> &[u8; 32] {
        &self.key
    }

    fn from_output(output: &[u8]) -> Self {
        let mut node = Self {
            key: [0_u8; 32],
            chain_code: [0_u8; 32],
        };
        node.key.copy_from_slice(&output[..32]);
        node.chain_code.copy_from_slice(&output[32..]);
        node
    }
}
