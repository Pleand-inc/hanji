mod every_example;

use js_sys::{Array, Object};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsError, JsValue};

use crate::every_example::Drawing;

fn handed_over(drawing: Drawing) -> Result<Object, JsValue> {
    let Drawing { name, light, dark } = drawing;
    let parts = [("name", name), ("light", light), ("dark", dark)].into_iter();
    let parts: Array = parts
        .map(|(part, text)| Array::of2(&JsValue::from(part), &JsValue::from(text)))
        .collect();
    Object::from_entries(&parts)
}

#[wasm_bindgen(
    unchecked_return_type = "{ readonly name: string; readonly light: string; readonly dark: string }[]"
)]
pub fn drawings(names: Vec<String>, texts: Vec<String>) -> Result<Vec<Object>, JsValue> {
    let drawings = every_example::drawings(names, texts)
        .map_err(|not_drawn| JsValue::from(JsError::new(&not_drawn.to_string())))?;
    drawings.into_iter().map(handed_over).collect()
}
