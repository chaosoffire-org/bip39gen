//! BIP39 generation.
//!
//! `random` uses OS entropy only. `rng_with_sources` adds optional mouse and
//! extra sources. `from_hex` / `from_base64` use raw 16/32-byte entropy.
//! `from_passphrase` and `hybrid` are deterministic Argon2id modes.

use anyhow::{bail, Context, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine;
use bip32::{DerivationPath, XPrv};
use bip39::{Language, Mnemonic};
use hmac::{Hmac, Mac};
use k256::elliptic_curve::sec1::ToEncodedPoint;
use rand::rngs::OsRng;
use rand::RngCore;
use ripemd::Ripemd160;
use sha2::{Digest, Sha256, Sha512};
use sha3::Keccak256;
use std::str::FromStr;

// Argon2id: 64 MiB, 3 passes, 1 lane. Fixed so outputs are reproducible.
const ARGON2_M_COST_KIB: u32 = 64 * 1024;
const ARGON2_T_COST: u32 = 3;
const ARGON2_P_COST: u32 = 1;

/// Result of a generation or derivation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    pub mnemonic: String,
    pub words: usize,
    /// The exact bytes used as Argon2 input, hex-encoded, when applicable.
    pub input_hex: Option<String>,
    /// SHA-256 of the Argon2 input, hex-encoded, when applicable.
    pub salt_hex: Option<String>,
}

/// Optional sources for [`hybrid`], concatenated in field order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HybridSources {
    pub random: bool,
    pub hex: Vec<String>,
    pub base64: Vec<String>,
    pub passphrase: Vec<String>,
}

/// First-address set for a mnemonic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Addresses {
    pub bitcoin: String,
    pub ethereum: String,
    pub solana: String,
    pub tron: String,
}

/// Derive the first address for Bitcoin, EVM, Solana, and TRON.
pub fn derive_addresses(mnemonic: &str) -> Result<Addresses> {
    let mnemonic = Mnemonic::parse_in_normalized(Language::English, mnemonic)
        .context("invalid BIP39 mnemonic")?;
    let seed = mnemonic.to_seed("");

    let bitcoin = bitcoin_address(&derive_secp(&seed, "m/44'/0'/0'/0/0")?);
    let ethereum = ethereum_address(&derive_secp(&seed, "m/44'/60'/0'/0/0")?);
    let tron = tron_address(&derive_secp(&seed, "m/44'/195'/0'/0/0")?);
    let solana = solana_address(&seed);

    Ok(Addresses {
        bitcoin,
        ethereum,
        solana,
        tron,
    })
}

/// Generate 12 or 24 words directly from OS entropy.
pub fn random(words: usize) -> Result<Generated> {
    let len = entropy_len(words)?;
    let entropy = random_entropy(len)?;
    let mnemonic = mnemonic_from_entropy(&entropy)?;
    Ok(generated(mnemonic, None, None))
}

/// OS entropy with optional mouse and extra sources.
///
/// No extra sources: OS + mouse are mixed with SHA-256. With extra sources:
/// the mixed seed and sources go through Argon2id. Order: hex, base64, passphrase.
pub fn rng_with_sources(
    words: usize,
    user_entropy: &[u8],
    hex_sources: &[String],
    base64_sources: &[String],
    passphrases: &[String],
) -> Result<Generated> {
    let len = entropy_len(words)?;
    let os = random_entropy(32)?;

    let mut extra = Vec::new();
    for value in hex_sources {
        extra.extend_from_slice(
            &hex::decode(value.trim()).with_context(|| format!("invalid hex source {value:?}"))?,
        );
    }
    for value in base64_sources {
        extra.extend_from_slice(
            &decode_base64(value).with_context(|| format!("invalid base64 source {value:?}"))?,
        );
    }
    for value in passphrases {
        extra.extend_from_slice(value.as_bytes());
    }

    if extra.is_empty() {
        let mixed = mix_os_and_user(&os, user_entropy, len);
        let mnemonic = mnemonic_from_entropy(&mixed)?;
        return Ok(generated(mnemonic, None, None));
    }

    let mut input = mix_os_and_user(&os, user_entropy, 32);
    input.extend_from_slice(&extra);
    let entropy = argon2_entropy(&input, len)?;
    let mnemonic = mnemonic_from_entropy(&entropy)?;
    let salt = Sha256::digest(&input);
    Ok(generated(
        mnemonic,
        Some(hex::encode(&input)),
        Some(hex::encode(salt)),
    ))
}

