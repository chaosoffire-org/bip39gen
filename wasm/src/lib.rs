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

#[wasm_bindgen]
pub fn random_with_user_entropy(words: u32, user_entropy: &[u8]) -> Result<JsValue, JsError> {
    to_js(bip39gen::random_with_user_entropy(
        words as usize,
        user_entropy,
    ))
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
pub fn hybrid_random_passphrase(
    words: u32,
    user_entropy: &[u8],
    passphrase: &str,
) -> Result<JsValue, JsError> {
    to_js(bip39gen::hybrid_random_passphrase(
        words as usize,
        user_entropy,
        passphrase,
    ))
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
