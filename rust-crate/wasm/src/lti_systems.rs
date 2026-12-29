// --- Auto-generated Wasm Wrapper ---
#![allow(non_snake_case)]
#![allow(unused_imports)]

use std::collections::{BTreeMap, HashMap};
use wasm_bindgen::prelude::*;
extern crate common as grath_common;
use grath_common::prelude::*;
use lti_systems::prelude::*;
use lti_systems::*;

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
pub struct WasmLtiSystemsApi(pub(crate) LtiSystemsApi);

impl WasmLtiSystemsApi {
    pub fn inner(&self) -> &LtiSystemsApi {
        &self.0
    }
}

#[wasm_bindgen]
impl WasmLtiSystemsApi {
    #[wasm_bindgen(js_name = toString)]
    pub fn to_string(&self) -> String {
        stringify!(LtiSystemsApi).to_string()
    }
}

#[wasm_bindgen]
impl WasmLtiSystemsApi {
    pub fn discrete_response(
        expression: String,
        definitions: String,
        period: f64,
        omega: Vec<f64>,
        count: usize,
    ) -> std::result::Result<String, JsError> {
        LtiSystemsApi::discrete_response(expression, definitions, period, omega, count)
            .map_err(|e| JsError::new(&format!("{:?}", e)))
    }
    pub fn stability_margins(
        expression: String,
        definitions: String,
        low: f64,
        high: f64,
    ) -> std::result::Result<String, JsError> {
        LtiSystemsApi::stability_margins(expression, definitions, low, high)
            .map_err(|e| JsError::new(&format!("{:?}", e)))
    }
    pub fn time_response(
        expression: String,
        definitions: String,
        duration: f64,
        count: usize,
    ) -> std::result::Result<Vec<f64>, JsError> {
        LtiSystemsApi::time_response(expression, definitions, duration, count)
            .map_err(|e| JsError::new(&format!("{:?}", e)))
    }
    pub fn pole_zero_map(
        expression: String,
        definitions: String,
    ) -> std::result::Result<Vec<f64>, JsError> {
        LtiSystemsApi::pole_zero_map(expression, definitions)
            .map_err(|e| JsError::new(&format!("{:?}", e)))
    }
    pub fn evaluate_transfer_expression(
        expression: String,
        definitions: String,
    ) -> std::result::Result<String, JsError> {
        LtiSystemsApi::evaluate_transfer_expression(expression, definitions)
            .map_err(|e| JsError::new(&format!("{:?}", e)))
    }
    pub fn frequency_response(
        expression: String,
        definitions: String,
        omega: Vec<f64>,
    ) -> std::result::Result<Vec<f64>, JsError> {
        LtiSystemsApi::frequency_response(expression, definitions, omega)
            .map_err(|e| JsError::new(&format!("{:?}", e)))
    }
}
