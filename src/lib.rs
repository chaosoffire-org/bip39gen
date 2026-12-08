//! BIP39 generation and first-address derivation.
//!
//! The crate is split into ports, adapters, and services:
//!
//! - [`WordCount`], [`Entropy`], [`Seed`], [`MnemonicOutput`], and [`AddressSet`]
//!   are the domain model.
//! - [`EntropySource`], [`KeyDerivation`], [`MnemonicCodec`], and
//!   [`AddressScheme`] are the injected ports.
//! - [`MnemonicGenerator`] and [`AddressDeriver`] are application services.
//! - [`KdfService`] is the role port; [`KdfSet`] is its composition-built set.
//! - OS entropy, Argon2id, SHA-256 (RNG KDF), BIP39 English, and the four
//!   address schemes are adapters.
//!
//! Use [`MnemonicGenerator::system`] and [`AddressDeriver::all`] for the
//! standard OS-backed stack, or call their constructors to inject test or
//! alternative implementations.

#![forbid(unsafe_code)]

mod adapters;
mod composition;
mod kdf;
mod model;
mod ports;
mod services;

pub use adapters::{
    Argon2idKdf, Bip39English, Bitcoin, Ethereum, OsEntropy, Sha256Kdf, Solana, Tron, ARGON2_LANES,
    ARGON2_MEMORY_KIB, ARGON2_PASSES,
};
pub use kdf::KdfSet;
pub use model::{AddressSet, Chain, DerivationTrace, Entropy, MnemonicOutput, Seed, WordCount};
pub use ports::{AddressScheme, EntropySource, KdfService, KeyDerivation, MnemonicCodec};
pub use services::{AddressDeriver, EntropySources, HybridSources, MnemonicGenerator};
