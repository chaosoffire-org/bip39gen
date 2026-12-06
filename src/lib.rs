//! BIP39 generation library.
//!
//! Modes:
//! - [`random`]: 12/24 words directly from OS entropy (128/256 bits).
//! - [`random_with_user_entropy`]: OS entropy mixed with user/mouse entropy.
//! - [`hybrid_random_passphrase`]: OS + user entropy + passphrase via Argon2id.
//! - [`from_hex`] / [`from_base64`]: exactly 16 bytes (12 words) or 32 bytes
//!   (24 words) used directly as BIP39 entropy; no KDF.
//! - [`from_passphrase`]: Argon2id(passphrase, salt = SHA-256(passphrase)).
//! - [`hybrid`]: concatenate optional random/hex/base64/passphrase sources in
//!   that order, then Argon2id(input, salt = SHA-256(input)).
//!
//! The Argon2id modes are intentionally non-standard and are for advanced or
//! testing use. Standard wallets cannot recover them without this exact tool,
//! the same inputs, and the same parameters.

use anyhow::{bail, Context, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine;
use bip39::{Language, Mnemonic};
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};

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

/// Generate 12 or 24 words directly from OS entropy.
pub fn random(words: usize) -> Result<Generated> {
    let len = entropy_len(words)?;
    let entropy = random_entropy(len)?;
    let mnemonic = mnemonic_from_entropy(&entropy)?;
    Ok(generated(mnemonic, None, None))
}

/// Generate 12/24 words from OS entropy mixed with user-supplied entropy.
///
/// The OS RNG contributes 32 bytes; user entropy is hashed and mixed in with
/// SHA-256. The mix is used directly as BIP39 entropy.
pub fn random_with_user_entropy(words: usize, user_entropy: &[u8]) -> Result<Generated> {
    let len = entropy_len(words)?;
    let os = random_entropy(32)?;
    let mixed = mix_os_and_user(&os, user_entropy, len);
    let mnemonic = mnemonic_from_entropy(&mixed)?;
    Ok(generated(mnemonic, None, None))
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

/// Hybrid mode: OS + user entropy mixed seed plus a passphrase, then Argon2id.
///
/// The random seed and passphrase are concatenated as the Argon2id input;
/// salt = SHA-256(input). The result is non-standard and reproducible only
/// with this tool, the same inputs, and the same parameters.
pub fn hybrid_random_passphrase(
    words: usize,
    user_entropy: &[u8],
    passphrase: &str,
) -> Result<Generated> {
    let len = entropy_len(words)?;
    let os = random_entropy(32)?;
    let mut input = mix_os_and_user(&os, user_entropy, 32);
    input.extend_from_slice(passphrase.as_bytes());
    let entropy = argon2_entropy(&input, len)?;
    let mnemonic = mnemonic_from_entropy(&entropy)?;
    let salt = Sha256::digest(&input);
    Ok(generated(
        mnemonic,
        Some(hex::encode(&input)),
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
    fn random_with_user_entropy_works_with_and_without_samples() {
        assert_eq!(random_with_user_entropy(12, &[]).unwrap().words, 12);
        assert_eq!(
            random_with_user_entropy(24, b"mouse samples")
                .unwrap()
                .words,
            24
        );
        assert!(random_with_user_entropy(15, b"mouse samples").is_err());
    }

    #[test]
    fn hybrid_random_passphrase_returns_details_and_differs() {
        let first = hybrid_random_passphrase(12, b"mouse samples", "pass").unwrap();
        assert_eq!(first.words, 12);
        assert!(first.input_hex.is_some());
        assert!(first.salt_hex.is_some());
        let second = hybrid_random_passphrase(12, b"mouse samples", "pass").unwrap();
        assert_ne!(first.mnemonic, second.mnemonic);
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
