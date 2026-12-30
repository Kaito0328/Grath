use crate::continuous_stats::Stats as ContStats;
use crate::distribution::continuous::core::Distribution as ContDist;
use crate::distribution::discrete::core::Distribution as DiscDist;
use crate::error::{Result, StatisticsError};
use crate::hypothesis::{
    chisq_gof, chisq_independence, correlation_t_test, f_test_variance_ratio, kruskal_wallis,
    mann_whitney_u, one_sample_t, one_way_anova, two_sample_t_pooled, two_sample_t_welch,
    wilcoxon_signed_rank, z_test_proportion, z_test_two_proportions, Tail, TestResult,
};
use crate::modeling::{
    bayesian_estimation, bayesian_estimation_with_precision, lasso_regression, logistic_predict,
    logistic_predict_proba, logistic_regression, ridge_regression,
    run_bayesian_em as run_bayesian_em_model, run_gmm_fit as run_gmm_fit_model,
    run_gmm_log_pdf as run_gmm_log_pdf_model, run_gmm_pdf as run_gmm_pdf_model,
    run_gmm_predict as run_gmm_predict_model, run_gmm_predict_proba as run_gmm_predict_proba_model,
    run_kalman_filter as run_kalman_filter_model, simple_linear_regression,
    solve_linear_system_ols, BayesianEmResult, BayesianPosteriorResult, GaussianMixtureFitResult,
    KalmanFilterRunResult, LogisticRegressionResult, RegressionResult, RegularizedRegressionResult,
};
use crate::plot;
use common::prelude::GrathCrateApi;
use linalg::{Matrix, Vector};
use rand::Rng;
use serde::Serialize;

use common::prelude::{GrathDto, GrathTypeApi};
mod distributions;
mod kalman;
pub use kalman::*;
mod legacy;
mod legacy_models;
mod models;
mod parsing;
mod results;
mod samples;
pub use models::*;
use parsing::*;
pub use results::*;
pub use samples::*;
pub struct StatisticsApi;

impl GrathCrateApi for StatisticsApi {
    const CRATE_NAME: &'static str = "statistics";
}

impl StatisticsApi {
    pub fn evaluate_expression(
        expression: String,
        definitions: String,
    ) -> std::result::Result<String, String> {
        let mut e = algebraic::expr::scalar_evaluator();
        e.define(&definitions, algebraic::expr::finite)?;
        use crate::distribution::continuous::{core::Distribution, normal::Normal};
        for (name, cdf) in [("normal_pdf", false), ("normal_cdf", true)] {
            e.functions.insert(
                name.into(),
                Box::new(move |args| match args {
                    [x, m, s] => {
                        let n = Normal::new(*m, *s).map_err(|err| err.to_string())?;
                        Ok(if cdf { n.cdf(*x) } else { n.pdf(*x) })
                    }
                    _ => Err("Expected x, mean, std".into()),
                }),
            );
        }
        let result = e.evaluate(&expression)?;
        if !result.is_finite() {
            return Err("Non-finite result".into());
        }
        Ok(result.to_string())
    }
}
