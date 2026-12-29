// --- Auto-generated Test Runner ---
#![allow(unused_imports)]
#![allow(non_snake_case)]
#![allow(unused_mut)]
#![allow(clippy::match_single_binding)]
#![allow(unused_variables)]

use lti_systems::prelude::*;
use lti_systems::*;
use std::collections::{BTreeMap, HashMap};
use std::str::FromStr;

fn vec_to_csv<T: ToString>(v: &[T]) -> String {
    v.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

pub fn run_dynamic_test(func_key: &str, inputs: &[String]) -> std::result::Result<String, String> {
    match func_key {
        "LtiSystemsApi::evaluate_transfer_expression" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();

            let result = LtiSystemsApi::evaluate_transfer_expression(arg0, arg1)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        _ => Err(format!("Unknown function: {}", func_key)),
    }
}
