// --- Auto-generated Wasm Wrapper ---
#![allow(non_snake_case)]
#![allow(unused_imports)]

use std::collections::{BTreeMap, HashMap};
use wasm_bindgen::prelude::*;
extern crate common as grath_common;
use grath_common::prelude::*;
use machine_learning::prelude::*;
use machine_learning::*;

fn js_error_from_app_error(app: AppError) -> JsError {
    let json =
        serde_json::to_string(&app).unwrap_or_else(|_| format!("{}: {}", app.code, app.message));
    JsError::new(&json)
}

fn js_error_from_code_message(code: &str, message: String, details: Option<String>) -> JsError {
    js_error_from_app_error(AppError::new(code.to_string(), message, details))
}

fn js_error_from_to_app_error<E: ToAppError>(e: E, details: Option<String>) -> JsError {
    js_error_from_app_error(e.to_app_error(details))
}

use std::str::FromStr;

fn parse_csv_to_vec<T>(s: &str) -> std::result::Result<Vec<T>, JsError>
where
    T: FromStr,
    T::Err: ToString,
{
    let s = s.trim();
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',')
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .map(|p| p.parse::<T>().map_err(|e| JsError::new(&e.to_string())))
        .collect::<std::result::Result<Vec<_>, _>>()
}

fn vec_to_csv<T>(v: Vec<T>) -> String
where
    T: ToString,
{
    v.into_iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_from_str<T>(s: &str) -> std::result::Result<T, JsError>
where
    T: FromStr,
    T::Err: ToString,
{
    s.parse::<T>().map_err(|e| JsError::new(&e.to_string()))
}

fn encode_to_string<T>(value: T) -> String
where
    T: ToString,
{
    value.to_string()
}

#[wasm_bindgen]
pub struct WasmMachineLearningApi(pub(crate) MachineLearningApi);

impl WasmMachineLearningApi {
    pub fn inner(&self) -> &MachineLearningApi {
        &self.0
    }
}

#[wasm_bindgen]
impl WasmMachineLearningApi {
    #[wasm_bindgen(js_name = toString)]
    pub fn to_string(&self) -> String {
        stringify!(MachineLearningApi).to_string()
    }
}

#[wasm_bindgen]
impl WasmMachineLearningApi {
    pub fn predict_classes(
        weights: Vec<f64>,
        features: Vec<f64>,
        width: usize,
        hidden: usize,
        classes: usize,
    ) -> std::result::Result<Vec<f64>, JsError> {
        MachineLearningApi::predict_classes(weights, features, width, hidden, classes)
            .map_err(|e| JsError::new(&format!("{:?}", e)))
    }
    pub fn train_epoch(
        weights: Vec<f64>,
        features: Vec<f64>,
        labels: Vec<f64>,
        width: usize,
        hidden: usize,
        classes: usize,
        rate: f64,
    ) -> std::result::Result<Vec<f64>, JsError> {
        MachineLearningApi::train_epoch(weights, features, labels, width, hidden, classes, rate)
            .map_err(|e| JsError::new(&format!("{:?}", e)))
    }
}
