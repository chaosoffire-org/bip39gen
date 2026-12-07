use bip39gen::{AddressSet, DerivationTrace, MnemonicOutput};
use serde::Serialize;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

pub(crate) fn js_error(error: impl std::fmt::Display) -> JsError {
    JsError::new(&error.to_string())
}

pub(crate) trait IntoJs {
    fn into_js(self) -> Result<JsValue, JsError>;
}

#[derive(Serialize)]
struct TraceResponse {
    input_hex: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    salt_hex: Option<String>,
}

impl From<DerivationTrace> for TraceResponse {
    fn from(trace: DerivationTrace) -> Self {
        Self {
            input_hex: trace.input_hex,
            salt_hex: trace.salt_hex,
        }
    }
}

#[derive(Serialize)]
struct MnemonicResponse {
    phrase: String,
    words: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    trace: Option<TraceResponse>,
}

impl From<MnemonicOutput> for MnemonicResponse {
    fn from(output: MnemonicOutput) -> Self {
        Self {
            phrase: output.phrase,
            words: output.word_count.words(),
            trace: output.trace.map(TraceResponse::from),
        }
    }
}

fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsError> {
    value
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(js_error)
}

impl IntoJs for MnemonicOutput {
    fn into_js(self) -> Result<JsValue, JsError> {
        to_js(&MnemonicResponse::from(self))
    }
}

impl IntoJs for AddressSet {
    fn into_js(self) -> Result<JsValue, JsError> {
        let addresses: BTreeMap<&'static str, String> = self
            .iter()
            .map(|(chain, address)| (chain.key(), address.to_string()))
            .collect();
        to_js(&addresses)
    }
}
