use bip39gen::{EntropySources, HybridSources};
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub(crate) struct RngRequest {
    #[serde(default)]
    hex: Vec<String>,
    #[serde(default)]
    base64: Vec<String>,
    #[serde(default)]
    passphrase: Vec<String>,
}

impl RngRequest {
    pub(crate) fn into_sources(self) -> EntropySources {
        EntropySources {
            hex: self.hex,
            base64: self.base64,
            passphrase: self.passphrase,
        }
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct HybridRequest {
    #[serde(default)]
    random: bool,
    #[serde(default)]
    hex: Vec<String>,
    #[serde(default)]
    base64: Vec<String>,
    #[serde(default)]
    passphrase: Vec<String>,
}

impl HybridRequest {
    pub(crate) fn into_sources(self) -> HybridSources {
        HybridSources {
            random: self.random,
            extra: EntropySources {
                hex: self.hex,
                base64: self.base64,
                passphrase: self.passphrase,
            },
        }
    }
}
