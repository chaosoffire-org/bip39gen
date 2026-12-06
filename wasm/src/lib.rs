use anyhow::Result as AnyResult;
use bip39gen::{Generated, HybridSources};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct Response {
    mnemonic: String,
    words: usize,
    input_hex: Option<String>,
    salt_hex: Option<String>,
}

impl From<Generated> for Response {
    fn from(generated: Generated) -> Self {
        Self {
            mnemonic: generated.mnemonic,
            words: generated.words,
            input_hex: generated.input_hex,
            salt_hex: generated.salt_hex,
        }
    }
}

fn to_js(result: AnyResult<Generated>) -> Result<JsValue, JsError> {
    let generated = result.map_err(|error| JsError::new(&error.to_string()))?;
    serde_wasm_bindgen::to_value(&Response::from(generated))
        .map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn random(words: u32) -> Result<JsValue, JsError> {
    to_js(bip39gen::random(words as usize))
}

#[derive(Deserialize)]
struct RngSpec {
    #[serde(default)]
    hex: Vec<String>,
    #[serde(default)]
    base64: Vec<String>,
    #[serde(default)]
    passphrase: Vec<String>,
}

#[wasm_bindgen]
pub fn rng_with_sources(
    words: u32,
    user_entropy: &[u8],
    spec: JsValue,
) -> Result<JsValue, JsError> {
    let spec: RngSpec =
        serde_wasm_bindgen::from_value(spec).map_err(|error| JsError::new(&error.to_string()))?;
    to_js(bip39gen::rng_with_sources(
        words as usize,
        user_entropy,
        &spec.hex,
        &spec.base64,
        &spec.passphrase,
    ))
}

#[derive(Serialize)]
struct AddressResponse {
    bitcoin: String,
    ethereum: String,
    solana: String,
    tron: String,
}

impl From<bip39gen::Addresses> for AddressResponse {
    fn from(addresses: bip39gen::Addresses) -> Self {
        Self {
            bitcoin: addresses.bitcoin,
            ethereum: addresses.ethereum,
            solana: addresses.solana,
            tron: addresses.tron,
        }
    }
}

#[wasm_bindgen]
pub fn derive_addresses(mnemonic: &str) -> Result<JsValue, JsError> {
    let addresses =
        bip39gen::derive_addresses(mnemonic).map_err(|error| JsError::new(&error.to_string()))?;
    serde_wasm_bindgen::to_value(&AddressResponse::from(addresses))
        .map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen]
pub fn from_hex(hex: &str) -> Result<JsValue, JsError> {
    to_js(bip39gen::from_hex(hex))
}

#[wasm_bindgen]
pub fn from_base64(base64: &str) -> Result<JsValue, JsError> {
    to_js(bip39gen::from_base64(base64))
}

#[wasm_bindgen]
pub fn from_passphrase(passphrase: &str, words: u32) -> Result<JsValue, JsError> {
    to_js(bip39gen::from_passphrase(passphrase, words as usize))
}

#[derive(Deserialize)]
struct HybridSpec {
    #[serde(default)]
    random: bool,
    #[serde(default)]
    hex: Vec<String>,
    #[serde(default)]
    base64: Vec<String>,
    #[serde(default)]
    passphrase: Vec<String>,
    words: u32,
}

#[wasm_bindgen]
pub fn hybrid(spec: JsValue) -> Result<JsValue, JsError> {
    let spec: HybridSpec =
        serde_wasm_bindgen::from_value(spec).map_err(|error| JsError::new(&error.to_string()))?;
    let sources = HybridSources {
        random: spec.random,
        hex: spec.hex,
        base64: spec.base64,
        passphrase: spec.passphrase,
    };
    to_js(bip39gen::hybrid(&sources, spec.words as usize))
}
