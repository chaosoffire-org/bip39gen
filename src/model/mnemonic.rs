use crate::model::WordCount;
use std::fmt;

/// A generated BIP39 mnemonic plus optional derivation metadata.
#[derive(Clone, PartialEq, Eq)]
pub struct MnemonicOutput {
    pub phrase: String,
    pub word_count: WordCount,
    pub trace: Option<DerivationTrace>,
}

impl MnemonicOutput {
    /// Build a mnemonic output with optional derivation metadata.
    pub fn new(phrase: String, word_count: WordCount, trace: Option<DerivationTrace>) -> Self {
        Self {
            phrase,
            word_count,
            trace,
        }
    }
}

impl fmt::Debug for MnemonicOutput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MnemonicOutput")
            .field("phrase", &"<redacted>")
            .field("word_count", &self.word_count)
            .field("trace", &self.trace)
            .finish()
    }
}

/// Reproducible input metadata for modes that have one.
#[derive(Clone, PartialEq, Eq)]
pub struct DerivationTrace {
    pub input_hex: String,
    pub salt_hex: Option<String>,
}

impl fmt::Debug for DerivationTrace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DerivationTrace")
            .field("input_hex", &"<redacted>")
            .field("salt_hex", &self.salt_hex.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl DerivationTrace {
    /// Trace for raw entropy modes.
    pub fn input(input_hex: String) -> Self {
        Self {
            input_hex,
            salt_hex: None,
        }
    }

    /// Trace for KDF-derived modes.
    pub fn kdf(input_hex: String, salt_hex: Option<String>) -> Self {
        Self {
            input_hex,
            salt_hex,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_redacts_phrase() {
        let output =
            MnemonicOutput::new("abandon abandon about".to_string(), WordCount::Twelve, None);
        let rendered = format!("{output:?}");
        assert!(rendered.contains("<redacted>"));
        assert!(!rendered.contains("abandon"));
    }

    #[test]
    fn trace_debug_does_not_expose_input() {
        let trace = DerivationTrace::kdf("c2VjcmV0".into(), Some("c2FsdA==".into()));
        let rendered = format!("{trace:?}");
        assert!(rendered.contains("<redacted>"));
        assert!(!rendered.contains("c2VjcmV0"));
        assert!(!rendered.contains("c2FsdA"));
    }

    #[test]
    fn trace_constructors_are_readable() {
        assert_eq!(DerivationTrace::input("aa".into()).salt_hex, None);
        assert_eq!(
            DerivationTrace::kdf("aa".into(), Some("bb".into())).salt_hex,
            Some("bb".to_string())
        );
    }
}
