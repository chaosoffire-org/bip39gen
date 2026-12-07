use std::collections::BTreeMap;
use std::fmt;

/// A supported destination chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Chain {
    Bitcoin,
    Ethereum,
    Solana,
    Tron,
}

impl Chain {
    pub const ALL: [Self; 4] = [Self::Bitcoin, Self::Ethereum, Self::Solana, Self::Tron];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Bitcoin => "bitcoin",
            Self::Ethereum => "ethereum",
            Self::Solana => "solana",
            Self::Tron => "tron",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Bitcoin => "Bitcoin",
            Self::Ethereum => "Ethereum (EVM)",
            Self::Solana => "Solana",
            Self::Tron => "TRON",
        }
    }
}

impl fmt::Display for Chain {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

/// An address set keyed by chain.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddressSet {
    entries: BTreeMap<Chain, String>,
}

impl AddressSet {
    /// Build an address set from chain/address pairs.
    pub fn new(entries: impl IntoIterator<Item = (Chain, String)>) -> Self {
        Self {
            entries: entries.into_iter().collect(),
        }
    }

    pub fn get(&self, chain: Chain) -> Option<&str> {
        self.entries.get(&chain).map(String::as_str)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Chain, &str)> + '_ {
        self.entries
            .iter()
            .map(|(chain, address)| (*chain, address.as_str()))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_looked_up_by_chain() {
        let addresses = AddressSet::new([
            (Chain::Bitcoin, "bc1".to_string()),
            (Chain::Solana, "sol".to_string()),
        ]);
        assert_eq!(addresses.get(Chain::Bitcoin), Some("bc1"));
        assert_eq!(addresses.get(Chain::Solana), Some("sol"));
        assert_eq!(addresses.get(Chain::Tron), None);
        assert_eq!(addresses.len(), 2);
    }

    #[test]
    fn chains_have_stable_labels() {
        assert_eq!(Chain::Bitcoin.label(), "Bitcoin");
        assert_eq!(Chain::Ethereum.label(), "Ethereum (EVM)");
        assert_eq!(Chain::Solana.label(), "Solana");
        assert_eq!(Chain::Tron.label(), "TRON");
        assert_eq!(Chain::Bitcoin.key(), "bitcoin");
        assert_eq!(Chain::Tron.to_string(), "TRON");
    }
}