/// Use exactly 16 bytes (12 words) or 32 bytes (24 words) of hex as entropy.
pub fn from_hex(hex: &str) -> Result<Generated> {
    let bytes = hex::decode(hex.trim()).context("invalid hex input")?;
    let mnemonic = mnemonic_from_entropy(&bytes)?;
    Ok(generated(mnemonic, Some(hex::encode(&bytes)), None))
}

/// Use exactly 16 bytes (12 words) or 32 bytes (24 words) of base64 as entropy.
pub fn from_base64(base64: &str) -> Result<Generated> {
    let bytes = decode_base64(base64)?;
    let mnemonic = mnemonic_from_entropy(&bytes)?;
    Ok(generated(mnemonic, Some(hex::encode(&bytes)), None))
}

/// Argon2id from a passphrase; salt = SHA-256(passphrase).
pub fn from_passphrase(passphrase: &str, words: usize) -> Result<Generated> {
    if passphrase.is_empty() {
        bail!("passphrase must not be empty");
    }
    let input = passphrase.as_bytes();
    let entropy = argon2_entropy(input, entropy_len(words)?)?;
    let mnemonic = mnemonic_from_entropy(&entropy)?;
    let salt = Sha256::digest(input);
    Ok(generated(
        mnemonic,
        Some(hex::encode(input)),
        Some(hex::encode(salt)),
    ))
}

/// Argon2id over a concatenation of optional sources; salt = SHA-256(input).
pub fn hybrid(sources: &HybridSources, words: usize) -> Result<Generated> {
    let input = hybrid_input(sources)?;
    let entropy = argon2_entropy(&input, entropy_len(words)?)?;
    let mnemonic = mnemonic_from_entropy(&entropy)?;
    let salt = Sha256::digest(&input);
    Ok(generated(
        mnemonic,
        Some(hex::encode(&input)),
        Some(hex::encode(salt)),
    ))
}

fn generated(mnemonic: Mnemonic, input_hex: Option<String>, salt_hex: Option<String>) -> Generated {
    Generated {
        words: mnemonic.word_count(),
        mnemonic: mnemonic.to_string(),
        input_hex,
        salt_hex,
    }
}

fn entropy_len(words: usize) -> Result<usize> {
    match words {
        12 => Ok(16),
        24 => Ok(32),
        _ => bail!("--words must be 12 or 24"),
    }
}

fn mnemonic_from_entropy(entropy: &[u8]) -> Result<Mnemonic> {
    match entropy.len() {
        16 | 32 => {}
        other => bail!(
            "deterministic input must be exactly 16 bytes (12 words) or 32 bytes (24 words); got {other} bytes"
        ),
    }
    Mnemonic::from_entropy_in(Language::English, entropy)
        .context("failed to build BIP39 mnemonic from entropy")
}

fn random_entropy(len: usize) -> Result<Vec<u8>> {
    let mut entropy = vec![0_u8; len];
    let mut rng = OsRng;
    rng.try_fill_bytes(&mut entropy)
        .context("failed to read entropy from the OS RNG")?;
    Ok(entropy)
}

fn decode_base64(input: &str) -> Result<Vec<u8>> {
    let compact: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    for engine in [
        &base64::engine::general_purpose::STANDARD,
        &base64::engine::general_purpose::STANDARD_NO_PAD,
        &base64::engine::general_purpose::URL_SAFE,
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
    ] {
        if let Ok(bytes) = engine.decode(&compact) {
            return Ok(bytes);
        }
    }
    bail!("invalid base64 input")
}

fn derive_secp(seed: &[u8], path: &str) -> Result<k256::SecretKey> {
    let path = DerivationPath::from_str(path).context("invalid derivation path")?;
    let key = XPrv::derive_from_path(seed, &path).context("BIP32 derivation failed")?;
    let bytes = key.private_key().to_bytes();
    Ok(k256::SecretKey::from_slice(bytes.as_slice())?)
}

fn bitcoin_address(secret: &k256::SecretKey) -> String {
    let public = secret.public_key();
    let compressed = public.to_encoded_point(true);
    let sha = Sha256::digest(compressed.as_bytes());
    let hash = Ripemd160::digest(sha);
    let mut payload = [0_u8; 21];
    payload[1..].copy_from_slice(&hash);
    bs58::encode(payload).with_check().into_string()
}

fn ethereum_address(secret: &k256::SecretKey) -> String {
    let public = secret.public_key();
    let uncompressed = public.to_encoded_point(false);
    let hash = Keccak256::digest(&uncompressed.as_bytes()[1..]);
    eip55(&hash[12..])
}

