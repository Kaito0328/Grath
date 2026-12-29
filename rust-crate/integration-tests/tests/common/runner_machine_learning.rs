// --- Auto-generated Test Runner ---
#![allow(unused_imports)]
#![allow(non_snake_case)]
#![allow(unused_mut)]
#![allow(clippy::match_single_binding)]
#![allow(unused_variables)]

use machine_learning::prelude::*;
use machine_learning::*;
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
        "MachineLearningApi::predict_classes" => {
            let raw = inputs[0].trim();
            let raw = raw.trim_start_matches('[').trim_end_matches(']');
            let arg0 = if raw.is_empty() {
                Vec::new()
            } else {
                raw.split(',')
                    .map(|s| s.trim().parse())
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|e| format!("Parse arg0 Vec error: {}", e))?
            };
            let raw = inputs[1].trim();
            let raw = raw.trim_start_matches('[').trim_end_matches(']');
            let arg1 = if raw.is_empty() {
                Vec::new()
            } else {
                raw.split(',')
                    .map(|s| s.trim().parse())
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|e| format!("Parse arg1 Vec error: {}", e))?
            };
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;
            let arg4 = inputs[4]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg4 error: {}", e))?;

            let result = MachineLearningApi::predict_classes(arg0, arg1, arg2, arg3, arg4)
                .map_err(|e| format!("{:?}", e))?;
            Ok(vec_to_csv(&result))
        }
        "MachineLearningApi::train_epoch" => {
            let raw = inputs[0].trim();
            let raw = raw.trim_start_matches('[').trim_end_matches(']');
            let arg0 = if raw.is_empty() {
                Vec::new()
            } else {
                raw.split(',')
                    .map(|s| s.trim().parse())
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|e| format!("Parse arg0 Vec error: {}", e))?
            };
            let raw = inputs[1].trim();
            let raw = raw.trim_start_matches('[').trim_end_matches(']');
            let arg1 = if raw.is_empty() {
                Vec::new()
            } else {
                raw.split(',')
                    .map(|s| s.trim().parse())
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|e| format!("Parse arg1 Vec error: {}", e))?
            };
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
            let arg3 = inputs[3]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;
            let arg4 = inputs[4]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg4 error: {}", e))?;
            let arg5 = inputs[5]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg5 error: {}", e))?;
            let arg6 = inputs[6]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg6 error: {}", e))?;

            let result = MachineLearningApi::train_epoch(arg0, arg1, arg2, arg3, arg4, arg5, arg6)
                .map_err(|e| format!("{:?}", e))?;
            Ok(vec_to_csv(&result))
        }
        _ => Err(format!("Unknown function: {}", func_key)),
    }
}
