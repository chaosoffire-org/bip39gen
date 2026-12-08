use super::sources::{decode_base64, EntropySources, HybridSources};
use crate::model::{DerivationTrace, Entropy, MnemonicOutput, WordCount};
use crate::ports::{EntropySource, MnemonicCodec};
use crate::ports::{KdfService, KeyDerivation};
use anyhow::{bail, Context, Result};

/// Creates mnemonics from entropy, with injectable entropy, KDFs, and codec.
pub struct MnemonicGenerator<E, K, C> {
    entropy: E,
    kdfs: K,
    codec: C,
}

impl<E, K, C> MnemonicGenerator<E, K, C> {
    /// Inject the entropy source, KDF map, and mnemonic codec.
    pub fn new(entropy: E, kdfs: K, codec: C) -> Self {
        Self {
            entropy,
            kdfs,
            codec,
        }
    }
}

impl<E, K, C> MnemonicGenerator<E, K, C>
where
    E: EntropySource,
    K: KdfService,
    C: MnemonicCodec,
{
    /// Generate a mnemonic directly from the injected entropy source.
    pub fn random(&self, words: WordCount) -> Result<MnemonicOutput> {
        let entropy = Entropy::new(self.entropy_bytes(words.entropy_len())?)?;
        self.output(entropy, None)
    }

    /// Use exactly 16 bytes (12 words) or 32 bytes (24 words) of hex as entropy.
    pub fn from_hex(&self, input: &str) -> Result<MnemonicOutput> {
        let bytes = hex::decode(input.trim()).context("invalid hex input")?;
        let entropy = Entropy::new(bytes)?;
        let trace = DerivationTrace::input(entropy.to_hex());
        self.output(entropy, Some(trace))
    }

    /// Use exactly 16 bytes (12 words) or 32 bytes (24 words) of base64 as entropy.
    pub fn from_base64(&self, input: &str) -> Result<MnemonicOutput> {
        let entropy = Entropy::new(decode_base64(input)?)?;
        let trace = DerivationTrace::input(entropy.to_hex());
        self.output(entropy, Some(trace))
    }

    /// Derive entropy with the injected KDF, then encode it as a mnemonic.
    pub fn from_passphrase(&self, passphrase: &str, words: WordCount) -> Result<MnemonicOutput> {
        if passphrase.is_empty() {
            bail!("passphrase must not be empty");
        }
        let (entropy, trace) =
            self.derive_entropy(self.kdfs.password(), passphrase.as_bytes(), words)?;
        self.output(entropy, Some(trace))
    }

    /// Injected entropy, user entropy, and extra sources.
    ///
    /// With no user or extra input, the injected entropy is used directly.
    /// Otherwise all inputs are concatenated and passed through the injected RNG KDF.
    pub fn from_rng(
        &self,
        user_entropy: &[u8],
        sources: &EntropySources,
        words: WordCount,
    ) -> Result<MnemonicOutput> {
        if user_entropy.is_empty() && sources.is_empty() {
            return self.random(words);
        }

        let mut input = self.entropy_bytes(32)?;
        input.extend_from_slice(user_entropy);
        input.extend_from_slice(&sources.collect()?);
        let (entropy, trace) = self.derive_entropy(self.kdfs.rng(), &input, words)?;
        self.output(entropy, Some(trace))
    }

    /// Random and/or extra sources, all through the injected KDF.
    pub fn from_hybrid(&self, sources: &HybridSources, words: WordCount) -> Result<MnemonicOutput> {
        let input = self.hybrid_input(sources)?;
        let (entropy, trace) = self.derive_entropy(self.kdfs.password(), &input, words)?;
        self.output(entropy, Some(trace))
    }

    fn entropy_bytes(&self, len: usize) -> Result<Vec<u8>> {
        let mut bytes = vec![0_u8; len];
        self.entropy.fill(&mut bytes)?;
        Ok(bytes)
    }

    fn hybrid_input(&self, sources: &HybridSources) -> Result<Vec<u8>> {
        let mut input = Vec::new();
        if sources.random {
            input.extend_from_slice(&self.entropy_bytes(32)?);
        }
        sources.extra.extend_into(&mut input)?;
        if input.is_empty() {
            bail!("hybrid mode requires at least one source: random, hex, base64, or passphrase");
        }
        Ok(input)
    }

    fn derive_entropy(
        &self,
        kdf: &dyn KeyDerivation,
        input: &[u8],
        words: WordCount,
    ) -> Result<(Entropy, DerivationTrace)> {
        let mut bytes = vec![0_u8; words.entropy_len()];
        kdf.derive(input, &mut bytes)?;
        let salt_hex = kdf.salt(input).map(hex::encode);
        Ok((
            Entropy::new(bytes)?,
            DerivationTrace::kdf(hex::encode(input), salt_hex),
        ))
    }

    fn output(&self, entropy: Entropy, trace: Option<DerivationTrace>) -> Result<MnemonicOutput> {
        let word_count = entropy.word_count();
        let phrase = self.codec.encode(&entropy)?;
        Ok(MnemonicOutput::new(phrase, word_count, trace))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::{Bip39English, OsEntropy};
    use crate::kdf::KdfSet;
    use base64::Engine;

    const ZERO_12: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    const ZERO_24: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";

    struct FixedEntropy(Vec<u8>);

    impl EntropySource for FixedEntropy {
        fn fill(&self, output: &mut [u8]) -> Result<()> {
            output.copy_from_slice(&self.0[..output.len()]);
            Ok(())
        }
    }

    struct FixedKdf(u8);

    impl KeyDerivation for FixedKdf {
        fn derive(&self, _input: &[u8], output: &mut [u8]) -> Result<()> {
            output.fill(self.0);
            Ok(())
        }
    }

    fn hybrid(random: bool, hex: &[&str], base64: &[&str], passphrase: &[&str]) -> HybridSources {
        HybridSources {
            random,
            extra: EntropySources {
                hex: hex.iter().map(|value| (*value).to_string()).collect(),
                base64: base64.iter().map(|value| (*value).to_string()).collect(),
                passphrase: passphrase
                    .iter()
                    .map(|value| (*value).to_string())
                    .collect(),
            },
        }
    }

    fn fixed_kdfs() -> KdfSet {
        KdfSet::new(FixedKdf(0), FixedKdf(0))
    }

    fn generator() -> MnemonicGenerator<OsEntropy, KdfSet, Bip39English> {
        MnemonicGenerator::system()
    }

    #[test]
    fn random_modes_have_expected_word_counts() {
        assert_eq!(
            generator().random(WordCount::Twelve).unwrap().word_count,
            WordCount::Twelve
        );
        assert_eq!(
            generator()
                .random(WordCount::TwentyFour)
                .unwrap()
                .word_count,
            WordCount::TwentyFour
        );
    }

    #[test]
    fn zero_entropy_matches_bip39_vectors() {
        assert_eq!(
            generator()
                .from_hex("00000000000000000000000000000000")
                .unwrap()
                .phrase,
            ZERO_12
        );
        assert_eq!(
            generator()
                .from_hex("0000000000000000000000000000000000000000000000000000000000000000")
                .unwrap()
                .phrase,
            ZERO_24
        );
    }

    #[test]
    fn rejects_wrong_entropy_lengths() {
        for len in [0_usize, 1, 15, 17, 20, 24, 28, 31, 33] {
            let hex = "00".repeat(len);
            assert!(
                generator().from_hex(&hex).is_err(),
                "length {len} should fail"
            );
        }
    }

    #[test]
    fn hex_and_base64_with_same_bytes_produce_same_mnemonic() {
        let hex = "00000000000000000000000000000000";
        let encoded = base64::engine::general_purpose::STANDARD.encode(hex::decode(hex).unwrap());
        assert_eq!(generator().from_hex(hex).unwrap().phrase, ZERO_12);
        assert_eq!(generator().from_base64(&encoded).unwrap().phrase, ZERO_12);
    }

    #[test]
    fn user_supplied_vectors_roundtrip() {
        let hex = "c2ca0bffa42dd826dbd0badbfee8661b4ddcd7de12ef292263751b38c8ff857e";
        let generated = generator().from_hex(hex).unwrap();
        assert_eq!(generated.word_count, WordCount::TwentyFour);
        assert_eq!(generated.trace.as_ref().unwrap().input_hex.as_str(), hex);
        assert_eq!(generated.trace.as_ref().unwrap().salt_hex, None);
        assert_eq!(
            generated.phrase,
            "security expect zoo embark talk beach hungry blanket swim warrior book custom tape hip joke fuel circle basic tail cushion milk lemon bicycle symptom"
        );

        let base64 = "znbmCnuK9I9BTy4jjej7p1GuVHPCoQmSI9gkeyuRfwM=";
        let generated = generator().from_base64(base64).unwrap();
        assert_eq!(generated.word_count, WordCount::TwentyFour);
        assert_eq!(
            generated.trace.as_ref().unwrap().input_hex,
            "ce76e60a7b8af48f414f2e238de8fba751ae5473c2a1099223d8247b2b917f03"
        );
        assert_eq!(
            generated.phrase,
            "solar rescue little warfare quantum element ahead total castle hungry discover exchange brain clay someone feature another much voyage employ razor silly winter keen"
        );
    }

    #[test]
    fn invalid_hex_and_base64_are_rejected() {
        assert!(generator().from_hex("zz").is_err());
        assert!(generator().from_base64("!!!not base64!!!").is_err());
    }

    #[test]
    fn passphrase_mode_pinned_vector_and_salt() {
        let generated = generator()
            .from_passphrase("test", WordCount::Twelve)
            .unwrap();
        assert_eq!(
            generated.phrase,
            "rug alcohol idle about rain great cart dutch shove give person cattle"
        );
        let trace = generated.trace.unwrap();
        assert_eq!(trace.input_hex, "74657374");
        assert_eq!(
            trace.salt_hex.as_deref(),
            Some("9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08")
        );
        assert!(generator().from_passphrase("", WordCount::Twelve).is_err());
    }

    #[test]
    fn hybrid_combines_sources_in_documented_order() {
        // "6162" -> "ab", "Yw==" -> "c", passphrase "de" -> "de"; combined = "abcde".
        let generated = generator()
            .from_hybrid(
                &hybrid(false, &["6162"], &["Yw=="], &["de"]),
                WordCount::Twelve,
            )
            .unwrap();
        assert_eq!(
            generated.trace.as_ref().unwrap().input_hex.as_str(),
            "6162636465"
        );
        assert_eq!(
            generated.phrase,
            "measure unique club happy inhale future virus advice garment tackle wolf disorder"
        );

        let other = hybrid(false, &["6162"], &["Yw=="], &["df"]);
        assert_ne!(
            generated.phrase,
            generator()
                .from_hybrid(&other, WordCount::Twelve)
                .unwrap()
                .phrase
        );
    }

    #[test]
    fn rng_without_extra_input_uses_entropy_directly() {
        let generated = generator()
            .from_rng(&[], &EntropySources::default(), WordCount::Twelve)
            .unwrap();
        assert_eq!(generated.word_count, WordCount::Twelve);
        assert!(generated.trace.is_none());
    }

    #[test]
    fn rng_with_user_entropy_uses_kdf() {
        let generated = generator()
            .from_rng(b"mouse", &EntropySources::default(), WordCount::TwentyFour)
            .unwrap();
        assert_eq!(generated.word_count, WordCount::TwentyFour);
        assert!(generated.trace.is_some());
    }

    #[test]
    fn rng_uses_sha256_kdf_without_argon2_salt() {
        let output = generator()
            .from_rng(b"mouse", &EntropySources::default(), WordCount::Twelve)
            .unwrap();
        assert_eq!(output.trace.unwrap().salt_hex, None);
    }

    #[test]
    fn rng_with_sources_uses_kdf_when_extra_are_present() {
        let sources = EntropySources {
            hex: vec!["6162".to_string()],
            base64: vec!["Yw==".to_string()],
            passphrase: vec!["pass".to_string()],
        };
        let first = generator()
            .from_rng(b"mouse", &sources, WordCount::Twelve)
            .unwrap();
        assert_eq!(first.word_count, WordCount::Twelve);
        assert!(first.trace.is_some());

        let second = generator()
            .from_rng(b"mouse", &sources, WordCount::Twelve)
            .unwrap();
        assert_ne!(first.phrase, second.phrase);
    }

    #[test]
    fn hybrid_requires_at_least_one_source() {
        assert!(generator()
            .from_hybrid(&HybridSources::default(), WordCount::Twelve)
            .is_err());
    }

    #[test]
    fn hybrid_with_random_is_12_or_24_words() {
        let generated = generator()
            .from_hybrid(&hybrid(true, &[], &[], &[]), WordCount::TwentyFour)
            .unwrap();
        assert_eq!(generated.word_count, WordCount::TwentyFour);
        assert!(generated.trace.is_some());
    }

    #[test]
    fn injected_entropy_and_kdf_drive_generation() {
        let generator =
            MnemonicGenerator::new(FixedEntropy(vec![0; 32]), fixed_kdfs(), Bip39English);
        assert_eq!(generator.random(WordCount::Twelve).unwrap().phrase, ZERO_12);
        assert_eq!(
            generator
                .from_passphrase("ignored", WordCount::Twelve)
                .unwrap()
                .phrase,
            ZERO_12
        );
        assert_eq!(
            generator
                .from_hybrid(
                    &HybridSources {
                        random: true,
                        extra: EntropySources::default()
                    },
                    WordCount::Twelve
                )
                .unwrap()
                .phrase,
            ZERO_12
        );
        assert_eq!(
            generator
                .from_rng(&[], &EntropySources::default(), WordCount::Twelve)
                .unwrap()
                .phrase,
            ZERO_12
        );
    }

    #[test]
    fn password_and_rng_roles_are_independent() {
        let forward = MnemonicGenerator::new(
            FixedEntropy(vec![0; 32]),
            KdfSet::new(FixedKdf(0), FixedKdf(1)),
            Bip39English,
        );
        assert_eq!(
            forward
                .from_passphrase("x", WordCount::Twelve)
                .unwrap()
                .phrase,
            ZERO_12
        );
        assert_ne!(
            forward
                .from_rng(b"x", &EntropySources::default(), WordCount::Twelve)
                .unwrap()
                .phrase,
            ZERO_12
        );

        let reverse = MnemonicGenerator::new(
            FixedEntropy(vec![0; 32]),
            KdfSet::new(FixedKdf(1), FixedKdf(0)),
            Bip39English,
        );
        assert_ne!(
            reverse
                .from_passphrase("x", WordCount::Twelve)
                .unwrap()
                .phrase,
            ZERO_12
        );
        assert_eq!(
            reverse
                .from_rng(b"x", &EntropySources::default(), WordCount::Twelve)
                .unwrap()
                .phrase,
            ZERO_12
        );
    }

    #[test]
    fn fixed_kdf_trace_has_no_salt() {
        let generator =
            MnemonicGenerator::new(FixedEntropy(vec![0; 32]), fixed_kdfs(), Bip39English);
        let output = generator
            .from_passphrase("anything", WordCount::Twelve)
            .unwrap();
        assert_eq!(output.trace.unwrap().salt_hex, None);
    }
}
