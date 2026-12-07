use anyhow::{bail, Context, Result};
use base64::Engine;
use std::fmt;

/// Extra inputs appended after OS/user entropy.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct EntropySources {
    /// Hex-encoded source bytes.
    pub hex: Vec<String>,
    /// Base64-encoded source bytes.
    pub base64: Vec<String>,
    /// UTF-8 passphrase source bytes.
    pub passphrase: Vec<String>,
}

impl fmt::Debug for EntropySources {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EntropySources")
            .field("hex_sources", &self.hex.len())
            .field("base64_sources", &self.base64.len())
            .field("passphrase_sources", &self.passphrase.len())
            .finish()
    }
}

impl EntropySources {
    pub fn is_empty(&self) -> bool {
        self.hex.is_empty() && self.base64.is_empty() && self.passphrase.is_empty()
    }

    pub(crate) fn collect(&self) -> Result<Vec<u8>> {
        let mut input = Vec::new();
        self.extend_into(&mut input)?;
        Ok(input)
    }

    pub(crate) fn extend_into(&self, input: &mut Vec<u8>) -> Result<()> {
        for value in &self.hex {
            input.extend_from_slice(
                &hex::decode(value.trim())
                    .with_context(|| format!("invalid hex source {value:?}"))?,
            );
        }
        for value in &self.base64 {
            input.extend_from_slice(
                &decode_base64(value)
                    .with_context(|| format!("invalid base64 source {value:?}"))?,
            );
        }
        for value in &self.passphrase {
            input.extend_from_slice(value.as_bytes());
        }
        Ok(())
    }
}

/// Inputs for [`crate::MnemonicGenerator::from_hybrid`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HybridSources {
    /// Include 32 bytes from the injected entropy source.
    pub random: bool,
    /// Additional hex, base64, and passphrase sources.
    pub extra: EntropySources,
}

pub(crate) fn decode_base64(input: &str) -> Result<Vec<u8>> {
    let compact: String = input
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn debug_is_redacted() {
        let sources = EntropySources {
            hex: vec!["hunter2".to_string()],
            base64: vec!["also-hunter2".to_string()],
            passphrase: vec!["correct horse".to_string()],
        };
        let rendered = format!("{sources:?}");
        assert!(rendered.contains("hex_sources: 1"));
        assert!(!rendered.contains("hunter2"));
        assert!(!rendered.contains("correct horse"));
    }
}
