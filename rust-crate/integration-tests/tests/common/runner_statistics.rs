// --- Auto-generated Test Runner ---
#![allow(unused_imports)]
#![allow(non_snake_case)]
#![allow(unused_mut)]
#![allow(clippy::match_single_binding)]
#![allow(unused_variables)]

use statistics::*;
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
        "StatisticsApi::get_descriptive_stats" => {
            let arg0 = inputs[0].to_string();

            let result =
                StatisticsApi::get_descriptive_stats(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_simple_linear_regression" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();

            let result = StatisticsApi::run_simple_linear_regression(arg0, arg1)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_ols_solve_linear_system" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();

            let result = StatisticsApi::run_ols_solve_linear_system(arg0, arg1)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_ridge_regression" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;

            let result = StatisticsApi::run_ridge_regression(arg0, arg1, arg2)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_lasso_regression" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;
            let arg4 = inputs[4]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg4 error: {}", e))?;

            let result = StatisticsApi::run_lasso_regression(arg0, arg1, arg2, arg3, arg4)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_bayesian_estimation" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2].to_string();
            let arg3 = inputs[3].to_string();
            let arg4 = inputs[4].to_string();

            let result = StatisticsApi::run_bayesian_estimation(arg0, arg1, arg2, arg3, arg4)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_bayesian_em" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;

            let result = StatisticsApi::run_bayesian_em(arg0, arg1, arg2, arg3)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_z_test_proportion" => {
            let arg0 = inputs[0]
                .parse::<u64>()
                .map_err(|e| format!("Parse arg0 error: {}", e))?;
            let arg1 = inputs[1]
                .parse::<u64>()
                .map_err(|e| format!("Parse arg1 error: {}", e))?;
            let arg2 = inputs[2]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3].to_string();
            let arg4 = inputs[4]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg4 error: {}", e))?;

            let result = StatisticsApi::run_z_test_proportion(arg0, arg1, arg2, arg3, arg4)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_logistic_regression" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;

            let result = StatisticsApi::run_logistic_regression(arg0, arg1, arg2, arg3)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::logistic_predict_proba" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();

            let result = StatisticsApi::logistic_predict_proba(arg0, arg1)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::logistic_predict" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();

            let result =
                StatisticsApi::logistic_predict(arg0, arg1).map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_kalman_filter" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2].to_string();
            let arg3 = inputs[3].to_string();
            let arg4 = inputs[4].to_string();
            let arg5 = inputs[5].to_string();
            let arg6 = inputs[6].to_string();

            let result = StatisticsApi::run_kalman_filter(arg0, arg1, arg2, arg3, arg4, arg5, arg6)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_gmm_fit" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg1 error: {}", e))?;
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;

            let result = StatisticsApi::run_gmm_fit(arg0, arg1, arg2, arg3)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_gmm_pdf" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;
            let arg4 = inputs[4]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg4 error: {}", e))?;

            let result = StatisticsApi::run_gmm_pdf(arg0, arg1, arg2, arg3, arg4)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_gmm_log_pdf" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;
            let arg4 = inputs[4]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg4 error: {}", e))?;

            let result = StatisticsApi::run_gmm_log_pdf(arg0, arg1, arg2, arg3, arg4)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_gmm_predict_proba" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;
            let arg4 = inputs[4]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg4 error: {}", e))?;

            let result = StatisticsApi::run_gmm_predict_proba(arg0, arg1, arg2, arg3, arg4)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_gmm_predict" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;
            let arg4 = inputs[4]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg4 error: {}", e))?;

            let result = StatisticsApi::run_gmm_predict(arg0, arg1, arg2, arg3, arg4)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_bayesian_estimation_with_precision" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2].to_string();
            let arg3 = inputs[3].to_string();
            let arg4 = inputs[4].to_string();

            let result =
                StatisticsApi::run_bayesian_estimation_with_precision(arg0, arg1, arg2, arg3, arg4)
                    .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_chisq_gof" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2].to_string();

            let result =
                StatisticsApi::run_chisq_gof(arg0, arg1, arg2).map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_one_sample_t_test" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg1 error: {}", e))?;
            let arg2 = inputs[2].to_string();
            let arg3 = inputs[3]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;

            let result = StatisticsApi::run_one_sample_t_test(arg0, arg1, arg2, arg3)
                .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::evaluate_expression" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();

            let result =
                StatisticsApi::evaluate_expression(arg0, arg1).map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatisticsApi::run_kalman_filter_step" => {
            let arg0 = inputs[0].to_string();
            let arg1 = inputs[1].to_string();
            let arg2 = inputs[2].to_string();
            let arg3 = inputs[3].to_string();
            let arg4 = inputs[4].to_string();
            let arg5 = inputs[5].to_string();
            let arg6 = inputs[6].to_string();

            let result =
                StatisticsApi::run_kalman_filter_step(arg0, arg1, arg2, arg3, arg4, arg5, arg6)
                    .map_err(|e| format!("{:?}", e))?;
            Ok(result.to_string())
        }
        "StatSampleApi::describe" => {
            let arg0: StatSampleValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;

            let result = StatSampleApi::describe(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "SamplePairApi::simple_linear_regression" => {
            let arg0: SamplePairValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;

            let result =
                SamplePairApi::simple_linear_regression(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "LinearSystemApi::ols_solve_linear_system" => {
            let arg0: LinearSystemValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;

            let result =
                LinearSystemApi::ols_solve_linear_system(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "RegressionDataApi::ridge_regression" => {
            let arg0: RegressionDataValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;
            let arg1 = inputs[1]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg1 error: {}", e))?;

            let result =
                RegressionDataApi::ridge_regression(arg0, arg1).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "RegressionDataApi::lasso_regression" => {
            let arg0: RegressionDataValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;
            let arg1 = inputs[1]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg1 error: {}", e))?;
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;

            let result = RegressionDataApi::lasso_regression(arg0, arg1, arg2, arg3)
                .map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "RegressionDataApi::logistic_regression" => {
            let arg0: RegressionDataValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;
            let arg1 = inputs[1]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg1 error: {}", e))?;
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;

            let result = RegressionDataApi::logistic_regression(arg0, arg1, arg2)
                .map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "KalmanSeriesApi::kalman_filter" => {
            let arg0: KalmanSeriesValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;

            let result = KalmanSeriesApi::kalman_filter(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "MixtureDataApi::gmm_fit" => {
            let arg0: MixtureDataValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;
            let arg1 = inputs[1]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg1 error: {}", e))?;
            let arg2 = inputs[2]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;
            let arg3 = inputs[3]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg3 error: {}", e))?;

            let result =
                MixtureDataApi::gmm_fit(arg0, arg1, arg2, arg3).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "BayesianDataApi::bayesian_estimation" => {
            let arg0: BayesianDataValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;

            let result =
                BayesianDataApi::bayesian_estimation(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "BayesianPrecisionDataApi::bayesian_estimation_with_precision" => {
            let arg0: BayesianPrecisionDataValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;

            let result = BayesianPrecisionDataApi::bayesian_estimation_with_precision(arg0)
                .map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "BayesianEmDataApi::bayesian_em" => {
            let arg0: BayesianEmDataValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;
            let arg1 = inputs[1]
                .parse::<usize>()
                .map_err(|e| format!("Parse arg1 error: {}", e))?;
            let arg2 = inputs[2]
                .parse::<f64>()
                .map_err(|e| format!("Parse arg2 error: {}", e))?;

            let result =
                BayesianEmDataApi::bayesian_em(arg0, arg1, arg2).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        "KalmanStepApi::advance" => {
            let arg0: KalmanStepValue = serde_json::from_str(&inputs[0])
                .map_err(|e| format!("Parse DTO arg0 error: {}", e))?;

            let result = KalmanStepApi::advance(arg0).map_err(|e| format!("{:?}", e))?;
            Ok(serde_json::to_string(&result).map_err(|e| e.to_string())?)
        }
        _ => Err(format!("Unknown function: {}", func_key)),
    }
}
