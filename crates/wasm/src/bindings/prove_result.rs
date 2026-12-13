//! `ProveResult`: what a `prove*` call returns: `statement`, the public statement as
//! JSON (what the transaction carries), and `proof`, the proof bytes.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct ProveResult {
    statement: String,
    proof: Vec<u8>,
}

#[wasm_bindgen]
impl ProveResult {
    #[wasm_bindgen(getter)]
    pub fn statement(&self) -> String {
        self.statement.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn proof(&self) -> Vec<u8> {
        self.proof.clone()
    }
}

impl From<(String, Vec<u8>)> for ProveResult {
    fn from((statement, proof): (String, Vec<u8>)) -> Self {
        Self { statement, proof }
    }
}