fn tron_address(secret: &k256::SecretKey) -> String {
    let public = secret.public_key();
    let uncompressed = public.to_encoded_point(false);
    let hash = Keccak256::digest(&uncompressed.as_bytes()[1..]);
    let mut payload = [0_u8; 21];
    payload[0] = 0x41;
    payload[1..].copy_from_slice(&hash[12..]);
    bs58::encode(payload).with_check().into_string()
}

fn eip55(address: &[u8]) -> String {
    let lower = hex::encode(address);
    let hash = Keccak256::digest(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");
    for (index, byte) in lower.bytes().enumerate() {
        let nibble = (hash[index / 2] >> if index % 2 == 0 { 4 } else { 0 }) & 0x0f;
        if byte.is_ascii_alphabetic() && nibble >= 8 {
            out.push((byte as char).to_ascii_uppercase());
        } else {
            out.push(byte as char);
        }
    }
    out
}

struct Slip10Node {
    key: [u8; 32],
    chain: [u8; 32],
}

fn slip10_master(seed: &[u8]) -> Slip10Node {
    let mut mac = Hmac::<Sha512>::new_from_slice(b"ed25519 seed").expect("HMAC key");
    mac.update(seed);
    let out = mac.finalize().into_bytes();
    let mut key = [0_u8; 32];
    let mut chain = [0_u8; 32];
    key.copy_from_slice(&out[..32]);
    chain.copy_from_slice(&out[32..]);
    Slip10Node { key, chain }
}

fn slip10_child(parent: &Slip10Node, index: u32) -> Slip10Node {
    let mut mac = Hmac::<Sha512>::new_from_slice(&parent.chain).expect("HMAC key");
    mac.update(&[0_u8]);
    mac.update(&parent.key);
    mac.update(&(index | 0x8000_0000).to_be_bytes());
    let out = mac.finalize().into_bytes();
    let mut key = [0_u8; 32];
    let mut chain = [0_u8; 32];
    key.copy_from_slice(&out[..32]);
    chain.copy_from_slice(&out[32..]);
    Slip10Node { key, chain }
}

fn solana_address(seed: &[u8]) -> String {
    let node = slip10_master(seed);
    let node = slip10_child(&node, 44);
    let node = slip10_child(&node, 501);
    let node = slip10_child(&node, 0);
    let node = slip10_child(&node, 0);
    let key = ed25519_dalek::SigningKey::from_bytes(&node.key);
    bs58::encode(key.verifying_key().to_bytes()).into_string()
}

fn mix_os_and_user(os: &[u8], user: &[u8], out_len: usize) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(b"bip39gen/random-mix/v1");
    hasher.update((os.len() as u32).to_be_bytes());
    hasher.update(os);
    hasher.update((user.len() as u32).to_be_bytes());
    hasher.update(user);
    hasher.finalize()[..out_len].to_vec()
}

fn argon2_entropy(input: &[u8], out_len: usize) -> Result<Vec<u8>> {
    let salt = Sha256::digest(input);
    let params = Params::new(
        ARGON2_M_COST_KIB,
        ARGON2_T_COST,
        ARGON2_P_COST,
        Some(out_len),
    )
    .map_err(|e| anyhow::anyhow!("invalid Argon2id parameters: {e}"))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = vec![0_u8; out_len];
    argon2
        .hash_password_into(input, salt.as_slice(), &mut out)
        .map_err(|e| anyhow::anyhow!("Argon2id derivation failed: {e}"))?;
    Ok(out)
}

