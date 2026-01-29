use wasm_bindgen::prelude::*;

use crate::elect::{Elect, Ty};

pub mod elect;

#[wasm_bindgen]
pub fn hello() -> String {
    "Hello from Rust".to_string()
}

#[derive(Debug, Default)]
#[wasm_bindgen]
pub struct Simulator {
    list: Vec<Elect>,
}

#[wasm_bindgen]
impl Simulator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    #[wasm_bindgen(js_name = "getList")]
    pub fn get_list(&self) -> Vec<Elect> {
        self.list.clone()
    }

    #[wasm_bindgen(js_name = "addElect")]
    pub fn add_elect(&mut self, x: usize, y: usize, ty: Ty) {
        self.list.push(Elect::new(x, y, ty));
    }

    pub fn update(&mut self) {
        self.list.iter_mut().for_each(Elect::update);
    }
}
