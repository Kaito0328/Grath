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
        "LtiSystemsApi::frequency_response" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let raw = inputs[2].trim();
            let raw = raw.trim_start_matches('[').trim_end_matches(']');
            let arg2 = if raw.is_empty() {
                Vec::new()
            } else {
                raw.split(',')
                    .map(|s| s.trim().parse())
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|e| format!("Parse arg2 Vec error: {}", e))?
            };

            let result = LtiSystemsApi::frequency_response(arg0, arg1, arg2)
                .map_err(|e| format!("{:?}", e))?;
            Ok(vec_to_csv(&result))
        }
        "LtiSystemsApi::time_response" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;

            let result = LtiSystemsApi::time_response(arg0, arg1, arg2, arg3)
                .map_err(|e| format!("{:?}", e))?;
            Ok(vec_to_csv(&result))
        }
        "LtiSystemsApi::pole_zero_map" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();

            let result =
                LtiSystemsApi::pole_zero_map(arg0, arg1).map_err(|e| format!("{:?}", e))?;
            Ok(vec_to_csv(&result))
        }
        "LtiSystemsApi::stability_margins" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;

            let result = LtiSystemsApi::stability_margins(arg0, arg1, arg2, arg3)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "LtiSystemsApi::discrete_response" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let raw = inputs[3].trim();
            let raw = raw.trim_start_matches('[').trim_end_matches(']');
            let arg3 = if raw.is_empty() {
                Vec::new()
            } else {
                raw.split(',')
                    .map(|s| s.trim().parse())
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|e| format!("Parse arg3 Vec error: {}", e))?
            };
            let arg4 = inputs[4]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg4 error: {}", e))?;

            let result = LtiSystemsApi::discrete_response(arg0, arg1, arg2, arg3, arg4)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        _ => Err(format!("Unknown function: {}", func_key)),
    }
}
