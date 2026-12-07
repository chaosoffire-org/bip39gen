use sha3::{Digest, Keccak256};

pub(crate) fn base58check(version: u8, payload: &[u8]) -> String {
    let mut data = Vec::with_capacity(1 + payload.len());
    data.push(version);
    data.extend_from_slice(payload);
    bs58::encode(data).with_check().into_string()
}

pub(crate) fn eip55(address: &[u8]) -> String {
    debug_assert_eq!(address.len(), 20);
    let lower = hex::encode(address);
    let hash = Keccak256::digest(lower.as_bytes());
    let mut output = String::with_capacity(42);
    output.push_str("0x");
    for (index, byte) in lower.bytes().enumerate() {
        let nibble = (hash[index / 2] >> if index % 2 == 0 { 4 } else { 0 }) & 0x0f;
        if byte.is_ascii_alphabetic() && nibble >= 8 {
            output.push((byte as char).to_ascii_uppercase());
        } else {
            output.push(byte as char);
        }
    }
    output
}
