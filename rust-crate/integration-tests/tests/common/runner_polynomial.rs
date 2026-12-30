// --- Auto-generated Test Runner ---
#![allow(unused_imports)]
#![allow(non_snake_case)]
#![allow(unused_mut)]
#![allow(clippy::match_single_binding)]
#![allow(unused_variables)]

use polynomial::prelude::*;
use polynomial::*;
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
        "PolynomialApi::solve_rational" => {
            let arg0 = inputs[0].to_string();

            let result = PolynomialApi::solve_rational(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "PolynomialApi::find_roots_symbolic_expr" => {
            let arg0 = inputs[0].to_string();

            let result =
                PolynomialApi::find_roots_symbolic_expr(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "PolynomialApi::evaluate_expression" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();

            let result =
                PolynomialApi::evaluate_expression(arg0, arg1).map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "ExactPolynomialApi::solve" => {
            let arg0: ExactPolynomialValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;

            let result = ExactPolynomialApi::solve(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        _ => Err(format!("Unknown function: {}", func_key)),
    }
}
