//! WASM adapter for `bip39gen`.
//!
//! The boundary is intentionally breaking: Rust uses the same service names as
//! the core crate, and the site JavaScript will be refactored later.

mod convert;
mod request;

use bip39gen::{AddressDeriver, MnemonicGenerator, WordCount};
use convert::{js_error, IntoJs};
use request::{HybridRequest, RngRequest};
use wasm_bindgen::prelude::*;

fn word_count(words: u32) -> Result<WordCount, JsError> {
    WordCount::from_words(words as usize).map_err(js_error)
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn generate_random(words: u32) -> Result<JsValue, JsError> {
    MnemonicGenerator::system()
        .random(word_count(words)?)
        .map_err(js_error)?
        .into_js()
}

#[wasm_bindgen]
pub fn generate_from_rng(
    user_entropy: &[u8],
    spec: JsValue,
    words: u32,
) -> Result<JsValue, JsError> {
    let spec: RngRequest = serde_wasm_bindgen::from_value(spec).map_err(js_error)?;
    MnemonicGenerator::system()
        .from_rng(user_entropy, &spec.into_sources(), word_count(words)?)
        .map_err(js_error)?
        .into_js()
}

#[wasm_bindgen]
pub fn generate_from_hex(hex: &str) -> Result<JsValue, JsError> {
    MnemonicGenerator::system()
        .from_hex(hex)
        .map_err(js_error)?
        .into_js()
}

#[wasm_bindgen]
pub fn generate_from_base64(base64: &str) -> Result<JsValue, JsError> {
    MnemonicGenerator::system()
        .from_base64(base64)
        .map_err(js_error)?
        .into_js()
}

#[wasm_bindgen]
pub fn generate_from_passphrase(passphrase: &str, words: u32) -> Result<JsValue, JsError> {
    MnemonicGenerator::system()
        .from_passphrase(passphrase, word_count(words)?)
        .map_err(js_error)?
        .into_js()
}

#[wasm_bindgen]
pub fn generate_hybrid(spec: JsValue, words: u32) -> Result<JsValue, JsError> {
    let spec: HybridRequest = serde_wasm_bindgen::from_value(spec).map_err(js_error)?;
    MnemonicGenerator::system()
        .from_hybrid(&spec.into_sources(), word_count(words)?)
        .map_err(js_error)?
        .into_js()
}

#[wasm_bindgen]
pub fn derive_addresses(phrase: &str) -> Result<JsValue, JsError> {
    AddressDeriver::all()
        .derive(phrase)
        .map_err(js_error)?
        .into_js()
}