fn hybrid_input(sources: &HybridSources) -> Result<Vec<u8>> {
    let mut input = Vec::new();
    if sources.random {
        input.extend_from_slice(&random_entropy(32)?);
    }
    for value in &sources.hex {
        input.extend_from_slice(
            &hex::decode(value.trim()).with_context(|| format!("invalid --hex input {value:?}"))?,
        );
    }
    for value in &sources.base64 {
        input.extend_from_slice(
            &decode_base64(value).with_context(|| format!("invalid --base64 input {value:?}"))?,
        );
    }
    for value in &sources.passphrase {
        input.extend_from_slice(value.as_bytes());
    }
    if input.is_empty() {
        bail!("hybrid mode requires at least one source: random, hex, base64, or passphrase");
    }
    Ok(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZERO_12: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    const ZERO_24: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";

    #[test]
    fn only_12_or_24_words() {
        assert_eq!(entropy_len(12).unwrap(), 16);
        assert_eq!(entropy_len(24).unwrap(), 32);
        for words in [0, 1, 15, 18, 21, 25] {
            assert!(entropy_len(words).is_err(), "words {words} should fail");
        }
    }

    #[test]
    fn random_modes_have_expected_word_counts() {
        assert_eq!(random(12).unwrap().words, 12);
        assert_eq!(random(24).unwrap().words, 24);
        assert!(random(15).is_err());
    }

    #[test]
    fn zero_entropy_matches_bip39_vectors() {
        assert_eq!(
            from_hex("00000000000000000000000000000000")
                .unwrap()
                .mnemonic,
            ZERO_12
        );
        assert_eq!(
            from_hex("0000000000000000000000000000000000000000000000000000000000000000")
                .unwrap()
                .mnemonic,
            ZERO_24
        );
    }

    #[test]
    fn rejects_wrong_entropy_lengths() {
        for len in [0_usize, 1, 15, 17, 20, 24, 28, 31, 33] {
            let hex = "00".repeat(len);
            assert!(from_hex(&hex).is_err(), "length {len} should fail");
        }
    }

    #[test]
    fn base64_accepts_standard_urlsafe_and_unpadded() {
        let raw = [0_u8; 16];
        let padded = base64::engine::general_purpose::STANDARD.encode(raw);
        assert_eq!(decode_base64(&padded).unwrap(), raw);
        assert_eq!(decode_base64(padded.trim_end_matches('=')).unwrap(), raw);

        let url = base64::engine::general_purpose::URL_SAFE.encode(raw);
        assert_eq!(decode_base64(&url).unwrap(), raw);
        assert_eq!(decode_base64(url.trim_end_matches('=')).unwrap(), raw);
    }

    #[test]
    fn hex_and_base64_with_same_bytes_produce_same_mnemonic() {
        let hex = "00000000000000000000000000000000";
        let encoded = base64::engine::general_purpose::STANDARD.encode(hex::decode(hex).unwrap());
        assert_eq!(from_hex(hex).unwrap().mnemonic, ZERO_12);
        assert_eq!(from_base64(&encoded).unwrap().mnemonic, ZERO_12);
    }

    #[test]
    fn user_supplied_vectors_roundtrip() {
        let hex = "c2ca0bffa42dd826dbd0badbfee8661b4ddcd7de12ef292263751b38c8ff857e";
        let bytes = hex::decode(hex).unwrap();
        let generated = from_hex(hex).unwrap();
        assert_eq!(generated.words, 24);
        assert_eq!(generated.input_hex.as_deref(), Some(hex));
        assert_eq!(generated.salt_hex, None);
        assert_eq!(
            Mnemonic::parse_in_normalized(Language::English, &generated.mnemonic)
                .unwrap()
                .to_entropy(),
            bytes
        );
        assert_eq!(
            generated.mnemonic,
            "security expect zoo embark talk beach hungry blanket swim warrior book custom tape hip joke fuel circle basic tail cushion milk lemon bicycle symptom"
        );

        let base64 = "znbmCnuK9I9BTy4jjej7p1GuVHPCoQmSI9gkeyuRfwM=";
        let bytes = decode_base64(base64).unwrap();
        let generated = from_base64(base64).unwrap();
        assert_eq!(generated.words, 24);
        assert_eq!(
            generated.input_hex.as_deref(),
            Some(hex::encode(&bytes).as_str())
        );
        assert_eq!(
            Mnemonic::parse_in_normalized(Language::English, &generated.mnemonic)
                .unwrap()
                .to_entropy(),
            bytes
        );
        assert_eq!(
            generated.mnemonic,
            "solar rescue little warfare quantum element ahead total castle hungry discover exchange brain clay someone feature another much voyage employ razor silly winter keen"
        );
    }

    #[test]
    fn invalid_hex_and_base64_are_rejected() {
        assert!(from_hex("zz").is_err());
        assert!(from_base64("!!!not base64!!!").is_err());
    }

    #[test]
    fn argon2_output_lengths_and_determinism() {
        let first = argon2_entropy(b"hello", 16).unwrap();
        let second = argon2_entropy(b"hello", 16).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.len(), 16);
        assert_eq!(argon2_entropy(b"hello", 32).unwrap().len(), 32);
        assert_ne!(first, argon2_entropy(b"hello!", 16).unwrap());
    }

    #[test]
    fn passphrase_mode_pinned_vector_and_salt() {
        let generated = from_passphrase("test", 12).unwrap();
        assert_eq!(
            generated.mnemonic,
            "rug alcohol idle about rain great cart dutch shove give person cattle"
        );
        assert_eq!(generated.input_hex.as_deref(), Some("74657374"));
        assert_eq!(
            generated.salt_hex.as_deref(),
            Some(hex::encode(Sha256::digest(b"test")).as_str())
        );
        assert!(from_passphrase("", 12).is_err());
    }

    #[test]
    fn hybrid_combines_sources_in_documented_order() {
        // "6162" -> "ab", "Yw==" -> "c", passphrase "de" -> "de"; combined = "abcde".
        let sources = HybridSources {
            random: false,
            hex: vec!["6162".to_string()],
            base64: vec!["Yw==".to_string()],
            passphrase: vec!["de".to_string()],
        };
        let generated = hybrid(&sources, 12).unwrap();
        assert_eq!(generated.input_hex.as_deref(), Some("6162636465"));
        assert_eq!(
            generated.salt_hex.as_deref(),
            Some(hex::encode(Sha256::digest(b"abcde")).as_str())
        );
        assert_eq!(
            generated.mnemonic,
            "measure unique club happy inhale future virus advice garment tackle wolf disorder"
        );

        let other = HybridSources {
            random: false,
            hex: vec!["6162".to_string()],
            base64: vec!["Yw==".to_string()],
            passphrase: vec!["df".to_string()],
        };
        assert_ne!(generated.mnemonic, hybrid(&other, 12).unwrap().mnemonic);
    }

    #[test]
    fn mix_os_and_user_is_deterministic_and_correct_length() {
        let first = mix_os_and_user(b"os", b"user", 16);
        let second = mix_os_and_user(b"os", b"user", 16);
        assert_eq!(first, second);
        assert_eq!(first.len(), 16);
        assert_eq!(mix_os_and_user(b"os", b"user", 32).len(), 32);
        assert_ne!(first, mix_os_and_user(b"os", b"different", 16));
        assert_ne!(first, mix_os_and_user(b"os2", b"user", 16));
    }

    #[test]
    fn rng_with_sources_handles_no_extra_sources() {
        let generated = rng_with_sources(12, &[], &[], &[], &[]).unwrap();
        assert_eq!(generated.words, 12);
        assert!(generated.input_hex.is_none());
        assert!(generated.salt_hex.is_none());
        assert_eq!(
            rng_with_sources(24, b"mouse", &[], &[], &[]).unwrap().words,
            24
        );
        assert!(rng_with_sources(15, &[], &[], &[], &[]).is_err());
    }

    #[test]
    fn rng_with_sources_uses_argon2_when_extras_are_present() {
        let first = rng_with_sources(
            12,
            b"mouse",
            &["6162".to_string()],
            &["Yw==".to_string()],
            &["pass".to_string()],
        )
        .unwrap();
        assert_eq!(first.words, 12);
        assert!(first.input_hex.is_some());
        assert!(first.salt_hex.is_some());

        let second = rng_with_sources(
            12,
            b"mouse",
            &["6162".to_string()],
            &["Yw==".to_string()],
            &["pass".to_string()],
        )
        .unwrap();
        assert_ne!(first.mnemonic, second.mnemonic);
    }

    #[test]
    fn first_addresses_match_known_vectors() {
        let addresses = derive_addresses(ZERO_12).unwrap();
        assert_eq!(addresses.bitcoin, "1LqBGSKuX5yYUonjxT5qGfpUsXKYYWeabA");
        assert_eq!(
            addresses.ethereum,
            "0x9858EfFD232B4033E47d90003D41EC34EcaEda94"
        );
        assert_eq!(
            addresses.solana,
            "HAgk14JpMQLgt6rVgv7cBQFJWFto5Dqxi472uT3DKpqk"
        );
        assert_eq!(addresses.tron, "TUEZSdKsoDHQMeZwihtdoBiN46zxhGWYdH");
    }

    #[test]
    fn hybrid_requires_at_least_one_source() {
        assert!(hybrid(&HybridSources::default(), 12).is_err());
    }

    #[test]
    fn hybrid_with_random_is_12_or_24_words() {
        let sources = HybridSources {
            random: true,
            ..Default::default()
        };
        let generated = hybrid(&sources, 24).unwrap();
        assert_eq!(generated.words, 24);
        assert!(generated.input_hex.is_some());
        assert!(generated.salt_hex.is_some());
    }
}
