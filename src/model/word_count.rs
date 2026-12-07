use anyhow::{bail, Result};
use std::fmt;
use std::str::FromStr;

/// Supported BIP39 mnemonic lengths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WordCount {
    #[default]
    Twelve,
    TwentyFour,
}

impl WordCount {
    pub const ALL: [Self; 2] = [Self::Twelve, Self::TwentyFour];

    pub const fn words(self) -> usize {
        match self {
            Self::Twelve => 12,
            Self::TwentyFour => 24,
        }
    }

    pub const fn entropy_len(self) -> usize {
        match self {
            Self::Twelve => 16,
            Self::TwentyFour => 32,
        }
    }

    pub fn from_words(words: usize) -> Result<Self> {
        match words {
            12 => Ok(Self::Twelve),
            24 => Ok(Self::TwentyFour),
            _ => bail!("words must be 12 or 24"),
        }
    }

    pub fn from_entropy_len(len: usize) -> Result<Self> {
        match len {
            16 => Ok(Self::Twelve),
            32 => Ok(Self::TwentyFour),
            _ => bail!(
                "entropy must be exactly 16 bytes (12 words) or 32 bytes (24 words); got {len} bytes"
            ),
        }
    }
}

impl FromStr for WordCount {
    type Err = String;

    fn from_str(input: &str) -> std::result::Result<Self, Self::Err> {
        let words = input
            .parse::<usize>()
            .map_err(|_| format!("invalid word count {input:?}; expected 12 or 24"))?;
        Self::from_words(words).map_err(|error| error.to_string())
    }
}

impl fmt::Display for WordCount {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Twelve => "12",
            Self::TwentyFour => "24",
        })
    }
}

impl From<WordCount> for usize {
    fn from(words: WordCount) -> Self {
        words.words()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_words_and_entropy_lengths() {
        assert_eq!(WordCount::Twelve.words(), 12);
        assert_eq!(WordCount::Twelve.entropy_len(), 16);
        assert_eq!(WordCount::TwentyFour.words(), 24);
        assert_eq!(WordCount::TwentyFour.entropy_len(), 32);
    }

    #[test]
    fn rejects_unsupported_lengths() {
        for words in [0, 1, 15, 18, 21, 25] {
            assert!(WordCount::from_words(words).is_err());
        }
        for len in [0, 15, 17, 31, 33] {
            assert!(WordCount::from_entropy_len(len).is_err());
        }
    }

    #[test]
    fn parses_and_displays() {
        assert_eq!("12".parse::<WordCount>().unwrap(), WordCount::Twelve);
        assert_eq!("24".parse::<WordCount>().unwrap(), WordCount::TwentyFour);
        assert_eq!(WordCount::Twelve.to_string(), "12");
        assert_eq!(WordCount::TwentyFour.to_string(), "24");
        assert!("15".parse::<WordCount>().is_err());
        assert!("twelve".parse::<WordCount>().is_err());
    }
}
